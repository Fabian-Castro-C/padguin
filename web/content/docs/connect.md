+++
title = "Connect a controller"
description = "Connect it once with Sync, pair it, and from then on any button wakes it up."
weight = 2
[extra]
group = "start"
+++

## Start Padguin

Open [the window](@/docs/window.md) and press **Start**:

```sh
padguin window
```

Or use [the screen in the terminal](@/docs/terminal.md), which starts Padguin on its own:

```sh
padguin
```

You can close either of them. Padguin stays in the background and your controllers keep working.

## The first time

1. Hold the **Sync** button of the controller until its lights sweep from side to side.
2. Wait until it vibrates softly and appears in the window. You can play already.
3. Press **Pair** in the window, `p` in the terminal, or write `padguin pair`.

The third step makes the controller remember this computer. If you skip it, you need Sync every time.

> [!WARNING]
> A controller remembers only one device. Once you pair it here, it no longer wakes your Switch 2 up. To use it there again, pair it again from the console.

## From then on

Press any button and it connects. If it does not at the first try, press it again.

Joy-Con are paired one by one, like any other controller. When both are connected, [they join on their own](@/docs/joy-con.md).

## Know who is who

- **The lights** of the controller show the number of its player.
- **Find** makes it vibrate. In the terminal, press `f` or write `padguin find 1`.
- **To change the order**, drag the players in the window, press `<` and `>` in the terminal, or write `padguin move 2 1`. If a controller disconnects, it comes back in the first free place.

The window and the terminal show the battery too. Padguin reads it when the controller connects and then every five minutes, while you are not touching it.

## Disconnect

**Disconnect** turns a controller off, and so do `d` in the terminal and `padguin disconnect 1`. Padguin then ignores it for a few seconds, so wait about ten before you press a button to bring it back.

To turn all of them off and stop Padguin, press **Stop Padguin** in the [settings of the window](@/docs/window.md#settings), `x` in the terminal, or write:

```sh
padguin stop
```

## Start with your session

Turn on **Start when you log in** in the [settings of the window](@/docs/window.md#settings), press `a` in the terminal, or write:

```sh
padguin autostart on
```
