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

Elígelo en la página **Gamepad** de la ventana, aprieta `m` en la terminal, o escribe su modo:

```sh
padguin mode xbox      # Todos, también de ahora en adelante
padguin mode xbox 2    # Solo el jugador 2
```

Lo que eliges para todos se recuerda. Lo que eliges para un solo jugador dura hasta que se desconecta: es lo que hace `m`, y también la ventana si hay varios jugadores. Para cambiarlos a todos desde la terminal, aprieta `M`.

Un juego también puede tener [su propio mando](@/docs/buttons.es.md#solo-para-un-juego).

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

## Vibración

Mueve la barra de la página **Gamepad**, usa `←` y `→` en la terminal, o escribe un porcentaje:

```sh
padguin vibration 60
```

Al máximo vibra tan fuerte como permite Padguin, que es un límite seguro para el control. Si el juego que tienes abierto tiene [su propia vibración](@/docs/buttons.es.md#solo-para-un-juego), la terminal y el comando cambian esa.

## Ten en cuenta

- **ZL y ZR** son botones simples en estos controles, así que los juegos ven los gatillos apretados hasta el fondo o sueltos.
- **El panel táctil** de los mandos de PlayStation se puede apretar, pero no deslizar.
- **La batería** que muestran los juegos y Steam siempre está llena. [Padguin muestra la real](@/docs/connect.es.md#saber-cual-es-cual).
- **PS5 with haptics** no tiene parlante ni micrófono. Si un juego reproduce un sonido ahí, no lo oyes.
