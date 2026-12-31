<div align="center">

<img src="web/static/icon.svg" alt="The logo of sw2pad: a penguin whose face is a gamepad" width="128" height="128">

# sw2pad

Use Nintendo Switch 2 controllers on Linux. sw2pad connects them over Bluetooth and turns them into gamepads that Steam and your games already know, with vibration and motion.

[Website](https://fabian-castro-c.github.io/sw2pad/) · [Documentation](https://fabian-castro-c.github.io/sw2pad/docs/) · [Español](README.es.md)

</div>

![The window of sw2pad, with a Pro Controller 2 and what its buttons can do](web/static/img/window-buttons-dark.webp)

## What it does

- **Connects by pressing any button**, once the controller is paired. It runs in the background, as your user and never as root.
- **Shows games a gamepad that they know:** PS5, PS4, Xbox 360, Xbox One, Switch or Switch 2. Each player can use a different one.
- **Passes on vibration and motion**, also to emulators that speak Cemuhook (DSU).
- **Uses Joy-Con 2 in three ways:** together, one for each player, or as a mouse on a table.
- **Changes what buttons do**, for every game or for a single one.
- **Is managed from a window, a screen in the terminal or commands.**

| Controller | Works |
|---|---|
| Pro Controller 2 | Yes |
| Joy-Con 2, as a pair or on their own | Yes |
| Others, such as the GameCube one for the Switch 2 | No |

## Quick start

You need Linux with systemd and BlueZ, a Bluetooth adapter with Low Energy, Rust, a C compiler, `pkg-config` and the development files of `fontconfig`. On Arch Linux:

```sh
sudo pacman -S --needed git rust base-devel fontconfig
```

Build it and give your user the permissions it needs. [What each one is for](web/content/docs/how-it-works.md#permissions).

```sh
git clone https://github.com/Fabian-Castro-C/sw2pad
cd sw2pad
cargo build --release --workspace
sudo scripts/install.sh
./target/release/sw2pad window
```

Press **Start**, hold **Sync** on the controller until its lights sweep, and press **Pair**. From then on, any button connects it.

A controller remembers only one device. Once paired here, it no longer wakes your console until you pair it there again.

## Documentation

It is in English and Spanish, in [`web/content/docs`](web/content/docs). It is not published yet. To read it as a website, install [Zola](https://www.getzola.org) 0.23 and run:

```sh
cd web
zola serve --open
```

Good places to start:

- [Install](web/content/docs/install.md) and [connect a controller](web/content/docs/connect.md)
- [The window](web/content/docs/window.md), [the screen in the terminal](web/content/docs/terminal.md) and [the commands](web/content/docs/commands.md)
- [When something fails](web/content/docs/troubleshooting.md)

## State of the project

sw2pad is young, and so far it has only been used on Arch Linux. There are no packages for any distribution yet.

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

sw2pad is not affiliated with Nintendo, Sony, Microsoft or Valve.
