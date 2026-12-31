#!/bin/sh
# Makes the files that the AUR needs for a published version, in OUT/padguin and
# OUT/padguin-bin. Needs curl, jq and makepkg, so it runs on Arch.
#   packaging/aur/update.sh VERSION OUT
set -eu
version=$1
mkdir -p "$2"
out=$(realpath "$2")
cd "$(dirname "$0")"
code=https://github.com/Fabian-Castro-C/padguin

# From the API, because reading a file of the release counts as a download.
package=$(curl -sSf "https://api.github.com/repos/Fabian-Castro-C/padguin/releases/tags/v$version" |
    jq -r '.assets[] | select(.name | endswith(".pkg.tar.zst")) | .digest | ltrimstr("sha256:")')
curl -sSfLo "$out/source.tar.gz" "$code/archive/refs/tags/v$version.tar.gz"
source=$(sha256sum "$out/source.tar.gz" | cut -d ' ' -f 1)
rm "$out/source.tar.gz"

# What a script of the other packages does, as a function of padguin.install.
function_of() {
    printf '%s() {\n' "$1"
    sed '1,2d; /^exit 0$/d; /^$/d; s/^/  /' "$2"
    printf '}\n'
}

fill() {
    mkdir -p "$out/$1"
    sed "s/^pkgver=.*/pkgver=$version/; s/(SKIP)/($2)/" "$1/PKGBUILD" > "$out/$1/PKGBUILD"
    {
        function_of post_install ../after-install.sh
        printf 'post_upgrade() {\n  post_install\n}\n'
        function_of post_remove ../after-remove.sh
    } > "$out/$1/padguin.install"
    (cd "$out/$1" && makepkg --printsrcinfo > .SRCINFO)
    # An empty checksum would not check anything.
    [ ${#2} -eq 64 ] && grep -q "$2" "$out/$1/.SRCINFO"
}
fill padguin "$source"
fill padguin-bin "$package"
