#!/bin/sh
# Runs as root after installing or updating the package.
helper=/usr/lib/sw2pad/sw2pad-link

systemd-sysusers sw2pad.conf || true
# The only privilege of sw2pad: opening the Bluetooth link to a controller.
setcap cap_net_raw=ep "$helper" ||
    echo "sw2pad: could not give $helper its permission, so controllers will not connect." >&2

# Nothing to apply while building an image or a container.
if [ -d /run/systemd/system ]; then
    modprobe -a uinput uhid vhci-hcd || true
    udevadm control --reload || true
    udevadm trigger --settle --action=change \
        /sys/class/misc/uinput /sys/class/misc/uhid /sys/devices/platform/vhci_hcd.0 || true
fi
exit 0
