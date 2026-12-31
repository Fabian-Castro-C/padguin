+++
title = "Comandos y teclas"
description = "Todo lo que Padguin puede hacer desde la terminal."
weight = 10
[extra]
group = "reference"
+++

## Comandos

| Comando | Qué hace |
|---|---|
| `padguin` | Abre [la pantalla de la terminal](@/docs/terminal.es.md), e inicia Padguin si hace falta |
| `padguin window` | Abre [la ventana](@/docs/window.es.md) |
| `padguin start` | Usa los controles como mandos, en segundo plano |
| `padguin stop` | Desconecta todos los controles y se detiene |
| `padguin autostart on` u `off` | Elige si parte cuando inicias sesión |
| `padguin status` | Muestra quién está jugando |
| `padguin pair` | Empareja un control, para que se conecte con cualquier botón |
| `padguin split [JUGADOR]` | Usa los Joy-Con de un par como dos mandos |
| `padguin join [JUGADOR JUGADOR]` | Usa dos Joy-Con como un mando |
| `padguin move JUGADOR NÚMERO` | Le da a un jugador el número de otro |
| `padguin mode MODO [JUGADOR]` | Elige [qué ven los juegos](@/docs/gamepads.es.md) |
| `padguin find JUGADOR [PORCENTAJE]` | Hace vibrar sus controles |
| `padguin disconnect JUGADOR` | Apaga sus controles |
| `padguin vibration PORCENTAJE` | Elige cuánto vibran los controles |
| `padguin cemuhook on` u `off` | Elige si los [emuladores](@/docs/emulators.es.md) pueden leerlos |
| `padguin config` | Abre el [archivo de configuración](@/docs/config.es.md) |
| `padguin run` | Como `start`, pero en esta terminal |
| `padguin probe [SEGUNDOS]` | Muestra lo que envía un control y mide su ritmo |
| `padguin help` | Muestra esta lista, en inglés |

- **En mayúsculas**, lo que tienes que completar. `JUGADOR` es un número que muestra `padguin status`, y también las luces del control.
- **Entre corchetes**, lo que puedes omitir. No escribas los corchetes.

Sin jugadores, `split`, `join` y `mode` se aplican a todos, también de ahora en adelante.

Los comandos que cambian algo responden con quién está jugando después del cambio, igual que `status`.

## Iniciar y detener

```sh
padguin start
padguin stop
```

`start` deja Padguin en segundo plano, así que puedes cerrar la terminal. `stop` apaga todos los controles.

```sh
padguin autostart on
```

Con `on`, Padguin parte cada vez que inicias sesión. No lo inicia ahora. Con `off`, lo inicias tú.

```sh
padguin run
```

`run` hace lo mismo que `start`, pero se queda en esta terminal y cuenta lo que pasa: quién se conecta, quién se va y qué falla. Aprieta <kbd>Ctrl</kbd> <kbd>C</kbd> para detenerlo. Solo puede haber un Padguin funcionando a la vez.

## Ver quién está jugando

```sh
padguin status
```

```text
  Player 1 (PS5): Joy-Con 2 (L) 100% + Joy-Con 2 (R) 66%
  Player 2 (Xbox 360): Pro Controller 2 55%
```

Cada línea tiene el jugador, el mando que ven los juegos, y sus controles con su batería. Arriba puede haber otras líneas, solo cuando hay algo que decir:

| Línea | Qué significa |
|---|---|
| `Problem: …` | Algo no funciona, como el Bluetooth o un error en el archivo de configuración |
| `Playing Fall Guys` | El juego que está abierto. Agrega `with its own settings` si el archivo tiene ajustes para él |
| `Vibration at 60%` | No está al máximo |
| `Emulators cannot read motion` | Lo apagaste, u otro programa está usando su puerto |

## Emparejar un control

```sh
padguin pair
```

```text
The controller will stop waking the console it is paired with.
To use it there again, pair it again from the console.

Hold Sync on the controller until its lights sweep...
Paired. From now on, any button connects it.
```

Te avisa que el control dejará de despertar a tu consola, y te pide mantener Sync hasta que las luces se muevan. Funciona con Padguin iniciado o detenido, y espera hasta un minuto. Si ya habías conectado controles con Sync, los empareja todos de inmediato. Cada control lo recuerda hasta que lo emparejes con otro equipo.

## Separar, unir y mover

| Ejemplo | Qué hace | Hasta cuándo |
|---|---|---|
| `padguin split` | Separa todos los pares | Queda recordado |
| `padguin split 1` | Separa solo al jugador 1 | Hasta que uno de los dos se vuelva a conectar |
| `padguin join` | Une cada izquierdo con un derecho | Queda recordado |
| `padguin join 2 3` | Une solo a los jugadores 2 y 3 | Hasta que ambos se desconecten |
| `padguin move 3 1` | Deja al jugador 3 como el primero | Hasta que se desconecte |

```text
$ padguin split 1
  Player 1 (PS5): Joy-Con 2 (L) 100%
  Player 2 (PS5): Pro Controller 2 55%
  Player 3 (PS5): Joy-Con 2 (R) 66%
```

- **Al separar**, el izquierdo se queda con el número y el derecho toma el primero libre.
- **Al unir**, el par se queda con el número más bajo.
- **Al mover**, los que están entremedio hacen espacio. Cada jugador mantiene el tipo de mando que eligió.

## Elegir qué ven los juegos

```sh
padguin mode xbox
padguin mode xbox 2
```

Los modos son `ps5`, `ps5haptics`, `ps4`, `xbox`, `xboxone`, `switch` y `switch2`: [cuál elegir](@/docs/gamepads.es.md#cual-elegir).

- **Para todos**, vale también para los controles que conectes después, y Padguin lo recuerda para la próxima vez.
- **Para un jugador**, dura hasta que sus controles se desconecten.

Los juegos ven que el mando anterior se desenchufa y que llega uno nuevo, así que es mejor cambiarlo antes de abrirlos.

## Encontrar y desconectar

```sh
padguin find 1
padguin find 1 40
padguin disconnect 2
```

`find` hace vibrar un momento los controles de un jugador, para saber cuáles son. Puedes decir con qué fuerza, de 0 a 100. Funciona aunque hayas apagado la vibración de los juegos.

`disconnect` los apaga. Para usarlos de nuevo, aprieta cualquier botón, o mantén Sync si no están emparejados.

## Cambiar la vibración

```sh
padguin vibration 60
```

Va de `0`, que la apaga, a `100`. Padguin lo escribe en el [archivo de configuración](@/docs/config.es.md). Si el juego que está abierto tiene ahí su propia vibración, cambia esa, y el resto queda como estaba.

## Dejar que los emuladores lean el movimiento

```sh
padguin cemuhook off
```

Lo enciende (`on`) o lo apaga (`off`) para todos los juegos, y lo escribe en el archivo de configuración. El puerto solo se cambia [en el archivo](@/docs/config.es.md) o en la ventana. [Cómo configurar un emulador](@/docs/emulators.es.md).

## Abrir los ajustes

```sh
padguin window
padguin config
```

`window` abre [la ventana](@/docs/window.es.md). Esta terminal queda ocupada hasta que la cierres, pero los controles no dependen de ella.

`config` escribe dónde está el [archivo de configuración](@/docs/config.es.md), lo crea con ejemplos si no existe, y lo abre con el editor de tu variable `VISUAL` o `EDITOR`. Si no tienes ninguna, solo dice dónde está. Para elegir uno por esta vez:

```sh
EDITOR=nano padguin config
```

## Medir un control

```sh
padguin stop
padguin probe 10
```

Muestra cada botón que aprietas durante 20 segundos, o los que escribas, de 1 a 3600. Termina con las palancas, el movimiento y el ritmo:

```text
Reports: 133.4 Hz | gap median 8.0 ms, p99 15.0 ms, max 24.0 ms
```

- **Reports** es cuántas veces por segundo habla el control. Lo correcto es cerca de 133.
- **Gap** es el tiempo entre una y la siguiente: el habitual, el que no superan 99 de cada 100, y el más largo.

No es el retraso completo hasta que lo ves en un juego. Padguin tiene que estar detenido, porque si no, se queda con el control.

## Cuando un comando falla

Escribe qué pasó después de `Error:`. Estos son los más comunes:

| Mensaje | Qué hacer |
|---|---|
| `padguin is not running` | Inícialo con `padguin start`. Lo necesitan `status`, `split`, `join`, `move`, `mode`, `find`, `disconnect`, `vibration` y `cemuhook` |
| `padguin is running and takes every controller` | Detenlo antes de usar `probe`, con `padguin stop` |
| `padguin is already running` | No necesitas `run`: ya está en segundo plano |
| `it is running in a terminal` | Alguien usó `padguin run`. Aprieta <kbd>Ctrl</kbd> <kbd>C</kbd> ahí |
| `it did not start` | Mira por qué con `journalctl --user -u padguin` |
| `there is no such player` | Mira los números con `padguin status` |
| `can only join a left and a right Joy-Con` | Elige uno izquierdo y uno derecho, los dos separados |
| `that player does not have joined Joy-Con` | No hay nada que separar |
| `no controller found` | Mantén Sync hasta que las luces se muevan, y prueba de nuevo |
| `pairing needs the link helper` | [Dale a Padguin sus permisos](@/docs/troubleshooting.es.md#dice-que-falta-el-ayudante-link-helper-is-missing) |
| `cannot use /dev/uhid`, o `virtual USB ports` | Lo mismo: ese mando los necesita |
| `config.toml has a mistake` | `padguin status` dice en qué línea. Corrígelo con `padguin config` |

Si escribes un comando que no existe, o un número que no corresponde, aparece la lista de comandos.

Para scripts, Padguin termina con `0` si salió bien, `1` si no pudo hacerlo y `2` si el comando estaba mal escrito. Los errores van a la salida de errores.

## Teclas de la pantalla

Lo que hace cada una, paso a paso, está en [la pantalla de la terminal](@/docs/terminal.es.md).

| Tecla | Qué hace |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> | Elegir un jugador |
| <kbd>&lt;</kbd> <kbd>&gt;</kbd> | Cambiar su número |
| <kbd>m</kbd> | El siguiente mando para este jugador |
| <kbd>M</kbd> | El siguiente mando para todos |
| <kbd>j</kbd> <kbd>s</kbd> | Unir o separar Joy-Con |
| <kbd>p</kbd> | Emparejar |
| <kbd>←</kbd> <kbd>→</kbd> | Vibrar menos o más |
| <kbd>e</kbd> | Encender o apagar el movimiento para emuladores |
| <kbd>a</kbd> | Iniciar con tu sesión, o no |
| <kbd>x</kbd> | Detener Padguin |
| <kbd>q</kbd> | Cerrar la pantalla. Los controles siguen funcionando |
