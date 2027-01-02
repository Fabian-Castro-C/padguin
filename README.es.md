<div align="center">

<img src="web/static/icon.svg" alt="El logo de Padguin: un pingüino cuya cara es un mando" width="128" height="128">

# Padguin

Usa los controles de Nintendo Switch 2 en Linux. Padguin los conecta por Bluetooth y los convierte en mandos que Steam y tus juegos ya conocen, con vibración y movimiento.

[![Última versión](https://img.shields.io/github/v/release/Fabian-Castro-C/padguin?label=versi%C3%B3n&color=1fa9e2)](https://github.com/Fabian-Castro-C/padguin/releases/latest)
[![Descargas](https://img.shields.io/github/downloads/Fabian-Castro-C/padguin/total?label=descargas&color=1fa9e2)](https://github.com/Fabian-Castro-C/padguin/releases)
[![Linux: Arch, Debian, Ubuntu, Fedora](https://img.shields.io/badge/Linux-Arch%20%C2%B7%20Debian%20%C2%B7%20Ubuntu%20%C2%B7%20Fedora-ff5a3c?logo=linux&logoColor=white)](https://fabian-castro-c.github.io/padguin/es/docs/install/)
[![Estrellas](https://img.shields.io/github/stars/Fabian-Castro-C/padguin?style=flat&label=estrellas&color=ffc21a)](https://github.com/Fabian-Castro-C/padguin/stargazers)
[![Licencia: GPL 3 o posterior](https://img.shields.io/badge/licencia-GPL--3.0-3fae6b)](LICENSE)

[Sitio web](https://fabian-castro-c.github.io/padguin/es/) · [Documentación](https://fabian-castro-c.github.io/padguin/es/docs/) · [English](README.md)

</div>

![La ventana de Padguin, con un Pro Controller 2 y lo que pueden hacer sus botones](web/static/img/window-buttons-dark.webp)

## Qué hace

- **Se conecta con cualquier botón**, una vez que el control está emparejado. Corre en segundo plano, con tu usuario y nunca como root.
- **Muestra a los juegos un mando que conocen:** PS5, PS4, Xbox 360, Xbox One, Switch o Switch 2. Cada jugador puede usar uno distinto.
- **Transmite la vibración y el movimiento**, también a los emuladores que usan Cemuhook (DSU).
- **Usa los Joy-Con 2 de tres formas:** juntos, uno para cada jugador, o como mouse en la mesa.
- **Cambia lo que hacen los botones**, para todos los juegos o para uno solo, y muestra en vivo lo que le llega al juego.
- **Se maneja desde una ventana, una pantalla en la terminal o comandos.** La aplicación está en inglés.

| Control | Funciona |
|---|---|
| Pro Controller 2 | Sí |
| Joy-Con 2, en par o por separado | Sí |
| Otros, como el de GameCube para Switch 2 | No |

## Para empezar

Una vez instalado, Padguin se actualiza con el resto del sistema.

```sh
# Debian, Ubuntu
sudo wget -P /etc/apt/sources.list.d https://fabian-castro-c.github.io/padguin/packages/padguin.sources
sudo apt update && sudo apt install padguin

# Fedora
sudo curl -o /etc/yum.repos.d/padguin.repo https://fabian-castro-c.github.io/padguin/packages/padguin.repo
sudo dnf install padguin

# Arch, Manjaro, Omarchy
curl -O https://fabian-castro-c.github.io/padguin/packages/key.asc
sudo pacman-key --add key.asc
sudo pacman-key --lsign-key 22242893A6F28F3E22E9E2EF625A45635A3B00D1
sudo curl -o /etc/pacman.d/padguin.conf https://fabian-castro-c.github.io/padguin/packages/padguin.conf
echo 'Include = /etc/pacman.d/padguin.conf' | sudo tee -a /etc/pacman.conf
sudo pacman -Syu padguin
```

Necesitas systemd, BlueZ, un adaptador Bluetooth con Low Energy y un procesador Intel o AMD. [Más sobre cómo instalarlo, y cómo compilarlo](https://fabian-castro-c.github.io/padguin/es/docs/install/).

Abre **Padguin** desde tu menú de aplicaciones. Aprieta **Start**, mantén **Sync** en el control hasta que sus luces se muevan de lado a lado, y aprieta **Pair**. Desde entonces se conecta con cualquier botón.

Un control recuerda un solo dispositivo. Cuando lo emparejas aquí, deja de despertar a tu consola hasta que lo emparejes de nuevo con ella.

## Documentación

Está en español e inglés, [en el sitio web](https://fabian-castro-c.github.io/padguin/es/docs/).

Buenos lugares para partir:

- [Instalar](https://fabian-castro-c.github.io/padguin/es/docs/install/) y [conectar un control](https://fabian-castro-c.github.io/padguin/es/docs/connect/)
- [La ventana](https://fabian-castro-c.github.io/padguin/es/docs/window/), [la pantalla de la terminal](https://fabian-castro-c.github.io/padguin/es/docs/terminal/) y [los comandos](https://fabian-castro-c.github.io/padguin/es/docs/commands/)
- [Cuando algo falla](https://fabian-castro-c.github.io/padguin/es/docs/troubleshooting/)

## Estado del proyecto

Padguin es un proyecto joven, y hasta ahora solo se ha usado con controles reales en Arch Linux. De los demás paquetes solo se revisa que se instalen y partan. [Qué cambia en cada versión](CHANGELOG.md), en inglés.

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

Padguin no tiene relación con Nintendo, Sony, Microsoft ni Valve.
