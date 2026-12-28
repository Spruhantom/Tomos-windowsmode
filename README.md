# TomOS Windows Mode

Standalone extraction of the Windows application integration subsystem from [Wild OS](https://github.com/wildorigins/wildos), prepared as the starting point for a TomOS-native implementation.

**Status: upstream source imported; TomOS port and runtime validation are not yet complete.** This repository is not an installable or production-ready TomOS feature yet.

## What is included

The source snapshot lives in [`upstream/wildos-winmode/`](upstream/wildos-winmode/) and contains the upstream Windows-mode host service and per-user agent, command-line tools, QEMU/libvirt integration, FreeRDP RemoteApp support, Windows guest helper, setup wizard, system integration files and Debian packaging metadata.

The design runs a licensed Windows guest in a QEMU/KVM virtual machine and presents Windows applications as individual desktop windows. It is not Wine.

## Planned TomOS direction

- Keep the virtual machine isolated behind QEMU/KVM and libvirt.
- Provide individual Windows application windows through FreeRDP RemoteApp.
- Add TomOS-native configuration, status UI and desktop/taskbar integration.
- Support pause, save, resume, restart and shutdown.
- Add opt-in shared folders, USB, printer, camera/microphone and graphics passthrough.
- Target TomOS Linux editions first; distro-specific packaging will follow.

## Current limitations

The imported source still contains Wild OS-specific service names, paths, package names, desktop integration and runtime dependencies. The upstream Debian package also depends on Wild OS components such as `wildos-ui` and `wildos-rdp`. **Do not install the upstream package on TomOS as-is.**

The first porting work is documented in [PORTING.md](PORTING.md). No Windows image or licence key is included. You must provide your own valid Windows licence and installation media.

## Build and checks

The upstream Debian package metadata and CMake setup are retained under `upstream/wildos-winmode/`. A successful build in the original Wild OS environment does not establish TomOS compatibility. Run the syntax check with:

```sh
make check
```

Package builds are intentionally not advertised as supported until the Wild OS-specific dependencies have been replaced.

## Upstream and licence

This project is derived from Wild OS Windows Mode, Copyright Wild OS contributors, and is distributed under GPL-3.0-or-later. See [LICENSE](LICENSE) and [UPSTREAM.md](UPSTREAM.md). TomOS Windows Mode is an independent community fork and is not affiliated with or endorsed by Wild Origins.
