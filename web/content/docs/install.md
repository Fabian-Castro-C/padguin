+++
title = "Install"
description = "Install Padguin on Debian, Ubuntu, Fedora or Arch, or compile it."
weight = 1
[extra]
group = "start"
+++

You need **Linux with systemd and BlueZ**, which is what most distributions use, an Intel or AMD processor, and **a Bluetooth adapter with Low Energy**, which almost every one since version 4.0 has.

## Install it

On **Debian 12, Ubuntu 24.04 or newer**, and on distributions based on them:

```sh
sudo wget -P /etc/apt/sources.list.d https://fabian-castro-c.github.io/padguin/packages/padguin.sources
sudo apt update
sudo apt install padguin
```

On **Fedora**:

```sh
sudo curl -o /etc/yum.repos.d/padguin.repo https://fabian-castro-c.github.io/padguin/packages/padguin.repo
sudo dnf install padguin
```

The first time, `dnf` asks whether you trust the key of Padguin. It has to be `2224 2893 A6F2 8F3E 22E9 E2EF 625A 4563 5A3B 00D1`.

On **Arch, Manjaro and Omarchy**, download the file that ends in `.pkg.tar.zst` from [the latest version](https://github.com/Fabian-Castro-C/padguin/releases/latest), and open a terminal in that folder:

```sh
sudo pacman -U padguin-*.pkg.tar.zst
```

Then open **Padguin** from your menu of applications, or write `padguin` in a terminal, and [connect a controller](@/docs/connect.md). There is nothing else to set up, and no need to restart.

> [!NOTE]
> Padguin has been used with real controllers only on Arch Linux. On the others, what has been checked is that the package installs and the programs start. If something fails, [tell us](https://github.com/Fabian-Castro-C/padguin/issues).

Padguin never runs as root. [See what permissions the package gives, and to whom](@/docs/how-it-works.md#permissions).

## Update it

On Debian, Ubuntu and Fedora, Padguin updates with the rest of your system. On Arch, download the new package and install it in the same way.

After an update, run `padguin stop`. The next time you open Padguin, it is the new version. [What changes in each one](https://github.com/Fabian-Castro-C/padguin/blob/main/CHANGELOG.md).

If you installed a `.deb` or `.rpm` that you had downloaded, follow the steps above once, and from then on it updates too.

> [!NOTE]
> Version 0.1.0 asked you to join the group `padguin` for two gamepads. It is not necessary anymore, so you can leave it: `sudo gpasswd -d $USER padguin`.

## Remove it

```sh
padguin stop
padguin autostart off
```

Then remove the package `padguin` with `sudo pacman -R`, `sudo apt remove` or `sudo dnf remove`, and the file that you added, `/etc/apt/sources.list.d/padguin.sources` or `/etc/yum.repos.d/padguin.repo`. Your settings stay in `~/.config/padguin` and `~/.local/state/padguin`, and the service in `~/.config/systemd/user/padguin.service`. You can delete them too.

## Check where a package comes from

`apt` and `dnf` check on their own that nobody has changed the package.

GitHub makes the packages from the public code, and signs that it did. With [its program](https://cli.github.com) you can check one that you downloaded:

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
