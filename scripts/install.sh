#!/usr/bin/env bash
# Gives Padguin the permissions it needs, for those who compile it. Packages do
# the same on their own.
#  - A small helper with CAP_NET_RAW, which opens links to controllers.
#  - Access to /dev/uinput and /dev/uhid, to create virtual gamepads.
#  - A group, padguin, for the gamepads that are whole virtual USB devices: the PS5
#    one with haptics and the Switch 2 one. Your user joins it.
#  - A rule so that the sound card of that PS5 gamepad never becomes the main one.
# Usage: sudo scripts/install.sh [--remove]
set -euo pipefail

group=padguin
helper=/usr/local/libexec/padguin-link
rule=/etc/udev/rules.d/70-padguin.rules
modules=/etc/modules-load.d/padguin.conf
sound=/etc/wireplumber/wireplumber.conf.d/70-padguin.conf
ports=/sys/devices/platform/vhci_hcd.0
root=$(dirname "$(dirname "$(readlink -f "$0")")")
source=$root/target/release/padguin-link

if [[ $EUID -ne 0 ]]; then
  echo "Run it as root: sudo $0" >&2
  exit 1
fi

apply_rules() {
  udevadm control --reload
  modprobe -a uinput uhid vhci-hcd
  udevadm trigger --settle --action=change /sys/class/misc/uinput /sys/class/misc/uhid "$ports"
}

if [[ ${1:-} == --remove ]]; then
  rm -f "$helper" "$rule" "$modules" "$sound"
  apply_rules
  # A package of Padguin, if there is one, still needs the group.
  if [[ ! -e /usr/lib/sysusers.d/padguin.conf ]]; then
    chown root:root "$ports/attach"
    chmod 0200 "$ports/attach"
    if getent group "$group" > /dev/null; then groupdel "$group"; fi
  fi
  echo "Removed $helper, $rule, $modules and $sound"
  exit 0
fi

if [[ ! -f $source ]]; then
  echo "Build it first: cargo build --release --workspace" >&2
  exit 1
fi

install -D -m 0755 "$source" "$helper"
setcap cap_net_raw=ep "$helper"
install -D -m 0644 "$root/packaging/udev.rules" "$rule"
install -D -m 0644 "$root/packaging/modules.conf" "$modules"
install -D -m 0644 "$root/packaging/wireplumber.conf" "$sound"
groupadd --system --force "$group"
apply_rules
echo "Installed $helper, $rule, $modules and $sound"

user=${SUDO_UID:-${PKEXEC_UID:-}}
if [[ -n $user ]]; then
  usermod --append --groups "$group" "$(id -nu "$user")"
  echo "Log out and in again to use the PS5 gamepad with haptics and the Switch 2 one."
fi
