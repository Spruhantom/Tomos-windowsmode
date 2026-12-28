# M2 — GTK desktop controller: presentation model

This change introduces the GTK-independent presentation layer that the desktop
controller will consume. It is deliberately a model-only foundation, not a
claim that the GTK application is implemented.

## Responsibilities

- Convert backend `VmStatus` values into immutable dashboard snapshots.
- Derive the allowed lifecycle controls from the current VM state.
- Disable all lifecycle controls while an operation is in progress.
- Provide stable state labels and a MiB display helper.
- Represent loading, ready, missing-domain and unavailable-backend states.

## Threading contract for the GTK application

The GTK main thread must never perform blocking libvirt calls. A worker should
own the VM manager and execute one requested action at a time. It sends
presentation snapshots and operation results back to the main thread through a
GLib main-context channel. GTK widgets are only read or modified on the main
thread. The UI must refresh backend status after an accepted operation rather
than assuming that the requested transition has completed.

## Safety and UX rules

- Keep the application unprivileged; libvirt/polkit remains the authorisation
  boundary.
- Derive button availability from the same lifecycle rules used by the core.
- Disable conflicting controls while a request is pending.
- Show permission-denied and unavailable-backend errors without hiding their
  actionable message.
- Require confirmation before graceful shutdown or managed-save.
- Do not expose forced destroy in the MVP.

## Validation

The model tests cover all VM states, busy-state disabling, action lookup,
memory display conversion and error presentation. The next M2 change will add
the GTK 4 application shell and connect it to this model through a worker/main
context boundary.
