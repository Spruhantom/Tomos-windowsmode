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

3. **TomOS GRUB direct-to-Windows mode**
   - Add an optional TomOS GRUB menu entry such as **TomOS Windows Mode**.
   - Selecting it boots the TomOS Linux host with a dedicated boot-mode parameter; it does not boot Windows directly as a bare-metal OS.
   - After the host kernel and required services start, a narrowly scoped systemd service starts QEMU/KVM and attaches the existing VM disk-image file (for example, QCOW2 or raw) as the guest's virtual hard drive. The disk image remains a VM disk file; it is not converted into a host block device or mounted as a physical Windows disk.
   - Open the VM console in a fullscreen, appliance-like session so the user sees Windows rather than the normal TomOS desktop. GRUB selects this boot mode; QEMU/KVM starts only after Linux has booted.
   - Keep the normal TomOS boot entry unchanged and provide a clear way to exit the VM session and return to the normal desktop or reboot.
   - Add a timeout and recovery path if the VM cannot start, the disk image is missing/unavailable, or the guest fails to become ready.
   - Generate GRUB configuration through supported TomOS tooling; never overwrite user boot entries or assume a fixed GRUB configuration path.
   - Preserve disk-encryption prompts, host authentication and normal security controls.

4. **Windows integration**
   - Port the host-side application discovery and RemoteApp/RDP routing to Rust.
   - Replace the upstream Python/C# guest helper with a maintainable Windows guest component and define a secure host/guest protocol.
   - Support application launch, window lifecycle, clipboard and file-transfer features only with explicit user permissions.
   - Preserve a full Windows desktop/session fallback when individual application forwarding is unavailable.

5. **Virtualisation and security**
   - Use QEMU/KVM and libvirt, with safe VM creation and Windows installation workflows.
   - Review libvirt permissions, polkit authorisation, guest-agent channels, network isolation, shared folders, USB passthrough and command execution.
   - Do not expose privileged VM operations directly to an untrusted UI process; use a narrowly scoped, authenticated service boundary where elevated access is required.

6. **Distribution support**
   - Maintain first-class packaging for Arch Linux, Fedora and NixOS.
   - Declare GTK 4, libadwaita (if adopted), libvirt and other runtime dependencies accurately for each distribution.
   - Validate clean installation, upgrades, removal, desktop launchers, icons, permissions and service setup on all three distributions.
   - Keep the Rust core and GTK application build reproducible from the same Cargo workspace/lockfile.

## Implementation milestones

Track delivery using milestone IDs M0–M8 in `ROADMAP.md`. The numbered implementation items below are engineering work packages; they should be grouped and reported against those delivery milestones rather than treated as separate releases.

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

4. **GRUB boot-mode integration**
   - Design a boot-mode parameter and systemd service that can be selected by a dedicated GRUB entry.
   - Start QEMU/KVM and attach the configured VM disk-image file (QCOW2 or raw) as the guest's virtual hard drive only after libvirt, storage and required host services are ready.
   - Launch the VM console fullscreen without requiring the user to open the GTK dashboard first; retain the disk image as a normal VM-managed file rather than attempting to boot it directly in GRUB.
   - Add boot timeout, VM-start failure recovery, exit behaviour and a safe default boot path.
   - Test generated GRUB entries and boot-mode handling on Arch, Fedora and NixOS without damaging existing boot configuration.

5. **Windows companion and RemoteApp**
   - Port application discovery and guest integration.
   - Implement secure application launch and window forwarding.
   - Add the Windows guest helper, protocol authentication and compatibility checks.

6. **Desktop integration and polish**
   - Add application launchers and file associations where appropriate.
   - Provide clipboard, file sharing and optional device integration behind explicit controls.
   - Ensure the app works on common GTK desktops without requiring a Plasma widget or shell extension.

7. **Packaging and validation**
   - Complete Arch, Fedora and NixOS packages, including safe GRUB integration.
   - Test installation and upgrade paths on each distribution.
   - Run end-to-end tests with a real libvirt daemon and a Windows guest on physical hardware.

## Release gate

Do not call the companion app production-ready until the GTK 4 application can safely provision and manage a Windows guest, the GRUB-selected boot mode can reliably start and recover the VM, the core VM lifecycle and RemoteApp flows have been tested on real hardware, security boundaries have been reviewed, and clean install/upgrade tests pass on Arch Linux, Fedora and NixOS.

## Current implementation boundary

The existing Rust CLI currently manages an already-defined libvirt domain. It does not yet provide the GTK 4 application, create a VM, install Windows, discover Windows applications, provide RemoteApp forwarding or integrate with GRUB. A GRUB menu entry will boot the TomOS host into a dedicated VM-launching session; it cannot launch a KVM guest before the Linux host kernel and hypervisor services are running. This plan describes future work; updating this document does not start any of those implementation tasks.
