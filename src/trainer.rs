use crate::brain::Brain;
use crate::car::{Car, DT};
use crate::track::Track;
use fastrand::Rng;
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

pub const POPULATION: usize = 100;
const ELITES: usize = 4;
const TOURNAMENT: usize = 5;
/// Fitness is distance covered in this time, so faster drivers win once they all finish laps.
const GENERATION_SECONDS: f32 = 45.0;

/// Everything worth keeping between launches.
#[derive(Serialize, Deserialize)]
struct Progress {
    brains: Vec<Brain>,
    history: Vec<f32>,
    best_lap: Option<f32>,
}

pub struct Trainer {
    pub track: Track,
    pub cars: Vec<Car>,
    progress: Progress,
    elapsed: f32,
    rng: Rng,
}

impl Trainer {
    pub fn new(track: Track, seed: u64) -> Self {
        let mut rng = Rng::with_seed(seed);
        let brains = (0..POPULATION).map(|_| Brain::random(&mut rng)).collect();
        let cars = (0..POPULATION).map(|_| Car::new(&track)).collect();
        let progress = Progress {
            brains,
            history: Vec::new(),
            best_lap: None,
        };
        Self {
            track,
            cars,
            progress,
            elapsed: 0.0,
            rng,
        }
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
        let finished = self.elapsed >= GENERATION_SECONDS || self.alive() == 0;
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
        self.cars = (0..POPULATION).map(|_| Car::new(&self.track)).collect();
        self.elapsed = 0.0;
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let temporary = path.with_extension("tmp");
        fs::write(&temporary, serde_json::to_vec(&self.progress)?)?;
        fs::rename(temporary, path)
    }

    /// Restores saved progress; the interrupted generation restarts from the start line.
    pub fn load(&mut self, path: &Path) -> io::Result<()> {
        let progress: Progress = serde_json::from_slice(&fs::read(path)?)?;
        if progress.brains.len() != POPULATION || !progress.brains.iter().all(Brain::is_valid) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "incompatible save",
            ));
        }
        self.progress = progress;
        self.cars = (0..POPULATION).map(|_| Car::new(&self.track)).collect();
        self.elapsed = 0.0;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learns_to_finish_a_lap_and_survives_a_restart() {
        let mut trainer = Trainer::new(Track::default_circuit(), 1);
        while trainer.best_lap().is_none() && trainer.generation() <= 60 {
            trainer.step();
        }
        println!(
            "generation {}, history {:?}",
            trainer.generation(),
            trainer.history()
        );
        assert!(trainer.best_lap().is_some());

        let path = std::env::temp_dir().join("motio-test/training.json");
        trainer.save(&path).unwrap();
        let mut restored = Trainer::new(Track::default_circuit(), 2);
        restored.load(&path).unwrap();
        assert_eq!(restored.generation(), trainer.generation());
        assert_eq!(restored.best_lap(), trainer.best_lap());
    }
}
