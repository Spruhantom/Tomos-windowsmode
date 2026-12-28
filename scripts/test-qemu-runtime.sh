#!/usr/bin/env bash
# Opt-in QEMU/KVM lifecycle smoke test using a disposable, diskless domain.
set -Eeuo pipefail

URI="${TOMOS_WINMODE_TEST_URI:-}"
if [[ "${TOMOS_WINMODE_ENABLE_QEMU_TEST:-}" != "YES" ]]; then
  echo "Refusing to run: set TOMOS_WINMODE_ENABLE_QEMU_TEST=YES to opt in." >&2
  exit 2
fi
if [[ -z "$URI" ]]; then
  echo "Refusing to run: set TOMOS_WINMODE_TEST_URI to an explicit libvirt QEMU URI." >&2
  exit 2
fi
if [[ "$URI" != qemu:///system && "$URI" != qemu:///session ]]; then
  echo "Refusing to run: only qemu:///system or qemu:///session is supported." >&2
  exit 2
fi
for tool in virsh python3 timeout; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Missing required tool: $tool" >&2; exit 2; }
done

if [[ ! -e /dev/kvm || ! -r /dev/kvm || ! -w /dev/kvm ]]; then
  echo "Refusing to run: /dev/kvm is missing or not accessible to this user." >&2
  exit 2
fi

NAME="tomos-winmode-ci-$(id -u)-$$"
XML="$(mktemp)"
DEFINED=0
cleanup() {
  if (( DEFINED )); then
    if virsh -c "$URI" domstate "$NAME" >/dev/null 2>&1; then
      virsh -c "$URI" destroy "$NAME" >/dev/null 2>&1 || true
    fi
    virsh -c "$URI" undefine "$NAME" --managed-save >/dev/null 2>&1 || true
  fi
  rm -f "$XML"
}
trap cleanup EXIT INT TERM

if virsh -c "$URI" dominfo "$NAME" >/dev/null 2>&1; then
  echo "Refusing to continue: generated domain name already exists: $NAME" >&2
  exit 1
fi

EMULATOR="$(virsh -c "$URI" capabilities | python3 -c '
import sys
import xml.etree.ElementTree as ET
root = ET.parse(sys.stdin).getroot()
for guest in root.findall("./guest"):
    arch = guest.find("arch")
    if arch is None or arch.get("name") != "x86_64":
        continue
    emulator = arch.find("./domain[@type=\"kvm\"]/emulator")
    if emulator is not None and emulator.text:
        print(emulator.text)
        break
')"
if [[ ! "$EMULATOR" =~ ^/[A-Za-z0-9_./+-]+$ ]] || [[ ! -x "$EMULATOR" ]]; then
  echo "Could not find an executable KVM QEMU emulator in libvirt capabilities." >&2
  exit 1
fi

cat >"$XML" <<EOF
<domain type='kvm'>
  <name>$NAME</name>
  <memory unit='MiB'>64</memory>
  <currentMemory unit='MiB'>64</currentMemory>
  <vcpu placement='static'>1</vcpu>
  <os>
    <type arch='x86_64'>hvm</type>
    <boot dev='hd'/>
  </os>
  <features><acpi/><apic/></features>
  <clock offset='utc'/>
  <on_poweroff>destroy</on_poweroff>
  <on_reboot>destroy</on_reboot>
  <on_crash>destroy</on_crash>
  <devices>
    <emulator>$EMULATOR</emulator>
  </devices>
</domain>
EOF

virsh -c "$URI" define "$XML" >/dev/null
DEFINED=1

wait_state() {
  local expected="$1"
  local i state
  for i in $(seq 1 30); do
    state="$(virsh -c "$URI" domstate "$NAME" 2>/dev/null | tr -d '\r' || true)"
    if [[ "$state" == "$expected" ]]; then
      echo "Observed state: $expected"
      return 0
    fi
    sleep 1
  done
  echo "Timed out waiting for '$expected' (last state: ${state:-unavailable})." >&2
  return 1
}

echo "Starting disposable diskless domain: $NAME"
timeout 30 virsh -c "$URI" start "$NAME" >/dev/null
wait_state "running"

timeout 20 virsh -c "$URI" suspend "$NAME" >/dev/null
wait_state "paused"

timeout 20 virsh -c "$URI" resume "$NAME" >/dev/null
wait_state "running"

timeout 45 virsh -c "$URI" managedsave "$NAME" >/dev/null
wait_state "shut off"

timeout 30 virsh -c "$URI" start "$NAME" >/dev/null
wait_state "running"

echo "PASS: disposable QEMU/KVM start, pause, resume, managed-save and restore."
echo "Cleanup will destroy and undefine only $NAME."
