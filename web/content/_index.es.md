+++
title = "Padguin: controles de Switch 2 en Linux, por Bluetooth"

[extra]
headline = ["Tus controles de Switch\u00A02,", "en Linux"]
intro = "Padguin los conecta por Bluetooth y le muestra a cada juego el mando que conoce: PS5, Xbox o Switch. Con vibración y movimiento."
install = "Instalar"
read = "Leer la documentación"
facts = [["Nunca corre como root", "Usa solo los permisos que le das, una vez."], ["Nunca se conecta a internet", "Todo queda entre tu control y tu computador."], ["Software libre", "GPL 3 o posterior, escrito en Rust."]]

[extra.stage]
hold = "Tienes"
model = "Pro Controller 2"
see = "Los juegos ven"
line = "Mover la línea que transforma un mando en el otro"
hint = "Aprieta un botón, aquí o en un mando que tengas conectado."

[extra.pace]
title = "Escucha 133 veces por segundo"
text = "Linux suele dejar que un control Bluetooth hable cada 30 a 50 milisegundos. Padguin le pide una lectura cada 7,5, así que un movimiento rápido de la palanca llega como lo hiciste, y no en escalones."
before = "Linux por sí solo"
after = "Con Padguin"
note = "Medido con un Pro Controller 2."
hint = "Mueve el puntero de arriba abajo aquí."

[extra.modes]
title = "Siete mandos en uno"
text = "Elige uno para cada jugador, o para un solo juego."

[extra.window]
title = "Cambia lo que quieras en la ventana o en la terminal"
text = "Qué hace cada botón, cuánto vibra, qué mando ve cada juego. Cada ajuste puede ser para todos tus juegos o solo para uno, y ves en vivo lo que les llega."
alt = "La ventana de Padguin: un Pro Controller 2 con el botón B apretado, todo lo que puede hacer en su lugar y el mando de Xbox que ven los juegos"
terminal = "La pantalla de Padguin en la terminal, con dos jugadores"

[extra.holds]
title = "Joy-Con 2, como quieras sujetarlos"

[[extra.holds.ways]]
id = "together"
pictures = ["left", "right"]
title = "Juntos"
text = "Se unen solos cuando conectas las dos mitades."

[[extra.holds.ways]]
id = "apart"
pictures = ["sideways-left", "sideways-right"]
title = "Uno para cada jugador"
text = "Sepáralos y sujeta cada uno de lado."

[[extra.holds.ways]]
id = "mouse"
pictures = ["resting-right"]
title = "Como mouse"
text = "Apoya uno en la mesa y deslízalo, igual que en la consola."
+++

## Qué funciona con cada control

| | Pro Controller 2 | Par de Joy-Con 2 | Un Joy-Con 2 |
|---|---|---|---|
| Botones y palancas | Sí | Sí | Sí, de lado |
| Vibración | Sí | Sí, en los dos | Sí |
| Movimiento | Sí | Sí, el del derecho | Sí |
| Mover el puntero girándolo | Sí | Sí, con el derecho | Sí |
| Mover el puntero en la mesa | No, le falta el sensor | Sí, con cualquiera | Sí |
| Conectarlo con cualquier botón | Sí | Sí | Sí |

Puedes usar varios controles a la vez, cada uno con su propio tipo de mando.

## Pruébalo

Una vez instalado, Padguin se actualiza con el resto del sistema. También puedes [compilarlo](@/docs/install.es.md#compilalo).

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
