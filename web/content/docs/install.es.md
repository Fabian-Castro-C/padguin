+++
title = "Instalar"
description = "Instala Padguin en Debian, Ubuntu, Fedora o Arch, o compílalo."
weight = 1
[extra]
group = "start"
+++

Necesitas **Linux con systemd y BlueZ**, que es lo que usa la mayoría de las distribuciones, un procesador Intel o AMD, y **un adaptador Bluetooth con Low Energy**, que tienen casi todos desde la versión 4.0.

## Instálalo

En **Debian 12, Ubuntu 24.04 o más nuevas**, y en las distribuciones basadas en ellas:

```sh
sudo wget -P /etc/apt/sources.list.d https://fabian-castro-c.github.io/padguin/packages/padguin.sources
sudo apt update
sudo apt install padguin
```

En **Fedora**:

```sh
sudo curl -o /etc/yum.repos.d/padguin.repo https://fabian-castro-c.github.io/padguin/packages/padguin.repo
sudo dnf install padguin
```

La primera vez, `dnf` pregunta si confías en la clave de Padguin. Tiene que ser `2224 2893 A6F2 8F3E 22E9 E2EF 625A 4563 5A3B 00D1`.

En **Arch, Manjaro y Omarchy**, confía en la clave de Padguin, agrega su repositorio e instálalo:

```sh
curl -O https://fabian-castro-c.github.io/padguin/packages/key.asc
sudo pacman-key --add key.asc
sudo pacman-key --lsign-key 22242893A6F28F3E22E9E2EF625A45635A3B00D1
sudo curl -o /etc/pacman.d/padguin.conf https://fabian-castro-c.github.io/padguin/packages/padguin.conf
echo 'Include = /etc/pacman.d/padguin.conf' | sudo tee -a /etc/pacman.conf
sudo pacman -Syu padguin
```

Después abre **Padguin** desde tu menú de aplicaciones, o escribe `padguin` en una terminal, y [conecta un control](@/docs/connect.es.md). No hay que configurar nada más, ni reiniciar.

> [!NOTE]
> Padguin solo se ha usado con controles reales en Arch Linux. En las demás, lo que se ha revisado es que el paquete se instale y los programas partan. Si algo falla, [cuéntanos](https://github.com/Fabian-Castro-C/padguin/issues).

Padguin nunca corre como root. [Mira qué permisos da el paquete, y a quién](@/docs/how-it-works.es.md#permisos).

## Actualízalo

Padguin se actualiza con el resto del sistema.

Después de actualizar, ejecuta `padguin stop`. La próxima vez que abras Padguin, será la versión nueva. [Qué cambia en cada una](https://github.com/Fabian-Castro-C/padguin/blob/main/CHANGELOG.md), en inglés.

Si instalaste un paquete descargado, sigue una vez los pasos de arriba y desde ahí también se actualizará.

En **Omarchy**, `omarchy refresh pacman` y cambiar de canal vuelven a escribir `/etc/pacman.conf`, sin Padguin. Para que se siga actualizando, agrega la línea otra vez:

```sh
echo 'Include = /etc/pacman.d/padguin.conf' | sudo tee -a /etc/pacman.conf
```

> [!NOTE]
> La versión 0.1.0 pedía unirse al grupo `padguin` para usar dos mandos. Ya no hace falta, así que puedes salir de él: `sudo gpasswd -d $USER padguin`.

## Quítalo

```sh
padguin stop
padguin autostart off
```

Después quita el paquete `padguin` con `sudo pacman -R`, `sudo apt remove` o `sudo dnf remove`, y lo que agregaste para instalarlo:

- **Debian y Ubuntu:** el archivo `/etc/apt/sources.list.d/padguin.sources`.
- **Fedora:** el archivo `/etc/yum.repos.d/padguin.repo`.
- **Arch:** la línea `Include = /etc/pacman.d/padguin.conf` al final de `/etc/pacman.conf`, y después ese archivo.

Tus ajustes quedan en `~/.config/padguin` y `~/.local/state/padguin`, y el servicio en `~/.config/systemd/user/padguin.service`. También puedes borrarlos.

## Comprueba de dónde viene un paquete

`apt`, `dnf` y `pacman` comprueban solos que nadie haya cambiado el paquete.

GitHub arma los paquetes a partir del código público, y firma que lo hizo. Con [su programa](https://cli.github.com) puedes comprobar uno que hayas descargado:

```sh
gh attestation verify ARCHIVO --repo Fabian-Castro-C/padguin
```

## Compílalo

Para otras distribuciones, o para modificarlo. Necesitas además [Rust](https://rustup.rs), probado con la 1.101, un compilador de C, `pkg-config` y los archivos de desarrollo de `fontconfig`. En Arch Linux:

```sh
sudo pacman -S --needed git rust base-devel fontconfig
```

Compílalo y dale sus permisos:

```sh
git clone https://github.com/Fabian-Castro-C/padguin
cd padguin
cargo build --release --workspace
sudo scripts/install.sh
```

Para escribir `padguin` desde cualquier carpeta, y para tenerlo en tu menú de aplicaciones:

```sh
mkdir -p ~/.local/bin
ln -s "$PWD/target/release/padguin" ~/.local/bin/
scripts/install-app.sh
```

Si la terminal no lo encuentra, agrega `~/.local/bin` a tu `PATH`. Después de esto no muevas ni borres la carpeta, porque Padguin corre desde ahí.

Para actualizarlo, ejecuta `git pull`, compílalo otra vez y repite `sudo scripts/install.sh`. Para quitarlo:

```sh
scripts/install-app.sh --remove
sudo scripts/install.sh --remove
rm ~/.local/bin/padguin
```
