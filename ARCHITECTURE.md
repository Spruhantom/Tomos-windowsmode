# TomOS Windows Mode — Architecture Decision Record

**Status:** M0 baseline for implementation review  
**Last updated:** 2026-12-28

## 1. Product scope
TomOS Windows Mode is a native Linux desktop companion for operating a Windows virtual machine and, later, launching Windows applications from that guest.

Components:
- Reusable Rust VM-management core.
- Diagnostic/headless CLI using the same core.
- Native Rust + GTK 4 desktop application.
- QEMU/KVM with libvirt backend.
- Optional GRUB-selected appliance boot mode, executed by the Linux host after kernel and hypervisor startup.
- Separately installed Windows guest companion for later authenticated integration.

KDE Plasma widgets, QML applets and Plasma shell integration are out of scope.

## 2. Supported host platforms
Initial targets: Arch Linux, Fedora and NixOS on x86_64 with hardware virtualisation support.

Host requirements: KVM-capable Linux kernel; CPU virtualisation enabled in firmware; QEMU/KVM; libvirt and a working qemu:///system connection; sufficient VM storage; GTK 4 for the desktop app.

Exact minimum CPU, RAM, storage, graphics and Windows-edition requirements remain an M1 compatibility-matrix task. Detect missing capabilities and explain them rather than assuming they exist.

## 3. Process and privilege boundaries
- GTK and CLI run as the logged-in user, never root.
- VM operations are authorised by libvirt and host polkit/group policy.
- Do not introduce a general-purpose root helper or arbitrary command-execution endpoint.
- Any future privileged helper must have a narrow API, authenticate its local caller, validate every request and expose only required operations.
- Treat the Windows guest as a separate, potentially compromised trust domain.
- Clipboard, shared folders, file transfer, USB, printer, camera and microphone integration are disabled unless explicitly enabled by the user.

## 4. Rust workspace and module boundaries
Intended Cargo workspace:
- crates/winmode-core: domain types, configuration, state mapping, lifecycle orchestration and backend traits.
- crates/winmode-libvirt: libvirt backend adapter, with no GTK dependencies.
- crates/winmode-cli: diagnostic CLI using the core.
- apps/winmode-gtk: GTK 4 UI using the core.
- crates/winmode-protocol: versioned host/guest protocol types and validation, introduced with guest integration.

Keep the current single-binary CLI usable during transition. Extract incrementally. The core must not depend on GTK; UI code must not duplicate libvirt logic.

## 5. VM lifecycle model
Public states:
- Unknown — state could not be determined.
- Defined — domain exists but is not running.
- Starting — start requested; running not yet confirmed.
- Running — libvirt reports running.
- Paused — guest suspended.
- Saving — managed-save operation in progress.
- Saved — guest saved and not currently running.
- ShuttingDown — graceful shutdown requested.
- Crashed — libvirt reports a crash.
- Missing — configured domain does not exist.

A request is not proof of success. The core reports whether the backend accepted an operation; state is then refreshed and the UI distinguishes request acceptance from completed transition. Timeouts and uncertain outcomes are explicit. Reject or safely coalesce conflicting requests.

## 6. Configuration and persistence
Use versioned per-user TOML configuration parsed with Serde. Store the libvirt URI, selected domain identity, UI preferences and references to VM settings. Never store secrets or guest pairing keys in plaintext configuration. M1 must define defaults, validation and migration behaviour before persisting user settings.

Initial defaults: qemu:///system and domain tomos-windows. Preserve TOMOS_WINMODE_DOMAIN as a CLI compatibility override. Reject invalid resource values and unsafe paths. Use standard per-user config/state directories and explicit schema migrations.

## 7. Backend and error model
Core operations: status, start, pause, resume, managed save and graceful shutdown.

Typed errors must distinguish unavailable libvirt/client, permission denied, missing domain, invalid state, backend failure, timeout/cancellation and malformed backend response. User-facing errors should be actionable and sanitised. Do not log raw command output without redaction.

M1's preferred native backend is the official libvirt Rust binding crate, `virt` (libvirt/libvirt-rust), currently surfaced at version 0.5.0. It requires the system libvirt development headers/libraries at build time. M1 must verify builds on Arch, Fedora and NixOS and test connection, domain lookup, lifecycle calls and error mapping before the dependency is considered locked. Keep the backend behind a narrow trait so the CLI and core tests do not depend on libvirt internals. The existing virsh implementation is a temporary compatibility adapter only; do not add shell interpolation.

## 8. GRUB-selected appliance boot flow
1. GRUB selects the TomOS kernel/initramfs and passes a dedicated boot-mode kernel parameter.
2. Linux boots normally and initialises storage, KVM, QEMU and libvirt.
3. A narrowly scoped systemd unit detects the parameter and validates the configured VM and storage.
4. The unit starts the existing libvirt domain; QEMU attaches its existing QCOW2/raw image as the guest virtual hard drive.
5. A fullscreen guest-console session is presented without first showing the normal desktop.
6. Failure, timeout or user exit returns to a safe host recovery/normal session.

GRUB does not read or boot the QCOW2/raw image. Windows remains a VM on the Linux host. Preserve the normal TomOS boot entry. This is a conceptual M0 design; implementation belongs to a later milestone.

## 9. Guest communication and RemoteApp
The guest companion is separate. Its protocol must be versioned, authenticated, least-privilege and resilient to restart/network changes.

Transport and authentication are not yet locked. During M5, compare a dedicated virtio-serial/libvirt channel with an authenticated network transport. No unauthenticated guest endpoint is acceptable.

Use RDP as the initial interoperability baseline, with RemoteApp where the selected Windows edition and RDP implementation support it. Full-desktop RDP is the fallback. Do not promise per-app forwarding where unsupported.

## 10. Distribution strategy
Keep the core free of distribution-specific paths and assumptions. Maintain separate Arch, Fedora and NixOS packaging. Detect capabilities at runtime. Install system integration only through explicit setup/package actions, with reversible uninstall and recovery.

## 11. Decisions and deferred decisions
Locked: Rust core + GTK 4 + diagnostic CLI; QEMU/KVM + libvirt; Arch/Fedora/NixOS; no Plasma widget; unprivileged UI/CLI; GRUB selects Linux boot mode and QEMU starts after Linux; existing VM disk image remains a virtual disk; optional integrations require explicit consent.

Deferred for technical spikes: minimum hardware and Windows editions; guest transport/pairing/key lifecycle; RDP client and RemoteApp compatibility; fullscreen graphics path; exact configuration migration policy. The `virt` 0.5.0 crate is the preferred M1 native-backend candidate, pending successful cross-distribution build and integration tests.

## 12. M0 exit checklist
- [x] Product scope and GTK 4 direction documented.
- [x] Supported distributions and virtualisation stack documented.
- [x] Process and privilege boundaries documented.
- [x] VM lifecycle state model documented.
- [x] Configuration and error requirements documented.
- [x] GRUB/Linux/QEMU boot sequence documented.
- [x] Guest communication and RDP strategy recorded, with unresolved choices explicit.
- [ ] Architecture and threat model reviewed and accepted.
- [ ] M1 implementation spikes confirm libvirt API and supported host baseline.

M0 is ready for review, not complete until review and implementation-spike criteria pass.
