use crate::brain::Brain;
use crate::car::Car;
use crate::track::Track;
use serde::{Deserialize, Serialize};

pub const LAPS: u32 = 3;

/// A saved driver: a frozen copy of one network.
#[derive(Clone, Serialize, Deserialize)]
pub struct Champion {
    pub id: u32,
    pub name: String,
    pub trained_on: String,
    pub brain: Brain,
}

pub struct Entry {
    pub driver: Champion,
    pub car: Car,
}

impl Entry {
    pub fn finished(&self) -> bool {
        self.car.laps() >= LAPS
    }
}

/// Champions drive the same track at once but pass through each other.
pub struct TimeTrial {
    pub track: Track,
    pub entries: Vec<Entry>,
}

impl TimeTrial {
    pub fn new(track: Track, drivers: Vec<Champion>) -> Self {
        let entries = drivers
            .into_iter()
            .map(|driver| Entry {
                driver,
                car: Car::new(&track),
            })
            .collect();
        Self { track, entries }
    }

    pub fn step(&mut self) {
        for entry in &mut self.entries {
            if !entry.finished() {
                entry.car.step(&self.track, &entry.driver.brain);
            }
        }
    }

    pub fn over(&self) -> bool {
        self.entries.iter().all(|e| e.finished() || !e.car.alive)
    }

    /// Entry indices, winner first: finishers by total time, the rest by distance.
    pub fn standings(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.entries.len()).collect();
        order.sort_by(|&a, &b| {
            let (a, b) = (&self.entries[a], &self.entries[b]);
            match (a.finished(), b.finished()) {
                (true, true) => a.car.age().total_cmp(&b.car.age()),
                (false, false) => b.car.distance.total_cmp(&a.car.distance),
                (first, second) => second.cmp(&first),
            }
        });
        order
    }

    pub fn restart(&mut self) {
        for entry in &mut self.entries {
            entry.car = Car::new(&self.track);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout;
    use crate::trainer::Trainer;

    #[test]
    fn a_trained_champion_beats_an_untrained_one() {
        let layout = &layout::builtin()[0];
        let mut trainer = Trainer::new(layout, 1);
        assert!(trainer.champion().is_none());
        while trainer.generation() <= 20 {
            trainer.step();
        }
        let champion = |id, brain| Champion {
            id,
            name: String::new(),
            trained_on: String::new(),
            brain,
        };
        let novice = Brain::random(&mut fastrand::Rng::with_seed(3));
        let drivers = vec![
            champion(1, novice),
            champion(2, trainer.champion().unwrap()),
        ];
        let mut trial = TimeTrial::new(layout.build(), drivers);
        for _ in 0..300 * 60 {
            trial.step();
        }
        assert!(trial.over());
        assert_eq!(trial.standings(), [1, 0]);
        assert!(trial.entries[1].finished());
    }
}
