+++
title = "When something fails"
description = "The usual problems, and how to see what is going on."
weight = 12
[extra]
group = "reference"
+++

## The controller does not connect

- **It is new here:** hold **Sync** until its lights sweep. Other buttons only work once it is [paired](@/docs/connect.md).
- **You used it with the console after pairing it here:** it remembers the console now. Pair it again with sw2pad.
- **It is paired and any button used to work:** press it again. If it still fails, hold Sync.
- **You have just turned it off with Disconnect:** sw2pad ignores it for a few seconds. Wait about ten.
- **Nothing works:** check that [Bluetooth is on](#bluetooth-is-not-working), and charge the controller.

## It says that the link helper is missing

sw2pad needs [its permissions](@/docs/install.md#give-it-permissions):

```sh
sudo scripts/install.sh
```

Without them, controllers are slow, may not wake up with a button, and cannot be paired.

## Bluetooth is not working

sw2pad says that there is *no powered Bluetooth adapter* if it is off or missing. Turn it on:

```sh
bluetoothctl power on
```

If that fails, check that the service of the system is running with `systemctl status bluetooth`. sw2pad keeps trying, so you do not have to restart it.

## The connection is slow

sw2pad measures each controller when it connects. If it sends less than 100 readings per second instead of its usual 133, [the log](#see-what-is-going-on) says that it has a slow connection. Come closer to the computer, and turn off Bluetooth headphones or other devices to see if they are the cause. If the link helper is missing, it is always slow.

To measure it, stop sw2pad and hold Sync on the controller:

```sh
sw2pad stop
sw2pad probe
```

## A game does not see the gamepad

1. Connect the controller **before** you open the game.
2. Press buttons in the [home page](@/_index.md). If they light up, sw2pad works and the problem is in the game.
3. Try [another gamepad](@/docs/gamepads.md). `xbox` is the one that most games know.
4. In Steam, look at the controller settings of the game and turn Steam Input on or off.

## A and B, or X and Y, are the other way around

With PlayStation and Xbox gamepads, buttons go by their place and not by their letter. If you want the letters, use the `switch` gamepad, or [swap the buttons](@/docs/buttons.md).

## Xbox gamepads or the mouse do not work

They need access to `/dev/uinput`, which most people already have because Steam sets it up. Without it, sw2pad stops and starts again when it needs one of them, so every controller disconnects. It can happen when you stand a Joy-Con on a table.

If you do not have Steam, install the package with its rules for controllers. In Arch Linux it is `steam-devices`. Then log out and back in.

## PlayStation or Switch gamepads do not work

They need permissions that `scripts/install.sh` gives. If one is missing, sw2pad uses an Xbox 360 gamepad instead and says why in [the log](#see-what-is-going-on), such as *cannot use /dev/uhid* or *cannot use virtual USB ports*. Run it again:

```sh
sudo scripts/install.sh
```

## The sound comes out of the gamepad

It happens with *PS5 with haptics* if you did not log out after installing sw2pad, because that gamepad has a sound card. Log out and back in.

## What its messages mean

| It says | What to do |
|---|---|
| *sw2pad is not running* | Start it with `sw2pad start` |
| *sw2pad is already running* | There is nothing to do. To use `sw2pad run`, stop it first |
| *it is running in a terminal* | Someone started it with `sw2pad run`. Press <kbd>Ctrl</kbd>+<kbd>C</kbd> there |
| *it did not start* | Look at [the log](#see-what-is-going-on) |
| *unexpected answer. Is it another version?* | You updated sw2pad and the old one is still running. Stop it and start it again |
| *cannot open sw2pad-window* | Build it all: `cargo build --release --workspace` |
| *config.toml, line 5* | There is [a mistake in that line](@/docs/config.md#if-there-is-a-mistake) of the file |
| *config.toml has a mistake. Fix it first* | The window cannot change the file until you fix it |
| *port 26760 in use* | [Another program has it](@/docs/emulators.md#turn-it-off-or-change-the-port) |
| *Could not connect to* a controller | Press the button again, closer to the computer |
| *cannot run /usr/local/libexec/sw2pad-link* | Its permissions are for another user. Run `sudo scripts/install.sh` with yours |
| *no controller found* | A minute went by without one. Write the command again and hold Sync |

## See what is going on

```sh
sw2pad status
journalctl --user -u sw2pad -e
```

The first one says who is playing and what fails right now. The second one is the log, with everything that happened. To see it live, stop sw2pad and write `sw2pad run`.

If you cannot solve it, [open an issue](https://github.com/Fabian-Castro-C/sw2pad/issues) with what those commands say, your distribution and your controller.
