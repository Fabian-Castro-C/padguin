+++
title = "Install"
description = "Download the package for your distribution, or compile it."
weight = 1
[extra]
group = "start"
+++

You need **Linux with systemd and BlueZ**, which is what most distributions use, an Intel or AMD processor, and **a Bluetooth adapter with Low Energy**, which almost every one since version 4.0 has.

## Install the package

Download the one for your distribution from [the latest version](https://github.com/Fabian-Castro-C/padguin/releases/latest), open a terminal in that folder, and install it:

| Distribution | Command |
|---|---|
| Arch, Manjaro, Omarchy | `sudo pacman -U padguin-*.pkg.tar.zst` |
| Debian 12, Ubuntu 24.04 or newer | `sudo apt install ./padguin_*_amd64.deb` |
| Fedora | `sudo dnf install ./padguin-*.x86_64.rpm` |

Then open **Padguin** from your menu of applications, or write `padguin` in a terminal, and [connect a controller](@/docs/connect.md).

> [!NOTE]
> Padguin has been used with real controllers only on Arch Linux. On the others, what has been checked is that the package installs and the programs start. If something fails, [tell us](https://github.com/Fabian-Castro-C/padguin/issues).

Padguin never runs as root. [See what permissions the package gives, and to whom](@/docs/how-it-works.md#permissions).

## Two gamepads need one more step

*PS5 with haptics* and *Switch 2* plug in a whole virtual USB device. As such a device could be anything, only the users that you choose may do it:

```sh
sudo usermod -aG padguin $USER
```

Restart the computer before you use them. The other gamepads do not need it.

## Update it

Install the new package in the same way, and run `padguin stop`. The next time you open Padguin, it is the new version. [What changes in each one](https://github.com/Fabian-Castro-C/padguin/blob/main/CHANGELOG.md).

Packages downloaded like this do not update on their own.

## Remove it

```sh
padguin stop
padguin autostart off
```

Then remove the package `padguin` with `sudo pacman -R`, `sudo apt remove` or `sudo dnf remove`. Your settings stay in `~/.config/padguin` and `~/.local/state/padguin`, and the service in `~/.config/systemd/user/padguin.service`. You can delete them too.

## Check where a package comes from

GitHub makes the packages from the public code, and signs that it did. With [its program](https://cli.github.com) you can check it:

```sh
gh attestation verify FILE --repo Fabian-Castro-C/padguin
```

## Compile it

For other distributions, or to change it. You also need [Rust](https://rustup.rs), tested with 1.101, a C compiler, `pkg-config` and the development files of `fontconfig`. On Arch Linux:

```sh
sudo pacman -S --needed git rust base-devel fontconfig
```

Build it, and give it its permissions:

```sh
git clone https://github.com/Fabian-Castro-C/padguin
cd padguin
cargo build --release --workspace
sudo scripts/install.sh
```

To write `padguin` from any folder, and to have it in your menu of applications:

```sh
mkdir -p ~/.local/bin
ln -s "$PWD/target/release/padguin" ~/.local/bin/
scripts/install-app.sh
```

If the terminal does not find it, add `~/.local/bin` to your `PATH`. Do not move or delete the folder after this, because Padguin runs from there.

To update it, run `git pull`, build it again, and repeat `sudo scripts/install.sh`. To remove it:

```sh
scripts/install-app.sh --remove
sudo scripts/install.sh --remove
rm ~/.local/bin/padguin
```
