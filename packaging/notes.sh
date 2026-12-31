#!/bin/sh
# Prints what CHANGELOG.md says about a version. Usage: packaging/notes.sh VERSION
set -eu
cd "$(dirname "$0")/.."
notes=$(awk -v start="## [$1]" '
    index($0, start) == 1 { on = 1; next }
    on && (/^## / || /^\[.*\]: /) { exit }
    on' CHANGELOG.md)
if [ -z "$notes" ]; then
    echo "CHANGELOG.md says nothing about $1" >&2
    exit 1
fi
printf '%s\n' "$notes"
