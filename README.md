# Motio

2D F1-style cars that learn to drive: each one is steered by a small neural network, and an evolutionary algorithm keeps the best.

## Overview

A hundred cars start on the same track. Each sees five rays to the edge of the road plus its own speed, and a hand-written 6 → 8 → 2 network turns that into steering and gas/brake. A generation lasts up to 45 seconds and is scored by distance along the track. The four best survive unchanged, the rest are mutated children of tournament winners. Grip is limited, so tight corners require braking.

## Features

- Live training with distinctly coloured cars and the leader's sensor rays.
- Simulation speed from 1x to 50x, pause, and a best-per-generation graph.
- Progress is saved after every generation to `save/training.json` and resumed on the next launch.
- Three built-in tracks, plus your own: draw a loop with the mouse and it becomes a road, kept in `save/tracks.json`.
- Switching tracks keeps the trained networks, so you can see how well they cope somewhere new.

Planned, in order:

1. Champions: save the best car with a name and colour, then run chosen champions against each other in a time trial.
2. Real races: a starting grid, collisions, and sensors that see other cars, so drivers learn to avoid each other.
3. F1 circuit presets from [bacinger/f1-circuits](https://github.com/bacinger/f1-circuits) (GeoJSON, MIT, attribution required), names only, with camera zoom if large tracks need it.
4. Click a car to see its inputs and neurons.
5. A visual design pass.

Networks trained on twisty tracks tend to drive other tracks right away, while those trained on the fast oval have to relearn.

## Technologies Used

- Rust
- `eframe` / `egui` for the window and drawing, `egui_plot` for the graph
- `serde` / `serde_json` for saves
- No ML libraries: the network is tiny and its internals are meant to be visible

## Getting Started

To get started with Motio, follow these steps:

1. Install [Rust](https://rustup.rs).
2. Run `cargo run --release`.
3. Run `cargo test --release` to check that every built-in track can still be learned.

## Usage

Once the project is running, you can:

1. Raise the speed slider to train faster.
2. Pick a track, or draw one: hold the left button and trace a loop in one stroke (Escape cancels).
3. Press Space to pause.
4. Start training over with the button in the side panel.

## License & Community Guidelines

- [License](LICENSE) — project license.
- [Code of Conduct](CODE_OF_CONDUCT.md) — expected behavior for contributors.
- [Contributing Guide](CONTRIBUTING.md) — how to help the project.
- [Security Policy](SECURITY.md) — reporting security issues.
