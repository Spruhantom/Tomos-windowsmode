use virt::{connect::Connect, sys};
use winmode_core::VmBackend;
use winmode_libvirt::LibvirtBackend;

#[test]
fn native_libvirt_test_driver_lists_and_inspects_a_domain() {
    let connection = match Connect::open(Some("test:///default")) {
        Ok(connection) => connection,
        Err(error) => {
            eprintln!("skipping optional test-driver check; driver unavailable: {error}");
            return;
        }
    };
    let flags = sys::VIR_CONNECT_LIST_DOMAINS_ACTIVE | sys::VIR_CONNECT_LIST_DOMAINS_INACTIVE;
    let domains = connection
        .list_all_domains(flags)
        .expect("test driver should list its fixture domains");
    let domain = domains
        .first()
        .expect("test driver should provide a fixture domain")
        .name()
        .expect("fixture domain should have a name");

    let backend = LibvirtBackend::connect("test:///default", &domain)
        .expect("adapter should connect to the isolated test driver");
    let status = backend
        .status()
        .expect("adapter should inspect the fixture domain");
    assert_eq!(status.domain, domain);
    assert_ne!(status.state.as_str(), "missing");
}
