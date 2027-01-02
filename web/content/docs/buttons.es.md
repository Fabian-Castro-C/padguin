+++
title = "Cambiar lo que hacen los botones"
description = "Haz que un botón actúe como otro, haga clic o no haga nada, también en un solo juego."
weight = 7
[extra]
group = "use"
+++

## En la ventana

{{ <window page="buttons" alt="La página Buttons de la ventana, con un Pro Controller 2 y lo que pueden hacer sus botones" /> }}

1. En la página **Buttons**, haz clic en un botón del dibujo, o apriétalo en tu control.
2. Elige qué hace: otro botón, un clic del mouse o nada.

Tus cambios aparecen debajo del dibujo. Aprieta la ✕ de uno para deshacerlo, o **Undo all** para deshacerlos todos. Se aplican de inmediato, y a todos tus controles.

Otra tarjeta muestra [el mando que ven los juegos](@/docs/window.es.md#what-games-see-que-ven-los-juegos) y en qué termina cada botón. Aprieta uno para revisar tus cambios, sin abrir un juego.

> [!NOTE]
> Si A y B, o X e Y, están al revés en un mando de Xbox, no hace falta que los intercambies aquí: [hay un interruptor para eso](@/docs/gamepads.es.md#si-quieres-que-a-sea-a-en-un-mando-de-xbox).

## En la terminal

En [la pantalla](@/docs/terminal.es.md#todos-los-ajustes), aprieta `c` y baja hasta **Buttons**. En un botón, aprieta <kbd>Enter</kbd> y escribe qué hace. Con <kbd>Backspace</kbd> vuelve a hacer lo suyo.

Con comandos:

```sh
padguin set buttons.GL L3          # GL aprieta la palanca izquierda
padguin set buttons.GR ZL+R        # Varios a la vez
padguin set buttons.C none         # Nada
padguin set buttons.GL default     # Vuelve a hacer lo suyo
```

Los nombres son los mismos que [en el archivo](#en-el-archivo).

## En el archivo

```sh
padguin config
```

Esto abre el [archivo de configuración](@/docs/config.es.md). Los cambios se aplican al guardarlo.

```toml
[buttons]
GL = "L3"
GR = "ZL+R"
C = "none"
```

- **A la izquierda**, el botón que aprietas.
- **A la derecha**, lo que hace. Une varios con `+`, o usa `"none"` para que no haga nada.

Los dos lados usan los nombres de tu control, sin importar qué mando ven los juegos. No importan las mayúsculas. Para intercambiar dos botones, escribe los dos: `A = "B"` y `B = "A"`.

| | Nombres |
|---|---|
| Frente | `A` `B` `X` `Y` `Up` `Down` `Left` `Right` |
| Arriba | `L` `R` `ZL` `ZR` |
| Atrás | `GL` `GR` |
| Palancas | `L3` `R3`, o `LStick` `RStick` |
| Centro | `Plus` `Minus` `Home` `Capture` `C`. Los dos últimos también son `Touchpad` y `Mute` |
| Riel del Joy-Con | `LeftSL` `LeftSR` `RightSL` `RightSR` |
| Mouse, solo a la derecha | `LeftClick` `RightClick` `MiddleClick` `BackClick` `ForwardClick` |

Un Joy-Con sujeto de lado usa los nombres de [lo que hacen sus botones](@/docs/joy-con.es.md#uno-para-cada-jugador): su SL es `L`. Los nombres del riel son para un par.

## Solo para un juego

En la ventana, abre el juego y elígelo en **Settings for**, o escribe su nombre ahí. En la terminal, aprieta `c` y haz lo mismo en **Settings for**. Con un comando, agrega el nombre del juego:

```sh
padguin set --game "Fall Guys" buttons.GL A
```

En el archivo:

```toml
[games."Fall Guys"]
mode = "xbox"
vibration = 50
buttons.GL = "A"
```

Lo que no escribes queda igual que en los demás juegos. Para que un botón vuelva a hacer lo suyo solo en este juego, haz que actúe como él mismo: `buttons.GL = "GL"`. Al cerrar el juego, todo vuelve a lo normal.

Para olvidar todos los ajustes de un juego, usa la lista de **Settings for** en [la ventana](@/docs/window.es.md#para-todos-los-juegos-o-para-uno), o escribe `padguin set --game "Fall Guys" default`.

Mientras juegas un juego de Steam, Padguin muestra su nombre, que es el de su carpeta. También sirve su número en Steam. En los demás, usa el nombre del programa, sin `.exe`: Padguin solo los reconoce cuando ya tienen ajustes. Puede ser cualquier programa, no solo un juego.

No importan las mayúsculas, los espacios ni la puntuación: `fallguys` es lo mismo.
