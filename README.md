# TomOS Windows Mode — Rust port

This branch starts the TomOS-native Rust implementation of the Windows Mode manager and its KDE Plasma 6 widget.

## Architecture

- **Rust manager:** `tomos-winmode` is the host-side command-line control and status application. It talks to the system libvirt daemon through the `virsh` client.
- **Plasma 6 widget:** a small QML applet displays the Rust manager's status and exposes VM lifecycle controls. Plasma 6 applets use KDE's QML/KPackage interface; VM management logic is Rust, while QML remains the native Plasma presentation layer.
- **Virtualisation:** QEMU/KVM + libvirt. Windows application-window forwarding still requires a compatible RemoteApp/RDP implementation and guest-side helper; those pieces are not yet ported from the upstream Python/C# code.
- **Distributions:** Arch Linux (PKGBUILD), Fedora (RPM spec), and NixOS (flake).

## Build

```sh
cargo build --release --locked
cargo test --locked
```

No third-party Rust crates are required. Runtime use requires `virsh` and permission to access `qemu:///system`.

## Commands

```sh
tomos-winmode status
tomos-winmode status --json
tomos-winmode start
tomos-winmode pause
tomos-winmode resume
tomos-winmode save
tomos-winmode shutdown
```

The default libvirt domain is `tomos-windows`. Override it with `TOMOS_WINMODE_DOMAIN`. The current implementation controls an already-defined libvirt domain; it does not yet create the VM, install Windows, configure RemoteApp, or provision a guest.

## Packaging

- Arch Linux: `packaging/arch/PKGBUILD`
- Fedora: `packaging/fedora/tomos-winmode.spec`
- NixOS: `nix build .#default`

These are initial packaging recipes. Their dependency names and runtime integration still need validation on each target distribution. The Arch recipe uses a release tarball; replace its skipped checksum with the checksum of the published release before distributing packages.

## Plasma widget

Install the applet under `/usr/share/plasma/plasmoids/org.tomos.winmode`, then add **TomOS Windows Mode** from Plasma's widget picker. It expects `tomos-winmode` in PATH and a working Plasma 6 session.

## Remaining milestones

1. Implement VM provisioning and safe first-run Windows installation.
2. Port app discovery, per-window RDP/RemoteApp routing and guest agent from Python/C# to Rust.
3. Add robust status/action IPC, polkit authorisation and least-privilege service integration. The current CLI uses the user's existing libvirt permissions.
4. Test against a real libvirt daemon and Windows guest.
5. Verify packaging on Arch, Fedora and NixOS.

Upstream inspiration and provenance: Wild OS Windows Mode, https://github.com/wildorigins/wildos. The original widget is QML and its edge-widget integration is C++/QML; this port keeps the Plasma-required QML surface while moving VM management into Rust.
