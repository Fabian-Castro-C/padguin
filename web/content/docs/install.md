+++
title = "Install"
description = "Build sw2pad and give it the permissions it needs."
weight = 1
[extra]
group = "start"
+++

Distributions do not have a package yet, so for now you build it from its source code.

## What you need

- **Linux with systemd and BlueZ**, which is what most distributions use. sw2pad is tested on Arch Linux, with Linux 7.3 and BlueZ 5.88.
- **A Bluetooth adapter with Low Energy.** Almost every one since version 4.0 has it.
- **[Rust](https://rustup.rs)**, a recent version. It is tested with 1.101.
- **A C compiler, `pkg-config` and the development files of `fontconfig`**, to build the window.

On Arch Linux:

```sh
sudo pacman -S --needed git rust base-devel fontconfig
```

## Build it

```sh
git clone https://github.com/Fabian-Castro-C/sw2pad
cd sw2pad
cargo build --release --workspace
```

## Give it permissions

```sh
sudo scripts/install.sh
```

You do this once. It lets **your user** open fast links to the controllers and create virtual gamepads. If someone else runs it later on the same computer, the permissions become theirs. sw2pad itself never runs as root: [see what each permission is for](@/docs/how-it-works.md#permissions).

> [!NOTE]
> Log out and back in before you use the *PS5 with haptics* gamepad. Until then, your computer could choose it as its main loudspeaker.

## Make it easy to open

To write `sw2pad` from any folder, as the rest of this documentation does:

```sh
mkdir -p ~/.local/bin
ln -s "$PWD/target/release/sw2pad" ~/.local/bin/
```

If the terminal does not find it, add `~/.local/bin` to your `PATH`.

To have [the window](@/docs/window.md) in your menu of applications:

```sh
scripts/install-app.sh
```

Do not move or delete the folder after this, because sw2pad runs from there.

## Update it

```sh
git pull
cargo build --release --workspace
sudo scripts/install.sh
sw2pad stop
```

The next time you open sw2pad, it is the new version.

## Remove it

```sh
sw2pad stop
sw2pad autostart off
scripts/install-app.sh --remove
sudo scripts/install.sh --remove
rm ~/.local/bin/sw2pad
```

Then delete the folder. Your settings stay in `~/.config/sw2pad` and `~/.local/state/sw2pad`, and the service in `~/.config/systemd/user/sw2pad.service`. You can delete them too.
