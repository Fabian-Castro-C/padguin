+++
title = "Cuando algo falla"
description = "Los problemas más comunes, y cómo ver qué está pasando."
weight = 12
[extra]
group = "reference"
+++

## El control no se conecta

- **Es nuevo aquí:** mantén **Sync** hasta que sus luces se muevan de lado a lado. Los demás botones solo sirven cuando está [emparejado](@/docs/connect.es.md).
- **Lo usaste con la consola después de emparejarlo aquí:** ahora recuerda a la consola. Emparéjalo de nuevo con Padguin.
- **Está emparejado y antes funcionaba con cualquier botón:** apriétalo otra vez. Si sigue fallando, mantén Sync.
- **Lo acabas de apagar con Disconnect:** Padguin lo ignora por unos segundos. Espera unos diez.
- **Nada funciona:** revisa que [el Bluetooth esté encendido](#el-bluetooth-no-funciona), y carga el control.

## Dice que falta el ayudante (*link helper is missing*)

Padguin necesita sus permisos. Instala el paquete otra vez, o si lo [compilaste](@/docs/install.es.md#compilalo):

```sh
sudo scripts/install.sh
```

Sin ellos, los controles son lentos, puede que no despierten con un botón, y no se pueden emparejar.

## El Bluetooth no funciona

Padguin dice *no powered Bluetooth adapter found* si está apagado o no existe. Enciéndelo:

```sh
bluetoothctl power on
```

Si eso falla, revisa que el servicio del sistema esté corriendo con `systemctl status bluetooth`. Padguin sigue intentando, así que no tienes que reiniciarlo.

## La conexión es lenta (*slow connection*)

Padguin muestra cuántas lecturas por segundo llegan de cada control, en la ventana, en la terminal y con `padguin status`. Lo correcto es cerca de 133, y menos de 100 es lento. Acércate al computador, y apaga audífonos Bluetooth u otros dispositivos para ver si son la causa. Si falta el ayudante, siempre es lenta.

Para medirla, detén Padguin y mantén Sync en el control:

```sh
padguin stop
padguin probe
```

## Un juego no ve el mando

1. Conecta el control **antes** de abrir el juego.
2. Aprieta botones en la [portada](@/_index.es.md). Si se iluminan, Padguin funciona y el problema está en el juego.
3. Prueba [otro mando](@/docs/gamepads.es.md). `xbox` es el que conocen más juegos.
4. En Steam, entra a los ajustes de control del juego y activa o desactiva Steam Input.

## A y B, o X e Y, están al revés

Con los mandos de PlayStation y Xbox, los botones van por su lugar y no por su letra. Si prefieres las letras:

- **Con un mando de Xbox**, activa [**A is A, and X is X**](@/docs/gamepads.es.md#si-quieres-que-a-sea-a-en-un-mando-de-xbox).
- **Con otro**, usa el mando `switch`, o [intercambia los botones](@/docs/buttons.es.md).

La página **Buttons** de la ventana muestra [lo que le llega al juego](@/docs/window.es.md#what-games-see-que-ven-los-juegos) mientras aprietas.

## No funcionan algunos mandos o el mouse

Si falta un permiso, Padguin usa un mando de Xbox 360 en su lugar y dice por qué en [el registro](#ver-que-esta-pasando).

- ***PS5 with haptics* o *Switch 2*, y dice *padguin-usb lost its permission* o *is not installed*:** instala Padguin otra vez.
- ***PS5 with haptics* o *Switch 2*, y dice *the kernel module vhci-hcd is missing*:** reinicia el computador. Si sigue igual, el kernel de tu distribución no lo incluye, así que usa otro mando.
- **PlayStation o Switch, y dice *cannot use /dev/uhid*:** reinicia el computador. Si sigue igual, instala Padguin otra vez.
- **Xbox o el mouse:** usan `/dev/uinput`. Haz lo mismo.

Los permisos son para quien está sentado frente al computador, así que Padguin no funciona desde una sesión remota.

## El sonido sale por el mando

Pasa con *PS5 with haptics* si no cerraste tu sesión después de instalar Padguin, porque ese mando tiene una tarjeta de sonido. Cierra tu sesión y vuelve a entrar.

## Qué significan sus mensajes

| Dice | Qué hacer |
|---|---|
| *Padguin is not running* | No está corriendo. Inícialo con `padguin start` |
| *Padguin is already running* | Ya está corriendo, no hay nada que hacer. Para usar `padguin run`, detenlo primero |
| *Padguin is running in a terminal* | Alguien lo inició con `padguin run`. Aprieta <kbd>Ctrl</kbd>+<kbd>C</kbd> ahí |
| *it did not start* | No partió. Mira [el registro](#ver-que-esta-pasando) |
| *unexpected answer. Is it another version?* | Actualizaste Padguin y todavía corre el anterior. Detenlo e inícialo de nuevo |
| *cannot open padguin-window* | Falta la ventana. Instala Padguin otra vez, o compílalo entero: `cargo build --release --workspace` |
| *config.toml, line 5* | Hay [un error en esa línea](@/docs/config.es.md#si-hay-un-error) del archivo |
| *config.toml has a mistake. Fix it first* | Solo tu editor puede cambiar el archivo hasta que corrijas el error |
| *port 26760 in use* | [Otro programa usa ese puerto](@/docs/emulators.es.md#apagalo-o-cambia-el-puerto) |
| *Could not connect to* un control | Aprieta el botón otra vez, más cerca del computador |
| *only whoever is using this computer can connect controllers* | Estás en una sesión remota, o falta `/dev/uhid`. Reinicia el computador |
| *cannot run* padguin-link o padguin-usb | Instala Padguin otra vez |
| *no controller found* | Pasó un minuto sin encontrar uno. Repite el comando y mantén Sync |

## Ver qué está pasando

```sh
padguin status
journalctl --user -u padguin -e
```

El primero dice quién está jugando y qué falla en este momento. El segundo es el registro, con todo lo que pasó. Para verlo en vivo, detén Padguin y escribe `padguin run`.

Si no logras resolverlo, [abre un issue](https://github.com/Fabian-Castro-C/padguin/issues) con lo que digan esos comandos, tu distribución y tu control.
