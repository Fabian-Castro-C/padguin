# Changelog

What changes in each version of Padguin, for those who use it. Versions follow
[Semantic Versioning](https://semver.org): until 1.0, a change in the middle
number may ask you to change your configuration.

## [0.2.0] - 2027-01-02

### Added

- On an Xbox gamepad, A can be A, B be B, X be X and Y be Y, for every game or for
  a single one. Until now they only went by their place, so B was A. It is off
  unless you turn it on, in the **Gamepad** page, in the terminal screen or with
  `padguin set xbox_letters on`.
- The **Buttons** page shows the gamepad that games see, moving and lighting up with
  what reaches them, and says where each button ends up. The terminal screen says it
  too.

You do not need to change anything in your configuration.

## [0.1.1] - 2026-12-31

### Fixed

- The PS5 gamepad with haptics and the Switch 2 one work as soon as you install
  Padguin, without joining a group or restarting. A small helper, `padguin-usb`,
  plugs them in now, and it cannot plug in anything else.

If you joined the group `padguin` for 0.1.0, leave it with
`sudo gpasswd -d $USER padguin`. It is not for users anymore.

## [0.1.0] - 2026-12-31

The first version.

### Controllers

- Pro Controller 2 and Joy-Con 2 over Bluetooth, several at once. Once paired, any
  button connects them.
- About 130 readings per second from each one.
- Joy-Con 2 as a single gamepad, or one for each player.
- Battery level, player lights, vibration and motion.

### Gamepads

- Games see a PS5, PS4, Xbox 360, Xbox One, Switch or Switch 2 gamepad. Each
  player can use a different one.
- A PS5 gamepad with haptics, for games that send vibration as sound.

### Settings

- A window, a screen in the terminal and commands, all able to change everything.
- Buttons, vibration and gamepad for every game, or for a single one.
- A Joy-Con 2 as a mouse on a table, and the pointer moved with motion.
- Motion for emulators that speak Cemuhook (DSU).

### Known limits

- Only for computers with an Intel or AMD processor (x86-64).
- Tested on Arch Linux with one Pro Controller 2 and one pair of Joy-Con 2. The mouse,
  the motion for emulators and the haptics have not been tested in many games yet.

[0.2.0]: https://github.com/Fabian-Castro-C/padguin/releases/tag/v0.2.0
[0.1.1]: https://github.com/Fabian-Castro-C/padguin/releases/tag/v0.1.1
[0.1.0]: https://github.com/Fabian-Castro-C/padguin/releases/tag/v0.1.0
