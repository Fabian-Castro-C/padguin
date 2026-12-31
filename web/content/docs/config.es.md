+++
title = "Archivo de configuración"
description = "Todos los ajustes de config.toml y lo que acepta cada uno."
weight = 9
[extra]
group = "reference"
+++

Es `~/.config/sw2pad/config.toml`. Este comando lo crea, con ejemplos, y lo abre en tu editor:

```sh
sw2pad config
```

Los cambios se aplican al guardarlo. Si hay un error, sw2pad dice en qué línea está y mantiene los últimos ajustes buenos. Lo que cambias en la ventana también se escribe aquí, y tus comentarios se conservan.

## Un ejemplo completo

```toml
vibration = 80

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
| `buttons` | [Nombres de botones](@/docs/buttons.es.md#en-el-archivo) | Cada botón hace lo suyo |
| `mouse.table` | `true` o `false` | `true` |
| `mouse.table_speed` | De 0.1 a 10 | `1.0` |
| `mouse.gyro` | `"off"`, `"always"` o un botón | `"off"` |
| `mouse.gyro_speed` | De 0.1 a 10 | `1.0` |
| `mouse.buttons` | Nombres de botones | [Clics](@/docs/mouse.es.md#desliza-un-joy-con) |
| `cemuhook.enabled` | `true` o `false` | `true` |
| `cemuhook.port` | De 1024 a 65535 | `26760` |

## Dentro de un juego

Un juego acepta `mode`, `vibration`, `buttons` y `mouse`. Los [modos](@/docs/gamepads.es.md) son `ps5`, `ps5haptics`, `ps4`, `xbox`, `xboxone`, `switch` y `switch2`.

`mode` solo existe dentro de un juego. Para los demás, [elígelo](@/docs/gamepads.es.md#cambialo) en la ventana o con un comando.
