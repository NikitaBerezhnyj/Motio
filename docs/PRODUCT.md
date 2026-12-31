# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

People who want to watch small neural networks learn to drive and to experiment with tracks: switch or draw a track, watch training, and check whether the cars have learned it.

## Product Purpose

A 2D F1-style simulation where evolution trains tiny networks to steer. Success is that the viewer can see the learning happen, tell at a glance whether it worked, and try the next experiment without instructions.

## Positioning

The network is hand-written and small enough that its inputs and neurons can be shown live for any car.

## Operating Context

One person at a desktop, leaving training running and coming back to it, raising the simulation speed, comparing saved champions over three laps.

## Capabilities and Constraints

- Native desktop app in Rust with `eframe`/`egui`. The platform field has no desktop value; `web` is the closest design language.
- Interface language is English.
- Three screens: training, tracks, races. A panel shows the selected car's inputs and neurons.
- Three hand-made tracks, 40 F1 circuits, and user-drawn loops.
- Training results (history, best lap) are kept only for the current track.

## Brand Commitments

Name: Motio. Not affiliated with Formula 1.

## Product Principles

- Learning is the content: the track and the progress come before controls.
- Show only what the simulation really knows.
- Destructive actions are confirmed and kept away from everyday ones.
