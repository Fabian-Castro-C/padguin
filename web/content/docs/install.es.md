+++
title = "Instalar"
description = "Compila sw2pad y dale los permisos que necesita."
weight = 1
[extra]
group = "start"
+++

Las distribuciones todavía no tienen un paquete, así que por ahora se compila desde el código fuente.

## Qué necesitas

- **Linux con systemd y BlueZ**, que es lo que usa la mayoría de las distribuciones. sw2pad está probado en Arch Linux, con Linux 7.3 y BlueZ 5.88.
- **Un adaptador Bluetooth con Low Energy.** Lo tienen casi todos desde la versión 4.0.
- **[Rust](https://rustup.rs)**, en una versión reciente. Está probado con la 1.101.
- **Un compilador de C, `pkg-config` y los archivos de desarrollo de `fontconfig`**, para compilar la ventana.

En Arch Linux:

```sh
sudo pacman -S --needed git rust base-devel fontconfig
```

## Compílalo

```sh
git clone https://github.com/Fabian-Castro-C/sw2pad
cd sw2pad
cargo build --release --workspace
```

## Dale permisos

```sh
sudo scripts/install.sh
```

Se hace una sola vez. Permite que **tu usuario** abra conexiones rápidas con los controles y cree mandos virtuales. Si otra persona lo ejecuta después en el mismo computador, los permisos pasan a ser suyos. sw2pad nunca corre como root: [mira para qué es cada permiso](@/docs/how-it-works.es.md#permisos).

> [!NOTE]
> Cierra tu sesión y vuelve a entrar antes de usar el mando *PS5 with haptics*. Hasta entonces, tu computador podría elegirlo como parlante principal.

## Ábrelo más fácil

Para escribir `sw2pad` desde cualquier carpeta, como en el resto de esta documentación:

```sh
mkdir -p ~/.local/bin
ln -s "$PWD/target/release/sw2pad" ~/.local/bin/
```

Si la terminal no lo encuentra, agrega `~/.local/bin` a tu `PATH`.

Para tener [la ventana](@/docs/window.es.md) en tu menú de aplicaciones:

```sh
scripts/install-app.sh
```

Después de esto no muevas ni borres la carpeta, porque sw2pad corre desde ahí.

## Actualízalo

```sh
git pull
cargo build --release --workspace
sudo scripts/install.sh
sw2pad stop
```

La próxima vez que abras sw2pad, será la versión nueva.

## Quítalo

```sh
sw2pad stop
sw2pad autostart off
scripts/install-app.sh --remove
sudo scripts/install.sh --remove
rm ~/.local/bin/sw2pad
```

Después borra la carpeta. Tus ajustes quedan en `~/.config/sw2pad` y `~/.local/state/sw2pad`, y el servicio en `~/.config/systemd/user/sw2pad.service`. También puedes borrarlos.
