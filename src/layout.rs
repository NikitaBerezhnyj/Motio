use crate::track::{Track, WORLD, catmull_rom};
use eframe::egui::{Pos2, pos2};
use serde::{Deserialize, Serialize};

const WIDTH: f32 = 70.0;
/// Converted from github.com/bacinger/f1-circuits (MIT, see assets/f1-circuits.LICENSE.md).
const CIRCUITS: &str = include_str!("../assets/f1-circuits.json");
const MARGIN: f32 = 45.0;
const CONTROL_SPACING: f32 = 40.0;
const MIN_LENGTH: f32 = 800.0;
const MIN_EXTENT: f32 = 250.0;

/// A named track as it is stored: the control points its road is smoothed through.
#[derive(Clone, Serialize, Deserialize)]
pub struct Layout {
    pub name: String,
    points: Vec<[f32; 2]>,
}

impl Layout {
    pub fn build(&self) -> Track {
        Track::new(&self.controls(), WIDTH)
    }

    /// The smoothed centerline alone, cheap enough to draw a preview with.
    pub fn outline(&self) -> Vec<Pos2> {
        catmull_rom(&self.controls())
    }

    fn controls(&self) -> Vec<Pos2> {
        self.points.iter().map(|&[x, y]| pos2(x, y)).collect()
    }

    /// Turns a mouse stroke, in world coordinates, into a closed track. The first point
    /// becomes the start line and the drawing direction the racing direction.
    pub fn from_stroke(name: String, stroke: &[Pos2]) -> Option<Self> {
        let mut points = vec![keep_inside(*stroke.first()?)];
        let mut length = 0.0;
        for &target in stroke {
            let target = keep_inside(target);
            let mut last = *points.last().unwrap();
            while last.distance(target) >= CONTROL_SPACING {
                last += (target - last).normalized() * CONTROL_SPACING;
                points.push(last);
                length += CONTROL_SPACING;
            }
        }

        // People overshoot the start when closing a loop, which would leave a tiny knot.
        let start = points[0];
        let tail = points.len() / 2;
        let closing =
            (tail..points.len()).find(|&i| points[i].distance(start) < CONTROL_SPACING * 1.5);
        points.truncate(closing.unwrap_or(points.len()));
        while points.len() > 1 && points[points.len() - 1].distance(start) < CONTROL_SPACING {
            points.pop();
        }

        let extent = points.iter().fold(0.0_f32, |max, p| {
            max.max((p.x - start.x).abs()).max((p.y - start.y).abs())
        });
        (length >= MIN_LENGTH && extent >= MIN_EXTENT).then(|| Self {
            name,
            points: points.iter().map(|p| [p.x, p.y]).collect(),
        })
    }
}

fn keep_inside(p: Pos2) -> Pos2 {
    p.clamp(
        pos2(MARGIN, MARGIN),
        pos2(WORLD.x - MARGIN, WORLD.y - MARGIN),
    )
}

/// How many of `builtin()` are hand-made; the F1 circuits follow them.
pub const HAND_MADE: usize = 3;

pub fn builtin() -> Vec<Layout> {
    let layout = |name: &str, points: &[[f32; 2]]| Layout {
        name: name.to_owned(),
        points: points.to_vec(),
    };
    let mut tracks = vec![
        layout(
            "Serpent",
            &[
                [150.0, 150.0],
                [450.0, 100.0],
                [750.0, 140.0],
                [1050.0, 110.0],
                [1110.0, 280.0],
                [920.0, 350.0],
                [700.0, 290.0],
                [560.0, 400.0],
                [720.0, 510.0],
                [1060.0, 540.0],
                [1080.0, 710.0],
                [750.0, 740.0],
                [380.0, 690.0],
                [140.0, 620.0],
                [260.0, 430.0],
                [110.0, 300.0],
            ],
        ),
        layout(
            "Speedway",
            &[
                [200.0, 200.0],
                [600.0, 130.0],
                [1000.0, 200.0],
                [1100.0, 410.0],
                [1000.0, 620.0],
                [600.0, 690.0],
                [200.0, 620.0],
                [100.0, 410.0],
            ],
        ),
        layout(
            "Hairpins",
            &[
                [120.0, 120.0],
                [300.0, 120.0],
                [340.0, 420.0],
                [420.0, 500.0],
                [500.0, 420.0],
                [540.0, 140.0],
                [680.0, 110.0],
                [760.0, 200.0],
                [760.0, 420.0],
                [840.0, 500.0],
                [920.0, 420.0],
                [940.0, 140.0],
                [1080.0, 130.0],
                [1100.0, 400.0],
                [1090.0, 700.0],
                [800.0, 720.0],
                [600.0, 620.0],
                [400.0, 720.0],
                [140.0, 700.0],
                [100.0, 400.0],
            ],
        ),
    ];
    let mut circuits: Vec<Layout> = serde_json::from_str(CIRCUITS).expect("bundled circuits");
    circuits.sort_by(|a, b| a.name.cmp(&b.name));
    tracks.extend(circuits);
    tracks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn circle(radius: f32, turns: f32) -> Vec<Pos2> {
        (0..=(200.0 * turns) as usize)
            .map(|i| {
                let angle = i as f32 / 200.0 * std::f32::consts::TAU;
                pos2(600.0, 410.0) + radius * eframe::egui::Vec2::angled(angle)
            })
            .collect()
    }

    #[test]
    fn drawn_loop_becomes_a_road_even_when_overshot() {
        let layout = Layout::from_stroke("circle".into(), &circle(300.0, 1.1)).unwrap();
        let track = layout.build();
        let expected = std::f32::consts::TAU * 300.0;
        assert!(
            (track.length() - expected).abs() < 80.0,
            "{}",
            track.length()
        );
        assert!(track.clearance(track.start().0) > 30.0);
    }

    #[test]
    fn builtin_tracks_start_on_a_road_that_stays_wide() {
        for layout in builtin() {
            let track = layout.build();
            let (start, _) = track.start();
            assert!(track.clearance(start) > 12.0, "{}", layout.name);
            let narrowest = 2.0 * track.narrowest_half_width();
            assert!(narrowest >= 55.0, "{} narrows to {narrowest}", layout.name);
        }
    }

    #[test]
    fn scribbles_are_rejected() {
        assert!(Layout::from_stroke("small".into(), &circle(40.0, 1.0)).is_none());
        assert!(Layout::from_stroke("empty".into(), &[]).is_none());
    }
}
