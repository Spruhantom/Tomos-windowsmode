# TomOS porting plan

## Imported baseline

The upstream host-side Python implementation, guest-side Windows helper, Qt/QML setup UI, QEMU/libvirt templates, system service definitions and Debian packaging metadata have been copied into `upstream/wildos-winmode/`.

## Blocking work before a TomOS release

1. **Remove Wild OS runtime coupling.** Replace `/usr/lib/wildos`, `/var/lib/wildos`, `/usr/share/wildos`, `org.wildos.*` D-Bus/polkit identifiers, systemd unit names and desktop IDs with a documented TomOS namespace. Migrate existing user state safely.
2. **Replace unavailable integrations.** The upstream package references `wildos-ui` and `wildos-rdp`; provide TomOS equivalents or explicit compatibility interfaces. Remove assumptions about Wild OS Settings and taskbar APIs.
3. **Packaging.** Split the core service, user agent, setup UI and optional runtime dependencies. Add and test packages/installers for the TomOS-supported distributions instead of reusing the Debian package unchanged.
4. **Security review.** Audit privileged D-Bus methods, polkit actions, libvirt XML, guest-agent channels, firewall rules, shared-folder permissions, ISO acquisition and all host/guest command execution.
5. **Hardware and lifecycle tests.** Test on real TomOS hardware with KVM enabled: fresh setup, launch/close, idle pause, save/restore, shutdown/recovery, networking isolation and failed guest startup.
6. **Optional device features.** Add opt-in USB, printer, camera/microphone and GPU passthrough only after isolation and recovery tests pass.

## Release gate

Do not call this feature ready until the package installs cleanly on supported TomOS systems, all upstream tests that remain applicable pass, TomOS-specific tests cover the service lifecycle and security boundaries, and a real Windows 11 Pro guest has been tested on physical hardware.
