#!/usr/bin/env bash
set -euo pipefail

REPO="Spruhantom/Tomos-windowsmode"
REF="main"
INSTALL_DIR="${HOME}/.local/bin"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

say() { printf '[tomos-winmode] %s\\n' "$*"; }
fail() { printf '[tomos-winmode] ERROR: %s\\n' "$*" >&2; exit 1; }

command -v curl >/dev/null 2>&1 || fail "curl is required."
command -v tar >/dev/null 2>&1 || fail "tar is required."
command -v cargo >/dev/null 2>&1 || fail "Cargo is required."
command -v pkg-config >/dev/null 2>&1 || fail "pkg-config is required."
pkg-config --exists libvirt || fail "libvirt development files are missing. Install libvirt/pkgconf (Arch), libvirt-devel/pkgconf-pkg-config (Fedora), or add pkgs.libvirt and pkgs.pkg-config to your Nix environment."

say "Downloading TomOS Windows Mode ($REF)..."
curl --fail --location --silent --show-error "https://github.com/$REPO/archive/refs/heads/$REF.tar.gz" -o "$TMP_DIR/source.tar.gz"
tar -xzf "$TMP_DIR/source.tar.gz" -C "$TMP_DIR"
SOURCE_DIR="$(find "$TMP_DIR" -mindepth 1 -maxdepth 1 -type d -name 'Tomos-windowsmode-*' -print -quit)"
[ -n "$SOURCE_DIR" ] && [ -d "$SOURCE_DIR" ] || fail "Downloaded archive did not contain the project."

say "Building the native libvirt CLI..."
(cd "$SOURCE_DIR" && cargo build -p winmode-cli --release --locked)
[ -x "$SOURCE_DIR/target/release/tomos-winmode" ] || fail "Build did not produce tomos-winmode."
mkdir -p "$INSTALL_DIR"
install -m 0755 "$SOURCE_DIR/target/release/tomos-winmode" "$INSTALL_DIR/tomos-winmode"
say "Installed to $INSTALL_DIR/tomos-winmode"
case ":$PATH:" in *":$INSTALL_DIR:"*) ;; *) say "Add $INSTALL_DIR to PATH." ;; esac
say "Runtime VM control requires access to the configured libvirt URI (default qemu:///system)."
