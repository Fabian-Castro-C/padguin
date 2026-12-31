+++
title = "Connect a controller"
description = "Connect it once with Sync, pair it, and from then on any button wakes it up."
weight = 2
[extra]
group = "start"
+++

## Start sw2pad

Open [the window](@/docs/window.md) and press **Start**:

```sh
sw2pad window
```

Or use [the screen in the terminal](@/docs/terminal.md), which starts sw2pad on its own:

```sh
sw2pad
```

You can close either of them. sw2pad stays in the background and your controllers keep working.

## The first time

1. Hold the **Sync** button of the controller until its lights sweep from side to side.
2. Wait until it vibrates softly and appears in the window. You can play already.
3. Press **Pair** in the window, `p` in the terminal, or write `sw2pad pair`.

The third step makes the controller remember this computer. If you skip it, you need Sync every time.

> [!WARNING]
> A controller remembers only one device. Once you pair it here, it no longer wakes your Switch 2 up. To use it there again, pair it again from the console.

## From then on

Press any button and it connects. If it does not at the first try, press it again.

Joy-Con are paired one by one, like any other controller. When both are connected, [they join on their own](@/docs/joy-con.md).

## Know who is who

- **The lights** of the controller show the number of its player.
- **Find** makes it vibrate. In the terminal, that is `sw2pad find 1`.
- **To change the order**, drag the players in the window, press `<` and `>` in the terminal, or write `sw2pad move 2 1`. If a controller disconnects, it comes back in the first free place.

The window and the terminal show the battery too. sw2pad reads it when the controller connects and then every five minutes, while you are not touching it.

## Disconnect

**Disconnect** turns a controller off, and so does `sw2pad disconnect 1`. sw2pad then ignores it for a few seconds, so wait about ten before you press a button to bring it back.

To turn all of them off and stop sw2pad, press `x` in the terminal or write:

```sh
sw2pad stop
```

## Start with your session

Turn on **Start with my session** in the window, press `a` in the terminal, or write:

```sh
sw2pad autostart on
```
