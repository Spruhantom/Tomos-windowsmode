use virt::{connect::Connect, sys};
use winmode_core::{VmAction, VmBackend, VmManager, VmState};
use winmode_libvirt::LibvirtBackend;

#[test]
fn native_libvirt_test_driver_runs_a_disposable_vm_lifecycle() {
    let connection = match Connect::open(Some("test:///default")) {
        Ok(connection) => connection,
        Err(error) => {
            eprintln!("skipping optional test-driver check; driver unavailable: {error}");
            return;
        }
    };

    let name = format!("tomos-winmode-m1-test-{}", std::process::id());
    let xml = format!(
        "<domain type='test'><name>{name}</name><memory unit='KiB'>1024</memory><vcpu>1</vcpu><os><type>hvm</type></os></domain>"
    );
    let fixture = connection
        .define_domain_xml(&xml)
        .expect("test driver should define an isolated fixture domain");

    let result = (|| {
        let backend = LibvirtBackend::connect("test:///default", &name)?;
        let manager = VmManager::new(backend);
        assert_eq!(manager.status()?.state, VmState::Defined);
        manager.perform(VmAction::Start)?;
        assert_eq!(manager.status()?.state, VmState::Running);
        manager.perform(VmAction::Pause)?;
        assert_eq!(manager.status()?.state, VmState::Paused);
        manager.perform(VmAction::Resume)?;
        assert_eq!(manager.status()?.state, VmState::Running);
        manager.perform(VmAction::Shutdown)?;
        assert_ne!(manager.status()?.state, VmState::Running);
        Ok::<(), winmode_core::VmError>(())
    })();

    // This is a throwaway test-driver domain, never a host QEMU guest.
    let _ = fixture.destroy();
    let _ = fixture.undefine();
    result.expect("native adapter should complete disposable test-driver lifecycle");
}
