+++
title = "Cambiar lo que hacen los botones"
description = "Haz que un botón actúe como otro, haga clic o no haga nada, también en un solo juego."
weight = 5
[extra]
group = "use"
+++

## En la ventana

{{ <window page="buttons" alt="La página Buttons de la ventana, con un Pro Controller 2 y lo que pueden hacer sus botones" /> }}

1. En la página **Buttons**, haz clic en un botón del dibujo, o apriétalo en tu control.
2. Elige qué hace: otro botón, un clic del mouse o nada.

Tus cambios aparecen debajo del dibujo. Haz clic en uno para deshacerlo. Se aplican de inmediato, y a todos tus controles.

## En el archivo

```sh
sw2pad config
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

Los dos lados usan los nombres de tu control, sin importar qué mando ven los juegos.

| | Nombres |
|---|---|
| Frente | `A` `B` `X` `Y` `Up` `Down` `Left` `Right` |
| Arriba | `L` `R` `ZL` `ZR` |
| Atrás | `GL` `GR` |
| Palancas | `L3` `R3`, o `LStick` `RStick` |
| Centro | `Plus` `Minus` `Home` `Capture` `C` |
| Riel del Joy-Con | `LeftSL` `LeftSR` `RightSL` `RightSR` |
| Mouse, solo a la derecha | `LeftClick` `RightClick` `MiddleClick` `BackClick` `ForwardClick` |

## Solo para un juego

En la ventana, abre el juego y elígelo en **Settings for**. En el archivo:

```toml
[games."Fall Guys"]
mode = "xbox"
vibration = 50
buttons.GL = "A"
```

Lo que no escribes queda igual que en los demás juegos. Al cerrar el juego, todo vuelve a lo normal.

Mientras juegas, sw2pad muestra el nombre del juego. En los de Steam es el nombre de su carpeta, y también sirve su número. En los demás, usa el nombre del programa. No importan las mayúsculas, los espacios ni la puntuación: `fallguys` es lo mismo.
