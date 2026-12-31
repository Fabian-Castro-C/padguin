+++
title = "Cómo funciona"
description = "Cómo un control se convierte en un mando, y para qué es cada permiso."
weight = 13
[extra]
group = "reference"
+++

Padguin es un traductor entre tu control y los juegos:

1. **Se conecta** al control por Bluetooth y le pide sus botones, palancas y movimiento.
2. **Crea un mando virtual**, que Linux y los juegos ven como uno real.
3. **Pasa todo de un lado a otro**: lo que aprietas va al juego, y la vibración del juego va a tu control.

Nunca se conecta a internet.

## Mandos virtuales

Linux tiene formas oficiales de crear dispositivos que no existen. Padguin usa tres, de la más simple a la más completa:

| Mando | Qué imita | Cómo |
|---|---|---|
| Xbox 360, Xbox One, el mouse | Solo el resultado: "se apretó A" | `uinput` |
| PS5, PS4, Switch | El mando por dentro: sus mensajes, calibración y respuestas | `uhid` |
| PS5 with haptics, Switch 2 | El aparato USB entero, como si hubieras enchufado un cable | USB/IP, `vhci-hcd` |

El mando de PS5 también es una tarjeta de sonido, y algunos juegos envían su vibración como sonido. Por eso el que tiene *haptics* necesita un aparato USB entero.

Quien conecta un aparato USB virtual decide qué es, y podría ser un teclado o un disco. Por eso no lo hace Padguin, sino un ayudante aparte que solo sabe ser uno de estos dos mandos.

## Una conexión rápida

Linux normalmente deja que un dispositivo Bluetooth Low Energy hable cada 30 a 50 milisegundos. Padguin pide 7,5, que son 133 lecturas por segundo, y el modo de radio de 2 Mbit/s si tu sistema lo tiene. Solo lo hace para los controles, y el resto de tu Bluetooth queda como estaba.

## Permisos

Padguin corre con tu usuario, nunca como root. El paquete, o `scripts/install.sh` si lo compilas, le da exactamente esto:

| Qué | Para qué | A quién |
|---|---|---|
| `padguin-link`, un ayudante pequeño con el permiso `CAP_NET_RAW` | Abre la conexión rápida, con la dirección que recuerda el control | Quien esté usando el computador |
| Acceso a `/dev/uinput` | Crea los mandos de Xbox y el mouse | Quien esté usando el computador |
| Acceso a `/dev/uhid` | Crea los mandos de PS5, PS4 y Switch | Quien esté usando el computador |
| `padguin-usb`, un ayudante pequeño que pertenece al grupo `padguin`. Solo ese grupo puede conectar aparatos USB virtuales, y nadie tiene que unirse a él | Conecta los mandos PS5 with haptics y Switch 2, y nada más | Quien esté usando el computador |
| Los módulos `uinput`, `uhid` y `vhci-hcd` de Linux | Los carga al iniciar el computador, porque los mandos los necesitan | Todos |
| Una regla para WirePlumber | Evita que la tarjeta de sonido del mando de PS5 sea la principal | Todos |

El acceso a `/dev/uinput` y `/dev/uhid` es poderoso: cualquier programa que ejecutes podría usarlo para hacerse pasar por un teclado u otro dispositivo. Todo esto se va cuando [quitas Padguin](@/docs/install.es.md#quitalo).

## Sus archivos

| Dónde | Qué |
|---|---|
| `~/.config/padguin/config.toml` | [Tus ajustes](@/docs/config.es.md) |
| `~/.local/state/padguin` | Lo que Padguin recuerda: el mando para todos, si los Joy-Con se unen, y el tema de la ventana |
| `~/.config/systemd/user/padguin.service` | El servicio en segundo plano. Lo escribe Padguin, y reemplaza cualquier cambio |
| `~/.local/share/applications/padguin.desktop` | La ventana en el menú, si compilaste Padguin y ejecutaste `scripts/install-app.sh` |

Si defines `XDG_CONFIG_HOME`, `XDG_STATE_HOME` o `XDG_DATA_HOME`, Padguin usa esas carpetas.
