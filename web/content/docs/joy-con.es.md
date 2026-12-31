+++
title = "Joy-Con 2"
description = "Úsalos juntos como un solo mando, o sepáralos para jugar con alguien."
weight = 6
[extra]
group = "use"
+++

## Juntos

Conecta uno izquierdo y uno derecho, y se convierten en un solo mando. Vibran los dos, y el movimiento viene del derecho.

## Uno para cada jugador

{{ <drawing name="sideways-right" alt="Un Joy-Con 2 derecho sujeto de lado, con el riel hacia arriba" /> }}

Aprieta **Split** en la ventana, `s` en la terminal, o escribe:

```sh
padguin split
```

El izquierdo conserva el número del jugador, y el derecho recibe el primer número libre.

Sujeta cada uno de lado, **con el riel hacia arriba**. La palanca y el movimiento giran con él, y los botones cambian de función:

| En el Joy-Con | Funciona como |
|---|---|
| Los cuatro botones | A, B, X e Y, según su lugar |
| SL y SR | L y R |
| L y ZL, o R y ZR | ZL y ZR, los gatillos |
| − o + | + |
| Capture o Home | Home |
| C, en el derecho | C |
| Apretar la palanca | Apretar la palanca izquierda |

## Únelos de nuevo

Aprieta **Join** en la ventana, o escribe:

```sh
padguin join        # Todos, de a pares
padguin join 2 3    # Los jugadores 2 y 3
```

En la terminal, elige uno y aprieta `j`. Si se puede unir con varios, elige el otro y aprieta `j` de nuevo.

Sin números, los comandos también valen para los Joy-Con que conectes después, y Padguin lo recuerda. La ventana y la terminal solo cambian los que eliges.

## Si uno se desconecta

El otro mantiene su lugar y la forma en que lo sujetas. Cuando el primero vuelve, todo queda como estaba.
