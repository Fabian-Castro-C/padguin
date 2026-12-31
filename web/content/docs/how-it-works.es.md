+++
title = "Cómo funciona"
description = "Cómo un control se convierte en un mando, y para qué es cada permiso."
weight = 11
[extra]
group = "reference"
+++

sw2pad es un traductor entre tu control y los juegos:

1. **Se conecta** al control por Bluetooth y le pide sus botones, palancas y movimiento.
2. **Crea un mando virtual**, que Linux y los juegos ven como uno real.
3. **Pasa todo de un lado a otro**: lo que aprietas va al juego, y la vibración del juego va a tu control.

Nunca se conecta a internet.

## Mandos virtuales

Linux tiene formas oficiales de crear dispositivos que no existen. sw2pad usa tres, de la más simple a la más completa:

| Mando | Qué imita | Cómo |
|---|---|---|
| Xbox 360, Xbox One, el mouse | Solo el resultado: "se apretó A" | `uinput` |
| PS5, PS4, Switch | El mando por dentro: sus mensajes, calibración y respuestas | `uhid` |
| PS5 with haptics, Switch 2 | El aparato USB entero, como si hubieras enchufado un cable | USB/IP, `vhci-hcd` |

El mando de PS5 también es una tarjeta de sonido, y algunos juegos envían su vibración como sonido. Por eso el que tiene *haptics* necesita un aparato USB entero.

## Una conexión rápida

Linux normalmente deja que un dispositivo Bluetooth Low Energy hable cada 30 a 50 milisegundos. sw2pad pide 7,5, que son 133 lecturas por segundo, y el modo de radio de 2 Mbit/s si tu sistema lo tiene. Solo lo hace para los controles, y el resto de tu Bluetooth queda como estaba.

## Permisos

sw2pad corre con tu usuario, nunca como root. `scripts/install.sh` le da exactamente esto:

| Qué | Para qué | A quién |
|---|---|---|
| `/usr/local/libexec/sw2pad-link`, un ayudante pequeño con el permiso `CAP_NET_RAW` | Abre la conexión rápida, con la dirección que recuerda el control | Tu grupo |
| Acceso a `/dev/uhid` | Crea los mandos de PS5, PS4 y Switch | Quien esté usando el computador |
| Permiso para conectar dispositivos USB virtuales | Crea los mandos PS5 with haptics y Switch 2 | Tu usuario |
| Una regla para WirePlumber | Evita que la tarjeta de sonido del mando de PS5 sea la principal | Todos |

Estos permisos son poderosos: cualquier programa que ejecutes podría usarlos para hacerse pasar por un teclado u otro dispositivo. Para quitarlos:

```sh
sudo scripts/install.sh --remove
```

## Sus archivos

| Dónde | Qué |
|---|---|
| `~/.config/sw2pad/config.toml` | [Tus ajustes](@/docs/config.es.md) |
| `~/.local/state/sw2pad` | Lo que sw2pad recuerda, como el último mando |
| `~/.config/systemd/user/sw2pad.service` | El servicio en segundo plano |
