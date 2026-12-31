#!/bin/sh
# Compiles Padguin and makes its packages in dist/. Needs cargo and nfpm.
# Programs only start where glibc is as new as here, so releases are built on an
# old Debian. See .github/workflows/release.yml.
set -eu
cd "$(dirname "$0")/.."

VERSION=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
export VERSION
cargo build --release --locked --workspace

rm -rf dist
mkdir dist
for kind in archlinux deb rpm; do
    nfpm package --config packaging/nfpm.yaml --packager "$kind" --target dist/
done
cd dist
sha256sum -- * > SHA256SUMS
