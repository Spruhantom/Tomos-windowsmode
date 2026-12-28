# M1 host runtime validation

The Rust CI and Arch/Fedora/Nix package jobs prove that the workspace compiles in those environments. They do **not** prove that a host's libvirt daemon, QEMU driver, socket permissions or KVM device work at runtime.

## Read-only preflight

Run this as the same unprivileged user who will run the GTK app/CLI:

```sh
bash scripts/check-libvirt-runtime.sh
```

The script does not create, start, stop, modify or delete any VM. It checks client tools, likely daemon/socket units, KVM device access, exposed CPU virtualisation flags, connection to `qemu:///system`, host capabilities and domain inventory.

Set a non-default connection only when intentionally testing another libvirt endpoint:

```sh
TOMOS_WINMODE_URI=qemu:///session bash scripts/check-libvirt-runtime.sh
```

Warnings are not necessarily blockers: a host without `/dev/kvm` may be able to run QEMU with software emulation, although performance will be poor. A service unit name may also differ by distribution; successful libvirt API calls are the authoritative connection check.

## Disposable lifecycle test

The existing automated lifecycle test uses libvirt's isolated `test:///default` driver. A real QEMU lifecycle test must be performed only against a disposable VM created specifically for this test. Never point a lifecycle test at the user's configured `tomos-windows` domain or any other production/personal VM.

Before enabling a real-system test in CI, the test harness must:
1. Require an explicit URI and disposable domain name.
2. Reject the default `tomos-windows` name and require a dedicated test-name prefix.
3. Verify that the domain is a disposable fixture and that its disk is not a user disk.
4. Record the initial state and clean up only resources created by the harness.
5. Bound every wait and leave a clear diagnostic if shutdown does not complete.

The current repository does not yet automate those safeguards, so this document deliberately provides a read-only preflight rather than claiming real guest lifecycle coverage.

## Record results

For each Arch, Fedora and NixOS host, record:
- Distribution and version, kernel version and architecture.
- CPU virtualisation flag visibility and `/dev/kvm` access.
- libvirt and QEMU package versions.
- Result of the read-only preflight.
- Whether a disposable QEMU guest lifecycle test has separately passed.

Do not mark M1 runtime acceptance complete from package-build results alone.
