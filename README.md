<div align="center">

<img src="web/static/icon.svg" alt="The logo of Padguin: a penguin whose face is a gamepad" width="128" height="128">

# Padguin

Use Nintendo Switch 2 controllers on Linux. Padguin connects them over Bluetooth and turns them into gamepads that Steam and your games already know, with vibration and motion.

[![Latest version](https://img.shields.io/github/v/release/Fabian-Castro-C/padguin?label=version&color=1fa9e2)](https://github.com/Fabian-Castro-C/padguin/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Fabian-Castro-C/padguin/total?label=downloads&color=1fa9e2)](https://github.com/Fabian-Castro-C/padguin/releases)
[![Linux: Arch, Debian, Ubuntu, Fedora](https://img.shields.io/badge/Linux-Arch%20%C2%B7%20Debian%20%C2%B7%20Ubuntu%20%C2%B7%20Fedora-ff5a3c?logo=linux&logoColor=white)](https://fabian-castro-c.github.io/padguin/docs/install/)
[![Stars](https://img.shields.io/github/stars/Fabian-Castro-C/padguin?style=flat&label=stars&color=ffc21a)](https://github.com/Fabian-Castro-C/padguin/stargazers)
[![License: GPL 3 or later](https://img.shields.io/badge/license-GPL--3.0-3fae6b)](LICENSE)

[Website](https://fabian-castro-c.github.io/padguin/) · [Documentation](https://fabian-castro-c.github.io/padguin/docs/) · [Español](README.es.md)

</div>

![The window of Padguin, with a Pro Controller 2 and what its buttons can do](web/static/img/window-buttons-dark.webp)

## What it does

- **Connects by pressing any button**, once the controller is paired. It runs in the background, as your user and never as root.
- **Shows games a gamepad that they know:** PS5, PS4, Xbox 360, Xbox One, Switch or Switch 2. Each player can use a different one.
- **Passes on vibration and motion**, also to emulators that speak Cemuhook (DSU).
- **Uses Joy-Con 2 in three ways:** together, one for each player, or as a mouse on a table.
- **Changes what buttons do**, for every game or for a single one, and shows live what reaches the game.
- **Is managed from a window, a screen in the terminal or commands.**

| Controller | Works |
|---|---|
| Pro Controller 2 | Yes |
| Joy-Con 2, as a pair or on their own | Yes |
| Others, such as the GameCube one for the Switch 2 | No |

## Quick start

Once installed, Padguin updates with the rest of your system.

```sh
# Debian, Ubuntu
sudo wget -P /etc/apt/sources.list.d https://fabian-castro-c.github.io/padguin/packages/padguin.sources
sudo apt update && sudo apt install padguin

# Fedora
sudo curl -o /etc/yum.repos.d/padguin.repo https://fabian-castro-c.github.io/padguin/packages/padguin.repo
sudo dnf install padguin

# Arch, Manjaro, Omarchy
curl -O https://fabian-castro-c.github.io/padguin/packages/key.asc
sudo pacman-key --add key.asc
sudo pacman-key --lsign-key 22242893A6F28F3E22E9E2EF625A45635A3B00D1
sudo curl -o /etc/pacman.d/padguin.conf https://fabian-castro-c.github.io/padguin/packages/padguin.conf
echo 'Include = /etc/pacman.d/padguin.conf' | sudo tee -a /etc/pacman.conf
sudo pacman -Syu padguin
```

You need systemd, BlueZ, a Bluetooth adapter with Low Energy and an Intel or AMD processor. [More about installing it, and how to compile it](https://fabian-castro-c.github.io/padguin/docs/install/).

Open **Padguin** from your menu of applications. Press **Start**, hold **Sync** on the controller until its lights sweep, and press **Pair**. From then on, any button connects it.

A controller remembers only one device. Once paired here, it no longer wakes your console until you pair it there again.

## Documentation

It is in English and Spanish, [on the website](https://fabian-castro-c.github.io/padguin/docs/).

Good places to start:

- [Install](https://fabian-castro-c.github.io/padguin/docs/install/) and [connect a controller](https://fabian-castro-c.github.io/padguin/docs/connect/)
- [The window](https://fabian-castro-c.github.io/padguin/docs/window/), [the screen in the terminal](https://fabian-castro-c.github.io/padguin/docs/terminal/) and [the commands](https://fabian-castro-c.github.io/padguin/docs/commands/)
- [When something fails](https://fabian-castro-c.github.io/padguin/docs/troubleshooting/)

## State of the project

Padguin is young, and so far it has only been used with real controllers on Arch Linux. The other packages are only checked to install and start. [What changes in each version](CHANGELOG.md).

Connecting, buttons, sticks, vibration, motion and battery have been tested with a real Pro Controller 2 and a pair of Joy-Con 2. The mouse and Cemuhook have only been tested with simulated controllers and programs, and not every gamepad has been tried in a real game.

## Contributing

These checks have to pass:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

They do not need a controller. Tests marked as ignored create virtual devices, so they need the permissions of `scripts/install.sh`. Each file in `tests` belongs to the module with the same name in `src`.

If you change the documentation, change both languages, and check it with `zola build` inside `web`.

## License

[GNU GPL, version 3](LICENSE) or later.

Padguin is not affiliated with Nintendo, Sony, Microsoft or Valve.
