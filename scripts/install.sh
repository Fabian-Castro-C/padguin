#!/usr/bin/env bash
# Gives sw2pad the permissions it needs, only for your user:
#  - A small helper with CAP_NET_RAW, which opens links to controllers.
#  - Access to /dev/uhid, to create virtual PlayStation and Switch gamepads.
#  - Permission to plug in virtual USB devices, for the PS5 gamepad with haptics.
#    Its sound card never becomes the main one, thanks to scripts/wireplumber.conf.
# Usage: sudo scripts/install.sh [--remove]
set -euo pipefail

helper=/usr/local/libexec/sw2pad-link
rule=/etc/udev/rules.d/70-sw2pad.rules
modules=/etc/modules-load.d/sw2pad.conf
ports=/sys/devices/platform/vhci_hcd.0
sound=/etc/wireplumber/wireplumber.conf.d/70-sw2pad.conf
here=$(dirname "$(readlink -f "$0")")
source=$here/../target/release/sw2pad-link

if [[ $EUID -ne 0 ]]; then
  echo "Run it as root: sudo $0" >&2
  exit 1
fi

apply_rules() {
  udevadm control --reload
  modprobe -a uhid vhci-hcd
  udevadm trigger --settle --action=change /dev/uhid "$ports"
}

if [[ ${1:-} == --remove ]]; then
  rm -f "$helper" "$rule" "$modules" "$sound"
  apply_rules
  chown root "$ports/attach"
  echo "Removed $helper, $rule, $modules and $sound"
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
cat > "$rule" <<RULE
KERNEL=="uhid", SUBSYSTEM=="misc", TAG+="uaccess", OPTIONS+="static_node=uhid"
KERNEL=="vhci_hcd.0", SUBSYSTEM=="platform", ACTION=="bind|change", RUN+="/usr/bin/chown $user /sys%p/attach"
RULE
printf '%s\n' uhid vhci-hcd > "$modules"
apply_rules
echo "Installed $rule and $modules"

install -D -m 0644 "$here/wireplumber.conf" "$sound"
echo "Installed $sound. It works from the next time you log in."
