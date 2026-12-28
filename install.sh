#!/usr/bin/env bash
set -euo pipefail

REPO="Spruhantom/Tomos-windowsmode"
REF="upstream/wildos-winmode-extraction"
INSTALL_DIR="${HOME}/.local/bin"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

say() { printf '[tomos-winmode] %s\n' "$*"; }
fail() { printf '[tomos-winmode] ERROR: %s\n' "$*" >&2; exit 1; }

command -v curl >/dev/null 2>&1 || fail "curl is required."
command -v tar >/dev/null 2>&1 || fail "tar is required."
command -v cargo >/dev/null 2>&1 || fail "Cargo is required. Install the Rust toolchain, then rerun this command."

say "Downloading TomOS Windows Mode source ($REF)..."
ARCHIVE_URL="https://github.com/$REPO/archive/refs/heads/$REF.tar.gz"
curl --fail --location --silent --show-error "$ARCHIVE_URL" -o "$TMP_DIR/source.tar.gz"
tar -xzf "$TMP_DIR/source.tar.gz" -C "$TMP_DIR"

SOURCE_DIR="$(find "$TMP_DIR" -mindepth 1 -maxdepth 1 -type d -name 'Tomos-windowsmode-*' -print -quit)"
[ -n "$SOURCE_DIR" ] && [ -d "$SOURCE_DIR" ] || fail "Downloaded source archive did not contain the expected project directory."

say "Building the current Rust CLI..."
(
  cd "$SOURCE_DIR"
  cargo build --release --locked
)

[ -x "$SOURCE_DIR/target/release/tomos-winmode" ] || fail "Build did not produce tomos-winmode."
mkdir -p "$INSTALL_DIR"
install -m 0755 "$SOURCE_DIR/target/release/tomos-winmode" "$INSTALL_DIR/tomos-winmode"

say "Installed to $INSTALL_DIR/tomos-winmode"
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) say "Add $INSTALL_DIR to PATH to run tomos-winmode directly." ;;
esac
say "This installs the current CLI prototype only. GTK 4, VM provisioning and GRUB boot mode are not implemented yet."
say "Runtime VM control also requires virsh and access to qemu:///system."
