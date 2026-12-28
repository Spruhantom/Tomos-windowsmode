//! GTK-independent presentation state for the M2 desktop controller.
//!
//! This crate deliberately contains no GTK or libvirt calls. The GTK main
//! thread can consume snapshots while a worker performs backend operations.

use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender, TryRecvError},
        Arc,
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use winmode_core::{VmAction, VmBackend, VmError, VmManager, VmState, VmStatus};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActionAvailability {
    pub start: bool,
    pub pause: bool,
    pub resume: bool,
    pub save: bool,
    pub shutdown: bool,
}

impl ActionAvailability {
    pub const fn for_state(state: VmState, busy: bool) -> Self {
        if busy {
            return Self::disabled();
        }

        Self {
            start: matches!(state, VmState::Defined | VmState::Saved),
            pause: matches!(state, VmState::Running),
            resume: matches!(state, VmState::Paused),
            save: matches!(state, VmState::Running),
            shutdown: matches!(state, VmState::Running),
        }
    }

    pub const fn disabled() -> Self {
        Self {
            start: false,
            pause: false,
            resume: false,
            save: false,
            shutdown: false,
        }
    }

    pub const fn allows(self, action: VmAction) -> bool {
        match action {
            VmAction::Start => self.start,
            VmAction::Pause => self.pause,
            VmAction::Resume => self.resume,
            VmAction::Save => self.save,
            VmAction::Shutdown => self.shutdown,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DashboardSnapshot {
    pub domain: String,
    pub state: VmState,
    pub vcpus: Option<u32>,
    pub memory_kib: Option<u64>,
}

impl From<VmStatus> for DashboardSnapshot {
    fn from(status: VmStatus) -> Self {
        Self {
            domain: status.domain,
            state: status.state,
            vcpus: status.vcpus,
            memory_kib: status.memory_kib,
        }
    }
}

impl DashboardSnapshot {
    pub const fn actions(&self, busy: bool) -> ActionAvailability {
        ActionAvailability::for_state(self.state, busy)
    }

    pub fn memory_mib(&self) -> Option<u64> {
        self.memory_kib.map(|kib| kib / 1024)
    }

    pub const fn state_label(&self) -> &'static str {
        self.state.as_str()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DashboardState {
    Loading,
    Ready(DashboardSnapshot),
    Unavailable { message: String },
    Missing { domain: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnectionState {
    Checking,
    Connected,
    DomainMissing { domain: String },
    Unavailable { message: String },
}

impl ConnectionState {
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Checking => "Checking connection",
            Self::Connected => "Connected",
            Self::DomainMissing { .. } => "VM not found",
            Self::Unavailable { .. } => "Connection unavailable",
        }
    }

    pub const fn is_connected(&self) -> bool {
        matches!(self, Self::Connected)
    }
}

impl DashboardState {
    pub fn connection_state(&self) -> ConnectionState {
        match self {
            Self::Loading => ConnectionState::Checking,
            Self::Ready(_) => ConnectionState::Connected,
            Self::Missing { domain } => ConnectionState::DomainMissing {
                domain: domain.clone(),
            },
            Self::Unavailable { message } => ConnectionState::Unavailable {
                message: message.clone(),
            },
        }
    }

    pub fn from_result(result: Result<VmStatus, impl std::fmt::Display>) -> Self {
        match result {
            Ok(status) if status.state == VmState::Missing => Self::Missing {
                domain: status.domain,
            },
            Ok(status) => Self::Ready(status.into()),
            Err(error) => Self::Unavailable {
                message: error.to_string(),
            },
        }
    }
}

/// Events delivered to the GTK main thread by the background VM worker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ControllerEvent {
    Snapshot(DashboardState),
    OperationStarted(VmAction),
    OperationFinished {
        action: VmAction,
        result: Result<(), VmError>,
    },
}

enum ControllerCommand {
    Refresh,
    Perform(VmAction),
}

/// A single-owner worker for blocking VM operations.
///
/// The backend and manager live entirely on the worker thread. The UI sends
/// commands and polls events from its main loop; it never calls libvirt itself.
pub struct VmController {
    commands: Option<Sender<ControllerCommand>>,
    events: Receiver<ControllerEvent>,
    worker: Option<JoinHandle<()>>,
    operation_pending: Arc<AtomicBool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControllerError {
    Busy,
    Unavailable,
}

impl VmController {
    pub fn spawn<B>(backend: B) -> Self
    where
        B: VmBackend + Send + 'static,
    {
        let (command_tx, command_rx) = mpsc::channel();
        let (event_tx, event_rx) = mpsc::channel();
        let operation_pending = Arc::new(AtomicBool::new(false));
        let worker = thread::Builder::new()
            .name("tomos-winmode-vm-worker".into())
            .spawn(move || worker_loop(VmManager::new(backend), command_rx, event_tx))
            .expect("failed to start TomOS Windows Mode VM worker");

        Self {
            commands: Some(command_tx),
            events: event_rx,
            worker: Some(worker),
            operation_pending,
        }
    }

    pub fn refresh(&self) -> Result<(), ControllerError> {
        self.send(ControllerCommand::Refresh)
    }

    pub fn perform(&self, action: VmAction) -> Result<(), ControllerError> {
        self.operation_pending
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map_err(|_| ControllerError::Busy)?;
        if let Err(error) = self.send(ControllerCommand::Perform(action)) {
            self.operation_pending.store(false, Ordering::Release);
            return Err(error);
        }
        Ok(())
    }

    pub fn is_busy(&self) -> bool {
        self.operation_pending.load(Ordering::Acquire)
    }

    fn send(&self, command: ControllerCommand) -> Result<(), ControllerError> {
        self.commands
            .as_ref()
            .ok_or(ControllerError::Unavailable)?
            .send(command)
            .map_err(|_| ControllerError::Unavailable)
    }

    /// Non-blocking event retrieval, suitable for a GLib main-loop tick.
    pub fn try_recv(&self) -> Result<ControllerEvent, TryRecvError> {
        let event = self.events.try_recv()?;
        if matches!(event, ControllerEvent::OperationFinished { .. }) {
            self.operation_pending.store(false, Ordering::Release);
        }
        Ok(event)
    }

    /// Drain every currently queued event without blocking.
    ///
    /// GTK/GLib integrations should call this from the main context and apply
    /// the returned events in order, avoiding a one-event-per-tick backlog.
    pub fn drain_events(&self) -> Vec<ControllerEvent> {
        let mut drained = Vec::new();
        loop {
            match self.events.try_recv() {
                Ok(event) => {
                    if matches!(event, ControllerEvent::OperationFinished { .. }) {
                        self.operation_pending.store(false, Ordering::Release);
                    }
                    drained.push(event);
                }
                Err(TryRecvError::Empty | TryRecvError::Disconnected) => break,
            }
        }
        drained
    }

    /// Optional blocking retrieval for tests and non-GTK front ends.
    pub fn recv_timeout(
        &self,
        timeout: Duration,
    ) -> Result<ControllerEvent, mpsc::RecvTimeoutError> {
        let event = self.events.recv_timeout(timeout)?;
        if matches!(event, ControllerEvent::OperationFinished { .. }) {
            self.operation_pending.store(false, Ordering::Release);
        }
        Ok(event)
    }

    /// Close the command channel and wait for the worker to finish.
    pub fn shutdown(mut self) {
        self.commands.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

impl Drop for VmController {
    fn drop(&mut self) {
        self.commands.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn worker_loop<B: VmBackend>(
    manager: VmManager<B>,
    commands: Receiver<ControllerCommand>,
    events: Sender<ControllerEvent>,
) {
    let _ = events.send(ControllerEvent::Snapshot(DashboardState::from_result(
        manager.status(),
    )));

    while let Ok(command) = commands.recv() {
        match command {
            ControllerCommand::Refresh => {
                let state = DashboardState::from_result(manager.status());
                if events.send(ControllerEvent::Snapshot(state)).is_err() {
                    break;
                }
            }
            ControllerCommand::Perform(action) => {
                if events
                    .send(ControllerEvent::OperationStarted(action))
                    .is_err()
                {
                    break;
                }
                let result = manager.perform(action);
                if events
                    .send(ControllerEvent::OperationFinished {
                        action,
                        result: result.clone(),
                    })
                    .is_err()
                {
                    break;
                }
                let state = DashboardState::from_result(manager.status());
                if events.send(ControllerEvent::Snapshot(state)).is_err() {
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connection_state_distinguishes_loading_missing_and_errors() {
        assert_eq!(
            DashboardState::Loading.connection_state(),
            ConnectionState::Checking
        );
        assert_eq!(
            DashboardState::Missing {
                domain: "tomos-windows".into()
            }
            .connection_state(),
            ConnectionState::DomainMissing {
                domain: "tomos-windows".into()
            }
        );
        assert_eq!(
            DashboardState::Unavailable {
                message: "permission denied".into()
            }
            .connection_state(),
            ConnectionState::Unavailable {
                message: "permission denied".into()
            }
        );
        assert!(ConnectionState::Connected.is_connected());
        assert!(!ConnectionState::Checking.is_connected());
    }

    #[test]
    fn controls_follow_lifecycle_state() {
        let cases = [
            (VmState::Defined, [true, false, false, false, false]),
            (VmState::Saved, [true, false, false, false, false]),
            (VmState::Running, [false, true, false, true, true]),
            (VmState::Paused, [false, false, true, false, false]),
            (VmState::Starting, [false; 5]),
            (VmState::Saving, [false; 5]),
            (VmState::ShuttingDown, [false; 5]),
            (VmState::Crashed, [false; 5]),
            (VmState::Unknown, [false; 5]),
            (VmState::Missing, [false; 5]),
        ];

        for (state, expected) in cases {
            let actions = ActionAvailability::for_state(state, false);
            assert_eq!(
                [
                    actions.start,
                    actions.pause,
                    actions.resume,
                    actions.save,
                    actions.shutdown
                ],
                expected,
                "unexpected controls for {state:?}"
            );
        }
    }

    #[test]
    fn busy_operation_disables_every_action() {
        for state in [
            VmState::Defined,
            VmState::Running,
            VmState::Paused,
            VmState::Saved,
        ] {
            assert_eq!(
                ActionAvailability::for_state(state, true),
                ActionAvailability::disabled()
            );
        }
    }

    #[test]
    fn action_lookup_matches_the_named_control() {
        let actions = ActionAvailability::for_state(VmState::Running, false);
        assert!(!actions.allows(VmAction::Start));
        assert!(actions.allows(VmAction::Pause));
        assert!(actions.allows(VmAction::Save));
        assert!(actions.allows(VmAction::Shutdown));
    }

    #[test]
    fn snapshot_converts_memory_without_losing_raw_value() {
        let snapshot = DashboardSnapshot::from(VmStatus {
            domain: "tomos-windows".into(),
            state: VmState::Running,
            vcpus: Some(4),
            memory_kib: Some(8 * 1024 * 1024),
        });

        assert_eq!(snapshot.memory_mib(), Some(8192));
        assert_eq!(snapshot.state_label(), "running");
        assert_eq!(snapshot.vcpus, Some(4));
    }

    #[test]
    fn result_maps_errors_to_an_actionable_unavailable_state() {
        let state = DashboardState::from_result(Err::<VmStatus, _>("permission denied by libvirt"));
        assert_eq!(
            state,
            DashboardState::Unavailable {
                message: "permission denied by libvirt".into()
            }
        );
    }
}

#[cfg(test)]
mod worker_tests {
    use super::*;

    #[derive(Clone)]
    struct WorkerFake(std::sync::Arc<std::sync::Mutex<VmStatus>>);

    impl WorkerFake {
        fn new(state: VmState) -> Self {
            Self(std::sync::Arc::new(std::sync::Mutex::new(VmStatus {
                domain: "tomos-windows".into(),
                state,
                vcpus: Some(4),
                memory_kib: Some(8 * 1024 * 1024),
            })))
        }
        fn set_state(&self, state: VmState) {
            self.0.lock().unwrap().state = state;
        }
    }

    impl VmBackend for WorkerFake {
        fn status(&self) -> Result<VmStatus, VmError> {
            Ok(self.0.lock().unwrap().clone())
        }
        fn start(&self) -> Result<(), VmError> {
            self.set_state(VmState::Starting);
            Ok(())
        }
        fn pause(&self) -> Result<(), VmError> {
            self.set_state(VmState::Paused);
            Ok(())
        }
        fn resume(&self) -> Result<(), VmError> {
            self.set_state(VmState::Running);
            Ok(())
        }
        fn save(&self) -> Result<(), VmError> {
            self.set_state(VmState::Saved);
            Ok(())
        }
        fn shutdown(&self) -> Result<(), VmError> {
            self.set_state(VmState::ShuttingDown);
            Ok(())
        }
    }

    #[test]
    fn worker_emits_initial_snapshot_and_operation_result() {
        let controller = VmController::spawn(WorkerFake::new(VmState::Running));
        let first = controller.recv_timeout(Duration::from_secs(1)).unwrap();
        assert!(matches!(
            first,
            ControllerEvent::Snapshot(DashboardState::Ready(ref snapshot))
                if snapshot.state == VmState::Running
        ));

        controller.perform(VmAction::Pause).unwrap();
        assert!(controller.is_busy());
        assert_eq!(
            controller.perform(VmAction::Resume),
            Err(ControllerError::Busy)
        );
        assert_eq!(
            controller.recv_timeout(Duration::from_secs(1)).unwrap(),
            ControllerEvent::OperationStarted(VmAction::Pause)
        );
        assert_eq!(
            controller.recv_timeout(Duration::from_secs(1)).unwrap(),
            ControllerEvent::OperationFinished {
                action: VmAction::Pause,
                result: Ok(())
            }
        );
        assert!(matches!(
            controller.recv_timeout(Duration::from_secs(1)).unwrap(),
            ControllerEvent::Snapshot(DashboardState::Ready(ref snapshot))
                if snapshot.state == VmState::Paused
        ));
        assert!(!controller.is_busy());
        controller.shutdown();
    }

    #[test]
    fn drain_events_collects_queued_events_and_clears_busy_state() {
        let controller = VmController::spawn(WorkerFake::new(VmState::Running));
        controller.perform(VmAction::Pause).unwrap();

        let deadline = std::time::Instant::now() + Duration::from_secs(1);
        let events = loop {
            let events = controller.drain_events();
            if events
                .iter()
                .any(|event| matches!(event, ControllerEvent::OperationFinished { .. }))
            {
                break events;
            }
            assert!(
                std::time::Instant::now() < deadline,
                "worker did not finish"
            );
            thread::sleep(Duration::from_millis(5));
        };

        assert!(matches!(events.first(), Some(ControllerEvent::Snapshot(_))));
        assert!(events
            .iter()
            .any(|event| { matches!(event, ControllerEvent::OperationStarted(VmAction::Pause)) }));
        assert!(events.iter().any(|event| {
            matches!(
                event,
                ControllerEvent::OperationFinished {
                    action: VmAction::Pause,
                    result: Ok(())
                }
            )
        }));
        assert!(matches!(
            events.last(),
            Some(ControllerEvent::Snapshot(DashboardState::Ready(
                DashboardSnapshot {
                    state: VmState::Paused,
                    ..
                }
            )))
        ));
        assert!(!controller.is_busy());
        assert!(controller.drain_events().is_empty());
        controller.shutdown();
    }

    #[test]
    fn worker_reports_invalid_actions_without_mutating_vm() {
        let controller = VmController::spawn(WorkerFake::new(VmState::Defined));
        let _initial = controller.recv_timeout(Duration::from_secs(1)).unwrap();
        controller.perform(VmAction::Pause).unwrap();

        assert_eq!(
            controller.recv_timeout(Duration::from_secs(1)).unwrap(),
            ControllerEvent::OperationStarted(VmAction::Pause)
        );
        assert!(matches!(
            controller.recv_timeout(Duration::from_secs(1)).unwrap(),
            ControllerEvent::OperationFinished {
                action: VmAction::Pause,
                result: Err(VmError::InvalidState {
                    action: VmAction::Pause,
                    state: VmState::Defined
                })
            }
        ));
        assert!(matches!(
            controller.recv_timeout(Duration::from_secs(1)).unwrap(),
            ControllerEvent::Snapshot(DashboardState::Ready(ref snapshot))
                if snapshot.state == VmState::Defined
        ));
        controller.shutdown();
    }
}
