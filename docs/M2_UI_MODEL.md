# M2 — GTK desktop controller: presentation model and worker

This change introduces the GTK-independent presentation layer and background
controller worker that the desktop application will consume. It is a tested
foundation, not a claim that the GTK application or desktop controller is
complete.

## Presentation model responsibilities

- Convert backend `VmStatus` values into dashboard snapshots.
- Derive allowed lifecycle controls from the current VM state.
- Disable lifecycle controls while an operation is in progress.
- Provide stable state labels and a MiB display helper.
- Represent loading, ready, missing-domain and unavailable-backend states.
- Derive a separate connection summary (`Checking connection`, `Connected`,
  `VM not found` or `Connection unavailable`) so the dashboard can render a
  consistent connection indicator without parsing error strings.

## Background controller

`VmController` runs a dedicated worker thread that owns the `VmManager` and
its backend. The UI-facing side communicates with it through channels:

- Commands request a status refresh or a VM lifecycle action.
- Events report snapshots, operation start and operation completion (including
  typed VM errors).
- The worker refreshes VM status after an operation so the UI does not assume
  that a requested transition has already completed.
- `try_recv()` provides single-event non-blocking polling, while
  `drain_events()` collects all currently queued events in order during one
  GLib main-loop callback. `recv_timeout()` is available for tests and
  non-GTK consumers.
- Shutdown closes the command channel and joins the worker thread.
- Only one lifecycle operation may be pending at a time. A second request is
  rejected immediately with `ControllerError::Busy`; the UI can query
  `is_busy()` to keep controls disabled. The pending flag is cleared when the
  corresponding `OperationFinished` event is consumed, whether the operation
  succeeded or failed. A closed worker channel is reported as
  `ControllerError::Unavailable`.

The worker serializes commands through its receive loop and does not depend on
GTK or GLib. The controller-side pending-operation guard prevents additional
lifecycle commands from being queued while an earlier operation is outstanding. The actual GTK application and GLib main-context adapter have not
yet been implemented.

## Threading contract for the GTK application

The GTK main thread must never perform blocking libvirt calls. The GTK layer
should submit commands to `VmController` and poll/drain its event receiver from
the GLib main context. GTK widgets must only be read or modified on the main
thread. The UI should display operation-started/completed events and use the
refreshed snapshot as the source of truth for lifecycle state.

## Safety and UX rules

- Keep the application unprivileged; libvirt/polkit remains the authorisation boundary.
- Derive button availability from the same lifecycle rules used by the core.
- Disable conflicting controls while a request is pending.
- Show permission-denied and unavailable-backend errors without hiding their actionable message.
- Require confirmation before graceful shutdown or managed-save.
- Do not expose forced destroy in the MVP.

## Validation

Unit tests cover all VM states, busy-state disabling, action lookup, memory
display conversion, error presentation and connection-state mapping. Worker tests cover the initial
snapshot, operation start/completion events, refreshed state, invalid
actions and draining a complete event batch without leaving the busy flag set. The PR's Rust checks and Linux platform build workflows passed for
the merged commit.

## Next M2 work

1. Add the GTK 4 application shell, navigation and dashboard widgets, using the typed connection summary for its status indicator.
2. Add a GLib main-context adapter to consume controller events without blocking the UI thread.
3. Connect lifecycle buttons to worker commands and present progress/errors.
4. Add CPU, memory, storage and connection-health presentation where the backend exposes reliable data.
5. Add desktop entry, application icon, keyboard accessibility and GTK integration tests on supported desktops.
