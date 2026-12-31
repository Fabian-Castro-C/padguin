+++
title = "Usarlo como mouse"
description = "Desliza un Joy-Con en la mesa, o gira cualquier control en el aire."
weight = 8
[extra]
group = "use"
+++

{{ <window page="motion" alt="La página Motion and mouse de la ventana, con el Joy-Con como mouse y el giroscopio como mouse" /> }}

Las dos formas están en la página **Motion and mouse** de [la ventana](@/docs/window.es.md).

## Desliza un Joy-Con

{{ <drawing name="resting-right" alt="Un Joy-Con 2 derecho apoyado en la mesa sobre su riel" /> }}

Apóyalo en la mesa sobre su riel y deslízalo. Viene activado. Puedes levantarlo para llegar más lejos, como cualquier mouse, y vuelve a ser un mando cuando lo giras y su riel deja de apuntar hacia abajo.

| Botón | Qué hace |
|---|---|
| L o R | Clic izquierdo |
| ZL o ZR | Clic derecho |
| Apretar la palanca | Clic central |
| Mover la palanca | Desplazar la página |

Sus demás botones, y el otro Joy-Con del par, siguen funcionando como mando.

Si el puntero salta o no se mueve, prueba en otra superficie. A los sensores como este les cuestan el vidrio y las mesas muy brillantes.

El Pro Controller 2 no tiene este sensor.

## Gira un control

Con el giroscopio, el puntero sigue hacia donde apuntas. Sirve en juegos que solo entienden el mouse. Está apagado hasta que eliges cuándo usarlo:

- **Mientras mantienes un botón**, para mover el control libremente el resto del tiempo.
- **Siempre**.

Funciona con todos los controles. En un par de Joy-Con, el que apunta es el derecho.

El botón que mantienes también hace lo suyo en el juego. Si sujetas un solo Joy-Con de lado, `ZL` es su botón L o R.

El giroscopio solo mueve el puntero. Para hacer clic también, [asigna un clic a un botón](@/docs/buttons.es.md), como `GL = "LeftClick"`.

## En el archivo

```toml
[mouse]
table = true
table_speed = 1.5
gyro = "ZL"          # o "always" (siempre), o "off" (nunca)
gyro_speed = 1.0

[mouse.buttons]      # Solo mientras el Joy-Con está en la mesa
LeftSL = "BackClick"
```

En `[mouse.buttons]` se escriben los nombres que tiene el Joy-Con, aunque el resto del tiempo lo sujetes de lado.

Las velocidades van de 0.1 a 10, y 2 es el doble de rápido que lo normal. Para usarlo en un solo juego, ponlo en ese juego:

```toml
[games."Un juego"]
mouse.gyro = "ZL"
```
