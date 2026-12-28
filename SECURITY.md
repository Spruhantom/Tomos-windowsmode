# TomOS Windows Mode — Security and Threat Model

**Status:** M0 review baseline  
**Last updated:** 2026-12-28

## 1. Security objectives
Protect the Linux host and user data from a compromised guest; prevent unprivileged processes from gaining host privileges; ensure VM operations are authorised and accurately reported; protect pairing credentials and host/guest messages; keep optional sharing disabled by default; preserve a recoverable normal boot path.

## 2. Assets
Host files and credentials; VM images, snapshots and configuration; libvirt/QEMU control interface; guest pairing keys and protocol messages; shared folders and clipboard; USB/printer/camera/microphone devices; GRUB and systemd configuration; logs and diagnostic output.

## 3. Trust boundaries
| Boundary | Assumption | Required control |
|---|---|---|
| GTK/CLI to core | Inputs may be malformed | Validate configuration and requests |
| Core to libvirt | Host-authorised channel | libvirt permissions/polkit; no broad root helper |
| Guest to host | Guest may be compromised | Isolation, minimal devices, no implicit trust |
| Guest protocol | Peer may be impersonated | Mutual authentication, versioning, replay protection, strict validation |
| Shared data/devices | Content may be malicious | Explicit opt-in, least privilege, safe file handling |
| Boot configuration | System-level sensitive state | Consent, backup, reversible changes, recovery |

## 4. Threats and mitigations
### T1 — Unauthorised VM control
Another local process/user controls the VM. Rely on libvirt access control; never make the UI setuid or run it as root; do not create a general-purpose privileged command service.

### T2 — Command injection and unsafe paths
Configuration is interpreted as shell syntax or escapes an intended directory. Use direct APIs or argument arrays, never shell interpolation; validate identifiers/resources; canonicalise paths before privileged file operations.

### T3 — Compromised guest attacks host
A guest exploits virtual devices or integration channels. Keep QEMU/host patched; use supported isolation defaults; expose only required devices; disable sharing by default; minimise guest-helper privileges.

### T4 — Guest impersonation or protocol abuse
An attacker impersonates the guest, replays messages or submits malformed launch requests. Require authenticated pairing, peer identity, versioned schemas, replay protection, bounded payloads, strict validation and revocation/reset. Never expose arbitrary shell execution through the protocol.

### T5 — Sensitive data in logs
Credentials, keys or file contents leak through diagnostics. Never log secrets or file contents; redact sensitive fields; bound diagnostics and sanitise error output.

### T6 — Unsafe shared folders/file transfer
Malicious files overwrite host data or traverse outside a share. Keep disabled by default; use user-selected directories; enforce path containment; use safe temporary files and atomic writes; do not follow unexpected symlinks; show transfer direction and destination.

### T7 — Unsafe device passthrough
Guest access exposes host devices or data. Require per-device consent; show device identity; never auto-attach; detach safely and explain that the guest receives device control.

### T8 — Boot-mode lockout
A failed VM or service prevents normal host access. Preserve normal GRUB entry; use timeout and recovery session; never blindly rewrite full GRUB configuration; back up generated configuration and provide rollback.

### T9 — Denial of service
Repeated requests, resource exhaustion or stalled guest harms host availability. Serialise conflicting operations; use timeouts/cancellation; validate allocations; avoid unbounded retries; provide recovery.

### T10 — Supply-chain compromise
Dependencies or artifacts introduce malicious code. Lock and audit dependencies; update deliberately; build reproducibly where practical; verify package sources/checksums; publish release provenance.

## 5. Security invariants
- GTK and CLI never require root to run.
- No general-purpose root shell or arbitrary command endpoint.
- The guest remains untrusted even after pairing.
- Pairing secrets are not stored in plaintext config or logs.
- Clipboard, file sharing, USB and other optional integrations default off.
- VM disk images are never treated as host physical Windows partitions.
- Boot integration never removes/replaces the normal host entry.
- A request is not reported as a completed state transition until state is confirmed.

## 6. Review limitations
This is a design threat model, not a security audit. It does not prove QEMU/libvirt configuration is secure or that the future guest protocol is safe.

Review before implementation: libvirt permissions/polkit on all targets; QEMU device model and resource limits; Rust binding maintenance; guest key storage/rotation/revocation; RDP exposure and network isolation; log redaction; GRUB/systemd recovery and rollback.

## 7. Review sign-off
- Architecture owner: pending.
- Security review: pending.
- M0 status: ready for review; not complete until accepted.
