+++
title = "sw2pad: controles de Switch 2 en Linux"

[extra]
headline = "Tus controles de Switch 2, en Linux"
intro = "sw2pad los conecta por Bluetooth y los convierte en mandos que Steam y tus juegos ya conocen, con vibración y movimiento."
install = "Instalar"
read = "Leer la documentación"

[extra.window]
title = "Cambia todo en una ventana"
text = "Elige qué hace cada botón, qué mando ven los juegos y cuánto vibra, para todos los juegos o solo para uno. Si prefieres la terminal, sw2pad también tiene una pantalla y comandos para usarlo ahí."
alt = "La ventana de sw2pad: un Pro Controller 2 con el botón A elegido y todo lo que puede hacer en su lugar"

[extra.holds]
title = "Tres formas de usar los Joy-Con 2"

[[extra.holds.ways]]
pictures = ["left", "right"]
title = "Juntos"
text = "Las dos mitades son un solo mando. Se unen solos cuando los conectas."

[[extra.holds.ways]]
pictures = ["sideways-left", "sideways-right"]
title = "Uno para cada jugador"
text = "Sepáralos y cada uno es un mando, sujeto de lado."

[[extra.holds.ways]]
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

Las distribuciones todavía no tienen un paquete, así que por ahora hay que compilarlo. Necesitas [Rust y algunas cosas más](@/docs/install.es.md).

```sh
git clone https://github.com/Fabian-Castro-C/sw2pad
cd sw2pad
cargo build --release --workspace
sudo scripts/install.sh
./target/release/sw2pad window
```
