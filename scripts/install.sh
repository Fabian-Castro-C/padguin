#!/usr/bin/env bash
# Gives sw2pad the two permissions it needs, only for your user:
#  - A small helper with CAP_NET_RAW, which opens links to controllers.
#  - Access to /dev/uhid, to create virtual PlayStation and Switch gamepads.
# Usage: sudo scripts/install.sh [--remove]
set -euo pipefail

helper=/usr/local/libexec/sw2pad-link
rule=/etc/udev/rules.d/70-sw2pad.rules
source=$(dirname "$(readlink -f "$0")")/../target/release/sw2pad-link

if [[ $EUID -ne 0 ]]; then
  echo "Run it as root: sudo $0" >&2
  exit 1
fi

apply_rules() {
  modprobe uhid
  udevadm control --reload
  udevadm trigger --settle --action=change /dev/uhid
}

if [[ ${1:-} == --remove ]]; then
  rm -f "$helper" "$rule"
  apply_rules
  echo "Removed $helper and $rule"
  exit 0
fi

user=${SUDO_UID:-${PKEXEC_UID:-}}
if [[ -z $user ]]; then
  echo "Run it with sudo from your own account, so only you get access." >&2
  exit 1
fi
if [[ ! -f $source ]]; then
  echo "Build it first: cargo build --release --workspace" >&2
  exit 1
fi

install -D -o root -g "$(id -g "$user")" -m 0750 "$source" "$helper"
setcap cap_net_raw=ep "$helper"
echo "Installed $helper"

# "uaccess" means whoever is sitting at the computer, as Steam does for uinput.
cat > "$rule" <<'RULE'
KERNEL=="uhid", SUBSYSTEM=="misc", TAG+="uaccess", OPTIONS+="static_node=uhid"
RULE
apply_rules
echo "Installed $rule"
