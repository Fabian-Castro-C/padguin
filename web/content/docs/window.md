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

You can also choose **Padguin** in your menu of applications, if you [added it there](@/docs/install.md#install-it).

If it says that Padguin is stopped, press **Start**. Then [connect a controller](@/docs/connect.md): the settings appear as soon as there is one.

{{ <window page="buttons" alt="The window, with the players on the left and the Buttons page of a Pro Controller 2" /> }}

You can close the window whenever you want, and your controllers keep working. To stop Padguin, open its [settings](#settings).

## Your players

The list on the left has a card for each player, with a drawing of the controller, lights with the number of the player, the gamepad that games see and the battery.

- **Click a card** to see that player on the right.
- **Drag a card** to another place to change the number of the player.
- **The battery** is green while it charges and red when it is almost empty. If it is not there, Padguin has not been able to read it yet.

{{ <window page="header" alt="The top of the window for a Joy-Con 2 on its own, with its 133 Hz, Pair, Find, Join and Disconnect" height={222} /> }}

These buttons are for the chosen player:

| Button | What it does |
|---|---|
| **Pair** | Makes the controller remember this computer, so that any button connects it. It is there until you pair it |
| **Find** | Makes it vibrate, so that you know which one it is |
| **Split** | Turns a pair of Joy-Con into two players |
| **Join** | Turns two Joy-Con into one player. It appears if both are on their own, one for each hand |
| **Disconnect** | Turns the controller off |

Next to them, **133 Hz** is how many readings per second arrive, one number per controller. About 133 is right. With less than 100, [the connection is slow](@/docs/troubleshooting.md#the-connection-is-slow).

> [!WARNING]
> **Pair** does not ask you to confirm. The controller stops waking your Switch 2 up until you [pair it there again](@/docs/connect.md#the-first-time).

## For every game, or for one

**Settings for**, at the top, says where your changes go:

- **Every game** is what Padguin uses unless a game has something else.
- **A game** changes only that one. The list has the games with their own settings, and the one that you are playing, marked as **Playing**.
- **Another game** is for one that is not in the list. Write [its name](@/docs/buttons.md#only-for-one-game) and press **Add**. It stays in the list once you change something for it.

What you do not change for a game stays the same as in the others. To undo what you changed for it:

- **One thing:** click **Only for this game. Use the usual one**, below the setting. For a button, choose **As usual**.
- **Everything:** open the list again and click **Forget the settings of this game** twice.

Changes are saved and applied right away. Except for the gamepad, they are the same for all of your controllers.

## Buttons

1. Click a button of the drawing, or press it on your controller.
2. Choose what it does. Point at a choice to read its name.

| Choice | What the button does |
|---|---|
| **Another button** | The same as that button |
| **As usual** | Its own job again. In a game, the same as in the others |
| **Nothing** | Nothing |
| **The mouse** | A left, right or middle click, or the back and forward buttons |

The drawing follows your controller: buttons light up and sticks move. You can use it to check that everything works.

### What games see

Another card has the gamepad that games see. It lights up and moves with what really reaches them, after all of your changes, so you can compare both while you press.

Below its name it says where the button that you chose ends up, such as **B → A** on an Xbox gamepad. **Nothing** means that the gamepad does not have that button, or that you took its job away.

If you open the settings of a game that you are not playing, it shows what that game would see.

### Your changes

Your changes are listed below the drawing. Click one to go to its button, or its **✕** to undo it. With two or more there is also **Undo all**, which includes the buttons that only your other controllers have.

To make a button act as several, turn on **Several at once**. Each choice, also those of the mouse, is then added, or taken away if it was there.

If the player has a Joy-Con, there are two sets of jobs. **In your hands** is the usual one, and **On a table** is for [when you slide it as a mouse](@/docs/mouse.md#change-its-buttons).

> [!NOTE]
> A Joy-Con on its own is held sideways, and [its buttons count as others](@/docs/joy-con.md#one-for-each-player). SL counts as L, for example, so if you change it, L changes on your other controllers too.

> [!NOTE]
> While you use a Joy-Con as a mouse in this page, clicking with it also chooses its own L or R button. To avoid it, choose buttons with your usual mouse. It does not happen in **On a table**.

## Gamepad

Choose a drawing for the family, and then the version below it. [See which one to choose](@/docs/gamepads.md).

- **With one controller connected**, Padguin also remembers it for those that you connect later.
- **With several**, it is only for the chosen player, until they disconnect. To change everyone, use the [settings](#settings).

{{ <window page="game" alt="The Gamepad page with the settings of Fall Guys, which has its own gamepad" height={1481} /> }}

If a game is chosen in **Settings for**, there is a switch called **Its own gamepad**. While it is on, every player gets that gamepad in that game. Choosing a drawing turns it on.

With an Xbox gamepad there is also **A is A, and X is X**, for those who [prefer the letters to the places](@/docs/gamepads.md#if-you-want-a-to-be-a-on-an-xbox-gamepad).

**Vibration** goes from 0, which is off, to 100. **Try it** makes the controller of the chosen player vibrate that much.

## Motion and mouse

{{ <window page="motion" alt="The Motion and mouse page, with a pair of Joy-Con 2" /> }}

| Card | What it is for |
|---|---|
| **Joy-Con as a mouse** | [Sliding a Joy-Con](@/docs/mouse.md#slide-a-joy-con) on a table. It only appears if the chosen player has one |
| **Gyroscope as a mouse** | [Turning a controller](@/docs/mouse.md#turn-a-controller) to move the pointer |

- **Change its buttons** goes to the **Buttons** page, to choose what they do on a table.
- **The gyroscope** can be **Off**, work **While holding** a button, or **Always**. The button is ZL, or the one that does its job on the chosen controller. To use another one, click **Hold another button**.
- **Speed** goes from 0.1× to 10×, with the usual one in the middle.

## Settings

The gear below the players opens what belongs to Padguin, and not to a player nor to a game. Close it with **✕**, or by choosing a player.

{{ <window page="settings" alt="The settings of Padguin: the gamepad for every player, motion for emulators, the theme, the configuration file and the button to stop it" /> }}

| Setting | What it does |
|---|---|
| **Every player** | Chooses [what games see](@/docs/gamepads.md) from everyone, now and from now on |
| **Join Joy-Con on their own** | Makes [one gamepad](@/docs/joy-con.md) out of a left and a right one. If it is off, each one is a player |
| **Motion for emulators** | Lets [emulators](@/docs/emulators.md) read how your controllers move, and chooses the port. If another program has it, the card says so |
| **Start when you log in** | Starts Padguin with your session, without opening the window |
| **Theme** | **Automatic** looks like the rest of your desktop |
| **Configuration file** | **Open it** opens [the file](@/docs/config.md) in the text editor of your desktop |
| **Stop Padguin** | Turns every controller off and stops. It asks before |

- **The port** can be from 1024 to 65535. Write it and press <kbd>Enter</kbd>, or click somewhere else. If it is not valid, the previous one comes back.
- **Every player** and **Join Joy-Con on their own** need Padguin to be running. You can change the rest while it is stopped too.

## In a small window

{{ <window page="narrow" alt="Two narrow windows, one of them with the settings open" /> }}

The window adapts to any size. When it is narrow:

- The players go on top, and you drag them sideways.
- **Find**, **Split**, **Join** and **Disconnect** only show their icon, in the same order.
- The battery and the readings per second of the chosen player are below its name.
- The gear of the settings is at the top right.

If something does not fit, use the wheel of the mouse.

## If something goes wrong

A notice appears at the bottom of the window. Close it with **✕**: if the problem goes on, it does not bother you again. If the text is cut, make the window wider.

For example, it tells you if Bluetooth stops working or if the configuration file has a mistake. [See how to solve the usual problems](@/docs/troubleshooting.md).
