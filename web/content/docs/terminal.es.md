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

Esto inicia Padguin si estaba detenido, y abre la pantalla. Todo lo de aquí se puede hacer también con [comandos](@/docs/commands.es.md), o en [la ventana](@/docs/window.es.md).

Puedes cerrarla con <kbd>q</kbd>, <kbd>Esc</kbd> o <kbd>Ctrl</kbd> <kbd>C</kbd>. **Tus controles siguen funcionando**, porque Padguin se queda en segundo plano.

## Qué ves

```text
┌ Padguin ────────────────────────────────────── Playing Fall Guys ┐
│                                                                  │
│ ▸ Player 1  PS5 gamepad                                          │
│     Joy-Con 2 (L)     ━━━━━━━━━ 100%                             │
│     Joy-Con 2 (R)     ━━━━━━━━━ 66%                              │
│                                                                  │
│   Player 2  Xbox 360 gamepad                                     │
│     Pro Controller 2  ━━━━━━━━━ 55%  not paired                  │
│                                                                  │
└ vibration 80% ─ emulators on ───────────────────── autostart off ┘

↑↓ choose   < > reorder   m gamepad   M for all   j join   s split
p pair   ←→ vibration   e emulators   a autostart   x stop   q close
```

| Parte | Qué dice |
|---|---|
| `▸` | El jugador que elegiste. Muchas teclas son para él |
| `Player 1` | Su número, el mismo de las luces del control |
| `PS5 gamepad` | [Qué ven los juegos](@/docs/gamepads.es.md) |
| La barra y el porcentaje | La batería. Se pone roja cuando casi no queda, y agrega `charging` mientras se carga |
| `not paired` | Lo conectaste con Sync, y todavía no recuerda este equipo |
| `Playing Fall Guys` | El juego que está abierto. Agrega `with its own settings` si [le diste ajustes propios](@/docs/buttons.es.md#solo-para-un-juego) |
| `vibration 80%` | Con qué fuerza vibran los controles |
| `emulators on` | Los [emuladores](@/docs/emulators.es.md) pueden leer el movimiento. Si está en rojo, otro programa está usando el puerto |
| `autostart off` | Si Padguin parte cuando inicias sesión |

La batería puede tardar un momento en aparecer. Si algo falla, como el Bluetooth o el [archivo de configuración](@/docs/config.es.md), se escribe en rojo arriba de los jugadores.

Las dos líneas de abajo son las teclas. En una terminal angosta las últimas no caben, pero funcionan igual.

## Elegir un jugador

- <kbd>↑</kbd> y <kbd>↓</kbd> mueven la `▸`.
- <kbd>&lt;</kbd> y <kbd>&gt;</kbd> suben o bajan al jugador en la lista, lo que le da otro número. La `▸` va con él.

## Para el jugador elegido

### `m`: cambiar el mando

Pasa al siguiente tipo de mando: PS5, PS5 with haptics, PS4, Xbox 360, Xbox One, Switch, Switch 2, y PS5 de nuevo. Dura hasta que el jugador se desconecta.

Con <kbd>M</kbd> mayúscula, todos reciben ese siguiente. Vale también para los controles que conectes después, y Padguin lo recuerda.

### `s`: separar un par

Cada Joy-Con pasa a ser un jugador. El izquierdo se queda con el número.

### `j`: unir dos Joy-Con

Si hay uno solo que sirva, se unen de inmediato. Si hay varios, Padguin espera a que elijas:

```text
▸ Player 1  PS5 gamepad  joining...
    Joy-Con 2 (L)     ━━━━━━━━━ 100%

  Player 2  PS5 gamepad
    Joy-Con 2 (R)     ━━━━━━━━━ 66%

  Player 3  PS5 gamepad
    Joy-Con 2 (R)     ━━━━━━━━━ 77%
```

1. Mueve la `▸` al otro Joy-Con.
2. Aprieta <kbd>j</kbd> de nuevo. Para dejarlo como estaba, aprieta <kbd>Esc</kbd>.

Tienen que ser uno izquierdo y uno derecho, y los dos separados.

### `p`: emparejar

Hace que los controles de este jugador recuerden este equipo, para que se conecten con cualquier botón. Ya tienen que estar conectados: antes mantén **Sync** en ellos. Pregunta antes, porque [dejarán de despertar a tu consola](@/docs/connect.es.md#la-primera-vez).

## Para todos

- <kbd>←</kbd> y <kbd>→</kbd> cambian la vibración, de diez en diez. Si el juego que está abierto tiene su propia vibración, cambian esa.
- <kbd>e</kbd> enciende o apaga el movimiento para emuladores.
- <kbd>a</kbd> elige si Padguin parte cuando inicias sesión.
- <kbd>x</kbd> detiene Padguin, apaga todos los controles y cierra la pantalla. Pregunta antes.

## Cuando pregunta

<kbd>p</kbd> y <kbd>x</kbd> escriben una pregunta que termina en `(y/n)`. Aprieta <kbd>y</kbd> para seguir. Cualquier otra tecla cancela.

Si algo no se puede hacer, el motivo aparece en el mismo lugar, debajo del cuadro.

## Lo que no está aquí

Lo que hace cada botón, el mouse y los ajustes de cada juego se cambian en [la ventana](@/docs/window.es.md) o en el [archivo de configuración](@/docs/config.es.md). Para hacer vibrar un control o apagar uno solo, usa [`find` y `disconnect`](@/docs/commands.es.md#encontrar-y-desconectar).

La [tabla con todas las teclas](@/docs/commands.es.md#teclas-de-la-pantalla) está junto a los comandos.
