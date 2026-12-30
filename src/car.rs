use crate::brain::{Brain, INPUTS};
use crate::layout;
use crate::track::Track;
use eframe::egui::{Pos2, Vec2};

pub const DT: f32 = 1.0 / 60.0;
pub const SENSOR_ANGLES: [f32; 5] = [-1.3, -0.6, 0.0, 0.6, 1.3];
pub const SENSOR_RANGE: f32 = 220.0;
const MAX_SPEED: f32 = 320.0;
const ACCELERATION: f32 = 220.0;
const BRAKING: f32 = 420.0;
const GRIP: f32 = 420.0;
const MIN_TURN_RADIUS: f32 = 15.0;
const BODY_RADIUS: f32 = 4.0;
const STALL_DISTANCE: f32 = 20.0;
const STALL_SECONDS: f32 = 3.0;

pub struct Car {
    pub position: Pos2,
    pub heading: f32,
    pub speed: f32,
    pub alive: bool,
    pub distance: f32,
    pub best_lap: Option<f32>,
    segment: usize,
    along: f32,
    age: f32,
    lap_started: f32,
    laps: u32,
    checkpoint: f32,
    stalled: f32,
}

impl Car {
    pub fn new(track: &Track) -> Self {
        let (position, heading) = track.start();
        Self {
            position,
            heading,
            speed: 0.0,
            alive: true,
            distance: 0.0,
            best_lap: None,
            segment: 0,
            along: 0.0,
            age: 0.0,
            lap_started: 0.0,
            laps: 0,
            checkpoint: 0.0,
            stalled: 0.0,
        }
    }

    pub fn laps(&self) -> u32 {
        self.laps
    }

    /// Seconds spent driving.
    pub fn age(&self) -> f32 {
        self.age
    }

    pub fn sensors(&self, track: &Track) -> [f32; 5] {
        SENSOR_ANGLES.map(|angle| {
            track.raycast(
                self.position,
                Vec2::angled(self.heading + angle),
                SENSOR_RANGE,
            )
        })
    }

    pub fn step(&mut self, track: &Track, brain: &Brain) {
        if !self.alive {
            return;
        }
        let mut inputs = [self.speed / MAX_SPEED; INPUTS];
        for (input, reading) in inputs.iter_mut().zip(self.sensors(track)) {
            // Distances are relative to road width, so what was learned on a wide track
            // still makes sense on a narrow one.
            *input = (reading * layout::WIDTH / track.width() / SENSOR_RANGE).min(1.0);
        }
        let [steering, pedal] = brain.think(inputs);

        let force = if pedal > 0.0 { ACCELERATION } else { BRAKING };
        self.speed = (self.speed + pedal * force * DT).clamp(0.0, MAX_SPEED);
        let turn_rate = (self.speed / MIN_TURN_RADIUS).min(GRIP / self.speed.max(1.0));
        self.heading += steering * turn_rate * DT;
        self.position += Vec2::angled(self.heading) * self.speed * DT;
        self.age += DT;

        self.alive = track.clearance(self.position) > BODY_RADIUS;
        if !self.alive {
            return;
        }
        self.advance(track);

        self.stalled += DT;
        if self.distance > self.checkpoint + STALL_DISTANCE {
            self.checkpoint = self.distance;
            self.stalled = 0.0;
        }
        self.alive = self.stalled < STALL_SECONDS;
    }

    fn advance(&mut self, track: &Track) {
        let length = track.length();
        let (segment, along) = track.locate(self.segment, self.position);
        let mut moved = along - self.along;
        if moved.abs() > length / 2.0 {
            moved -= length.copysign(moved);
        }
        self.segment = segment;
        self.along = along;
        self.distance += moved;

        if self.distance >= (self.laps + 1) as f32 * length {
            let lap = self.age - self.lap_started;
            self.best_lap = Some(self.best_lap.map_or(lap, |best| best.min(lap)));
            self.lap_started = self.age;
            self.laps += 1;
        }
    }
}
