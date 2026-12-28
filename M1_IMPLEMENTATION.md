# M1 — Reliable VM Engine

**Status:** native Rust/libvirt engine and cross-distribution package-build checks are merged. Runtime acceptance remains in progress.

## Implemented

- Workspace crates: `winmode-core`, `winmode-libvirt` and `winmode-cli`.
- Backend-neutral VM states, typed errors and lifecycle precondition validation.
- Native libvirt adapter using `virt = 0.5.0`.
- CLI lifecycle and JSON status commands, with `TOMOS_WINMODE_URI` and `TOMOS_WINMODE_DOMAIN` overrides.
- Isolated `test:///default` lifecycle integration test.
- Ubuntu Rust CI and Arch/Fedora container build checks; Nix flake evaluation and CLI package build.
- Read-only host diagnostics in `scripts/check-libvirt-runtime.sh`.
- Opt-in disposable QEMU/KVM smoke test in `scripts/test-qemu-runtime.sh`.

## CI evidence

- [PR #3 Rust checks](https://github.com/Spruhantom/Tomos-windowsmode/actions/runs/52296451738): formatting, tests, Clippy and release build passed.
- [PR #4 Linux platform builds](https://github.com/Spruhantom/Tomos-windowsmode/actions/runs/52298702340): Arch, Fedora and Nix jobs passed.
- [PR #5 Rust checks](https://github.com/Spruhantom/Tomos-windowsmode/actions/runs/52304748591): passed.
- [PR #5 Linux platform builds](https://github.com/Spruhantom/Tomos-windowsmode/actions/runs/52304748561): passed.

These CI results prove compilation and isolated test-driver coverage, not a real QEMU/KVM guest lifecycle on a physical host.

## Runtime test approach

The read-only preflight checks host KVM visibility and libvirt connectivity without changing any VM.

The opt-in QEMU/KVM smoke test creates a unique, diskless domain with no network or host-device passthrough. It tests start, pause, resume, managed-save and restore. It requires explicit opt-in and an explicit QEMU URI; it never targets the configured `tomos-windows` domain. Cleanup only destroys and undefines the uniquely generated test domain.

See [M1 host runtime validation](docs/M1_RUNTIME_VALIDATION.md) and [disposable QEMU runtime test](docs/M1_QEMU_RUNTIME_TEST.md).

## Remaining acceptance work

- [ ] Run the read-only preflight on supported Arch, Fedora and NixOS hosts.
- [ ] Run the opt-in disposable QEMU/KVM smoke test on each supported host and record versions/results.
- [ ] Verify the disposable-domain lifecycle against the actual native Rust adapter, not only the virsh smoke test.
- [ ] Expand error mapping tests and exercise permission-denied/unavailable-daemon cases.
- [ ] Agree minimum hardware and supported Windows editions.
- [ ] Review lifecycle concurrency across multiple CLI processes.

M1 is not complete until host runtime acceptance passes. GTK desktop UI, VM provisioning, GRUB boot mode, guest companion and RemoteApp/RDP remain later milestones.
