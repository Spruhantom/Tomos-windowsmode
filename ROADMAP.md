# TomOS Windows Mode — Development Roadmap

**Product target:** a native Rust + GTK 4 Windows companion application for Linux, backed by QEMU/KVM and libvirt, with an optional TomOS GRUB entry for a direct-to-Windows appliance-style boot.

**Status:** M0 architecture and threat-model baseline drafted; review and implementation-spike confirmation remain open. M1 VM engine foundation, cross-distro build validation and disposable QEMU/KVM smoke-test harness are merged; real-host acceptance remains outstanding. M2 dashboard presentation model and background VM worker are merged. The GTK 4 application shell and GTK/GLib integration are the next M2 deliverables.

## Delivery milestones

Development will be tracked through milestone releases rather than treating every roadmap phase as a release. Each milestone has a concrete demo target and an acceptance gate. A milestone is only complete when its acceptance criteria pass; documentation, mock-ups and partial implementations do not count as completion.

| Milestone | Target outcome | Roadmap phases |
|---|---|---|
| **M0 — Architecture locked** | Agreed Rust/GTK architecture, threat model, VM configuration and boot-mode design | Phase 0 |
| **M1 — Reliable VM engine** | Tested Rust VM core and working diagnostic CLI | Phase 1 |
| **M2 — Desktop controller MVP** | GTK 4 dashboard can manage an existing Windows VM | Phase 2 |
| **M3 — Windows VM setup** | Guided provisioning creates and boots a Windows VM | Phase 3 |
| **M4 — Boot straight into the VM session** | GRUB entry starts TomOS in appliance mode, attaches the existing QCOW2/raw disk image through QEMU/KVM and opens fullscreen Windows | Phase 4 |
| **M5 — Guest integration** | Authenticated Windows guest helper reports health and capabilities | Phase 5 |
| **M6 — Windows apps on Linux** | Windows applications can be discovered and launched through RemoteApp/RDP, with full-desktop fallback | Phase 6 |
| **M7 — Feature-complete packages** | Optional integrations, distribution packages, safe GRUB integration and upgrade paths are validated | Phases 7–8 |
| **M8 — Stable release** | Real-hardware validation, security review, documentation and release candidates completed | Phase 9 |

### Milestone acceptance gates

- **M0:** architecture, security boundary, supported distributions and GRUB/QEMU boot flow are documented and reviewed. Drafts: [ARCHITECTURE.md](ARCHITECTURE.md) and [SECURITY.md](SECURITY.md). Review and technical confirmation remain open.
- **M1:** lifecycle operations and failure cases are tested; CLI uses the shared Rust core. See [M1_IMPLEMENTATION.md](M1_IMPLEMENTATION.md) for API, dependency, test and acceptance specifications.
- **M2:** a user can manage an existing VM from GTK 4; UI stays responsive and reports failures accurately. The GTK-independent presentation model and dedicated VM worker are implemented and tested. GTK widgets, GLib main-loop event integration, user-facing lifecycle controls and desktop packaging remain outstanding.
- **M3:** a clean setup provisions a bootable VM; interrupted setup can be recovered safely.
- **M4:** the GRUB-selected mode boots the TomOS host, starts the configured VM, attaches its existing disk-image file as a virtual drive and reaches fullscreen Windows. Normal boot and recovery remain available.
- **M5:** host and guest authenticate, reject unauthorised requests and pass compatibility tests.
- **M6:** supported applications launch reliably; reconnect and full-desktop fallback are tested.
- **M7:** Arch, Fedora and NixOS install, upgrade and removal paths pass; optional features remain permission-controlled.
- **M8:** end-to-end real-hardware tests pass and no critical/high security issue remains open.

**Tracking rule:** use milestone IDs (M0–M8) in issues, pull requests, release notes and progress reports. Keep each milestone's work split into small, reviewable tasks. Do not start a later milestone's dependent work until the earlier milestone's acceptance gate is met, unless the dependency is explicitly documented.

## M0 architecture documents

- [System architecture and decisions](ARCHITECTURE.md)
- [Security and threat model](SECURITY.md)
- [M1 reliable VM engine specification](M1_IMPLEMENTATION.md)
- [M0 native libvirt dependency feasibility review](M0_FEASIBILITY.md)

These documents establish the design baseline; their review sign-off and M1 feasibility spikes are still required before M0 can be closed.

## Product principles

- Rust owns VM management, host integration, provisioning logic and the reusable application core.
- GTK 4 is the sole planned graphical interface. No Plasma widget or shell-specific widget is in scope.
- Keep the core independent of GTK so the CLI, services and automated tests can reuse it.
- Support Arch Linux, Fedora and NixOS from the beginning of packaging design.
- Prefer secure, explicit user consent for shared folders, clipboard, USB and other host/guest integration.
- GRUB direct mode boots the TomOS host into a dedicated VM session; it does not bypass Linux to boot a virtual machine directly.
- The existing QCOW2/raw VM disk image is attached by QEMU/KVM as the guest's virtual hard drive after Linux starts; GRUB does not read or boot the image itself.
- Do not claim Windows application integration works until it has been tested against a real Windows guest.

## Phase 0 — Scope and architecture

**Goal:** agree the interfaces and responsibilities before building the GUI.

Deliverables:
- Define a Cargo workspace separating the VM core, GTK application, CLI and service/protocol components.
- Decide the supported Windows editions and minimum host requirements (KVM, libvirt, storage and memory).
- Document VM lifecycle states, error model, configuration format and state persistence.
- Define the boundary between the unprivileged GTK process and any privileged host service.
- Decide the guest communication protocol and RemoteApp/RDP strategy.
- Design the GRUB boot-mode parameter, systemd startup path and safe recovery behaviour.
- Mark the Plasma widget and QML prototype as deprecated; exclude them from the target architecture.

Exit criteria:
- Architecture and threat-model documents reviewed.
- Core APIs and service boundary documented.
- Arch, Fedora and NixOS dependency strategy agreed.

## Phase 1 — Rust core hardening

**Goal:** turn the current CLI prototype into a reliable reusable VM-management library.

Deliverables:
- Extract libvirt operations into a testable Rust library/API.
- Add typed VM states, structured errors, timeouts and cancellation.
- Implement reliable status refresh and detection of missing, stopped, paused and saved domains.
- Handle concurrent or repeated lifecycle requests safely.
- Add configuration for domain name, connection URI and resource settings.
- Add integration tests using a disposable libvirt test environment where possible.

Exit criteria:
- Status, start, pause, resume, save and shutdown are covered by tests.
- Failure cases return actionable errors and never report false success.
- CLI continues to work using the shared core.

## Phase 2 — GTK 4 companion MVP

**Goal:** deliver a usable native desktop controller for an existing Windows VM.

**Completed foundation:** the GTK-independent `winmode-ui-model` crate provides dashboard snapshots, lifecycle action availability, busy-state disabling and loading/ready/missing/unavailable states. Its `VmController` owns `VmManager` on a dedicated worker thread, accepts refresh and lifecycle commands, emits snapshot/operation events, refreshes status after operations, and exposes non-blocking event polling. Unit tests cover initial snapshots, operation results and invalid actions. This is not yet a graphical application.

**Remaining deliverables:**
- Create the Rust GTK 4 application shell with navigation and a responsive dashboard.
- Show VM status, basic CPU/memory/storage information and connection health.
- Add start, pause, resume, save and shutdown actions with progress and clear feedback.
- Add confirmation for disruptive operations and disable conflicting controls while actions run.
- Add useful empty, loading, permission-denied and libvirt-unavailable states.
- Add desktop entry, application icon and accessible keyboard navigation.

Exit criteria:
- A user can manage an already-defined VM entirely through the GTK app.
- UI remains responsive during VM operations.
- Core and UI tests pass on a supported GTK desktop.

## Phase 3 — First-run setup and VM provisioning

**Goal:** let users create and configure a Windows VM without manually writing libvirt XML.

Deliverables:
- Guided setup for storage location, disk size, CPU, memory and networking.
- Detect host virtualisation capability and explain missing KVM/libvirt requirements.
- Windows ISO selection, source validation and checksum verification.
- Safe VM definition generation and installation launch.
- Progress reporting, cancellation and recovery after interrupted setup.
- VM configuration editor and repair path for an existing installation.

Exit criteria:
- Clean setup can create and boot a Windows VM on supported hardware.
- Invalid or unsafe configurations are rejected with clear guidance.
- Interrupted setup does not leave the VM in an unrecoverable state.

## Phase 4 — GRUB-selected VM disk-image boot session

**Goal:** make the existing Windows VM feel like the computer's primary boot destination while preserving the VM disk image and virtual hardware.

Deliverables:
- Add a dedicated GRUB entry (for example, **TomOS Windows Mode**) that selects a special TomOS boot mode using a kernel command-line parameter.
- Boot the TomOS Linux kernel and the minimum required host services; GRUB itself does not boot the VM disk image.
- After libvirt, storage and KVM are ready, start the configured QEMU/KVM guest automatically.
- Attach the existing QCOW2 or raw VM disk-image file as the guest's virtual hard drive using its normal libvirt/QEMU configuration. Do not convert it to a host physical partition or attempt to mount it as a bare-metal Windows installation.
- Open the guest display in a fullscreen console/appliance-style session, without requiring the normal GTK desktop to appear first.
- Keep normal TomOS boot available as a separate GRUB entry.
- Provide a safe exit path and recovery mode if the VM, disk image, storage or hypervisor fails to start.
- Validate image permissions, storage availability, VM identity and configuration before launching; avoid concurrent starts of the same VM.
- Preserve host disk encryption, Secure Boot and existing user boot entries.

Exit criteria:
- Selecting the GRUB entry starts the TomOS host and automatically launches the configured VM.
- Windows boots from the existing VM disk image, attached as a virtual drive, without disk conversion.
- The user reaches a fullscreen Windows session and can safely exit or recover to normal TomOS boot.
- Boot and recovery behaviour is tested on Arch Linux, Fedora and NixOS.

## Phase 5 — Windows guest companion

**Goal:** establish secure communication and capability negotiation between Linux host and Windows guest.

Deliverables:
- Define and document a versioned host/guest protocol.
- Implement a Windows guest helper with authenticated pairing and least-privilege operation.
- Add guest health, readiness and capability reporting.
- Add secure application inventory discovery and launch requests.
- Design update, uninstall and recovery behaviour for the guest helper.

Exit criteria:
- Host and guest authenticate each other and reject malformed or unauthorised requests.
- Guest helper installs, starts, updates and uninstalls reliably.
- Protocol compatibility is tested across supported Windows versions.

## Phase 6 — Windows application integration

**Goal:** launch Windows applications from Linux with a reliable fallback.

Deliverables:
- Implement application discovery, metadata, icons, search, categories and favourites.
- Integrate RemoteApp/RDP application launch and window lifecycle handling.
- Add Linux desktop launchers for discovered Windows applications.
- Handle session reconnect, guest restart and unavailable applications.
- Provide a full Windows desktop/session fallback where per-app forwarding is unavailable.

Exit criteria:
- Supported Windows applications can be launched from the GTK app and Linux desktop.
- Window close, reconnect and guest shutdown behave predictably.
- Fallback behaviour is clear and tested.

## Phase 7 — Optional host/guest features

**Goal:** add convenience features without weakening isolation.

Deliverables:
- User-controlled clipboard sharing.
- Explicitly enabled shared folders and file transfer.
- Optional USB and printer passthrough.
- Camera/microphone support where technically supported.
- Clear per-feature permissions, status and disable controls.

Exit criteria:
- Each feature can be independently enabled and disabled.
- Permissions and isolation are tested.
- No optional integration is silently enabled by default.

## Phase 8 — Distribution packaging and release readiness

**Goal:** ship repeatable packages for the three target distributions.

Deliverables:
- Arch Linux PKGBUILD with verified source checksums.
- Fedora RPM spec with correct runtime/build dependencies and service integration.
- Nix flake package and development shell with reproducible inputs.
- Desktop entry, icons, polkit rules, systemd units and safe GRUB integration where required.
- Test GRUB entry lifecycle and recovery on all three distributions.
- Upgrade, uninstall and rollback documentation.
- CI for formatting, tests, Clippy, package builds and static checks.

Exit criteria:
- Fresh install, upgrade and removal tested on Arch, Fedora and NixOS.
- Package permissions and privileged operations reviewed.
- No release blocker remains in the security or reliability checklist.

## Phase 9 — Beta and stable release

**Goal:** validate the complete experience with real hardware and users.

Deliverables:
- End-to-end tests with a real libvirt daemon and Windows guest.
- Hardware compatibility matrix covering CPU virtualisation, storage and graphics paths.
- Test normal boot, GRUB direct mode, VM auto-start, fullscreen console, exit and recovery.
- Performance, suspend/resume, failure recovery and security testing.
- User documentation, troubleshooting guide and known-limitations list.
- Beta feedback cycle followed by release candidate and stable release.

Exit criteria:
- VM provisioning, lifecycle management, GRUB direct mode and application integration pass real-hardware tests.
- No unresolved critical/high severity security issues.
- Arch, Fedora and NixOS release artifacts are reproducible and installable.

## Suggested priority order

1. Phase 0 — architecture and scope.
2. Phase 1 — Rust core hardening.
3. Phase 2 — GTK 4 companion MVP.
4. Phase 3 — VM provisioning.
5. Phase 4 — GRUB-selected VM disk-image boot session.
6. Phase 5 — Windows guest companion.
7. Phase 6 — RemoteApp and application integration.
8. Phase 7 — optional features.
9. Phase 8 — packaging and release readiness.
10. Phase 9 — beta and stable release.

Phases may overlap where interfaces are stable, but later phases must not be marked complete by documentation or mock UI alone.

## Current baseline

The main branch contains a Rust workspace with shared VM core, native libvirt adapter, diagnostic CLI, GTK-independent dashboard model and background VM controller worker. For the merged M2 change, Rust checks and Linux platform builds passed on the PR head; the platform workflow validates Arch, Fedora and Nix build paths. The disposable QEMU/KVM lifecycle harness is merged but still needs execution on real supported hosts. Minimum hardware/Windows edition decisions and M0 review remain open. The GTK 4 application shell, GLib integration, provisioning workflow, Windows guest companion, RemoteApp integration and GRUB boot mode remain planned work. The previous Plasma widget is out of scope.
