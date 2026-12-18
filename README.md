# THE CODEX · S0

Primer ensayo de Rust y Bevy para PC ([D-013](docs/07-audit/decision-log.md#d-013), [entrega C](docs/06-production/team-plan.md)). La escena prueba que mundo e inspección comparten una sola caja. Todavía no incluye al protagonista ni al editor.

## Arranque desde una copia limpia

1. Instalá [rustup](https://rustup.rs/). En Windows elegí el entorno MSVC e instalá las herramientas de compilación de Visual Studio con **Desarrollo para el escritorio con C++** y el SDK de Windows. Reiniciá la terminal.
2. En Debian/Ubuntu, instalá `build-essential pkg-config libx11-dev libxkbcommon-dev libxkbcommon-x11-0 libxi6 libxrandr2 libxcursor1 libvulkan1 mesa-vulkan-drivers` con `sudo apt install`. Usá una sesión gráfica con X11 o XWayland y un controlador compatible con Vulkan.
3. Abrí una terminal en la carpeta que contiene `Cargo.lock`. La primera compilación necesita Internet y tarda varios minutos. Rustup usa Rust 1.93.1; Cargo toma Bevy 0.17.3 y las dependencias fijadas en el repositorio.

```sh
cargo fmt --all -- --check
cargo check --workspace --locked
cargo test --workspace --locked
cargo run --locked -p codex_game
```

Las pruebas automáticas no necesitan ventana. Para comprobar la entrada y el renderizado, Horacio y Arturo deben repetir el último comando en sus propias máquinas y comparar:

- Una ventana de 960 × 540 muestra una caja sobre una plataforma y puntos de luz que ascienden.
- Pulsá **Tab**. Las luces se detienen, la pista inferior desaparece y aparece, a la derecha, un panel de estilo terminal (fuente JetBrains Mono, barra verde `HACKER_MODE`) con las filas `id:` (`WOOD_BOX_001`), `material:` (`Madera`) y `dureza:` (`25`).
- Escribí algo: aparece en la línea `> texto_` del panel (**Backspace** borra; **Tab** no escribe ni cierra).
- Pulsá **Esc**. El panel se oculta, vuelve la pista y las luces siguen desde su posición anterior. **Esc** con el juego corriendo no hace nada. Cerrá la ventana para salir.
- Un rectángulo naranja es el jugador. Caminá con **A / D** o las flechas y saltá con **Espacio**, **W** o la flecha arriba. Podés subir al pedestal y a la caja.
- Saltá y pulsá **Tab** en el aire: el jugador queda quieto. Pulsá **Esc** y el salto continúa. Una tecla de salto pulsada durante la pausa no se arrastra al reanudar.

## Dónde trabajar

- [`codex_core`](crates/codex_core/src/lib.rs): `Inspectable` y `Simulation` son el contrato compartido. Acordar sus cambios entre ambos.
- [`codex_world`](crates/codex_world/src/lib.rs): Arturo crea los objetos y decide qué sistemas corren en `Simulation::Running`.
- [`codex_hack`](crates/codex_hack/src/lib.rs): Horacio lee el único objeto de esta prueba y controla la pausa mediante `HackMode` (abierto/cerrado, `Tab` abre y `Esc` cierra). El panel (`panel.rs`, `bevy_ui`) lee ese objeto en vivo; el panel captura el teclado en una línea de entrada (todavía no ejecuta el texto); la selección con el mouse queda para después.
- [`codex_game`](crates/codex_game/src/main.rs): montaje de los plugins, cámara y pruebas de integración. Mundo e inspección no se importan entre sí.

El arte y la resolución son provisionales. Ver [diseño del juego](docs/README.md) y [plan de prototipado](docs/06-production/prototype-roadmap.md).
