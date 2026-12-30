#!/usr/bin/env bash
# Sets the interval Linux requests for NEW Bluetooth LE connections.
# Affects every LE device on the adapter and lasts until reboot.
# Usage: sudo scripts/ble-interval.sh fast|default|show
set -euo pipefail

dir=/sys/kernel/debug/bluetooth/${HCI:-hci0}

# Units of 1.25 ms. The kernel rejects min > max, so lower min first
# and raise max first.
case "${1:-}" in
  fast)    echo 6 > "$dir/conn_min_interval"; echo 6 > "$dir/conn_max_interval" ;;
  default) echo 40 > "$dir/conn_max_interval"; echo 24 > "$dir/conn_min_interval" ;;
  show)    ;;
  *)       echo "Usage: sudo $0 fast|default|show" >&2; exit 2 ;;
esac

echo "min=$(<"$dir/conn_min_interval") max=$(<"$dir/conn_max_interval") (x1.25 ms)"
