+++
title = "Emulators"
description = "Give Cemu, Dolphin and others the motion of your controllers."
weight = 7
[extra]
group = "use"
+++

Emulators can read the motion, buttons and sticks of players 1 to 4 straight from sw2pad, even if games see an Xbox gamepad. They call this protocol **Cemuhook**, **DSU** or **DualShock UDP**.

## Set it up

1. In the emulator, look for a controller or a source of input with one of those names.
2. Use this server: address `127.0.0.1`, port `26760`. Many emulators already have it written.
3. Choose the player and assign its motion.

If the emulator already reads the buttons well with the normal gamepad, use this one for motion only.

## Turn it off or change the port

It is on from the start. You can change it at the end of the **Motion and mouse** page of the window, with `e` in the terminal, or with:

```sh
sw2pad cemuhook off
```

If sw2pad says that the port is in use, another program has it, such as another Cemuhook server. Close it, or write another port in sw2pad and in the emulator.

## Good to know

- **It stays in your computer.** No one on your network can reach it. The protocol has no password, though, so any program that you run can read your controllers while it is on.
- **Capture** is the touchpad button. GL, GR and C do not exist in this protocol, but you can [make them act like other buttons](@/docs/buttons.md).
- **If something moves the wrong way**, [tell us](https://github.com/Fabian-Castro-C/sw2pad/issues) which emulator it is and which way it goes.
