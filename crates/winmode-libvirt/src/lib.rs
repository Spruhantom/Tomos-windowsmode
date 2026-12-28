use virt::{
    connect::Connect,
    domain::{Domain, DomainState, DomainStateEnum},
    enumutil::Enum,
    error::{clear_error_callback, ErrorNumber},
};
use winmode_core::{VmBackend, VmError, VmState, VmStatus};

pub struct LibvirtBackend {
    connection: Connect,
    domain: String,
}

impl LibvirtBackend {
    pub fn connect(uri: &str, domain: &str) -> Result<Self, VmError> {
        if uri.trim().is_empty() || domain.trim().is_empty() || domain.chars().any(char::is_control)
        {
            return Err(VmError::ConfigurationInvalid(
                "invalid libvirt URI or domain name".into(),
            ));
        }
        clear_error_callback();
        let connection = Connect::open(Some(uri)).map_err(classify_error)?;
        Ok(Self {
            connection,
            domain: domain.to_owned(),
        })
    }

    fn with_domain<T>(&self, f: impl FnOnce(&Domain) -> Result<T, VmError>) -> Result<T, VmError> {
        let domain = self
            .connection
            .lookup_domain_by_name(&self.domain)
            .map_err(|e| classify_domain_error(&self.domain, e))?;
        f(&domain)
    }
}

fn classify_error(error: virt::error::Error) -> VmError {
    let message = error.to_string();
    let code = error.code();
    if code.is(ErrorNumber::AccessDenied)
        || code.is(ErrorNumber::OperationDenied)
        || code.is(ErrorNumber::AuthFailed)
    {
        VmError::PermissionDenied(message)
    } else if code.is(ErrorNumber::OperationTimeout) {
        VmError::OperationTimedOut(message)
    } else if code.is(ErrorNumber::NoConnect) || code.is(ErrorNumber::InvalidConn) {
        VmError::LibvirtUnavailable(message)
    } else if code.is(ErrorNumber::NoDomain) {
        VmError::DomainNotFound(message)
    } else {
        VmError::BackendFailure(message)
    }
}
fn classify_domain_error(name: &str, error: virt::error::Error) -> VmError {
    if error.code().is(ErrorNumber::NoDomain) {
        VmError::DomainNotFound(name.to_owned())
    } else {
        classify_error(error)
    }
}

fn map_state(state: DomainStateEnum) -> VmState {
    match state {
        Enum::Known(DomainState::Running | DomainState::Blocked) => VmState::Running,
        Enum::Known(DomainState::Paused | DomainState::PMSuspended) => VmState::Paused,
        Enum::Known(DomainState::Shutdown) => VmState::ShuttingDown,
        Enum::Known(DomainState::Crashed) => VmState::Crashed,
        Enum::Known(DomainState::Shutoff) => VmState::Defined,
        Enum::Known(DomainState::NoState) | Enum::Unknown(_) => VmState::Unknown,
    }
}

impl VmBackend for LibvirtBackend {
    fn status(&self) -> Result<VmStatus, VmError> {
        self.with_domain(|domain| {
            let info = domain.info().map_err(classify_error)?;
            let (raw_state, _) = domain.state().map_err(classify_error)?;
            let mut state = map_state(raw_state);
            if state == VmState::Defined && domain.has_managed_save(0).map_err(classify_error)? {
                state = VmState::Saved;
            }
            Ok(VmStatus {
                domain: self.domain.clone(),
                state,
                vcpus: Some(info.nr_virt_cpu),
                memory_kib: Some(info.max_mem),
            })
        })
    }
    fn start(&self) -> Result<(), VmError> {
        self.with_domain(|d| d.create().map_err(classify_error))
    }
    fn pause(&self) -> Result<(), VmError> {
        self.with_domain(|d| d.suspend().map_err(classify_error))
    }
    fn resume(&self) -> Result<(), VmError> {
        self.with_domain(|d| d.resume().map_err(classify_error))
    }
    fn save(&self) -> Result<(), VmError> {
        self.with_domain(|d| d.managed_save(0).map_err(classify_error))
    }
    fn shutdown(&self) -> Result<(), VmError> {
        self.with_domain(|d| d.shutdown().map_err(classify_error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maps_libvirt_domain_states() {
        assert_eq!(
            map_state(Enum::Known(DomainState::Running)),
            VmState::Running
        );
        assert_eq!(
            map_state(Enum::Known(DomainState::Blocked)),
            VmState::Running
        );
        assert_eq!(map_state(Enum::Known(DomainState::Paused)), VmState::Paused);
        assert_eq!(
            map_state(Enum::Known(DomainState::PMSuspended)),
            VmState::Paused
        );
        assert_eq!(
            map_state(Enum::Known(DomainState::Shutdown)),
            VmState::ShuttingDown
        );
        assert_eq!(
            map_state(Enum::Known(DomainState::Shutoff)),
            VmState::Defined
        );
        assert_eq!(
            map_state(Enum::Known(DomainState::Crashed)),
            VmState::Crashed
        );
        assert_eq!(map_state(Enum::Unknown(99)), VmState::Unknown);
    }
}
