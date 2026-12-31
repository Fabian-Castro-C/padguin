+++
title = "Cuando algo falla"
description = "Los problemas más comunes, y cómo ver qué está pasando."
weight = 10
[extra]
group = "reference"
+++

## El control no se conecta

- **Es nuevo aquí:** mantén **Sync** hasta que sus luces se muevan de lado a lado. Los demás botones solo sirven cuando está [emparejado](@/docs/connect.es.md).
- **Lo usaste con la consola después de emparejarlo aquí:** ahora recuerda a la consola. Emparéjalo de nuevo con sw2pad.
- **Está emparejado y antes funcionaba con cualquier botón:** apriétalo otra vez. Si sigue fallando, mantén Sync.
- **Nada funciona:** revisa que el Bluetooth esté encendido con `bluetoothctl show`, y carga el control.

## Dice que falta el ayudante (*link helper is missing*)

sw2pad necesita [sus permisos](@/docs/install.es.md#dale-permisos):

```sh
sudo scripts/install.sh
```

## La conexión es lenta (*slow connection*)

sw2pad te avisa cuando un control envía claramente menos que sus 133 lecturas por segundo de siempre. Acércate al computador, y apaga audífonos Bluetooth u otros dispositivos para ver si son la causa.

Para medirla, detén sw2pad y mantén Sync en el control:

```sh
sw2pad stop
sw2pad probe
```

## Un juego no ve el mando

1. Conecta el control **antes** de abrir el juego.
2. Aprieta botones en la [portada](@/_index.es.md). Si se iluminan, sw2pad funciona y el problema está en el juego.
3. Prueba [otro mando](@/docs/gamepads.es.md). `xbox` es el que conocen más juegos.
4. En Steam, entra a los ajustes de control del juego y activa o desactiva Steam Input.

## A y B, o X e Y, están al revés

Con los mandos de PlayStation y Xbox, los botones van por su lugar y no por su letra. Si prefieres las letras, usa el mando `switch`, o [intercambia los botones](@/docs/buttons.es.md).

## No funcionan los mandos de Xbox o el mouse

Necesitan acceso a `/dev/uinput`, que casi todos ya tienen porque Steam lo configura. Si no tienes Steam, instala el paquete con sus reglas para controles. En Arch Linux es `steam-devices`. Después cierra tu sesión y vuelve a entrar.

## No funcionan los mandos de PlayStation o Switch

Ejecuta otra vez `sudo scripts/install.sh`. Necesitan permisos que entrega ese comando.

## El sonido sale por el mando

Pasa con *PS5 with haptics* si no cerraste tu sesión después de instalar sw2pad, porque ese mando tiene una tarjeta de sonido. Cierra tu sesión y vuelve a entrar.

## Ver qué está pasando

```sh
sw2pad status
journalctl --user -u sw2pad -e
```

Si no logras resolverlo, [abre un issue](https://github.com/Fabian-Castro-C/sw2pad/issues) con lo que digan esos comandos, tu distribución y tu control.
