<div align="center">

<img src="web/static/icon.svg" alt="El logo de sw2pad: un pingüino cuya cara es un mando" width="128" height="128">

# sw2pad

Usa los controles de Nintendo Switch 2 en Linux. sw2pad los conecta por Bluetooth y los convierte en mandos que Steam y tus juegos ya conocen, con vibración y movimiento.

[Sitio web](https://fabian-castro-c.github.io/sw2pad/es/) · [Documentación](https://fabian-castro-c.github.io/sw2pad/es/docs/) · [English](README.md)

</div>

![La ventana de sw2pad, con un Pro Controller 2 y lo que pueden hacer sus botones](web/static/img/window-buttons-dark.webp)

## Qué hace

- **Se conecta con cualquier botón**, una vez que el control está emparejado. Corre en segundo plano, con tu usuario y nunca como root.
- **Muestra a los juegos un mando que conocen:** PS5, PS4, Xbox 360, Xbox One, Switch o Switch 2. Cada jugador puede usar uno distinto.
- **Transmite la vibración y el movimiento**, también a los emuladores que usan Cemuhook (DSU).
- **Usa los Joy-Con 2 de tres formas:** juntos, uno para cada jugador, o como mouse en la mesa.
- **Cambia lo que hacen los botones**, para todos los juegos o para uno solo.
- **Se maneja desde una ventana, una pantalla en la terminal o comandos.** La aplicación está en inglés.

| Control | Funciona |
|---|---|
| Pro Controller 2 | Sí |
| Joy-Con 2, en par o por separado | Sí |
| Otros, como el de GameCube para Switch 2 | No |

## Para empezar

Necesitas Linux con systemd y BlueZ, un adaptador Bluetooth con Low Energy, Rust, un compilador de C, `pkg-config` y los archivos de desarrollo de `fontconfig`. En Arch Linux:

```sh
sudo pacman -S --needed git rust base-devel fontconfig
```

Compílalo y dale a tu usuario los permisos que necesita. [Para qué es cada uno](web/content/docs/how-it-works.es.md#permisos).

```sh
git clone https://github.com/Fabian-Castro-C/sw2pad
cd sw2pad
cargo build --release --workspace
sudo scripts/install.sh
./target/release/sw2pad window
```

Aprieta **Start**, mantén **Sync** en el control hasta que sus luces se muevan de lado a lado, y aprieta **Pair**. Desde entonces se conecta con cualquier botón.

Un control recuerda un solo dispositivo. Cuando lo emparejas aquí, deja de despertar a tu consola hasta que lo emparejes de nuevo con ella.

## Documentación

Está en español e inglés, en [`web/content/docs`](web/content/docs). Todavía no está publicada. Para leerla como sitio web, instala [Zola](https://www.getzola.org) 0.23 y ejecuta:

```sh
cd web
zola serve --open
```

Buenos lugares para partir:

- [Instalar](web/content/docs/install.es.md) y [conectar un control](web/content/docs/connect.es.md)
- [La ventana](web/content/docs/window.es.md), [la pantalla de la terminal](web/content/docs/terminal.es.md) y [los comandos](web/content/docs/commands.es.md)
- [Cuando algo falla](web/content/docs/troubleshooting.es.md)

## Estado del proyecto

sw2pad es un proyecto joven, y hasta ahora solo se ha usado en Arch Linux. Todavía no hay paquetes para ninguna distribución.

La conexión, los botones, las palancas, la vibración, el movimiento y la batería se probaron con un Pro Controller 2 y un par de Joy-Con 2 reales. El mouse y Cemuhook solo se han probado con controles y programas simulados, y no todos los mandos se han usado en un juego real.

## Contribuir

Estas revisiones tienen que pasar:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

No necesitan un control. Los tests marcados como ignorados crean dispositivos virtuales, así que necesitan los permisos de `scripts/install.sh`. Cada archivo de `tests` corresponde al módulo del mismo nombre en `src`.

Si cambias la documentación, cambia los dos idiomas y revísala con `zola build` dentro de `web`.

## Licencia

[GNU GPL, versión 3](LICENSE) o posterior.

sw2pad no tiene relación con Nintendo, Sony, Microsoft ni Valve.
