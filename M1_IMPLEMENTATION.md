# M1 — Reliable VM Engine

**Status:** implementation in progress on `feature/m1-native-vm-engine`.  
**Scope:** shared Rust core, native libvirt adapter and diagnostic CLI only.

## Implemented in this branch

- Cargo workspace split into `winmode-core`, `winmode-libvirt` and `winmode-cli`.
- Backend-neutral VM state/action types and typed error taxonomy.
- Lifecycle precondition validation and manager-instance operation serialisation.
- Fake-backend tests for state labels, valid transitions and invalid operations.
- Native adapter using official `virt = 0.5.0` bindings.
- Libvirt domain state mapping, status information and managed-save detection.
- Native lifecycle calls for start, pause, resume, managed save and graceful shutdown.
- CLI migrated away from invoking `virsh` subprocesses.
- Existing commands and `TOMOS_WINMODE_DOMAIN` override retained; `TOMOS_WINMODE_URI` added.
- JSON status output has stable numeric/null resource fields and escaped strings.

## Remaining acceptance work

- [ ] Generate and commit the complete workspace Cargo.lock.
- [ ] Pass formatting, workspace tests, Clippy and release build in CI.
- [ ] Confirm native `virt` API compatibility and linking.
- [ ] Test connection, domain lookup and supported operations with `test:///default`.
- [ ] Map libvirt error codes explicitly for missing domain, permissions, unavailable daemon and timeout.
- [ ] Add opt-in real-daemon tests using only disposable domains/disks.
- [ ] Validate builds on Arch, Fedora and NixOS independently.
- [ ] Agree minimum hardware and supported Windows editions.

The `virt` crate wraps the native libvirt C API and requires system development headers/libraries. M1 is not complete until the acceptance work above passes. Never run destructive integration tests against a user's configured `tomos-windows` guest.
