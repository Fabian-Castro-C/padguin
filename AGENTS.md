# Padguin

App en Rust para usar controles de Nintendo Switch 2 por Bluetooth en Linux.

Se conecta al control por BLE, lee sus botones, palancas y movimiento, y crea un mando virtual que ven Steam y los juegos. Se maneja desde una ventana, una pantalla en la terminal o comandos, y las tres permiten hacer lo mismo.

## Dónde está cada cosa

- `src`: el programa, el servicio y la pantalla de la terminal.
- `window`: la ventana, con Slint.
- `link-helper` y `usb-helper`: los dos ayudantes con permisos. Hacen lo mínimo, para que lo demás corra sin ellos.
- `tests`, y otra carpeta igual en cada programa: cada archivo corresponde al módulo del mismo nombre en `src`.
- `web`: la web y la documentación, con Zola, en inglés y español.
- `packaging`: los paquetes y los repositorios de `apt`, `dnf` y `pacman`. `packaging/aur` está listo, pero sin publicar.

Las comprobaciones que tienen que pasar están en el [README](README.md#contributing).

## Publicar una versión

1. Elige el número: el del medio si agrega funciones (`0.3.0`), el último si solo arregla fallas (`0.2.1`). Ponlo en los cuatro `Cargo.toml` y en `packaging/metainfo.xml`, y ejecuta `cargo check --workspace` para actualizar `Cargo.lock`.
2. Escribe los cambios en `CHANGELOG.md`, para quien usa el programa.
3. Sube el commit a `main` y ensaya con `gh workflow run release.yml`. Arma los paquetes y los instala en cinco sistemas, sin publicar nada.
4. Si pasa, crea la etiqueta y súbela: `git tag -a v0.3.0 -m "Padguin 0.3.0" && git push origin v0.3.0`. GitHub publica la versión y actualiza los repositorios.
5. Comprueba que se instale desde la web, como en el comentario de `packaging/try-repository.sh`.

## Referencias

[Switch2Connect](https://github.com/TommyWabg/Switch2Connect) (Windows, GPL-3.0) y [switch2-controllers-linux](https://github.com/trevlars/switch2-controllers-linux) (Python, MIT). Sirven de guía, pero no se copia su código.
