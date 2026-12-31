#!/bin/sh
# Makes the repositories that apt, dnf and pacman update Padguin from, with one
# version:
#   repository.sh DIST OUT
# Needs apt-ftparchive, createrepo_c, repo-add and gpg, with the key that signs them.
#
# All three check the signature of the list of packages, and the list has the
# checksum of each package. So nobody can change a package without the key.
set -eu
dist=$(realpath "$1")
out=$2
# Where they are served from. Only the tests use other places.
site=${SITE:-https://fabian-castro-c.github.io/padguin/packages}
version=$(basename "$dist"/padguin_*_amd64.deb | sed 's/^padguin_\(.*\)-1_amd64\.deb$/\1/')
releases=https://github.com/Fabian-Castro-C/padguin/releases
rpms=${RPMS:-$releases/download/v$version}

mkdir -p "$out/deb" "$out/rpm" "$out/arch/x86_64"
out=$(realpath "$out")
gpg --batch --armor --export > "$out/key.asc"
grep -q 'BEGIN PGP PUBLIC KEY' "$out/key.asc"

cp "$dist"/padguin_*_amd64.deb "$out/deb/"
cd "$out/deb"
apt-ftparchive packages . > Packages
gzip -9kn Packages
apt-ftparchive \
    -o APT::FTPArchive::Release::Origin=Padguin \
    -o APT::FTPArchive::Release::Label=Padguin \
    -o APT::FTPArchive::Release::Architectures=amd64 \
    release . > ../Release
mv ../Release .
gpg --batch --yes --clearsign --output InRelease Release
{
    printf 'Types: deb\nURIs: %s/deb/\nSuites: ./\nArchitectures: amd64\nSigned-By:\n' "$site"
    sed 's/^$/./; s/^/ /' ../key.asc
} > ../padguin.sources

# The package itself stays in the release, where GitHub counts its downloads.
cp "$dist"/padguin-*.x86_64.rpm "$out/rpm/"
cd "$out/rpm"
createrepo_c --quiet --no-database --baseurl "$rpms/" .
rm -- *.rpm
gpg --batch --yes --armor --detach-sign --output repodata/repomd.xml.asc repodata/repomd.xml
cat > ../padguin.repo <<REPO
[padguin]
name=Padguin
baseurl=$site/rpm/
enabled=1
gpgcheck=0
repo_gpgcheck=1
gpgkey=$site/key.asc
REPO

# pacman wants a signature of the package too.
cp "$dist"/padguin-*-x86_64.pkg.tar.zst "$out/arch/x86_64/"
cd "$out/arch/x86_64"
for package in *.pkg.tar.zst; do
    gpg --batch --yes --no-armor --detach-sign --output "$package.sig" "$package"
done
repo-add --quiet --nocolor --sign padguin.db.tar.gz ./*.pkg.tar.zst
# pacman asks for these names, which are links that a website may not follow.
for list in db files; do
    mv "padguin.$list.tar.gz" "padguin.$list"
    mv "padguin.$list.tar.gz.sig" "padguin.$list.sig"
done
# It takes the package from the release, where GitHub counts its downloads, and
# from here if that fails.
cat > ../../padguin.conf <<REPO
[padguin]
SigLevel = Required
CacheServer = ${CACHE:-$releases/latest/download}
Server = $site/arch/\$arch
REPO
