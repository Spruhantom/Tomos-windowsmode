//! GTK-independent presentation state for the M2 desktop controller.
//!
//! This crate deliberately contains no GTK or libvirt calls. The GTK main
//! thread can consume snapshots while a worker performs backend operations.

use winmode_core::{VmAction, VmState, VmStatus};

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

impl DashboardState {
    pub fn from_result(result: Result<VmStatus, impl std::fmt::Display>) -> Self {
        match result {
            Ok(status) if status.state == VmState::Missing => {
                Self::Missing { domain: status.domain }
            }
            Ok(status) => Self::Ready(status.into()),
            Err(error) => Self::Unavailable {
                message: error.to_string(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let state = DashboardState::from_result(
            Err::<VmStatus, _>("permission denied by libvirt"),
        );
        assert_eq!(
            state,
            DashboardState::Unavailable {
                message: "permission denied by libvirt".into()
            }
        );
    }
}
