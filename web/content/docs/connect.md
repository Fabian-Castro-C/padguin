+++
title = "Connect a controller"
description = "Connect it once with Sync, pair it, and from then on any button wakes it up."
weight = 2
[extra]
group = "start"
+++

## Start sw2pad

Open the window and press **Start**:

```sh
sw2pad window
```

Or use the screen for the terminal, which starts sw2pad on its own:

```sh
sw2pad
```

You can close either of them. sw2pad stays in the background and your controllers keep working.

## The first time

1. Hold the **Sync** button of the controller until its lights sweep from side to side.
2. Wait until it appears in the window. You can play already.
3. Press **Pair** in the window, or `p` in the terminal.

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

The window shows the battery too. It is read every five minutes, while you are not touching the controller.

## Disconnect

**Disconnect** turns a controller off. To turn all of them off and stop sw2pad:

```sh
sw2pad stop
```

## Start with your session

Turn on **Start with my session** in the window, or write:

```sh
sw2pad autostart on
```
