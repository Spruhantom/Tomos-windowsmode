# M1 — Reliable VM Engine

**Status:** implementation delivered for review; cross-distribution and host integration gates remain open.  
**Branch:** `feature/m1-native-vm-engine`  
**Scope:** shared Rust core, native libvirt adapter and diagnostic CLI only.

## Implemented

- Cargo workspace split into `winmode-core`, `winmode-libvirt` and `winmode-cli`.
- Backend-neutral VM states, actions, status model and typed error taxonomy.
- Lifecycle precondition validation and manager-instance operation serialisation.
- Fake-backend tests for state labels, valid transitions and invalid operations.
- Native adapter using official `virt = 0.5.0` bindings.
- Libvirt state mapping, status information, managed-save detection and lifecycle calls.
- Native libvirt error-code mapping for missing domain, access denial, authentication, timeout and unavailable connection.
- CLI migrated from `virsh` subprocesses to the shared native VM manager.
- Existing command names and `TOMOS_WINMODE_DOMAIN` override retained; `TOMOS_WINMODE_URI` added.
- JSON status output has stable numeric/null resource fields and escaped strings.
- Isolated `test:///default` integration test creates a disposable fixture domain and exercises start, pause, resume and graceful shutdown when the libvirt test driver is available.
- Cargo.lock generated and committed for the workspace.
- CI installs libvirt development headers and runs formatting, workspace tests, Clippy and release build.

## Validation recorded

The GitHub Actions run [#22 — Rust checks](https://github.com/Spruhantom/Tomos-windowsmode/actions/runs/52295847874) passed:
- `cargo generate-lockfile` consistency check
- `cargo fmt --all -- --check`
- `cargo test --workspace --locked`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo build -p winmode-cli --release --locked`

The disposable test-driver lifecycle integration test passed in CI, including start, pause, resume and graceful shutdown. This uses libvirt's isolated test driver, not a real QEMU/KVM guest.

## Remaining M1 acceptance work

- [ ] Validate native builds independently on Arch Linux and Fedora.
- [ ] Validate the NixOS flake build and runtime library discovery.
- [ ] Add opt-in disposable `qemu:///system` integration tests; never target the user's configured `tomos-windows` domain.
- [ ] Expand error mapping tests and exercise permission-denied/unavailable-daemon cases.
- [ ] Agree minimum hardware and supported Windows editions.
- [ ] Review lifecycle concurrency across multiple CLI processes (the current mutex serialises operations within one manager instance; libvirt remains the cross-process authority).

M1 is not marked complete until the remaining host/distribution gates pass. The GTK application, VM provisioning, GRUB boot mode, guest companion and RemoteApp/RDP remain out of scope.
