# Lab 2: Conway’s Game of Life

Simulación interactiva del autómata celular de John Conway, construida en Rust sobre el framebuffer y el render loop del laboratorio anterior. Cada célula es exactamente un píxel lógico y `minifb` amplía la imagen con aspecto conservado.

## Reglas

En cada generación, todas las células se actualizan simultáneamente:

1. Una célula viva con menos de dos vecinas vivas muere.
2. Una célula viva con dos o tres vecinas sobrevive.
3. Una célula viva con más de tres vecinas muere.
4. Una célula muerta con exactamente tres vecinas nace.

El estado usa dos `Vec<bool>` contiguos: `current` se lee sin cambios mientras se llena `next`; al terminar se intercambian. Las orillas son toroidales: izquierda conecta con derecha y arriba con abajo mediante `rem_euclid`.

## Tecnologías y estructura

- Rust 2021.
- `minifb 0.26` para ventana, teclado y presentación del framebuffer.

```text
src/
├── main.rs          # ventana, entradas, temporizador y render loop
├── framebuffer.rs   # buffer RGB, point, get_color y clear
├── game_of_life.rs  # estado, reglas, doble buffer y pruebas
└── patterns.rs      # organismos en coordenadas relativas
docs/                # ubicación de la demostración
```

## Resolución y presentación

El framebuffer lógico mide **100 × 100** y la ventana inicial **800 × 800**. `update_with_buffer` presenta el buffer completo y `ScaleMode::AspectRatioStretch` mantiene la proporción al redimensionar la ventana. La ampliación 8× inicial conserva células nítidas; no se dibujan miles de rectángulos.

## Patrones

La composición inicial distribuye 30 instancias por todo el tablero, incluyendo:

- Block, Beehive, Boat, Blinker, Toad y Beacon.
- Pulsar y Pentadecathlon.
- Glider y light-weight spaceship (LWSS).
- Loaf, Tub, R-pentomino y Acorn.

Incluye vidas estáticas, osciladores, naves y methuselahs con espacio para evolucionar.

## Requisitos, compilación y ejecución

Instala una versión estable de [Rust](https://rustup.rs/). En Windows no se requieren bibliotecas del sistema adicionales. Luego, desde la raíz:

```bash
cargo build
cargo run
```

La primera ejecución descarga las dependencias declaradas en `Cargo.lock`.

## Controles

- `Espacio`: pausar/reanudar.
- `N`: una generación manual (solo en pausa).
- `R`: restaurar la composición inicial.
- `C`: limpiar el tablero y pausar.
- `↑` o `+`: aumentar velocidad.
- `↓` o `-`: reducir velocidad.
- `Escape`: cerrar.

El título muestra generación, población viva, estado e intervalo. El intervalo inicial es 120 ms y está limitado entre 30 y 1000 ms.

El render loop mide el tiempo transcurrido con `Instant` y lo acumula de forma independiente a los FPS. Solo ejecuta `step` cuando el acumulador alcanza el intervalo; luego limpia exclusivamente el framebuffer visual, dibuja el estado actual mediante `point` y lo presenta en la ventana.

## Pruebas

Las pruebas puras no abren una ventana y cubren nacimientos, supervivencia, muertes, las dos fases de Blinker, orillas toroidales, colocación segura, reset y clear. También verifican la estabilidad de los cinco still lifes, los períodos de los cinco osciladores, el movimiento de Glider/LWSS y la distribución y actividad prolongada de la composición inicial.

```bash
cargo fmt --check
cargo check
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo build
```

## Demostración

El GIF final debe guardarse en `docs/conway-game-of-life.gif`:

![Conway's Game of Life](docs/conway-game-of-life.gif)

Para grabarlo:

1. Inicia una captura de pantalla que incluya terminal y ventana.
2. Ejecuta `cargo build` y `cargo run`.
3. Muestra varias generaciones automáticas.
4. Pulsa `Espacio`, luego `N` para avanzar manualmente.
5. Pulsa `R` y después `Espacio` para reanudar.
6. Detén la captura, recórtala y expórtala a la ruta indicada.

El GIF incluido muestra una ejecución real y la evolución de varias generaciones. Para completar la entrega, recuerda subir también este archivo al servidor de Discord.
