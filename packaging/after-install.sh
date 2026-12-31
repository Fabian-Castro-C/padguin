#!/bin/sh
# Runs as root after installing or updating the package.
link=/usr/lib/padguin/padguin-link
usb=/usr/lib/padguin/padguin-usb

systemd-sysusers padguin.conf || true
# Opens the Bluetooth link to a controller.
setcap cap_net_raw=ep "$link" ||
    echo "padguin: could not give $link its permission, so controllers will not connect." >&2
# Plugs in the gamepads that are whole USB devices. See 70-padguin.rules.
{ chgrp padguin "$usb" && chmod 2755 "$usb"; } ||
    echo "padguin: could not give $usb its permission, so two gamepads will not work." >&2

# Nothing to apply while building an image or a container.
if [ -d /run/systemd/system ]; then
    modprobe -a uinput uhid vhci-hcd || true
    udevadm control --reload || true
    udevadm trigger --settle --action=change \
        /sys/class/misc/uinput /sys/class/misc/uhid /sys/devices/platform/vhci_hcd.0 || true
fi
exit 0
