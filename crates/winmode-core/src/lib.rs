use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VmState {
    Unknown,
    Defined,
    Starting,
    Running,
    Paused,
    Saving,
    Saved,
    ShuttingDown,
    Crashed,
    Missing,
}

impl VmState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Defined => "defined",
            Self::Starting => "starting",
            Self::Running => "running",
            Self::Paused => "paused",
            Self::Saving => "saving",
            Self::Saved => "saved",
            Self::ShuttingDown => "shutting_down",
            Self::Crashed => "crashed",
            Self::Missing => "missing",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VmStatus {
    pub domain: String,
    pub state: VmState,
    pub vcpus: Option<u32>,
    pub memory_kib: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VmAction {
    Start,
    Pause,
    Resume,
    Save,
    Shutdown,
}

impl VmAction {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Pause => "pause",
            Self::Resume => "resume",
            Self::Save => "save",
            Self::Shutdown => "shutdown",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VmError {
    ConfigurationInvalid(String),
    LibvirtUnavailable(String),
    PermissionDenied(String),
    DomainNotFound(String),
    InvalidState { action: VmAction, state: VmState },
    OperationRejected(String),
    OperationTimedOut(String),
    OperationCancelled(String),
    BackendFailure(String),
    UnexpectedBackendResponse(String),
}

impl std::fmt::Display for VmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ConfigurationInvalid(m) => write!(f, "invalid configuration: {m}"),
            Self::LibvirtUnavailable(m) => write!(f, "libvirt unavailable: {m}"),
            Self::PermissionDenied(m) => write!(f, "permission denied: {m}"),
            Self::DomainNotFound(d) => write!(f, "libvirt domain '{d}' was not found"),
            Self::InvalidState { action, state } => write!(
                f,
                "cannot {} a VM in '{}' state",
                action.as_str(),
                state.as_str()
            ),
            Self::OperationRejected(m) => write!(f, "operation rejected: {m}"),
            Self::OperationTimedOut(m) => write!(f, "operation timed out: {m}"),
            Self::OperationCancelled(m) => write!(f, "operation cancelled: {m}"),
            Self::BackendFailure(m) => write!(f, "VM backend failure: {m}"),
            Self::UnexpectedBackendResponse(m) => write!(f, "unexpected libvirt response: {m}"),
        }
    }
}
impl std::error::Error for VmError {}

pub trait VmBackend {
    fn status(&self) -> Result<VmStatus, VmError>;
    fn start(&self) -> Result<(), VmError>;
    fn pause(&self) -> Result<(), VmError>;
    fn resume(&self) -> Result<(), VmError>;
    fn save(&self) -> Result<(), VmError>;
    fn shutdown(&self) -> Result<(), VmError>;
}

/// Serialises lifecycle requests within this manager. A successful action means
/// libvirt accepted the request; refresh status to confirm the final state.
pub struct VmManager<B: VmBackend> {
    backend: B,
    operation_lock: Mutex<()>,
}

impl<B: VmBackend> VmManager<B> {
    pub fn new(backend: B) -> Self {
        Self {
            backend,
            operation_lock: Mutex::new(()),
        }
    }
    pub fn status(&self) -> Result<VmStatus, VmError> {
        self.backend.status()
    }

    pub fn perform(&self, action: VmAction) -> Result<(), VmError> {
        let _guard = self
            .operation_lock
            .lock()
            .map_err(|_| VmError::BackendFailure("lifecycle lock poisoned".into()))?;
        let state = self.backend.status()?.state;
        let allowed = match action {
            VmAction::Start => matches!(state, VmState::Defined | VmState::Saved),
            VmAction::Pause | VmAction::Save | VmAction::Shutdown => state == VmState::Running,
            VmAction::Resume => state == VmState::Paused,
        };
        if !allowed {
            return Err(VmError::InvalidState { action, state });
        }
        match action {
            VmAction::Start => self.backend.start(),
            VmAction::Pause => self.backend.pause(),
            VmAction::Resume => self.backend.resume(),
            VmAction::Save => self.backend.save(),
            VmAction::Shutdown => self.backend.shutdown(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex as M};

    #[derive(Clone)]
    struct Fake(Arc<M<VmStatus>>);
    impl Fake {
        fn new(state: VmState) -> Self {
            Self(Arc::new(M::new(VmStatus {
                domain: "test".into(),
                state,
                vcpus: Some(2),
                memory_kib: Some(4096),
            })))
        }
        fn set(&self, state: VmState) {
            self.0.lock().unwrap().state = state;
        }
    }
    impl VmBackend for Fake {
        fn status(&self) -> Result<VmStatus, VmError> {
            Ok(self.0.lock().unwrap().clone())
        }
        fn start(&self) -> Result<(), VmError> {
            self.set(VmState::Starting);
            Ok(())
        }
        fn pause(&self) -> Result<(), VmError> {
            self.set(VmState::Paused);
            Ok(())
        }
        fn resume(&self) -> Result<(), VmError> {
            self.set(VmState::Running);
            Ok(())
        }
        fn save(&self) -> Result<(), VmError> {
            self.set(VmState::Saved);
            Ok(())
        }
        fn shutdown(&self) -> Result<(), VmError> {
            self.set(VmState::ShuttingDown);
            Ok(())
        }
    }

    #[test]
    fn stable_state_labels() {
        assert_eq!(VmState::ShuttingDown.as_str(), "shutting_down");
    }
    #[test]
    fn invalid_transition_is_rejected() {
        let m = VmManager::new(Fake::new(VmState::Defined));
        assert_eq!(
            m.perform(VmAction::Pause),
            Err(VmError::InvalidState {
                action: VmAction::Pause,
                state: VmState::Defined
            })
        );
    }
    #[test]
    fn valid_lifecycle_transitions() {
        let b = Fake::new(VmState::Defined);
        let m = VmManager::new(b.clone());
        m.perform(VmAction::Start).unwrap();
        assert_eq!(m.status().unwrap().state, VmState::Starting);
        b.set(VmState::Running);
        m.perform(VmAction::Pause).unwrap();
        assert_eq!(m.status().unwrap().state, VmState::Paused);
        m.perform(VmAction::Resume).unwrap();
        assert_eq!(m.status().unwrap().state, VmState::Running);
    }
    #[test]
    fn save_only_allowed_while_running() {
        let m = VmManager::new(Fake::new(VmState::Running));
        m.perform(VmAction::Save).unwrap();
        assert!(matches!(
            m.perform(VmAction::Shutdown),
            Err(VmError::InvalidState { .. })
        ));
    }
}
