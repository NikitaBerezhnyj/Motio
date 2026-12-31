# Motio

<p align="center">
    <img src="assets/icon/icon.svg" alt="Motio icon" width="25%">
</p>

2D F1-style cars that learn to drive. Each one is steered by a small neural network, and an evolutionary algorithm keeps the best.

## Overview

A hundred cars start on the same track. Each sees five rays to the edge of the road plus its own speed, and a hand-written 6 → 8 → 2 network turns that into steering and gas or brake. A generation lasts 45 seconds or more, depending on track length, and is scored by distance along the track. The four best survive unchanged and the rest are mutated children of tournament winners. Grip is limited, so tight corners require braking.

## Features

- Three screens: Training, Tracks and Races.
- Training answers whether the cars have learned the track: the fastest lap, or how far they got, with a chart of every generation.
- The network of the leader, or of any car you click, is drawn live with its inputs, neurons and outputs.
- Simulation speed from 1x to 50x, pause, sensor rays, and a camera that zooms, pans and follows.
- Three practice tracks, all 40 circuits from the F1 dataset at one common scale, and tracks you draw with the mouse. Circuit sections that run closer than the road is wide are moved apart, so shapes are adapted rather than exact.
- Switching tracks keeps the trained networks, so you can see how well they cope somewhere new.
- Champions: save the best driver of a generation, rename it, and race the ones you choose over three laps.
- Progress is saved after every generation and resumed on the next launch.

Planned: real races with a starting grid, collisions, and sensors that see other cars, so drivers learn to avoid each other.

## Technologies Used

- Rust
- `eframe` and `egui` for the window and drawing, `egui_plot` for the chart
- `serde` and `serde_json` for saves
- No ML libraries: the network is tiny and its internals are meant to be visible
- [Rubik](https://github.com/googlefonts/rubik) typeface, SIL Open Font License ([license](assets/Rubik.LICENSE.txt))
- Circuit shapes from [bacinger/f1-circuits](https://github.com/bacinger/f1-circuits), MIT ([license](assets/f1-circuits.LICENSE.md)). This project is not affiliated with Formula 1.

## Getting Started

To get started with Motio development, follow these steps:

1. Install the stable toolchain with [Rust](https://rustup.rs) 1.96 or newer.
2. Clone the repository and enter its folder. If you plan to send changes back, fork it on GitHub first and clone your fork.

   ```sh
   git clone https://github.com/NikitaBerezhnyj/Motio.git
   cd Motio
   ```

3. Run `cargo run`. The dev profile is fully optimised, so training runs at a usable speed.
4. Before opening a pull request, run the checks the release workflow runs:

   ```sh
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

Where to look in `src/`:

| Files | What is in them |
|---|---|
| `brain.rs`, `car.rs`, `trainer.rs` | the network, driving physics and sensors, evolution |
| `track.rs`, `layout.rs` | road geometry, the built-in tracks and circuits |
| `race.rs` | champion time trials |
| `main.rs`, `training.rs`, `tracks.rs`, `races.rs` | app state and the three screens |
| `view.rs`, `brain_view.rs`, `theme.rs` | the track view, the network drawing, colors and fonts |
| `storage.rs` | saving and loading JSON |

The interface design is described in [docs/DESIGN.md](docs/DESIGN.md), the product in [docs/PRODUCT.md](docs/PRODUCT.md).

## Usage

Download a build for Windows or Linux from the [Releases](../../releases) page, or run it from source with `cargo run`. Progress is kept in a `save` folder in the directory the app is started from.

Once the project is running, you can:

1. On the Training screen, raise the speed slider to train faster, or press Space to pause.
2. Click a car to see its network, and turn on **Follow** to keep the camera on it.
3. On the Tracks screen, pick a track and press **Train here**, or press **Draw a track** and trace a loop in one stroke (Escape cancels).
4. Press **Save champion** once a generation has finished, then tick champions on the Races screen and start a time trial.
5. Press **Restart training** under the side cards to start over.

## License & Community Guidelines

- [License](LICENSE) — project license.
- [Code of Conduct](CODE_OF_CONDUCT.md) — expected behavior for contributors.
- [Contributing Guide](CONTRIBUTING.md) — how to help the project.
- [Security Policy](SECURITY.md) — reporting security issues.
