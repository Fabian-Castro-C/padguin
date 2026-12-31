+++
title = "Emuladores"
description = "Entrega el movimiento de tus controles a Cemu, Dolphin y otros."
weight = 9
[extra]
group = "use"
+++

Los emuladores pueden leer el movimiento, los botones y las palancas de los jugadores 1 a 4 directo desde Padguin, aunque los juegos vean un mando de Xbox. A este protocolo le dicen **Cemuhook**, **DSU** o **DualShock UDP**.

## Configúralo

1. En el emulador, busca un control o una fuente de entrada con uno de esos nombres.
2. Usa este servidor: dirección `127.0.0.1`, puerto `26760`. Muchos emuladores ya lo traen escrito.
3. Elige el jugador y asigna su movimiento.

Si el emulador ya lee bien los botones con el mando normal, usa este solo para el movimiento.

Los botones van por su lugar, como en un mando de PlayStation, y con [tus cambios](@/docs/buttons.es.md).

## Apágalo o cambia el puerto

Viene encendido. Puedes apagarlo al final de la página **Motion and mouse** de la ventana, con `e` en la terminal, o con:

```sh
padguin cemuhook off
```

Para usar otro puerto, escríbelo en esa misma página de la ventana, o en el [archivo de configuración](@/docs/config.es.md). Los dos ajustes valen para todos los juegos.

Si Padguin dice que el puerto está en uso (*port in use*), lo tiene otro programa, como otro servidor de Cemuhook. Ciérralo y dile a Padguin que lo intente de nuevo con `padguin cemuhook on`, o escribe otro puerto en Padguin y en el emulador.

## Ten en cuenta

- **No sale de tu computador.** Nadie en tu red puede leerlo. Pero el protocolo no tiene contraseña, así que cualquier programa que ejecutes puede leer tus controles mientras esté encendido.
- **Capture** es el botón del panel táctil. GL, GR y C no existen en este protocolo, pero puedes [hacer que actúen como otros botones](@/docs/buttons.es.md).
- **Si algo se mueve al revés**, [cuéntanos](https://github.com/Fabian-Castro-C/padguin/issues) en qué emulador y hacia qué lado.
