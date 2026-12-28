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

The opt-in harness at [scripts/test-qemu-runtime.sh](../scripts/test-qemu-runtime.sh) creates a uniquely named, diskless QEMU/KVM domain. It requires an explicit opt-in, an explicit QEMU URI, and access to `/dev/kvm`. It refuses to target the configured `tomos-windows` domain, attaches no user disk, network or host-device passthrough, and cleans up only the domain it created.

Run it only on a host reserved for testing, after reviewing the script:

```sh
TOMOS_WINMODE_ENABLE_QEMU_TEST=YES \
TOMOS_WINMODE_TEST_URI=qemu:///system \
bash scripts/test-qemu-runtime.sh
```

The test exercises start, pause, resume, managed-save and restore. It is a real QEMU/KVM lifecycle smoke test, not a Windows boot test. CI checks script syntax and refusal paths; it does not execute this privileged host test. A hard kill or host crash may leave the disposable domain defined, in which case identify it by the `tomos-winmode-ci-` prefix before manual cleanup.

## Record results

For each Arch, Fedora and NixOS host, record:
- Distribution and version, kernel version and architecture.
- CPU virtualisation flag visibility and `/dev/kvm` access.
- libvirt and QEMU package versions.
- Result of the read-only preflight.
- Whether a disposable QEMU guest lifecycle test has separately passed.

Do not mark M1 runtime acceptance complete from package-build results alone.
