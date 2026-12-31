+++
title = "Instalar"
description = "Descarga el paquete para tu distribución, o compílalo."
weight = 1
[extra]
group = "start"
+++

Necesitas **Linux con systemd y BlueZ**, que es lo que usa la mayoría de las distribuciones, un procesador Intel o AMD, y **un adaptador Bluetooth con Low Energy**, que tienen casi todos desde la versión 4.0.

## Instala el paquete

Descarga el de tu distribución desde [la última versión](https://github.com/Fabian-Castro-C/sw2pad/releases/latest), abre una terminal en esa carpeta e instálalo:

| Distribución | Comando |
|---|---|
| Arch, Manjaro, Omarchy | `sudo pacman -U sw2pad-*.pkg.tar.zst` |
| Debian 12, Ubuntu 24.04 o más nuevas | `sudo apt install ./sw2pad_*_amd64.deb` |
| Fedora | `sudo dnf install ./sw2pad-*.x86_64.rpm` |

Después abre **sw2pad** desde tu menú de aplicaciones, o escribe `sw2pad` en una terminal, y [conecta un control](@/docs/connect.es.md).

> [!NOTE]
> sw2pad solo se ha usado con controles reales en Arch Linux. En las demás, lo que se ha revisado es que el paquete se instale y los programas partan. Si algo falla, [cuéntanos](https://github.com/Fabian-Castro-C/sw2pad/issues).

sw2pad nunca corre como root. [Mira qué permisos da el paquete, y a quién](@/docs/how-it-works.es.md#permisos).

## Dos mandos necesitan un paso más

*PS5 with haptics* y *Switch 2* conectan un dispositivo USB virtual completo. Como un dispositivo así podría ser cualquier cosa, solo pueden hacerlo los usuarios que tú elijas:

```sh
sudo usermod -aG sw2pad $USER
```

Reinicia el computador antes de usarlos. Los demás mandos no lo necesitan.

## Actualízalo

Instala el paquete nuevo de la misma forma y ejecuta `sw2pad stop`. La próxima vez que abras sw2pad, será la versión nueva. [Qué cambia en cada una](https://github.com/Fabian-Castro-C/sw2pad/blob/main/CHANGELOG.md), en inglés.

Los paquetes descargados así no se actualizan solos.

## Quítalo

```sh
sw2pad stop
sw2pad autostart off
```

Después quita el paquete `sw2pad` con `sudo pacman -R`, `sudo apt remove` o `sudo dnf remove`. Tus ajustes quedan en `~/.config/sw2pad` y `~/.local/state/sw2pad`, y el servicio en `~/.config/systemd/user/sw2pad.service`. También puedes borrarlos.

## Comprueba de dónde viene un paquete

GitHub arma los paquetes a partir del código público, y firma que lo hizo. Con [su programa](https://cli.github.com) puedes comprobarlo:

```sh
gh attestation verify ARCHIVO --repo Fabian-Castro-C/sw2pad
```

## Compílalo

Para otras distribuciones, o para modificarlo. Necesitas además [Rust](https://rustup.rs), probado con la 1.101, un compilador de C, `pkg-config` y los archivos de desarrollo de `fontconfig`. En Arch Linux:

```sh
sudo pacman -S --needed git rust base-devel fontconfig
```

Compílalo y dale sus permisos:

```sh
git clone https://github.com/Fabian-Castro-C/sw2pad
cd sw2pad
cargo build --release --workspace
sudo scripts/install.sh
```

Para escribir `sw2pad` desde cualquier carpeta, y para tenerlo en tu menú de aplicaciones:

```sh
mkdir -p ~/.local/bin
ln -s "$PWD/target/release/sw2pad" ~/.local/bin/
scripts/install-app.sh
```

Si la terminal no lo encuentra, agrega `~/.local/bin` a tu `PATH`. Después de esto no muevas ni borres la carpeta, porque sw2pad corre desde ahí.

Para actualizarlo, ejecuta `git pull`, compílalo otra vez y repite `sudo scripts/install.sh`. Para quitarlo:

```sh
scripts/install-app.sh --remove
sudo scripts/install.sh --remove
rm ~/.local/bin/sw2pad
```
