# M0 — Native libvirt dependency feasibility

**Status:** source-level review completed; native builds and runtime tests are still pending.  
**Date:** 2026-12-28  
**Candidate:** official `virt` Rust bindings (libvirt/libvirt-rust), version 0.5.0.

## Findings

The `virt` crate is a direct Rust binding to the native libvirt C API. Its upstream documentation explicitly requires the libvirt development headers/libraries (commonly packaged as `libvirt-dev` or `libvirt-devel`). The crate exposes Rust `Result`/ `Option`-style errors and describes its API as relatively stable, while acknowledging that the C API is not fully covered.

This supports retaining `virt` as the preferred native-backend candidate behind the planned adapter trait. It does **not** establish that TomOS Windows Mode builds or runs on the target distributions.

## Distribution dependency baseline

| Host | Package/configuration baseline | Review result |
|---|---|---|
| Arch Linux | `libvirt` package; `pkgconf`/pkg-config available to the Rust build | Package exists in the official Extra repository. Actual header discovery and Cargo build are untested. |
| Fedora | `libvirt-devel` at build time; `libvirt-client` for the current CLI's `virsh` runtime | Fedora publishes `libvirt-devel` with headers and pkg-config metadata. Actual build is untested. |
| NixOS | `pkgs.libvirt` and `pkgs.pkg-config` in the build environment; enable `virtualisation.libvirtd` in the host configuration for runtime use | NixOS documents the libvirt service configuration. The flake dependency's development output/header discovery and a derivation build are untested. |

References:
- [virt 0.5.0 crate documentation](https://docs.rs/crate/virt/0.5.0) — native development-library requirement and API coverage.
- [Official libvirt-rust mirror](https://github.com/libvirt/libvirt-rust) — binding project and build/test notes.
- [Arch Linux libvirt package](https://archlinux.org/packages/extra/x86_64/libvirt/) — official package availability.
- [NixOS libvirt configuration](https://wiki.nixos.org/wiki/Libvirt) — service and user-access configuration.
- [libvirt installation documentation](https://www.libvirt.org/compiling.html) — recommends distribution packages for normal installations.

## Important test caveats

- The upstream crate's documented integration tests are not all hermetic; its README describes ignored tests that connect to a real libvirt daemon. Do not run those against a user's normal VM.
- M1 should first test connection and domain/state mapping with libvirt's `test:///default` driver, after confirming the selected crate version supports the required operations with that driver.
- A separate opt-in test job may use a disposable `qemu:///system` domain and disposable disk image. It must never target the default `tomos-windows` guest.
- Build and runtime validation must be recorded independently for Arch, Fedora and NixOS. A successful Ubuntu build is not evidence of support on all three.
- The current repository CI only runs on Ubuntu and, before this M0 follow-up, its path filter omitted future `crates/**` workspace changes. The workflow needs broadening before M1 extraction.

## Repository hygiene found during review

The existing Nix flake, Arch package and Fedora spec still installed a KDE Plasma/QML widget and described the product as a Plasma widget, despite the agreed GTK-only direction. Those obsolete packaging references have now been removed. The package recipes remain preliminary and are not validated builds.

## M0 conclusion

**Feasibility: plausible, not proven.** The native dependency is a reasonable candidate and all three target environments have an identifiable libvirt package/configuration path. M0 cannot be marked complete until:
1. the user accepts the architecture and security baseline;
2. a minimal `virt` spike builds on Arch, Fedora and NixOS;
3. connection, domain lookup, state mapping and safe error handling are exercised with the test driver; and
4. the minimum host hardware and supported Windows editions are agreed.

Proceed to M1 implementation only after the architecture review is accepted. Keep the backend behind a trait so a dependency or distribution-specific issue can be isolated without changing the public core API.
