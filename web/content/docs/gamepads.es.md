+++
title = "Qué ven los juegos"
description = "Los juegos aún no conocen los controles de Switch 2, así que sw2pad les muestra un mando que sí conocen."
weight = 3
[extra]
group = "use"
+++

{{ <window page="gamepad" alt="La página Gamepad de la ventana, con mandos de PlayStation, Xbox y Switch para elegir" /> }}

## Cuál elegir

| Nombre | Modo | Movimiento | Elígelo |
|---|---|---|---|
| PS5 | `ps5` | Sí | Para casi todo. Es el que usa sw2pad si no lo cambias |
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
sw2pad mode xbox      # Todos, también de ahora en adelante
sw2pad mode xbox 2    # Solo el jugador 2
```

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

Puedes darles una función a los que no hacen nada: [cambia lo que hacen los botones](@/docs/buttons.es.md).

## Vibración

Mueve la barra de la página **Gamepad**, usa `←` y `→` en la terminal, o escribe un porcentaje:

```sh
sw2pad vibration 60
```

Al máximo vibra tan fuerte como permite sw2pad, que es un límite seguro para el control.
