+++
title = "When something fails"
description = "The usual problems, and how to see what is going on."
weight = 10
[extra]
group = "reference"
+++

## The controller does not connect

- **It is new here:** hold **Sync** until its lights sweep. Other buttons only work once it is [paired](@/docs/connect.md).
- **You used it with the console after pairing it here:** it remembers the console now. Pair it again with sw2pad.
- **It is paired and any button used to work:** press it again. If it still fails, hold Sync.
- **Nothing works:** check that Bluetooth is on with `bluetoothctl show`, and charge the controller.

## It says that the link helper is missing

sw2pad needs [its permissions](@/docs/install.md#give-it-permissions):

```sh
sudo scripts/install.sh
```

## The connection is slow

sw2pad warns you when a controller sends clearly less than its usual 133 readings per second. Come closer to the computer, and turn off Bluetooth headphones or other devices to see if they are the cause.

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

They need access to `/dev/uinput`, which most people already have because Steam sets it up. If you do not have Steam, install the package with its rules for controllers. In Arch Linux it is `steam-devices`. Then log out and back in.

## PlayStation or Switch gamepads do not work

Run `sudo scripts/install.sh` again. They need permissions that it gives.

## The sound comes out of the gamepad

It happens with *PS5 with haptics* if you did not log out after installing sw2pad, because that gamepad has a sound card. Log out and back in.

## See what is going on

```sh
sw2pad status
journalctl --user -u sw2pad -e
```

If you cannot solve it, [open an issue](https://github.com/Fabian-Castro-C/sw2pad/issues) with what those commands say, your distribution and your controller.
