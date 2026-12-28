# TomOS Windows Mode

TomOS Windows Mode is being developed as a native **Rust + GTK 4** companion for running and integrating a Windows virtual machine on Linux. The virtualisation backend is **QEMU/KVM with libvirt**.

The project is currently an early Rust CLI prototype. The GTK desktop application, VM provisioning, GRUB-selected VM session and Windows guest/application integration are planned milestones, not completed features.

## Product direction

- **Rust core:** shared VM-management library and diagnostic CLI.
- **GTK 4 desktop app:** the planned primary graphical interface for VM status, lifecycle controls, setup and Windows application integration.
- **Virtualisation:** QEMU/KVM + libvirt.
- **GRUB Windows Mode:** an optional boot entry starts TomOS in a dedicated boot mode. After the Linux kernel and required host services start, QEMU/KVM launches the Windows VM and attaches its existing QCOW2 or raw disk-image file as the guest's virtual hard drive. The VM console opens fullscreen, without showing the normal TomOS desktop first.
- **Distributions:** Arch Linux, Fedora and NixOS.
- **No Plasma widget:** KDE Plasma applet/QML work is out of scope. The GTK 4 application is the planned desktop interface.

> GRUB does not boot a QCOW2/raw VM image itself. Linux and KVM/QEMU must start first; QEMU then attaches the image to the guest. This mode provides an appliance-like direct-to-Windows experience while retaining the VM disk image and virtual hardware.

## Install (Arch Linux, Fedora and NixOS)

The current installer builds the Rust CLI from this branch and installs it to `~/.local/bin` without requiring root privileges:

```sh
curl -fsSL https://raw.githubusercontent.com/Spruhantom/Tomos-windowsmode/upstream/wildos-winmode-extraction/install.sh | bash
```

Requirements: `curl`, `tar` and an installed Rust toolchain with Cargo. The installer does not install system packages or configure libvirt; runtime VM control requires `virsh` and permission to access `qemu:///system`. On NixOS, ensure the Rust toolchain and libvirt client are available through your system configuration or development environment. Review `install.sh` before piping it into a shell if you prefer to inspect installer scripts first.

This installs the **current CLI prototype only**. It does not install the future GTK 4 app, provision Windows, configure GRUB or enable the planned fullscreen VM boot mode.

## Current implementation

The existing Rust CLI manages an already-defined libvirt domain through the `virsh` client.

```sh
cargo build --release --locked
cargo test --locked
```

Runtime use currently requires `virsh` and permission to access `qemu:///system`.

Available commands:

```sh
tomos-winmode status
tomos-winmode status --json
tomos-winmode start
tomos-winmode pause
tomos-winmode resume
tomos-winmode save
tomos-winmode shutdown
```

The default libvirt domain is `tomos-windows`. Override it with `TOMOS_WINMODE_DOMAIN`.

**Not implemented yet:** GTK 4 GUI, VM creation/provisioning, Windows installation wizard, GRUB boot integration, automatic fullscreen VM session, Windows guest companion, application discovery and RemoteApp/RDP forwarding.

## Delivery milestones

Development is tracked through milestone IDs M0–M8. Each milestone has a demonstrable outcome and acceptance gate. A milestone is only complete after its acceptance criteria pass.

| Milestone | Target |
|---|---|
| **M0 — Architecture locked** | Architecture, threat model and boot flow agreed |
| **M1 — Reliable VM engine** | Tested Rust VM core and diagnostic CLI |
| **M2 — Desktop controller MVP** | GTK 4 dashboard manages an existing VM |
| **M3 — Windows VM setup** | Guided VM provisioning and installation |
| **M4 — Boot straight into the VM session** | GRUB boot mode launches the existing VM disk image in a fullscreen session |
| **M5 — Guest integration** | Authenticated Windows guest companion |
| **M6 — Windows apps on Linux** | Application discovery and RemoteApp/RDP integration |
| **M7 — Feature-complete packages** | Optional integrations and validated Arch/Fedora/NixOS packaging |
| **M8 — Stable release** | Real-hardware validation, security review and stable release |

See [ROADMAP.md](ROADMAP.md) for deliverables and acceptance criteria, [ARCHITECTURE.md](ARCHITECTURE.md) for the system design, [SECURITY.md](SECURITY.md) for the initial threat model, and [PORTING.md](PORTING.md) for the implementation plan.

## Packaging status

Initial packaging work exists for:

- Arch Linux: `packaging/arch/PKGBUILD`
- Fedora: `packaging/fedora/tomos-winmode.spec`
- NixOS: `flake.nix`

These recipes are preliminary and require validation on their target distributions. They should not be considered production-ready packages.

## Upstream provenance

This project was initially extracted from [Wild OS Windows Mode](https://github.com/wildorigins/wildos). See [UPSTREAM.md](UPSTREAM.md) for provenance and licensing information. TomOS Windows Mode does not include Windows or grant a Windows licence.
