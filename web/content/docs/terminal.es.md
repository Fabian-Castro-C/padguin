+++
title = "La pantalla de la terminal"
description = "Lo mismo sin salir de la terminal, tecla por tecla."
weight = 4
[extra]
group = "use"
+++

```sh
padguin
```

Esto inicia Padguin si estaba detenido, y abre la pantalla. Desde aquí puedes cambiar todos los ajustes, igual que con [comandos](@/docs/commands.es.md) o en [la ventana](@/docs/window.es.md).

Puedes cerrarla con <kbd>q</kbd>, <kbd>Esc</kbd> o <kbd>Ctrl</kbd> <kbd>C</kbd>. **Tus controles siguen funcionando**, porque Padguin se queda en segundo plano.

## Qué ves

```text
┌ Padguin ────────────────────────────────────── Playing Fall Guys ┐
│                                                                  │
│ ▸ Player 1  PS5 gamepad   B → Cross                              │
│     Joy-Con 2 (L)     ━━━━━━━━━ 100%  133 Hz                     │
│     Joy-Con 2 (R)     ━━━━━━━━━ 66%  132 Hz                      │
│                                                                  │
│   Player 2  Xbox 360 gamepad                                     │
│     Pro Controller 2  ━━━━━━━━━ 55%  133 Hz  not paired          │
│                                                                  │
└ vibration 80% ─ emulators on ───────────────────── autostart off ┘

↑↓ choose   < > reorder   m gamepad   M all   j join   J all
s split   S all   p pair   f find   d disconnect   ←→ vibration
e emulators   a autostart   c settings   x stop   q close
```

| Parte | Qué dice |
|---|---|
| `▸` | El jugador que elegiste. Muchas teclas son para él |
| `Player 1` | Su número, el mismo de las luces del control |
| `PS5 gamepad` | [Qué ven los juegos](@/docs/gamepads.es.md) |
| `B → Cross` | Lo que aprieta ese jugador, y [lo que ven los juegos](@/docs/gamepads.es.md#a-donde-va-cada-boton). `nothing` significa que el mando no tiene ese botón, o que le quitaste su función |
| La barra y el porcentaje | La batería. Se pone roja cuando casi no queda, y agrega `charging` mientras se carga |
| `133 Hz` | Cuántas lecturas por segundo llegan. Con menos de 100, [la conexión es lenta](@/docs/troubleshooting.es.md#la-conexion-es-lenta-slow-connection) |
| `not paired` | Lo conectaste con Sync, y todavía no recuerda este computador |
| `Playing Fall Guys` | El juego que está abierto. Agrega `with its own settings` si [le diste ajustes propios](@/docs/buttons.es.md#solo-para-un-juego) |
| `vibration 80%` | Con qué fuerza vibran los controles |
| `emulators on` | Los [emuladores](@/docs/emulators.es.md) pueden leer el movimiento. Si está en rojo, otro programa está usando el puerto |
| `autostart off` | Si Padguin parte cuando inicias sesión |

La batería puede tardar un momento en aparecer. Si algo falla, como el Bluetooth o el [archivo de configuración](@/docs/config.es.md), se escribe en rojo arriba de los jugadores.

Las líneas de abajo son las teclas. En una terminal angosta ocupan más líneas.

## Elegir un jugador

- <kbd>↑</kbd> y <kbd>↓</kbd> mueven la `▸`.
- <kbd>&lt;</kbd> y <kbd>&gt;</kbd> suben o bajan al jugador en la lista, lo que le da otro número. La `▸` va con él.

## Para el jugador elegido

### `m`: cambiar el mando

Pasa al siguiente tipo de mando: PS5, PS5 with haptics, PS4, Xbox 360, Xbox One, Switch, Switch 2, y PS5 de nuevo. Dura hasta que el jugador se desconecta.

### `s`: separar un par

Cada Joy-Con pasa a ser un jugador. El izquierdo se queda con el número.

### `j`: unir dos Joy-Con

Si hay uno solo que sirva, se unen de inmediato. Si hay varios, Padguin espera a que elijas:

```text
▸ Player 1  PS5 gamepad  joining...
    Joy-Con 2 (L)     ━━━━━━━━━ 100%  133 Hz

  Player 2  PS5 gamepad
    Joy-Con 2 (R)     ━━━━━━━━━ 66%  132 Hz

  Player 3  PS5 gamepad
    Joy-Con 2 (R)     ━━━━━━━━━ 77%  133 Hz
```

1. Mueve la `▸` al otro Joy-Con.
2. Aprieta <kbd>j</kbd> de nuevo. Para dejarlo como estaba, aprieta <kbd>Esc</kbd>.

Tienen que ser uno izquierdo y uno derecho, y los dos separados.

### `p`: emparejar

Hace que los controles de este jugador recuerden este computador, para que se conecten con cualquier botón. Ya tienen que estar conectados: antes mantén **Sync** en ellos. Pregunta antes, porque [dejarán de despertar a tu consola](@/docs/connect.es.md#la-primera-vez).

### `f` y `d`: encontrar y desconectar

<kbd>f</kbd> hace vibrar sus controles, para que sepas cuáles son. <kbd>d</kbd> los apaga, y no pregunta antes.

## Para todos

- <kbd>M</kbd> les da a todos el mando que sigue al del jugador elegido. Vale también para los controles que conectes después, y Padguin lo recuerda.
- <kbd>S</kbd> separa todos los pares de Joy-Con y <kbd>J</kbd> los une todos, también de ahora en adelante.
- <kbd>←</kbd> y <kbd>→</kbd> cambian la vibración, de diez en diez. Si el juego que está abierto tiene su propia vibración, cambian esa.
- <kbd>e</kbd> enciende o apaga el movimiento para emuladores.
- <kbd>a</kbd> elige si Padguin parte cuando inicias sesión.
- <kbd>x</kbd> detiene Padguin, apaga todos los controles y cierra la pantalla. Pregunta antes.

## Todos los ajustes

Aprieta <kbd>c</kbd> para verlos, y <kbd>Esc</kbd> para volver a los jugadores.

```text
┌ Padguin ────────────────────────────────────── Playing Fall Guys ┐
│                                                                  │
│ ▸ Settings for                     Every game                    │
│   Vibration                        80%                           │
│   On an Xbox gamepad, A is A       off                           │
│                                                                  │
│ Mouse                                                            │
│   A Joy-Con on a table is a mouse  on                            │
│   Speed on a table                 1                             │
│   Turning moves the pointer        off                           │
│   Speed when turning               1                             │
│                                                                  │
│ Padguin                                                          │
│   Emulators can read motion        on                            │
│   Port for emulators               26760                         │
│   Gamepad for everyone             PS5                           │
│   Joy-Con                          join on their own             │
│   Start when you log in            off                           │
│   Configuration file               ~/.config/padguin/config.toml │
│                                                                  │
└ vibration 80% ─ emulators on ───────────────────── autostart off ┘

↑↓ choose   ←→ change   Enter write   Backspace as usual
PgUp PgDn page   Esc back   q close
```

| Ajuste | Qué es |
|---|---|
| `Settings for` | Para qué juego son los ajustes. `Every game` es para todos |
| `Vibration` | Cuánto vibran los controles |
| `On an Xbox gamepad, A is A` | Si en un mando de Xbox los botones van [por su letra](@/docs/gamepads.es.md#si-quieres-que-a-sea-a-en-un-mando-de-xbox) y no por su lugar |
| `A Joy-Con on a table is a mouse` | Si un Joy-Con en la mesa [es un mouse](@/docs/mouse.es.md#desliza-un-joy-con), y debajo su velocidad |
| `Turning moves the pointer` | Cuándo [girar un control](@/docs/mouse.es.md#gira-un-control) mueve el puntero, y debajo su velocidad |
| `Emulators can read motion` | Si los [emuladores](@/docs/emulators.es.md) pueden leer el movimiento, y debajo en qué puerto |
| `Gamepad for everyone` | [Qué ven los juegos](@/docs/gamepads.es.md) de todos los jugadores |
| `Joy-Con` | Si [se unen solos](@/docs/joy-con.es.md#todos-tambien-de-ahora-en-adelante) o quedan separados |
| `Start when you log in` | Si Padguin parte cuando inicias sesión |

Más abajo hay otras dos listas: lo que hace [cada botón](@/docs/buttons.es.md), y lo que hacen los de un Joy-Con [en la mesa](@/docs/mouse.es.md#cambia-sus-botones).

| Tecla | Qué hace |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> | Elegir un ajuste. <kbd>PgUp</kbd> y <kbd>PgDn</kbd> avanzan de diez en diez |
| <kbd>←</kbd> <kbd>→</kbd> | Pasar al valor anterior o al siguiente |
| <kbd>Enter</kbd> | Escribir el valor: un número, el nombre de un botón o el de un juego. Si no hay nada que escribir, es como <kbd>→</kbd> |
| <kbd>Backspace</kbd> | Volver a lo normal. Es la tecla de borrar |

- **Mientras escribes**, al lado aparece lo que puedes poner. <kbd>Enter</kbd> lo guarda y <kbd>Esc</kbd> lo deja como estaba.
- **En `Configuration file`**, <kbd>Enter</kbd> abre [el archivo](@/docs/config.es.md) con el editor de tu variable `VISUAL` o `EDITOR`.

### Solo para un juego

1. En `Settings for`, aprieta <kbd>→</kbd> hasta ver el juego. Están el que tienes abierto y los que ya tienen ajustes.
2. Si no está, aprieta <kbd>Enter</kbd> y escribe [su nombre](@/docs/buttons.es.md#solo-para-un-juego).
3. Cambia lo que quieras. Lo que dice `as always` es igual que en todos los juegos.

Para olvidar todos sus ajustes, aprieta <kbd>Backspace</kbd> en `Settings for`. Pregunta antes.

## Cuando pregunta

Algunas teclas escriben una pregunta que termina en `(y/n)`. Aprieta <kbd>y</kbd> para seguir. Cualquier otra tecla cancela.

Si algo no se puede hacer, el motivo aparece en el mismo lugar, debajo del cuadro.

La [tabla con todas las teclas](@/docs/commands.es.md#teclas-de-la-pantalla) está junto a los comandos.
