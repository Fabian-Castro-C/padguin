#!/usr/bin/env bash
# Installs the small privileged helper that opens links to controllers.
# Only you (your group) can run it, and it only gets CAP_NET_RAW.
# Usage: sudo scripts/install-helper.sh [--remove]
set -euo pipefail

target=/usr/local/libexec/sw2pad-link
source=$(dirname "$(readlink -f "$0")")/../target/release/sw2pad-link

if [[ $EUID -ne 0 ]]; then
  echo "Run it as root: sudo $0" >&2
  exit 1
fi

if [[ ${1:-} == --remove ]]; then
  rm -f "$target"
  echo "Removed $target"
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

install -D -o root -g "$(id -g "$user")" -m 0750 "$source" "$target"
setcap cap_net_raw=ep "$target"
echo "Installed $target"
