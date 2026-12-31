+++
title = "Conectar un control"
description = "Conéctalo una vez con Sync, emparéjalo y desde entonces se despierta con cualquier botón."
weight = 2
[extra]
group = "start"
+++

La ventana y los comandos de Padguin están en inglés, así que aquí aparecen los nombres tal como los verás.

## Inicia Padguin

Abre [la ventana](@/docs/window.es.md) y aprieta **Start**:

```sh
padguin window
```

O usa [la pantalla de la terminal](@/docs/terminal.es.md), que inicia Padguin por su cuenta:

```sh
padguin
```

Puedes cerrar cualquiera de las dos. Padguin sigue en segundo plano y tus controles siguen funcionando.

## La primera vez

1. Mantén apretado el botón **Sync** del control hasta que sus luces se muevan de lado a lado.
2. Espera a que vibre suavemente y aparezca en la ventana. Ya puedes jugar.
3. Aprieta **Pair** en la ventana, `p` en la terminal, o escribe `padguin pair`.

El tercer paso hace que el control recuerde este computador. Si te lo saltas, necesitarás Sync cada vez.

> [!WARNING]
> Un control recuerda un solo dispositivo. Cuando lo emparejas aquí, deja de despertar a tu Switch 2. Para volver a usarlo ahí, emparéjalo de nuevo desde la consola.

## Desde entonces

Aprieta cualquier botón y se conecta. Si no lo hace al primer intento, apriétalo otra vez.

Los Joy-Con se emparejan uno por uno, como cualquier otro control. Cuando los dos están conectados, [se unen solos](@/docs/joy-con.es.md).

## Saber cuál es cuál

- **Las luces** del control muestran el número de su jugador.
- **Find** lo hace vibrar. En la terminal, aprieta `f` o escribe `padguin find 1`.
- **Para cambiar el orden**, arrastra los jugadores en la ventana, aprieta `<` y `>` en la terminal, o escribe `padguin move 2 1`. Si un control se desconecta, vuelve en el primer lugar libre.

La ventana y la terminal también muestran la batería. Padguin la lee cuando el control se conecta y después cada cinco minutos, mientras no lo estés tocando.

## Desconectar

**Disconnect** apaga un control, igual que `d` en la terminal y que `padguin disconnect 1`. Después Padguin lo ignora por unos segundos, así que espera unos diez antes de apretar un botón para que vuelva.

Para apagarlos todos y detener Padguin, aprieta **Stop Padguin** en los [ajustes de la ventana](@/docs/window.es.md#settings-los-ajustes), `x` en la terminal, o escribe:

```sh
padguin stop
```

## Iniciar con tu sesión

Activa **Start when you log in** en los [ajustes de la ventana](@/docs/window.es.md#settings-los-ajustes), aprieta `a` en la terminal, o escribe:

```sh
padguin autostart on
```
