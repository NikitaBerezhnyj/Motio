# Motio

2D F1-style cars that learn to drive: each one is steered by a small neural network, and an evolutionary algorithm keeps the best.

## Overview

A hundred cars start on the same track. Each sees five rays to the edge of the road plus its own speed, and a hand-written 6 → 8 → 2 network turns that into steering and gas/brake. A generation lasts 45 seconds or more, depending on track length, and is scored by distance along the track. The four best survive unchanged, the rest are mutated children of tournament winners. Grip is limited, so tight corners require braking.

## Features

- Three screens: training, tracks (a gallery with previews) and races.
- Live training with distinctly coloured cars and the watched car's sensor rays.
- Click any car to see its inputs, neurons and outputs as it drives.
- Simulation speed from 1x to 50x, pause, and a best-per-generation graph.
- Progress is saved after every generation to `save/training.json` and resumed on the next launch.
- Three built-in tracks, plus your own: draw a loop with the mouse and it becomes a road, kept in `save/tracks.json`.
- Switching tracks keeps the trained networks, so you can see how well they cope somewhere new.
- All 40 circuits from the F1 dataset, at one common scale. Sections that run closer than the road is wide are moved apart, so shapes are adapted rather than exact.
- Camera: zoom with the wheel, drag to pan, or follow the leader.
- Champions: save the best driver of the last generation, name it, and race chosen champions over three laps, passing through each other.

Planned, in order:

1. Real races: a starting grid, collisions, and sensors that see other cars, so drivers learn to avoid each other.

Switching tracks during training is cheap: a population trained elsewhere usually laps a new circuit within a few generations. A single champion has no such margin and can crash on a track it has never seen.

## Technologies Used

- Rust
- `eframe` / `egui` for the window and drawing, `egui_plot` for the graph
- `serde` / `serde_json` for saves
- No ML libraries: the network is tiny and its internals are meant to be visible
- [Rubik](https://github.com/googlefonts/rubik) typeface, SIL Open Font License ([licence](assets/Rubik.LICENSE.txt))
- Circuit shapes from [bacinger/f1-circuits](https://github.com/bacinger/f1-circuits), MIT ([licence](assets/f1-circuits.LICENSE.md)). This project is not affiliated with Formula 1.

## Getting Started

To get started with Motio, follow these steps:

1. Install [Rust](https://rustup.rs).
2. Run `cargo run --release`.
3. Run `cargo test --release` to check that training still works.

## Usage

Once the project is running, you can:

1. On the training screen, raise the speed slider to train faster; press Space to pause.
2. Click a car to see its network, or follow it with the camera.
3. On the tracks screen, pick a track and press **Train here**, or draw one: hold the left button and trace a loop in one stroke (Escape cancels).
4. Save champions after a generation finishes, then tick some on the races screen and start a time trial.
5. Start training over with the button under the side cards.

## License & Community Guidelines

- [License](LICENSE) — project license.
- [Code of Conduct](CODE_OF_CONDUCT.md) — expected behavior for contributors.
- [Contributing Guide](CONTRIBUTING.md) — how to help the project.
- [Security Policy](SECURITY.md) — reporting security issues.
