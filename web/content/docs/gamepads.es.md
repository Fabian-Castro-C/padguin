+++
title = "Qué ven los juegos"
description = "Los juegos aún no conocen los controles de Switch 2, así que Padguin les muestra un mando que sí conocen."
weight = 5
[extra]
group = "use"
+++

{{ <window page="gamepad" alt="La página Gamepad de la ventana, con mandos de PlayStation, Xbox y Switch para elegir" /> }}

## Cuál elegir

| Nombre | Modo | Movimiento | Elígelo |
|---|---|---|---|
| PS5 | `ps5` | Sí | Para casi todo. Es el que usa Padguin si no lo cambias |
| PS5 with haptics | `ps5haptics` | Sí | Para juegos con la vibración detallada de PS5 |
| PS4 | `ps4` | Sí | Si un juego no conoce el de PS5 |
| Xbox 360 | `xbox` | No | Si un juego no conoce ningún mando de PlayStation |
| Xbox One | `xboxone` | No | Si un juego prefiere un mando de Xbox más nuevo |
| Switch | `switch` | Sí | Para conservar las letras de tu control |
| Switch 2 | `switch2` | Sí | Para tener además GL, GR y C. Pocos juegos lo conocen |

Con los mandos de PlayStation, muchos juegos muestran los símbolos de PlayStation en pantalla.

## Cámbialo

| Para | En la ventana | En la terminal | Con un comando |
|---|---|---|---|
| Todos | **Settings**, **Every player** | `M`, o `c` y **Gamepad for everyone** | `padguin mode xbox` |
| Un jugador | La página **Gamepad** | `m` | `padguin mode xbox 2` |
| Un juego | La misma página, con el juego en **Settings for** | `c`, y después el juego en **Settings for** | `padguin set --game "Fall Guys" mode xbox` |

- **Para todos**, vale también para los controles que conectes después, y Padguin lo recuerda. Si hay un solo jugador, la página **Gamepad** también hace esto.
- **Para un jugador**, dura hasta que se desconecta.
- **Para un juego**, todos los jugadores usan ese mando mientras lo juegas. [Cómo se escribe su nombre](@/docs/buttons.es.md#solo-para-un-juego).

## A dónde va cada botón

Con los mandos de PlayStation y Xbox, los botones van **por su lugar**: el de más abajo es B en tu control, Cruz en PlayStation y A en Xbox. Así coinciden con lo que muestran los juegos. Con los de Switch van **por su letra**.

| El tuyo | PlayStation | Xbox |
|---|---|---|
| B, A, Y, X | Cruz, Círculo, Cuadrado, Triángulo | A, B, X, Y |
| L, R | L1, R1 | LB, RB |
| ZL, ZR | L2, R2 | LT, RT |
| − y + | Create y Options | View y Menu |
| Home | PS | Xbox |
| Capture | Apretar el panel táctil | Nada |
| C | Silencio, solo en los de PS5 | Nada |
| GL, GR | Nada | Nada |

Las direcciones y apretar las palancas funcionan igual en todos. El mando `switch` no tiene GL, GR ni C, y `switch2` tiene todos los botones.

Puedes darles una función a los que no hacen nada: [cambia lo que hacen los botones](@/docs/buttons.es.md).

Para verlo en vivo, aprieta un botón con la página **Buttons** de [la ventana](@/docs/window.es.md#what-games-see-que-ven-los-juegos) abierta: el mando que ven los juegos se ilumina junto a tu control.

## Si quieres que A sea A en un mando de Xbox

Un mando de Xbox tiene las mismas letras que tu control, pero en otros lugares. Como los botones van por su lugar, tu B es A para el juego, y tu Y es X. Si prefieres las letras, puedes hacer que A sea A, B sea B, X sea X e Y sea Y.

| En la ventana | En la terminal | Con un comando |
|---|---|---|
| **A is A, and X is X**, en la página **Gamepad**, con uno de Xbox elegido | `c`, y después **On an Xbox gamepad, A is A** | `padguin set xbox_letters on` |

- **Cuando un juego dice *aprieta A***, aprietas el botón que dice A. No está donde lo tiene un mando de Xbox, así que los juegos que cuentan con el lugar, como los que saltan con el de más abajo, se sienten distintos.
- **Para un solo juego**, elígelo antes en **Settings for**, o escribe `padguin set --game "Fall Guys" xbox_letters on`.
- **Es solo para los mandos de Xbox 360 y Xbox One.** Los de Switch siempre van por la letra.

## Vibración

Mueve la barra de la página **Gamepad**, usa `←` y `→` en la terminal, o escribe un porcentaje:

```sh
padguin vibration 60
```

Al máximo vibra tan fuerte como permite Padguin, que es un límite seguro para el control. Si el juego que tienes abierto tiene [su propia vibración](@/docs/buttons.es.md#solo-para-un-juego), esas teclas y ese comando cambian esa.

## Ten en cuenta

- **ZL y ZR** son botones simples en estos controles, así que los juegos ven los gatillos apretados hasta el fondo o sueltos.
- **El panel táctil** de los mandos de PlayStation se puede apretar, pero no deslizar.
- **La batería** que muestran los juegos y Steam siempre está llena. [Padguin muestra la real](@/docs/connect.es.md#saber-cual-es-cual).
- **PS5 with haptics** no tiene parlante ni micrófono. Si un juego reproduce un sonido ahí, no lo oyes.
