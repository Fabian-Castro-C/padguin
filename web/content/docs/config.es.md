+++
title = "Archivo de configuración"
description = "Todos los ajustes de config.toml y lo que acepta cada uno."
weight = 11
[extra]
group = "reference"
+++

Es `~/.config/padguin/config.toml`. Este comando lo crea, con ejemplos, y lo abre en tu editor:

```sh
padguin config
```

El editor es el de tu variable `$VISUAL` o `$EDITOR`. Si no tienes ninguna, el comando solo dice dónde está el archivo, y puedes abrirlo con cualquier editor de texto.

Los cambios se aplican más o menos un segundo después de guardarlo.

Todo lo de aquí se puede cambiar también desde la [ventana](@/docs/window.es.md), desde [la pantalla de la terminal](@/docs/terminal.es.md#todos-los-ajustes) o con [`padguin set`](@/docs/commands.es.md#cambiar-cualquier-ajuste), que usa los mismos nombres. Escriben en este archivo y conservan tus comentarios. Al deshacer un ajuste solo borran su línea.

## Si hay un error

Padguin dice en qué línea está, en la ventana, en la terminal y con `padguin status`. Mientras tanto mantiene los últimos ajustes buenos, o los normales si recién se inició, y solo tu editor puede cambiar el archivo. Un ajuste que no existe también cuenta como error, así que revisa cómo lo escribiste.

## Un ejemplo completo

```toml
vibration = 80
xbox_letters = false

[buttons]
GL = "L3"
GR = "R3"

[mouse]
table = true
table_speed = 1.0
gyro = "off"
gyro_speed = 1.0

[mouse.buttons]
LeftSL = "BackClick"

[cemuhook]
enabled = true
port = 26760

[games."Fall Guys"]
mode = "xbox"
vibration = 50
buttons.GL = "A"
mouse.gyro = "ZL"
```

## Ajustes

| Ajuste | Acepta | Si no lo escribes |
|---|---|---|
| `vibration` | De 0 a 100 | `100` |
| `xbox_letters` | `true` o `false` | `false` |
| `buttons` | [Nombres de botones](@/docs/buttons.es.md#en-el-archivo) | Cada botón hace lo suyo |
| `mouse.table` | `true` o `false` | `true` |
| `mouse.table_speed` | De 0.1 a 10 | `1.0` |
| `mouse.gyro` | `"off"`, `"always"` o un botón | `"off"` |
| `mouse.gyro_speed` | De 0.1 a 10 | `1.0` |
| `mouse.buttons` | Nombres de botones | [Clics](@/docs/mouse.es.md#desliza-un-joy-con) |
| `cemuhook.enabled` | `true` o `false` | `true` |
| `cemuhook.port` | De 1024 a 65535 | `26760` |

- **`vibration`** es cuánto vibran los controles, en porcentaje y sin decimales.
- **`xbox_letters`** hace que A, B, X e Y [vayan por su letra](@/docs/gamepads.es.md#si-quieres-que-a-sea-a-en-un-mando-de-xbox), y no por su lugar, en un mando de Xbox.
- **`buttons`** cambia lo que hacen los botones: actuar como otros, hacer clic o no hacer nada.
- **`mouse.table`** convierte un Joy-Con en la mesa en [un mouse](@/docs/mouse.es.md), y `mouse.buttons` es lo que hacen sus botones ahí.
- **`mouse.gyro`** es cuándo girar un control mueve el puntero: nunca, siempre o mientras mantienes un botón.
- **`mouse.table_speed`** y **`mouse.gyro_speed`** son la velocidad del puntero en cada caso.
- **`cemuhook`** permite que los [emuladores](@/docs/emulators.es.md) lean el movimiento, en ese puerto.

## Dentro de un juego

El [nombre del juego](@/docs/buttons.es.md#solo-para-un-juego) va entre comillas. Un juego acepta `mode`, `vibration`, `xbox_letters`, `buttons` y `mouse`. Lo que escribes en él se suma a los ajustes para todos los juegos, y les gana. Los [modos](@/docs/gamepads.es.md) son `ps5`, `ps5haptics`, `ps4`, `xbox`, `xboxone`, `switch` y `switch2`.

`mode` solo existe dentro de un juego. El mando de cada jugador y el de todos no están en este archivo: [elígelos](@/docs/gamepads.es.md#cambialo) en la ventana, en la terminal o con un comando.
