use crate::brain::Brain;
use crate::car::{Car, DT};
use crate::layout::{self, Layout};
use crate::storage;
use crate::track::Track;
use fastrand::Rng;
use serde::{Deserialize, Serialize};
use std::{io, path::Path};

pub const POPULATION: usize = 100;
const ELITES: usize = 4;
const TOURNAMENT: usize = 5;
/// Fitness is distance covered within a generation, so faster drivers win once they all
/// finish laps. Long tracks get more time so that a lap fits.
const MIN_GENERATION_SECONDS: f32 = 45.0;
const SLOWEST_AVERAGE_SPEED: f32 = 80.0;

/// Everything worth keeping between launches.
#[derive(Serialize, Deserialize)]
struct Progress {
    brains: Vec<Brain>,
    history: Vec<f32>,
    best_lap: Option<f32>,
    /// Name of the track the history and best lap belong to.
    #[serde(default = "first_track")]
    track: String,
    /// Its length then, to notice that a track of the same name has changed.
    #[serde(default)]
    length: f32,
}

fn first_track() -> String {
    layout::builtin().swap_remove(0).name
}

pub struct Trainer {
    pub track: Track,
    pub cars: Vec<Car>,
    progress: Progress,
    elapsed: f32,
    rng: Rng,
}

impl Trainer {
    pub fn new(layout: &Layout, seed: u64) -> Self {
        let track = layout.build();
        let mut rng = Rng::with_seed(seed);
        let brains = (0..POPULATION).map(|_| Brain::random(&mut rng)).collect();
        let cars = (0..POPULATION).map(|_| Car::new(&track)).collect();
        let progress = Progress {
            brains,
            history: Vec::new(),
            best_lap: None,
            track: layout.name.clone(),
            length: track.length(),
        };
        Self {
            track,
            cars,
            progress,
            elapsed: 0.0,
            rng,
        }
    }

    /// Moves the same brains to another track. Results are per track, so they reset
    /// unless this is the track they were earned on.
    pub fn set_track(&mut self, layout: &Layout) {
        self.track = layout.build();
        let length = self.track.length();
        if self.progress.track != layout.name || (self.progress.length - length).abs() > 1.0 {
            self.progress.track = layout.name.clone();
            self.progress.length = length;
            self.progress.history.clear();
            self.progress.best_lap = None;
        }
        self.restart();
    }

    pub fn track_name(&self) -> &str {
        &self.progress.track
    }

    fn restart(&mut self) {
        self.cars = (0..POPULATION).map(|_| Car::new(&self.track)).collect();
        self.elapsed = 0.0;
    }

    pub fn generation(&self) -> usize {
        self.progress.history.len() + 1
    }

    /// Best distance of every finished generation, in laps.
    pub fn history(&self) -> &[f32] {
        &self.progress.history
    }

    pub fn best_lap(&self) -> Option<f32> {
        self.progress.best_lap
    }

    /// The winner of the last finished generation on this track.
    pub fn champion(&self) -> Option<Brain> {
        (!self.progress.history.is_empty()).then(|| self.progress.brains[0].clone())
    }

    pub fn brain(&self, car: usize) -> &Brain {
        &self.progress.brains[car]
    }

    pub fn alive(&self) -> usize {
        self.cars.iter().filter(|car| car.alive).count()
    }

    pub fn leader(&self) -> usize {
        let score = |i: &usize| (self.cars[*i].alive, self.cars[*i].distance);
        (0..self.cars.len())
            .max_by(|a, b| {
                score(a)
                    .partial_cmp(&score(b))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(0)
    }

    /// Advances one tick and returns true when it closed a generation.
    pub fn step(&mut self) -> bool {
        for (car, brain) in self.cars.iter_mut().zip(&self.progress.brains) {
            car.step(&self.track, brain);
            if let Some(lap) = car.best_lap {
                let best = self.progress.best_lap.map_or(lap, |best| best.min(lap));
                self.progress.best_lap = Some(best);
            }
        }
        self.elapsed += DT;
        let limit = (self.track.length() / SLOWEST_AVERAGE_SPEED).max(MIN_GENERATION_SECONDS);
        let finished = self.elapsed >= limit || self.alive() == 0;
        if finished {
            self.evolve();
        }
        finished
    }

    fn evolve(&mut self) {
        let mut ranked: Vec<usize> = (0..POPULATION).collect();
        ranked.sort_by(|&a, &b| self.cars[b].distance.total_cmp(&self.cars[a].distance));
        self.progress
            .history
            .push(self.cars[ranked[0]].distance / self.track.length());

        let parents = &self.progress.brains;
        let mut next: Vec<Brain> = ranked[..ELITES]
            .iter()
            .map(|&i| parents[i].clone())
            .collect();
        while next.len() < POPULATION {
            let mut pick = || {
                let rank = (0..TOURNAMENT).map(|_| self.rng.usize(..POPULATION)).min();
                ranked[rank.unwrap_or(0)]
            };
            let (a, b) = (pick(), pick());
            next.push(Brain::child(&parents[a], &parents[b], &mut self.rng));
        }
        self.progress.brains = next;
        self.restart();
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        storage::write(path, &self.progress)
    }

    /// Restores saved progress. Call `set_track` with the layout named by `track_name` next.
    pub fn load(&mut self, path: &Path) -> io::Result<()> {
        let progress: Progress = storage::read(path)?;
        if progress.brains.len() != POPULATION || !progress.brains.iter().all(Brain::is_valid) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "incompatible save",
            ));
        }
        self.progress = progress;
        self.restart();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Some circuits are hard enough that a single unlucky population never gets round.
    fn learn_a_lap(layout: &Layout) -> Trainer {
        for seed in 1..=4 {
            let mut trainer = Trainer::new(layout, seed);
            while trainer.best_lap().is_none() && trainer.generation() <= 200 {
                trainer.step();
            }
            if trainer.best_lap().is_some() {
                let generation = trainer.generation();
                println!(
                    "{}: lap by generation {generation}, seed {seed}",
                    layout.name
                );
                return trainer;
            }
        }
        panic!("{} cannot be learned", layout.name);
    }

    #[test]
    fn tracks_can_be_learned() {
        let builtin = layout::builtin();
        let circuits = ["Monza", "Monaco"];
        let circuits = builtin
            .iter()
            .filter(|l| circuits.contains(&l.name.as_str()));
        for layout in builtin[..layout::HAND_MADE].iter().chain(circuits) {
            learn_a_lap(layout);
        }
    }

    #[test]
    fn progress_survives_a_restart_and_brains_survive_a_new_track() {
        let layouts = layout::builtin();
        let trainer = learn_a_lap(&layouts[0]);

        let path = std::env::temp_dir().join("motio-test/training.json");
        trainer.save(&path).unwrap();
        let mut restored = Trainer::new(&layouts[1], 2);
        restored.load(&path).unwrap();
        restored.set_track(&layouts[0]);
        assert_eq!(restored.generation(), trainer.generation());
        assert_eq!(restored.best_lap(), trainer.best_lap());

        restored.set_track(&layouts[1]);
        assert_eq!(restored.generation(), 1);
        assert_eq!(restored.best_lap(), None);
    }
}
