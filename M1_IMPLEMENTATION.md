# M1 — Reliable VM Engine: Implementation Specification

**Status:** Ready for implementation  
**Milestone:** M1  
**Depends on:** M0 architecture review and libvirt binding feasibility check  
**Scope:** Rust VM core and diagnostic CLI only. GTK, provisioning, GRUB and guest integration are not M1 deliverables.

## 1. Goal and demo

Deliver a reusable Rust library that safely manages an already-defined libvirt domain, with the existing CLI acting as a thin client of that library.

Demo: with a configured libvirt domain, run status, start, pause, resume, save and shutdown commands; show accurate state and actionable failures when the domain, daemon or permissions are unavailable.

## 2. Dependency decisions

### Native libvirt backend
Preferred candidate: the official libvirt Rust bindings crate `virt` (libvirt/libvirt-rust), surfaced as version 0.5.0 during M0 research. It wraps the native libvirt C API and requires system libvirt development headers/libraries.

M1 spike must:
- Pin a compatible `virt` version in Cargo.toml/Cargo.lock.
- Build on Arch, Fedora and NixOS with their native libvirt development packages.
- Connect to `test:///default` for safe automated integration tests.
- Verify `qemu:///system` connection and domain lifecycle against a real libvirt daemon where available.
- Record the minimum supported libvirt version and any missing API coverage.

Do not adopt an unmaintained or pure-Rust protocol reimplementation as the default backend without a separate review. Keep backend-specific types out of the public core API.

### Configuration
Use TOML + Serde for versioned user configuration. Store config in the standard user config directory and mutable runtime state in the user state directory. No secrets in TOML. Preserve `TOMOS_WINMODE_DOMAIN` as a compatibility override while migrating the CLI.

### Runtime model
Keep M1 synchronous at the core boundary. The CLI can call it directly. The future GTK app must execute blocking VM operations off the GTK main thread and marshal results back to the UI thread. Do not introduce an async runtime solely for M1.

## 3. Target workspace

Create the workspace incrementally:

- `crates/winmode-core`: public domain types, configuration validation, backend trait, lifecycle service and typed errors.
- `crates/winmode-libvirt`: adapter implementing the core backend trait using `virt`.
- `crates/winmode-cli`: CLI binary, argument parsing, output formatting and exit codes.

Keep the existing `tomos-winmode` executable name and command syntax. Do not add GTK dependencies to the core or CLI.

## 4. Core API contract

The core should expose:
- `VmManager::status()`
- `VmManager::start()`
- `VmManager::pause()`
- `VmManager::resume()`
- `VmManager::save()`
- `VmManager::shutdown()`

The public VM state enum must include Unknown, Defined, Starting, Running, Paused, Saving, Saved, ShuttingDown, Crashed and Missing. Map libvirt states centrally and test every mapping.

Each operation returns a typed result. A successful return means the backend accepted the operation, not that the guest has completed the requested transition. The caller must refresh status to confirm the resulting state.

The backend trait should be small enough to implement with a fake backend in unit tests. No libvirt connection or domain handle should escape the adapter.

## 5. Lifecycle and concurrency rules

- Validate operation preconditions against a fresh backend state.
- Reject pause unless the domain is running; reject resume unless paused; reject save unless running or otherwise explicitly supported by the backend.
- Start only a defined/stopped domain; report already-running distinctly rather than treating it as a fresh start.
- Shutdown requests graceful guest shutdown; do not silently force-destroy the domain.
- Serialise lifecycle operations per configured domain. Do not run conflicting actions concurrently.
- Never report success solely because a command/process returned zero; refresh state where the backend permits.
- Treat timeouts and uncertain outcomes distinctly; do not blindly retry non-idempotent operations.
- A missing domain is a first-class Missing state, not a generic parser error.

## 6. Typed error taxonomy

At minimum:
- ConfigurationInvalid
- LibvirtUnavailable
- PermissionDenied
- DomainNotFound
- InvalidState
- OperationRejected
- OperationTimedOut
- OperationCancelled
- BackendFailure
- UnexpectedBackendResponse

Errors must retain safe context (operation and domain identifier) without exposing secrets or dumping unfiltered backend output. CLI exit codes must distinguish usage/configuration errors from runtime/backend failures.

## 7. CLI compatibility

Retain:
```text
tomos-winmode status
tomos-winmode status --json
tomos-winmode start
tomos-winmode pause
tomos-winmode resume
tomos-winmode save
tomos-winmode shutdown
```

Keep `TOMOS_WINMODE_DOMAIN` as an override. JSON output must be valid, stable and machine-readable; send diagnostics to stderr, not stdout. Do not break the existing command names or default domain during the workspace migration.

## 8. Test strategy

### Unit tests
- Every libvirt-to-domain-state mapping.
- Configuration defaults, validation and malformed TOML.
- Typed error mapping.
- Operation preconditions and state transitions using a fake backend.
- Concurrent/conflicting request serialisation.
- JSON escaping and stable output schema.

### Safe libvirt integration tests
- Use libvirt's `test:///default` driver where supported by the binding.
- Verify connection failure and missing-domain behaviour.
- Verify state inspection and lifecycle operations against the test driver; document operations unsupported by that driver rather than skipping silently.

### Optional host integration tests
- Run against `qemu:///system` only when an explicitly provisioned test domain is available.
- Never start, pause, save or shut down the user's default Windows VM in CI.
- Use a disposable domain and disk image; clean up only resources created by the test.
- Keep privileged/system tests opt-in and clearly marked.

## 9. CI and quality gates

For each change:
- `cargo fmt --all -- --check`
- `cargo test --workspace --locked`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- Build the CLI release target.
- Validate dependency and native-library requirements on Arch, Fedora and NixOS CI/build environments where practical.

Do not claim cross-distribution support from a single Linux build. Record any distribution not exercised.

## 10. M1 acceptance checklist

- [ ] Cargo workspace exists with core, libvirt adapter and CLI crates.
- [ ] Native libvirt binding builds on all three target distributions.
- [ ] Core API exposes typed states, errors and lifecycle operations.
- [ ] CLI uses the shared core and preserves existing commands.
- [ ] State mapping and operation preconditions have unit tests.
- [ ] Test-driver integration tests cover safe libvirt interactions.
- [ ] Missing daemon, permission denied and missing domain produce actionable errors.
- [ ] Conflicting lifecycle operations are serialised/rejected.
- [ ] JSON output is valid and stable.
- [ ] fmt, tests, Clippy and release build pass.
- [ ] No GTK, GRUB, provisioning or guest integration is represented as complete.

## 11. Implementation order

1. Add workspace manifests and move the existing CLI without changing behaviour.
2. Define core domain types, backend trait and fake backend tests.
3. Implement the native libvirt adapter and state/error mapping.
4. Migrate CLI commands to the shared manager.
5. Add test-driver and optional real-daemon integration coverage.
6. Add CI quality gates and update packaging dependency documentation.

M1 is complete only when all acceptance criteria pass. A compiling skeleton or CLI that still shells out to virsh does not satisfy the milestone.
