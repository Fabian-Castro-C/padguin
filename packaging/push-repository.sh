#!/bin/sh
# Replaces the branch that the website takes the repositories from:
#   push-repository.sh FOLDER REMOTE
set -eu
cd "$1"
version=$(basename deb/padguin_*_amd64.deb | sed 's/^padguin_\(.*\)-1_amd64\.deb$/\1/')
rm -rf .git
git init --quiet --initial-branch packages
git add --all
git -c user.name=Fabian-Castro-C -c user.email=80862685+Fabian-Castro-C@users.noreply.github.com \
    commit --quiet --message "build: repositories of apt, dnf and pacman with $version"
git push --quiet --force "$2" packages
rm -rf .git
