+++
title = "Comandos y teclas"
description = "Todo lo que sw2pad puede hacer desde la terminal."
weight = 8
[extra]
group = "reference"
+++

## Comandos

| Comando | Qué hace |
|---|---|
| `sw2pad` | Abre la pantalla para la terminal, e inicia sw2pad si hace falta |
| `sw2pad window` | Abre la ventana |
| `sw2pad start` | Usa los controles como mandos, en segundo plano |
| `sw2pad stop` | Desconecta todos los controles y se detiene |
| `sw2pad autostart on` u `off` | Elige si parte cuando inicias sesión |
| `sw2pad status` | Muestra quién está jugando |
| `sw2pad pair` | Empareja un control, para que se conecte con cualquier botón |
| `sw2pad split [JUGADOR]` | Usa los Joy-Con de un par como dos mandos |
| `sw2pad join [JUGADOR JUGADOR]` | Usa dos Joy-Con como un mando |
| `sw2pad move JUGADOR NÚMERO` | Le da a un jugador el número de otro |
| `sw2pad mode MODO [JUGADOR]` | Elige [qué ven los juegos](@/docs/gamepads.es.md) |
| `sw2pad find JUGADOR` | Hace vibrar sus controles |
| `sw2pad disconnect JUGADOR` | Apaga sus controles |
| `sw2pad vibration PORCENTAJE` | Elige cuánto vibran los controles |
| `sw2pad cemuhook on` u `off` | Elige si los [emuladores](@/docs/emulators.es.md) pueden leerlos |
| `sw2pad config` | Abre el [archivo de configuración](@/docs/config.es.md) |
| `sw2pad run` | Como `start`, pero en esta terminal |
| `sw2pad probe [SEGUNDOS]` | Muestra lo que envía un control y mide su ritmo |

Sin jugadores, `split`, `join` y `mode` se aplican a todos, también de ahora en adelante.

## Teclas de la pantalla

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
| <kbd>x</kbd> | Detener sw2pad |
| <kbd>q</kbd> | Cerrar la pantalla. Los controles siguen funcionando |
