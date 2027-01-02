+++
title = "When something fails"
description = "The usual problems, and how to see what is going on."
weight = 12
[extra]
group = "reference"
+++

## The controller does not connect

- **It is new here:** hold **Sync** until its lights sweep. Other buttons only work once it is [paired](@/docs/connect.md).
- **You used it with the console after pairing it here:** it remembers the console now. Pair it again with Padguin.
- **It is paired and any button used to work:** press it again. If it still fails, hold Sync.
- **You have just turned it off with Disconnect:** Padguin ignores it for a few seconds. Wait about ten.
- **Nothing works:** check that [Bluetooth is on](#bluetooth-is-not-working), and charge the controller.

## It says that the link helper is missing

Padguin needs its permissions. Reinstall the package, or if you [compiled it](@/docs/install.md#compile-it):

```sh
sudo scripts/install.sh
```

Without them, controllers are slow, may not wake up with a button, and cannot be paired.

## Bluetooth is not working

Padguin says that there is *no powered Bluetooth adapter* if it is off or missing. Turn it on:

```sh
bluetoothctl power on
```

If that fails, check that the service of the system is running with `systemctl status bluetooth`. Padguin keeps trying, so you do not have to restart it.

## The connection is slow

Padguin shows how many readings per second arrive from each controller, in the window, in the terminal and with `padguin status`. About 133 is right, and less than 100 is slow. Come closer to the computer, and turn off Bluetooth headphones or other devices to see if they are the cause. If the link helper is missing, it is always slow.

To measure it, stop Padguin and hold Sync on the controller:

```sh
padguin stop
padguin probe
```

## A game does not see the gamepad

1. Connect the controller **before** you open the game.
2. Press buttons in the [home page](@/_index.md). If they light up, Padguin works and the problem is in the game.
3. Try [another gamepad](@/docs/gamepads.md). `xbox` is the one that most games know.
4. In Steam, look at the controller settings of the game and turn Steam Input on or off.

## A and B, or X and Y, are the other way around

With PlayStation and Xbox gamepads, buttons go by their place and not by their letter. If you want the letters:

- **With an Xbox gamepad**, turn on [**A is A, and X is X**](@/docs/gamepads.md#if-you-want-a-to-be-a-on-an-xbox-gamepad).
- **With another one**, use the `switch` gamepad, or [swap the buttons](@/docs/buttons.md).

The **Buttons** page of the window shows [what reaches the game](@/docs/window.md#what-games-see) while you press.

## Some gamepads or the mouse do not work

If a permission is missing, Padguin uses an Xbox 360 gamepad instead and says why in [the log](#see-what-is-going-on).

- ***PS5 with haptics* or *Switch 2*, and it says *padguin-usb lost its permission* or *is not installed*:** install Padguin again.
- ***PS5 with haptics* or *Switch 2*, and it says *the kernel module vhci-hcd is missing*:** restart the computer. If it goes on, the kernel of your distribution does not include it, so use another gamepad.
- **PlayStation or Switch, and it says *cannot use /dev/uhid*:** restart the computer. If it goes on, install Padguin again.
- **Xbox or the mouse:** they use `/dev/uinput`. Do the same.

Permissions are for whoever is sitting at the computer, so Padguin does not work from a remote session.

## The sound comes out of the gamepad

It happens with *PS5 with haptics* if you did not log out after installing Padguin, because that gamepad has a sound card. Log out and back in.

## What its messages mean

| It says | What to do |
|---|---|
| *Padguin is not running* | Start it with `padguin start` |
| *Padguin is already running* | There is nothing to do. To use `padguin run`, stop it first |
| *Padguin is running in a terminal* | Someone started it with `padguin run`. Press <kbd>Ctrl</kbd>+<kbd>C</kbd> there |
| *it did not start* | Look at [the log](#see-what-is-going-on) |
| *unexpected answer. Is it another version?* | You updated Padguin and the old one is still running. Stop it and start it again |
| *cannot open padguin-window* | Install Padguin again, or compile all of it: `cargo build --release --workspace` |
| *config.toml, line 5* | There is [a mistake in that line](@/docs/config.md#if-there-is-a-mistake) of the file |
| *config.toml has a mistake. Fix it first* | Only your editor can change the file until you fix it |
| *port 26760 in use* | [Another program has it](@/docs/emulators.md#turn-it-off-or-change-the-port) |
| *Could not connect to* a controller | Press the button again, closer to the computer |
| *only whoever is using this computer can connect controllers* | You are in a remote session, or `/dev/uhid` is missing. Restart the computer |
| *cannot run* padguin-link or padguin-usb | Install Padguin again |
| *no controller found* | A minute went by without one. Write the command again and hold Sync |

## See what is going on

```sh
padguin status
journalctl --user -u padguin -e
```

The first one says who is playing and what fails right now. The second one is the log, with everything that happened. To see it live, stop Padguin and write `padguin run`.

If you cannot solve it, [open an issue](https://github.com/Fabian-Castro-C/padguin/issues) with what those commands say, your distribution and your controller.
