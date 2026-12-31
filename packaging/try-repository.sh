#!/bin/sh
# Adds the repository to a clean system, as the guide says, and installs from it:
#   docker run --rm --network host -v "$PWD:/padguin:ro" debian:12 sh /padguin/packaging/try-repository.sh [SITE]
set -eu
site=${1:-https://fabian-castro-c.github.io/padguin/packages}

if command -v apt-get; then
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -q
    apt-get install -qy --no-install-recommends wget ca-certificates
    wget -nv -P /etc/apt/sources.list.d "$site/padguin.sources"
    apt-get update -q
    apt-get install -qy --no-install-recommends padguin
    apt-cache policy padguin | grep -F "$site"
elif command -v pacman; then
    # A new system already has these keys, but a container does not.
    pacman-key --init
    pacman-key --populate
    curl -fsSo /tmp/key.asc "$site/key.asc"
    pacman-key --add /tmp/key.asc
    pacman-key --lsign-key 22242893A6F28F3E22E9E2EF625A45635A3B00D1
    curl -fsSo /etc/pacman.d/padguin.conf "$site/padguin.conf"
    echo 'Include = /etc/pacman.d/padguin.conf' >> /etc/pacman.conf
    pacman -Syu --noconfirm --noprogressbar padguin
    pacman -Sl padguin | grep installed
else
    curl -fsSo /etc/yum.repos.d/padguin.repo "$site/padguin.repo"
    dnf install -qy --setopt=install_weak_deps=False padguin
    dnf repoquery --installed --qf '%{name} %{version} %{from_repo}\n' padguin | grep padguin
fi
padguin version
echo "It works."
