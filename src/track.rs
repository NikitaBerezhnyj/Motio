use eframe::egui::{Pos2, Vec2, pos2};

pub const WORLD: Vec2 = Vec2::new(1200.0, 820.0);
pub const CELL: f32 = 2.0;
const SPACING: f32 = 8.0;
const SEARCH: isize = 10;
/// Sections this far apart along the lap count as separate roads.
const SEPARATE: f32 = 165.0;
const MIN_HALF_WIDTH: f32 = 18.0;

/// A closed road, narrowed only where another part of it passes close by. Walls are defined by the distance to the centerline,
/// so any shape works, including tight hand-drawn corners where offset edges would fold.
pub struct Track {
    points: Vec<Pos2>,
    cumulative: Vec<f32>,
    grid: Vec<f32>,
    half_widths: Vec<f32>,
    size: Vec2,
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
        let half_widths = half_widths(&points, &cumulative, width / 2.0);
        let far = points.iter().fold(Pos2::ZERO, |far, p| far.max(*p));
        let size = WORLD.max(far.to_vec2() + Vec2::splat(width));
        let columns = (size.x / CELL) as usize;
        let rows = (size.y / CELL) as usize;
        let mut grid = vec![-width; columns * rows];
        for i in 0..points.len() {
            let next = (i + 1) % points.len();
            let (a, b) = (points[i], points[next]);
            let cell = |v: f32, limit: usize| ((v / CELL).max(0.0) as usize).min(limit - 1);
            for y in cell(a.y.min(b.y) - width, rows)..=cell(a.y.max(b.y) + width, rows) {
                for x in cell(a.x.min(b.x) - width, columns)..=cell(a.x.max(b.x) + width, columns) {
                    let center = pos2((x as f32 + 0.5) * CELL, (y as f32 + 0.5) * CELL);
                    let (distance, t) = project(center, a, b);
                    let half = half_widths[i] + t * (half_widths[next] - half_widths[i]);
                    let slot = &mut grid[y * columns + x];
                    *slot = slot.max(half - distance);
                }
            }
        }
        Self {
            points,
            cumulative,
            grid,
            half_widths,
            size,
            columns,
        }
    }

    pub fn size(&self) -> Vec2 {
        self.size
    }

    /// Distance to the nearest wall; negative outside the road.
    pub fn clearance(&self, p: Pos2) -> f32 {
        let (x, y) = ((p.x / CELL).floor(), (p.y / CELL).floor());
        let rows = self.grid.len() / self.columns;
        if x < 0.0 || y < 0.0 || x >= self.columns as f32 || y >= rows as f32 {
            return -1.0;
        }
        self.grid[y as usize * self.columns + x as usize]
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

    #[cfg(test)]
    pub fn narrowest_half_width(&self) -> f32 {
        self.half_widths.iter().copied().fold(f32::MAX, f32::min)
    }

    /// Position along the lap of the centerline point nearest to `p`, searched everywhere.
    pub fn along(&self, p: Pos2) -> f32 {
        let distance = |i: &usize| self.points[*i].distance_sq(p);
        let nearest = (0..self.points.len()).min_by(|a, b| distance(a).total_cmp(&distance(b)));
        let i = nearest.unwrap_or(0);
        let next = self.points[(i + 1) % self.points.len()];
        let direction = (next - self.points[i]).normalized();
        self.cumulative[i] + (p - self.points[i]).dot(direction)
    }

    pub fn start_half_width(&self) -> f32 {
        self.half_widths[0]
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

/// Keeps a wall between sections that run close to each other.
fn half_widths(points: &[Pos2], cumulative: &[f32], full: f32) -> Vec<f32> {
    let length = cumulative[points.len()];
    let apart = |i: usize, j: usize| {
        let along = (cumulative[i] - cumulative[j]).abs();
        along.min(length - along)
    };
    let crossings = crossings(points, apart);
    let tight: Vec<f32> = (0..points.len())
        .map(|i| {
            if crossings.iter().any(|&c| apart(i, c) <= SEPARATE) {
                return full;
            }
            let gap = (0..points.len())
                .filter(|&j| apart(i, j) > SEPARATE)
                .map(|j| points[i].distance(points[j]))
                .fold(f32::MAX, f32::min);
            (gap / 2.0 - 2.0).max(MIN_HALF_WIDTH).min(full)
        })
        .collect();
    let n = tight.len();
    (0..n)
        .map(|i| (0..9).map(|k| tight[(i + n + k - 4) % n]).sum::<f32>() / 9.0)
        .collect()
}

/// Points where the road runs over itself on purpose, so there is nothing to keep apart.
fn crossings(points: &[Pos2], apart: impl Fn(usize, usize) -> f32) -> Vec<usize> {
    let n = points.len();
    let side = |a: Pos2, b: Pos2, p: Pos2| (b - a).x * (p - a).y - (b - a).y * (p - a).x;
    let mut found = Vec::new();
    for i in 0..n {
        let (a, b) = (points[i], points[(i + 1) % n]);
        for j in i + 1..n {
            let (c, d) = (points[j], points[(j + 1) % n]);
            if a.distance_sq(c) < 1024.0
                && apart(i, j) > SEPARATE
                && side(a, b, c) * side(a, b, d) < 0.0
                && side(c, d, a) * side(c, d, b) < 0.0
            {
                found.extend([i, j]);
            }
        }
    }
    found
}

fn project(p: Pos2, a: Pos2, b: Pos2) -> (f32, f32) {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_sq().max(f32::EPSILON)).clamp(0.0, 1.0);
    (p.distance(a + ab * t), t)
}

pub fn catmull_rom(controls: &[Pos2]) -> Vec<Pos2> {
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
        let track = crate::layout::builtin()[0].build();
        let (start, heading) = track.start();
        assert!(track.clearance(start) > 30.0);
        let side = Vec2::angled(heading + std::f32::consts::FRAC_PI_2);
        let wall = track.raycast(start, side, 200.0);
        assert!((30.0..40.0).contains(&wall), "{wall}");
    }
}
