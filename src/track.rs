use eframe::egui::{Pos2, Vec2, pos2};

pub const WORLD: Vec2 = Vec2::new(1200.0, 820.0);
pub const CELL: f32 = 2.0;
const SPACING: f32 = 8.0;
const SEARCH: isize = 10;

/// A closed road of constant width. Walls are defined by the distance to the centerline,
/// so any shape works, including tight hand-drawn corners where offset edges would fold.
pub struct Track {
    points: Vec<Pos2>,
    cumulative: Vec<f32>,
    grid: Vec<f32>,
    columns: usize,
}

impl Track {
    pub fn new(controls: &[Pos2], width: f32) -> Self {
        let points = resample(&catmull_rom(controls));
        let mut cumulative = vec![0.0];
        for i in 0..points.len() {
            let next = points[(i + 1) % points.len()];
            cumulative.push(cumulative[i] + points[i].distance(next));
        }
        let columns = (WORLD.x / CELL) as usize;
        let rows = (WORLD.y / CELL) as usize;
        let half = width / 2.0;
        let mut grid = vec![-half; columns * rows];
        for i in 0..points.len() {
            let (a, b) = (points[i], points[(i + 1) % points.len()]);
            let cell = |v: f32, limit: usize| ((v / CELL).max(0.0) as usize).min(limit - 1);
            for y in cell(a.y.min(b.y) - width, rows)..=cell(a.y.max(b.y) + width, rows) {
                for x in cell(a.x.min(b.x) - width, columns)..=cell(a.x.max(b.x) + width, columns) {
                    let center = pos2((x as f32 + 0.5) * CELL, (y as f32 + 0.5) * CELL);
                    let clearance = half - project(center, a, b).0;
                    let slot = &mut grid[y * columns + x];
                    *slot = slot.max(clearance);
                }
            }
        }
        Self {
            points,
            cumulative,
            grid,
            columns,
        }
    }

    pub fn default_circuit() -> Self {
        let controls = [
            (150.0, 150.0),
            (450.0, 100.0),
            (750.0, 140.0),
            (1050.0, 110.0),
            (1110.0, 280.0),
            (920.0, 350.0),
            (700.0, 290.0),
            (560.0, 400.0),
            (720.0, 510.0),
            (1060.0, 540.0),
            (1080.0, 710.0),
            (750.0, 740.0),
            (380.0, 690.0),
            (140.0, 620.0),
            (260.0, 430.0),
            (110.0, 300.0),
        ];
        Self::new(&controls.map(|(x, y)| pos2(x, y)), 70.0)
    }

    /// Distance to the nearest wall; negative outside the road.
    pub fn clearance(&self, p: Pos2) -> f32 {
        if p.x < 0.0 || p.y < 0.0 || p.x >= WORLD.x || p.y >= WORLD.y {
            return -1.0;
        }
        self.grid[(p.y / CELL) as usize * self.columns + (p.x / CELL) as usize]
    }

    pub fn raycast(&self, from: Pos2, direction: Vec2, range: f32) -> f32 {
        let mut travelled = 0.0;
        while travelled < range {
            let clearance = self.clearance(from + direction * travelled);
            if clearance < 1.0 {
                break;
            }
            travelled += clearance;
        }
        travelled.min(range)
    }

    pub fn start(&self) -> (Pos2, f32) {
        let direction = self.points[1] - self.points[0];
        (self.points[0], direction.angle())
    }

    pub fn length(&self) -> f32 {
        *self.cumulative.last().unwrap()
    }

    /// Finds the position along the lap, looking only near the previous segment so that
    /// neighbouring or crossing parts of the road cannot make progress jump.
    pub fn locate(&self, segment: usize, p: Pos2) -> (usize, f32) {
        let count = self.points.len() as isize;
        let mut best = (f32::MAX, segment, 0.0);
        for offset in -SEARCH..=SEARCH {
            let i = (segment as isize + offset).rem_euclid(count) as usize;
            let (distance, t) =
                project(p, self.points[i], self.points[(i + 1) % self.points.len()]);
            if distance < best.0 {
                let along = self.cumulative[i] + t * (self.cumulative[i + 1] - self.cumulative[i]);
                best = (distance, i, along);
            }
        }
        (best.1, best.2)
    }
}

fn project(p: Pos2, a: Pos2, b: Pos2) -> (f32, f32) {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_sq().max(f32::EPSILON)).clamp(0.0, 1.0);
    (p.distance(a + ab * t), t)
}

fn catmull_rom(controls: &[Pos2]) -> Vec<Pos2> {
    let n = controls.len();
    let mut out = Vec::new();
    for i in 0..n {
        let [p0, p1, p2, p3] = [n - 1, 0, 1, 2].map(|k| controls[(i + k) % n].to_vec2());
        for step in 0..32 {
            let t = step as f32 / 32.0;
            let v = (p1 * 2.0
                + (p2 - p0) * t
                + (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3) * t * t
                + (p1 * 3.0 - p0 - p2 * 3.0 + p3) * t * t * t)
                * 0.5;
            out.push(v.to_pos2());
        }
    }
    out
}

fn resample(path: &[Pos2]) -> Vec<Pos2> {
    let mut out = vec![path[0]];
    for i in 1..=path.len() {
        let target = path[i % path.len()];
        let mut last = *out.last().unwrap();
        while last.distance(target) >= SPACING {
            last += (target - last).normalized() * SPACING;
            out.push(last);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn road_is_inside_and_rays_stop_at_walls() {
        let track = Track::default_circuit();
        let (start, heading) = track.start();
        assert!(track.clearance(start) > 30.0);
        let side = Vec2::angled(heading + std::f32::consts::FRAC_PI_2);
        let wall = track.raycast(start, side, 200.0);
        assert!((30.0..40.0).contains(&wall), "{wall}");
    }
}
