# TomOS Windows Mode

TomOS Windows Mode is a native **Rust + GTK 4** companion for managing a Windows VM on Linux using **QEMU/KVM and libvirt**.

The workspace separates a reusable VM lifecycle core, native libvirt adapter, diagnostic CLI and GTK-independent dashboard presentation model. The GTK application shell, VM provisioning, GRUB appliance boot and Windows guest/application integration remain in development or later milestones.

## Workspace

- `crates/winmode-core`: backend-neutral VM states, typed errors and lifecycle validation.
- `crates/winmode-libvirt`: native libvirt adapter using the `virt` Rust bindings.
- `crates/winmode-cli`: diagnostic `tomos-winmode` executable.
- `crates/winmode-ui-model`: GTK-independent dashboard snapshots, lifecycle-control availability and a background VM worker for the M2 desktop app.

The CLI and future GTK app run unprivileged. VM permissions are delegated to libvirt/polkit; no root shell helper is provided.

## Build requirements

The native `virt` binding requires libvirt development headers/libraries and pkg-config metadata.

- Arch: `libvirt`, `pkgconf`
- Fedora: `libvirt-devel`, `pkgconf-pkg-config`
- NixOS: `pkgs.libvirt`, `pkgs.pkg-config`; enable `virtualisation.libvirtd` for runtime access.

Build and test:

```sh
cargo build -p winmode-cli --release --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

## CLI

```sh
tomos-winmode status
tomos-winmode status --json
tomos-winmode start
tomos-winmode pause
tomos-winmode resume
tomos-winmode save
tomos-winmode shutdown
```

Defaults: libvirt URI `qemu:///system`, domain `tomos-windows`. Override with `TOMOS_WINMODE_URI` and `TOMOS_WINMODE_DOMAIN`.

A successful lifecycle command means libvirt accepted the request, not that the guest has completed the transition. Refresh `status` to confirm. Shutdown is graceful; forced destroy is not exposed.

## M1 status

M1 implementation is in progress. The core and adapter need CI validation, test-driver integration and native builds on Arch, Fedora and NixOS before M1 can be marked complete. The GTK 4 GUI, VM provisioning, GRUB mode, guest companion and RemoteApp/RDP are not implemented yet.

See [M1_IMPLEMENTATION.md](M1_IMPLEMENTATION.md), [ROADMAP.md](ROADMAP.md), [ARCHITECTURE.md](ARCHITECTURE.md) and [SECURITY.md](SECURITY.md).

## Licensing and provenance

Initially extracted from [Wild OS Windows Mode](https://github.com/wildorigins/wildos). See [UPSTREAM.md](UPSTREAM.md). This project does not include Windows or grant a Windows licence.
