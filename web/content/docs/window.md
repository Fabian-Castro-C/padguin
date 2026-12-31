+++
title = "The window"
description = "See your controllers and change every setting with the mouse."
weight = 3
[extra]
group = "use"
+++

## Open it

```sh
padguin window
```

You can also choose **Padguin** in your menu of applications, if you [added it there](@/docs/install.md#install-the-package).

If it says that Padguin is stopped, press **Start**. Then [connect a controller](@/docs/connect.md): the settings appear as soon as there is one.

{{ <window page="buttons" alt="The window, with the players on the left and the Buttons page of a Pro Controller 2" /> }}

You can close the window whenever you want, and your controllers keep working. To stop Padguin, use `padguin stop` or [the screen in the terminal](@/docs/terminal.md).

## Your players

The list on the left has a card for each player, with a drawing of the controller, lights with the number of the player, the gamepad that games see and the battery.

- **Click a card** to see that player on the right.
- **Drag a card** to another place to change the number of the player.
- **The battery** is green while it charges and red when it is almost empty. If it is not there, Padguin has not been able to read it yet.

{{ <window page="header" alt="The top of the window for a Joy-Con 2 on its own, with Pair, Find, Join and Disconnect" height={222} /> }}

These buttons are for the chosen player:

| Button | What it does |
|---|---|
| **Pair** | Makes the controller remember this computer, so that any button connects it. It is there until you pair it |
| **Find** | Makes it vibrate, so that you know which one it is |
| **Split** | Turns a pair of Joy-Con into two players |
| **Join** | Turns two Joy-Con into one player. It appears if both are on their own, one for each hand |
| **Disconnect** | Turns the controller off |

> [!WARNING]
> **Pair** does not ask you to confirm. The controller stops waking your Switch 2 up until you [pair it there again](@/docs/connect.md#the-first-time).

## For every game, or for one

**Settings for**, at the top, says where your changes go:

- **Every game** is what Padguin uses unless a game has something else.
- **A game** changes only that one. The list has the games with their own settings, and the one that you are playing, marked as **Playing**.
- **Another game** is for one that is not in the list. Write [its name](@/docs/buttons.md#only-for-one-game) and press **Add**. It stays in the list once you change something for it.

What you do not change for a game stays the same as in the others. To forget the settings of a game, delete its part of the [configuration file](@/docs/config.md).

Changes are saved and applied right away. Except for the gamepad, they are the same for all of your controllers.

## Buttons

1. Click a button of the drawing, or press it on your controller.
2. Choose what it does. Point at a choice to read its name.

| Choice | What the button does |
|---|---|
| **Another button** | The same as that button |
| **As usual** | Its own job again |
| **Nothing** | Nothing |
| **The mouse** | A left, right or middle click, or the back and forward buttons |

The drawing follows your controller: buttons light up and sticks move. You can use it to check that everything works.

Your changes are listed below the drawing. Click one to go to its button, or its **✕** to undo it. With two or more there is also **Undo all**, which includes the buttons that only your other controllers have.

To make a button act as several at once, use [the configuration file](@/docs/buttons.md#in-the-file).

> [!NOTE]
> A Joy-Con on its own is held sideways, and [its buttons count as others](@/docs/joy-con.md#one-for-each-player). SL counts as L, for example, so if you change it, L changes on your other controllers too.

> [!NOTE]
> While you use a Joy-Con as a mouse in this page, clicking with it also chooses its own L or R button. To avoid it, choose buttons with your usual mouse.

## Gamepad

Choose a drawing for the family, and then the version below it. [See which one to choose](@/docs/gamepads.md).

- **With one controller connected**, Padguin also remembers it for those that you connect later.
- **With several**, it is only for the chosen player, until they disconnect.

{{ <window page="game" alt="The Gamepad page with the settings of Fall Guys, which has its own gamepad" height={1222} /> }}

If a game is chosen in **Settings for**, there is a switch called **Its own gamepad**. While it is on, every player gets that gamepad in that game. Choosing a drawing turns it on.

**Vibration** goes from 0, which is off, to 100. **Try it** makes the controller of the chosen player vibrate that much.

## Motion and mouse

{{ <window page="motion" alt="The Motion and mouse page, with a pair of Joy-Con 2" /> }}

| Card | What it is for |
|---|---|
| **Joy-Con as a mouse** | [Sliding a Joy-Con](@/docs/mouse.md#slide-a-joy-con) on a table. It only appears if the chosen player has one |
| **Gyroscope as a mouse** | [Turning a controller](@/docs/mouse.md#turn-a-controller) to move the pointer |
| **Motion for emulators** | Letting [emulators](@/docs/emulators.md) read how your controllers move |

- **The gyroscope** can be **Off**, work **While holding** a button, or **Always**. The button is ZL, or the one that does its job on the chosen controller. To use another one, write it in [the configuration file](@/docs/mouse.md#in-the-file).
- **Speed** goes from 0.2× to 4×.
- **The port** for emulators can be from 1024 to 65535. Write it and press <kbd>Enter</kbd>, or click somewhere else. If it is not valid, the previous one comes back. This card is always for every game.

If another program is using the port, the card says so.

## The rest

Below the players there are two switches:

- **Start with my session** starts Padguin when you log in, but does not open the window.
- **Dark theme** changes the window. Until you use it, the window looks like the rest of your desktop.

## In a small window

{{ <window page="narrow" alt="Two narrow windows, one of them with the menu of the button with three dots open" /> }}

The window adapts to any size. When it is narrow:

- The players go on top, and you drag them sideways.
- **Find**, **Split**, **Join** and **Disconnect** only show their icon, in the same order.
- The battery of the chosen player is below its name.
- **⋯** has the two switches.

If something does not fit, use the wheel of the mouse.

## If something goes wrong

A notice appears at the bottom of the window. Close it with **✕**: if the problem goes on, it does not bother you again. If the text is cut, make the window wider.

For example, it tells you if Bluetooth stops working or if the configuration file has a mistake. [See how to solve the usual problems](@/docs/troubleshooting.md).
