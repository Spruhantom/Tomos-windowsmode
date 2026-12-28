#!/usr/bin/env bash
# Read-only host diagnostics for TomOS Windows Mode M1.
set -u

URI="${TOMOS_WINMODE_URI:-qemu:///system}"
errors=0
warnings=0

ok()   { printf '[ OK ] %s\n' "$1"; }
warn() { printf '[WARN] %s\n' "$1"; warnings=$((warnings + 1)); }
fail() { printf '[FAIL] %s\n' "$1"; errors=$((errors + 1)); }

printf 'TomOS Windows Mode — libvirt host diagnostics\n'
printf 'URI: %s\n\n' "$URI"

if command -v virsh >/dev/null 2>&1; then
  ok "virsh is installed"
else
  fail "virsh is not installed (install the libvirt client tools)"
fi

if command -v systemctl >/dev/null 2>&1; then
  if systemctl is-active --quiet libvirtd.service || \
     systemctl is-active --quiet virtqemud.service || \
     systemctl is-active --quiet virtqemud.socket; then
    ok "a libvirt daemon or socket unit is active"
  else
    warn "no recognised libvirt daemon/socket unit is active; socket activation or a differently named service may be in use"
  fi
else
  warn "systemctl is unavailable; daemon state cannot be checked"
fi

if [[ -e /dev/kvm ]]; then
  if [[ -r /dev/kvm && -w /dev/kvm ]]; then
    ok "/dev/kvm exists and is accessible to this user"
  else
    warn "/dev/kvm exists but is not both readable and writable by this user"
  fi
else
  warn "/dev/kvm is absent; hardware acceleration is unavailable (QEMU TCG may still work)"
fi

if [[ -r /proc/cpuinfo ]] && grep -Eqm1 '(^flags[[:space:]]*:.*(vmx|svm))' /proc/cpuinfo; then
  ok "CPU virtualisation capability is exposed by the host"
else
  warn "CPU virtualisation flags are not visible; firmware or the outer hypervisor may be hiding them"
fi

if ! command -v virsh >/dev/null 2>&1; then
  printf '\nDiagnostics incomplete: install libvirt client tools and rerun.\n'
  exit 2
fi

if virsh -c "$URI" uri >/dev/null 2>&1; then
  ok "libvirt connection succeeds"
else
  fail "cannot connect to $URI; check daemon state, socket permissions and polkit policy"
fi

if virsh -c "$URI" nodeinfo >/dev/null 2>&1; then
  ok "libvirt host information is readable"
else
  fail "libvirt host information query failed"
fi

if virsh -c "$URI" capabilities >/dev/null 2>&1; then
  ok "libvirt host capabilities are readable"
else
  fail "libvirt capabilities query failed"
fi

if virsh -c "$URI" domcapabilities >/dev/null 2>&1; then
  ok "QEMU domain capabilities are readable"
else
  warn "QEMU domain capabilities could not be queried; QEMU driver may be unavailable or restricted"
fi

if virsh -c "$URI" list --all >/dev/null 2>&1; then
  ok "domain inventory is readable"
else
  fail "domain inventory query failed"
fi

printf '\nSummary: %d failure(s), %d warning(s).\n' "$errors" "$warnings"
if (( errors > 0 )); then
  exit 1
fi
exit 0
