#!/usr/bin/env bash
# Gives Padguin the permissions it needs, for those who compile it. Packages do
# the same on their own.
#  - A small helper with CAP_NET_RAW, which opens links to controllers.
#  - Access to /dev/uinput and /dev/uhid, to create virtual gamepads.
#  - Another helper, of the group padguin, which plugs in the gamepads that are whole
#    virtual USB devices: the PS5 one with haptics and the Switch 2 one.
#  - A rule so that the sound card of that PS5 gamepad never becomes the main one.
# Usage: sudo scripts/install.sh [--remove]
set -euo pipefail

group=padguin
link=/usr/local/libexec/padguin-link
usb=/usr/local/libexec/padguin-usb
rule=/etc/udev/rules.d/70-padguin.rules
modules=/etc/modules-load.d/padguin.conf
sound=/etc/wireplumber/wireplumber.conf.d/70-padguin.conf
ports=/sys/devices/platform/vhci_hcd.0
root=$(dirname "$(dirname "$(readlink -f "$0")")")
built=$root/target/release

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
  rm -f "$link" "$usb" "$rule" "$modules" "$sound"
  apply_rules
  # A package of Padguin, if there is one, still needs the group.
  if [[ ! -e /usr/lib/sysusers.d/padguin.conf ]]; then
    chown root:root "$ports/attach"
    chmod 0200 "$ports/attach"
    if getent group "$group" > /dev/null; then groupdel "$group"; fi
  fi
  echo "Removed $link, $usb, $rule, $modules and $sound"
  exit 0
fi

if [[ ! -f $built/padguin-link || ! -f $built/padguin-usb ]]; then
  echo "Build it first: cargo build --release --workspace" >&2
  exit 1
fi

groupadd --system --force "$group"
install -D -m 0755 "$built/padguin-link" "$link"
setcap cap_net_raw=ep "$link"
install -D -m 2755 -g "$group" "$built/padguin-usb" "$usb"
install -D -m 0644 "$root/packaging/udev.rules" "$rule"
install -D -m 0644 "$root/packaging/modules.conf" "$modules"
install -D -m 0644 "$root/packaging/wireplumber.conf" "$sound"
apply_rules
echo "Installed $link, $usb, $rule, $modules and $sound"
