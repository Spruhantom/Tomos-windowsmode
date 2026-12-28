# TomOS Windows Mode

TomOS Windows Mode is a native **Rust + GTK 4** companion for managing a Windows VM on Linux using **QEMU/KVM and libvirt**.

The workspace separates a reusable VM lifecycle core, native libvirt adapter, diagnostic CLI and GTK-independent dashboard presentation model with a dedicated background VM worker. The GTK application shell, VM provisioning, GRUB appliance boot and Windows guest/application integration remain future work.

## Workspace

- `crates/winmode-core`: backend-neutral VM states, typed errors and lifecycle validation.
- `crates/winmode-libvirt`: native libvirt adapter using the `virt` Rust bindings.
- `crates/winmode-cli`: diagnostic `tomos-winmode` executable.
- `crates/winmode-ui-model`: GTK-independent dashboard snapshots, lifecycle-control availability, typed connection summaries, batched non-blocking controller event draining and a background VM worker.

The CLI and planned GTK app run unprivileged. VM permissions are delegated to libvirt/polkit; no root shell helper is provided.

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

## Development status

- **M1 — VM engine foundation:** Rust core, libvirt adapter, diagnostic CLI, cross-distribution build validation and an opt-in disposable QEMU/KVM lifecycle smoke-test harness are merged. Real-host acceptance of the smoke test remains outstanding.
- **M2 — desktop controller foundation:** dashboard presentation model and background VM controller worker are merged. The worker owns the VM manager on a dedicated thread, accepts refresh/lifecycle commands, emits snapshots and operation events, and supports non-blocking event polling by a future GTK/GLib main loop. Unit tests cover worker events and invalid actions.
- **Not yet implemented:** GTK 4 application shell/widgets, actual GTK/GLib integration, VM provisioning, GRUB boot mode, Windows guest companion and RemoteApp/RDP.

See [ROADMAP.md](ROADMAP.md), [M1_IMPLEMENTATION.md](M1_IMPLEMENTATION.md), [M2_UI_MODEL.md](docs/M2_UI_MODEL.md), [ARCHITECTURE.md](ARCHITECTURE.md) and [SECURITY.md](SECURITY.md).

## Licensing and provenance

Initially extracted from [Wild OS Windows Mode](https://github.com/wildorigins/wildos). See [UPSTREAM.md](UPSTREAM.md). This project does not include Windows or grant a Windows licence.
