+++
title = "La ventana"
description = "Mira tus controles y cambia todos los ajustes con el mouse."
weight = 3
[extra]
group = "use"
+++

## Ábrela

```sh
padguin window
```

También puedes elegir **Padguin** en tu menú de aplicaciones, si [lo agregaste ahí](@/docs/install.es.md#instala-el-paquete).

Si dice que Padguin está detenido (*Padguin is stopped*), aprieta **Start**. Después [conecta un control](@/docs/connect.es.md): los ajustes aparecen apenas hay uno.

{{ <window page="buttons" alt="La ventana, con los jugadores a la izquierda y la página Buttons de un Pro Controller 2" /> }}

Puedes cerrar la ventana cuando quieras, y tus controles siguen funcionando. Para detener Padguin, usa `padguin stop` o [la pantalla de la terminal](@/docs/terminal.es.md).

## Tus jugadores

La lista de la izquierda tiene una tarjeta por jugador, con un dibujo del control, luces con el número del jugador, el mando que ven los juegos y la batería.

- **Haz clic en una tarjeta** para ver a ese jugador a la derecha.
- **Arrastra una tarjeta** a otro lugar para cambiar el número del jugador.
- **La batería** está verde mientras se carga y roja cuando casi se acaba. Si no aparece, Padguin todavía no ha podido leerla.

{{ <window page="header" alt="La parte de arriba de la ventana para un Joy-Con 2 suelto, con Pair, Find, Join y Disconnect" height={222} /> }}

Estos botones son para el jugador elegido:

| Botón | Qué hace |
|---|---|
| **Pair** | Hace que el control recuerde este computador, para que se conecte con cualquier botón. Está ahí hasta que lo emparejas |
| **Find** | Lo hace vibrar, para que sepas cuál es |
| **Split** | Convierte un par de Joy-Con en dos jugadores |
| **Join** | Convierte dos Joy-Con en un jugador. Aparece si los dos están sueltos, uno para cada mano |
| **Disconnect** | Apaga el control |

> [!WARNING]
> **Pair** no te pide confirmar. El control deja de despertar a tu Switch 2 hasta que [lo emparejes de nuevo con ella](@/docs/connect.es.md#la-primera-vez).

## Para todos los juegos o para uno

**Settings for**, arriba, dice a dónde van tus cambios:

- **Every game** es lo que Padguin usa si un juego no tiene algo distinto.
- **Un juego** cambia solo ese. La lista tiene los juegos con ajustes propios y el que estás jugando, marcado como **Playing**.
- **Another game** es para uno que no está en la lista. Escribe [su nombre](@/docs/buttons.es.md#solo-para-un-juego) y aprieta **Add**. Se queda en la lista cuando le cambias algo.

Lo que no cambias para un juego queda igual que en los demás. Para olvidar los ajustes de un juego, borra su parte del [archivo de configuración](@/docs/config.es.md).

Los cambios se guardan y se aplican de inmediato. Salvo el mando, son los mismos para todos tus controles.

## Buttons: los botones

1. Haz clic en un botón del dibujo, o apriétalo en tu control.
2. Elige qué hace. Pon el puntero sobre una opción para leer su nombre.

| Opción | Qué hace el botón |
|---|---|
| **Another button** | Lo mismo que ese otro botón |
| **As usual** | Vuelve a hacer lo suyo |
| **Nothing** | Nada |
| **The mouse** | Un clic izquierdo, derecho o central, o los botones de atrás y adelante |

El dibujo sigue a tu control: los botones se iluminan y las palancas se mueven. Puedes usarlo para revisar que todo funcione.

Tus cambios aparecen debajo del dibujo. Haz clic en uno para ir a su botón, o en su **✕** para deshacerlo. Si hay dos o más, también está **Undo all**, que los deshace todos, incluso los de botones que solo tienen tus otros controles.

Para que un botón actúe como varios a la vez, usa [el archivo de configuración](@/docs/buttons.es.md#en-el-archivo).

> [!NOTE]
> Un Joy-Con suelto se sujeta de lado, y [sus botones cuentan como otros](@/docs/joy-con.es.md#uno-para-cada-jugador). SL, por ejemplo, cuenta como L: si lo cambias, L también cambia en tus otros controles.

> [!NOTE]
> Mientras usas un Joy-Con como mouse en esta página, al hacer clic con él también se elige su propio botón L o R. Para evitarlo, elige los botones con tu mouse de siempre.

## Gamepad: el mando

Elige un dibujo para la familia y después la versión, más abajo. [Mira cuál te conviene](@/docs/gamepads.es.md).

- **Con un solo control conectado**, Padguin también lo recuerda para los que conectes después.
- **Con varios**, es solo para el jugador elegido, hasta que se desconecte.

{{ <window page="game" alt="La página Gamepad con los ajustes de Fall Guys, que tiene su propio mando" height={1222} /> }}

Si hay un juego elegido en **Settings for**, aparece un interruptor llamado **Its own gamepad**. Mientras está encendido, todos los jugadores usan ese mando en ese juego. Al elegir un dibujo, se enciende solo.

**Vibration** va de 0, que es apagada, a 100. **Try it** hace vibrar con esa fuerza el control del jugador elegido.

## Motion and mouse: movimiento y mouse

{{ <window page="motion" alt="La página Motion and mouse, con un par de Joy-Con 2" /> }}

| Tarjeta | Para qué sirve |
|---|---|
| **Joy-Con as a mouse** | [Deslizar un Joy-Con](@/docs/mouse.es.md#desliza-un-joy-con) sobre la mesa. Solo aparece si el jugador elegido tiene uno |
| **Gyroscope as a mouse** | [Girar un control](@/docs/mouse.es.md#gira-un-control) para mover el puntero |
| **Motion for emulators** | Dejar que los [emuladores](@/docs/emulators.es.md) lean cómo se mueven tus controles |

- **El giroscopio** puede estar apagado (**Off**), funcionar mientras mantienes un botón (**While holding**) o siempre (**Always**). El botón es ZL, o el que cumple su función en el control elegido. Para usar otro, escríbelo en [el archivo de configuración](@/docs/mouse.es.md#en-el-archivo).
- **Speed**, la velocidad, va de 0,2× a 4×.
- **Port**, el puerto para los emuladores, puede ir de 1024 a 65535. Escríbelo y aprieta <kbd>Enter</kbd>, o haz clic en otra parte. Si no es válido, vuelve el anterior. Esta tarjeta siempre es para todos los juegos.

Si otro programa está usando el puerto, la tarjeta te avisa.

## Lo demás

Debajo de los jugadores hay dos interruptores:

- **Start with my session** inicia Padguin cuando entras a tu sesión, pero no abre la ventana.
- **Dark theme** cambia la ventana a oscura o clara. Hasta que lo uses, la ventana se ve como el resto de tu escritorio.

## En una ventana chica

{{ <window page="narrow" alt="Dos ventanas angostas, una de ellas con el menú del botón de tres puntos abierto" /> }}

La ventana se adapta a cualquier tamaño. Cuando es angosta:

- Los jugadores pasan arriba, y se arrastran hacia los lados.
- **Find**, **Split**, **Join** y **Disconnect** muestran solo su ícono, en el mismo orden.
- La batería del jugador elegido está debajo de su nombre.
- **⋯** tiene los dos interruptores.

Si algo no cabe, usa la rueda del mouse.

## Si algo sale mal

Aparece un aviso en la parte de abajo de la ventana. Ciérralo con **✕**: si el problema continúa, no te vuelve a molestar. Si el texto está cortado, agranda la ventana.

Por ejemplo, te avisa si el Bluetooth deja de funcionar o si el archivo de configuración tiene un error. [Mira cómo resolver los problemas más comunes](@/docs/troubleshooting.es.md).
