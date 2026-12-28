# TomOS Windows Mode — Rust + GTK 4 porting plan

## Product direction

Build TomOS Windows Mode as a native Rust desktop companion application using **GTK 4**. The GTK 4 application is the primary user interface for managing the Windows virtual machine and launching Windows applications from the Linux desktop.

**The KDE Plasma widget has been scrapped.** Do not spend further development time on a Plasma applet, QML interface, Plasma integration or desktop-specific widget. The existing prototype files are historical work only and are not part of the target product; remove them during a later implementation/cleanup pass, not as part of this planning update.

Keep the VM-management logic in Rust and separate it from the GTK interface so the same core can support the graphical app, CLI, background services and tests.

## Target architecture

1. **Rust core and VM manager**
   - Keep libvirt/QEMU/KVM interaction in Rust.
   - Provide a stable internal API for VM status, start, pause, resume, save and shutdown.
   - Add structured errors, operation timeouts, cancellation and reliable state refresh.
   - Keep the existing CLI available as a diagnostic and headless interface.

2. **GTK 4 companion application**
   - Build the desktop application in Rust with gtk-rs (gtk4).
   - Provide a main dashboard showing VM state, resource information and clear lifecycle actions.
   - Add first-run setup, VM configuration, Windows installation/provisioning progress and recovery flows.
   - Provide a Windows application library with search, categories, favourites and launch controls.
   - Use GTK 4 adaptive layouts and standard desktop conventions; avoid dependence on KDE or GNOME-specific shell extensions.
   - Keep UI code separate from VM, provisioning and RemoteApp services.

3. **Windows integration**
   - Port the host-side application discovery and RemoteApp/RDP routing to Rust.
   - Replace the upstream Python/C# guest helper with a maintainable Windows guest component and define a secure host/guest protocol.
   - Support application launch, window lifecycle, clipboard and file-transfer features only with explicit user permissions.
   - Preserve a full Windows desktop/session fallback when individual application forwarding is unavailable.

4. **Virtualisation and security**
   - Use QEMU/KVM and libvirt, with safe VM creation and Windows installation workflows.
   - Review libvirt permissions, polkit authorisation, guest-agent channels, network isolation, shared folders, USB passthrough and command execution.
   - Do not expose privileged VM operations directly to an untrusted UI process; use a narrowly scoped, authenticated service boundary where elevated access is required.

5. **Distribution support**
   - Maintain first-class packaging for Arch Linux, Fedora and NixOS.
   - Declare GTK 4, libadwaita (if adopted), libvirt and other runtime dependencies accurately for each distribution.
   - Validate clean installation, upgrades, removal, desktop launchers, icons, permissions and service setup on all three distributions.
   - Keep the Rust core and GTK application build reproducible from the same Cargo workspace/lockfile.

## Implementation milestones

1. **GTK 4 application foundation**
   - Establish the Rust GTK 4 application structure and application entry point.
   - Create the dashboard shell, navigation, status view, action feedback and error presentation.
   - Connect the UI to the existing Rust VM manager without duplicating libvirt logic.
   - Add UI and core tests where practical.

2. **Reliable VM lifecycle**
   - Implement and test status refresh, start, pause, resume, save and shutdown from the GTK application.
   - Handle unavailable libvirt, permission errors, missing domains, timeouts and unexpected VM state changes.
   - Add clear confirmation for disruptive actions and prevent duplicate/conflicting operations.

3. **VM provisioning and first-run setup**
   - Add guided VM creation, resource configuration, storage selection and Windows installation.
   - Validate ISO sources and checksums, report progress and recover safely from interrupted setup.
   - Provide a way to inspect and repair an existing VM configuration.

4. **Windows companion and RemoteApp**
   - Port application discovery and guest integration.
   - Implement secure application launch and window forwarding.
   - Add the Windows guest helper, protocol authentication and compatibility checks.

5. **Desktop integration and polish**
   - Add application launchers and file associations where appropriate.
   - Provide clipboard, file sharing and optional device integration behind explicit controls.
   - Ensure the app works on common GTK desktops without requiring a Plasma widget or shell extension.

6. **Packaging and validation**
   - Complete Arch, Fedora and NixOS packages.
   - Test installation and upgrade paths on each distribution.
   - Run end-to-end tests with a real libvirt daemon and a Windows guest on physical hardware.

## Release gate

Do not call the companion app production-ready until the GTK 4 application can safely provision and manage a Windows guest, the core VM lifecycle and RemoteApp flows have been tested on real hardware, security boundaries have been reviewed, and clean install/upgrade tests pass on Arch Linux, Fedora and NixOS.

## Current implementation boundary

The existing Rust CLI currently manages an already-defined libvirt domain. It does not yet provide the GTK 4 application, create a VM, install Windows, discover Windows applications or provide RemoteApp forwarding. This plan describes future work; updating this document does not start any of those implementation tasks.
