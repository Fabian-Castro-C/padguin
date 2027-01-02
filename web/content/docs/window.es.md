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

También puedes elegir **Padguin** en tu menú de aplicaciones, si [lo agregaste ahí](@/docs/install.es.md#instalalo).

Si dice que Padguin está detenido (*Padguin is stopped*), aprieta **Start**. Después [conecta un control](@/docs/connect.es.md): los ajustes aparecen apenas hay uno.

{{ <window page="buttons" alt="La ventana, con los jugadores a la izquierda y la página Buttons de un Pro Controller 2" /> }}

Puedes cerrar la ventana cuando quieras, y tus controles siguen funcionando. Para detener Padguin, abre sus [ajustes](#settings-los-ajustes).

## Tus jugadores

La lista de la izquierda tiene una tarjeta por jugador, con un dibujo del control, luces con el número del jugador, el mando que ven los juegos y la batería.

- **Haz clic en una tarjeta** para ver a ese jugador a la derecha.
- **Arrastra una tarjeta** a otro lugar para cambiar el número del jugador.
- **La batería** está verde mientras se carga y roja cuando casi se acaba. Si no aparece, Padguin todavía no ha podido leerla.

{{ <window page="header" alt="La parte de arriba de la ventana para un Joy-Con 2 suelto, con sus 133 Hz, Pair, Find, Join y Disconnect" height={222} /> }}

Estos botones son para el jugador elegido:

| Botón | Qué hace |
|---|---|
| **Pair** | Hace que el control recuerde este computador, para que se conecte con cualquier botón. Está ahí hasta que lo emparejas |
| **Find** | Lo hace vibrar, para que sepas cuál es |
| **Split** | Convierte un par de Joy-Con en dos jugadores |
| **Join** | Convierte dos Joy-Con en un jugador. Aparece si los dos están sueltos, uno para cada mano |
| **Disconnect** | Apaga el control |

Al lado, **133 Hz** es cuántas lecturas por segundo llegan, un número por control. Lo correcto es cerca de 133. Con menos de 100, [la conexión es lenta](@/docs/troubleshooting.es.md#la-conexion-es-lenta-slow-connection).

> [!WARNING]
> **Pair** no te pide confirmar. El control deja de despertar a tu Switch 2 hasta que [lo emparejes de nuevo con ella](@/docs/connect.es.md#la-primera-vez).

## Para todos los juegos o para uno

**Settings for**, arriba, dice a dónde van tus cambios:

- **Every game** es lo que Padguin usa si un juego no tiene algo distinto.
- **Un juego** cambia solo ese. La lista tiene los juegos con ajustes propios y el que estás jugando, marcado como **Playing**.
- **Another game** es para uno que no está en la lista. Escribe [su nombre](@/docs/buttons.es.md#solo-para-un-juego) y aprieta **Add**. Se queda en la lista cuando le cambias algo.

Lo que no cambias para un juego queda igual que en los demás. Para deshacer lo que le cambiaste:

- **Una cosa:** haz clic en **Only for this game. Use the usual one**, debajo del ajuste. En un botón, elige **As usual**.
- **Todo:** abre la lista de nuevo y haz clic dos veces en **Forget the settings of this game**.

Los cambios se guardan y se aplican de inmediato. Salvo el mando, son los mismos para todos tus controles.

## Buttons: los botones

1. Haz clic en un botón del dibujo, o apriétalo en tu control.
2. Elige qué hace. Pon el puntero sobre una opción para leer su nombre.

| Opción | Qué hace el botón |
|---|---|
| **Another button** | Lo mismo que ese otro botón |
| **As usual** | Vuelve a hacer lo suyo. En un juego, lo mismo que en los demás |
| **Nothing** | Nada |
| **The mouse** | Un clic izquierdo, derecho o central, o los botones de atrás y adelante |

El dibujo sigue a tu control: los botones se iluminan y las palancas se mueven. Puedes usarlo para revisar que todo funcione.

### What games see: qué ven los juegos

Otra tarjeta tiene el mando que ven los juegos. Se ilumina y se mueve con lo que de verdad les llega, después de todos tus cambios, así que puedes comparar los dos mientras aprietas.

Debajo de su nombre dice en qué termina el botón que elegiste, como **B → A** en un mando de Xbox. **Nothing** (nada) significa que el mando no tiene ese botón, o que le quitaste su función.

Si abres los ajustes de un juego que no estás jugando, muestra lo que vería ese juego.

### Tus cambios

Tus cambios aparecen debajo del dibujo. Haz clic en uno para ir a su botón, o en su **✕** para deshacerlo. Si hay dos o más, también está **Undo all**, que los deshace todos, incluso los de botones que solo tienen tus otros controles.

Para que un botón actúe como varios, activa **Several at once**, *varios a la vez*. Desde entonces cada opción, también las del mouse, se agrega, o se quita si ya estaba.

Si el jugador tiene un Joy-Con, hay dos grupos de funciones. **In your hands** (en tus manos) es el de siempre, y **On a table** (en la mesa) es para [cuando lo deslizas como mouse](@/docs/mouse.es.md#cambia-sus-botones).

> [!NOTE]
> Un Joy-Con suelto se sujeta de lado, y [sus botones cuentan como otros](@/docs/joy-con.es.md#uno-para-cada-jugador). SL, por ejemplo, cuenta como L: si lo cambias, L también cambia en tus otros controles.

> [!NOTE]
> Mientras usas un Joy-Con como mouse en esta página, al hacer clic con él también se elige su propio botón L o R. Para evitarlo, elige los botones con tu mouse de siempre. En **On a table** no pasa.

## Gamepad: el mando

Elige un dibujo para la familia y después la versión, más abajo. [Mira cuál te conviene](@/docs/gamepads.es.md).

- **Con un solo control conectado**, Padguin también lo recuerda para los que conectes después.
- **Con varios**, es solo para el jugador elegido, hasta que se desconecte. Para cambiarlos a todos, usa los [ajustes](#settings-los-ajustes).

{{ <window page="game" alt="La página Gamepad con los ajustes de Fall Guys, que tiene su propio mando" height={1481} /> }}

Si hay un juego elegido en **Settings for**, aparece un interruptor llamado **Its own gamepad**. Mientras está encendido, todos los jugadores usan ese mando en ese juego. Al elegir un dibujo, se enciende solo.

Con un mando de Xbox también está **A is A, and X is X** (A es A, y X es X), para quien [prefiere las letras a los lugares](@/docs/gamepads.es.md#si-quieres-que-a-sea-a-en-un-mando-de-xbox).

**Vibration** va de 0, que es apagada, a 100. **Try it** hace vibrar con esa fuerza el control del jugador elegido.

## Motion and mouse: movimiento y mouse

{{ <window page="motion" alt="La página Motion and mouse, con un par de Joy-Con 2" /> }}

| Tarjeta | Para qué sirve |
|---|---|
| **Joy-Con as a mouse** | [Deslizar un Joy-Con](@/docs/mouse.es.md#desliza-un-joy-con) sobre la mesa. Solo aparece si el jugador elegido tiene uno |
| **Gyroscope as a mouse** | [Girar un control](@/docs/mouse.es.md#gira-un-control) para mover el puntero |

- **Change its buttons** te lleva a la página **Buttons**, para elegir qué hacen sus botones en la mesa.
- **El giroscopio** puede estar apagado (**Off**), funcionar mientras mantienes un botón (**While holding**) o siempre (**Always**). El botón es ZL, o el que cumple su función en el control elegido. Para usar otro, haz clic en **Hold another button**.
- **Speed**, la velocidad, va de 0,1× a 10×, con la de siempre al medio.

## Settings: los ajustes

El engranaje debajo de los jugadores abre lo que es de Padguin, y no de un jugador ni de un juego. Ciérralo con **✕**, o eligiendo un jugador.

{{ <window page="settings" alt="Los ajustes de Padguin: el mando de todos los jugadores, el movimiento para emuladores, el tema, el archivo de configuración y el botón para detenerlo" /> }}

| Ajuste | Qué hace |
|---|---|
| **Every player** | Elige [qué ven los juegos](@/docs/gamepads.es.md) de todos los jugadores, ahora y de ahora en adelante |
| **Join Joy-Con on their own** | Hace [un solo mando](@/docs/joy-con.es.md) con uno izquierdo y uno derecho. Si está apagado, cada uno es un jugador |
| **Motion for emulators** | Deja que los [emuladores](@/docs/emulators.es.md) lean cómo se mueven tus controles, y elige el puerto. Si lo tiene otro programa, la tarjeta te avisa |
| **Start when you log in** | Inicia Padguin con tu sesión, sin abrir la ventana |
| **Theme** | El tema, oscuro (**Dark**) o claro (**Light**). **Automatic** se ve como el resto de tu escritorio |
| **Configuration file** | **Open it** abre [el archivo](@/docs/config.es.md) en el editor de texto de tu escritorio |
| **Stop Padguin** | Apaga todos los controles y se detiene. Pregunta antes |

- **Port**, el puerto, puede ir de 1024 a 65535. Escríbelo y aprieta <kbd>Enter</kbd>, o haz clic en otra parte. Si no es válido, vuelve el anterior.
- **Every player** y **Join Joy-Con on their own** necesitan que Padguin esté funcionando. Lo demás se puede cambiar aunque esté detenido.

## En una ventana chica

{{ <window page="narrow" alt="Dos ventanas angostas, una de ellas con los ajustes abiertos" /> }}

La ventana se adapta a cualquier tamaño. Cuando es angosta:

- Los jugadores pasan arriba, y se arrastran hacia los lados.
- **Find**, **Split**, **Join** y **Disconnect** muestran solo su ícono, en el mismo orden.
- La batería y las lecturas por segundo del jugador elegido están debajo de su nombre.
- El engranaje de los ajustes está arriba a la derecha.

Si algo no cabe, usa la rueda del mouse.

## Si algo sale mal

Aparece un aviso en la parte de abajo de la ventana. Ciérralo con **✕**: si el problema continúa, no te vuelve a molestar. Si el texto está cortado, agranda la ventana.

Por ejemplo, te avisa si el Bluetooth deja de funcionar o si el archivo de configuración tiene un error. [Mira cómo resolver los problemas más comunes](@/docs/troubleshooting.es.md).
