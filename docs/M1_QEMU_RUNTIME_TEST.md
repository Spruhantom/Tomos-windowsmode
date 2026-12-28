# Disposable QEMU/KVM runtime smoke test

This test is opt-in and creates a uniquely named, **diskless** QEMU/KVM domain. It never uses the configured `tomos-windows` domain and never attaches a user disk.

## Requirements

- A working libvirt QEMU connection.
- `virsh`, `python3` and `timeout`.
- `/dev/kvm` readable and writable by the invoking user.
- Permission to define, start, pause, resume, managed-save, restore, destroy and undefine a disposable domain.

## Run

Review the script before running it. Then explicitly opt in:

```sh
TOMOS_WINMODE_ENABLE_QEMU_TEST=YES \
TOMOS_WINMODE_TEST_URI=qemu:///system \
bash scripts/test-qemu-runtime.sh
```

The script refuses to run without the explicit opt-in and URI. It accepts only `qemu:///system` and `qemu:///session`. It discovers a KVM emulator from libvirt capabilities, defines a fresh domain named `tomos-winmode-ci-<uid>-<pid>`, and exercises:

1. Start and wait for `running`.
2. Pause and wait for `paused`.
3. Resume and wait for `running`.
4. Managed-save and wait for `shut off`.
5. Restore from managed-save and wait for `running`.

A shell trap destroys and undefines only the generated disposable domain on normal exit or interruption. The domain has no disk, network, graphics or host device passthrough. The script does not delete storage or touch an existing VM. A hard kill or host crash may leave the disposable domain defined; its predictable prefix lets an administrator identify it for manual cleanup.

## Limitations

This is a real QEMU/KVM lifecycle smoke test, not a Windows boot test. It does not validate guest firmware, Windows installation, graphics, networking, RDP, USB, or the TomOS GUI. It requires a KVM-capable host; it intentionally does not silently fall back to software emulation. Run separately on supported Arch, Fedora and NixOS hosts and record distribution, kernel, libvirt and QEMU versions alongside the result.
