mod brain;
mod car;
mod layout;
mod panel;
mod race;
mod storage;
mod track;
mod trainer;
mod view;

use car::DT;
use eframe::egui;
use layout::Layout;
use race::{Champion, TimeTrial};
use std::{collections::BTreeSet, io, path::Path};
use trainer::Trainer;

const SAVE_PATH: &str = "save/training.json";
const TRACKS_PATH: &str = "save/tracks.json";
const CHAMPIONS_PATH: &str = "save/champions.json";

struct App {
    trainer: Trainer,
    builtin: Vec<Layout>,
    custom: Vec<Layout>,
    /// The mouse stroke while a new track is being drawn.
    drawing: Option<Vec<egui::Pos2>>,
    champions: Vec<Champion>,
    entrants: BTreeSet<u32>,
    /// The running time trial and the name of its track; training waits meanwhile.
    trial: Option<(String, TimeTrial)>,
    track_texture: Option<egui::TextureHandle>,
    camera: view::Camera,
    speed: u32,
    paused: bool,
    show_sensors: bool,
    pending_ticks: f32,
    status: String,
}

impl App {
    fn new() -> Self {
        let builtin = layout::builtin();
        let mut status = String::new();
        let custom = load_list(TRACKS_PATH, &mut status);
        let champions = load_list(CHAMPIONS_PATH, &mut status);
        let mut trainer = Trainer::new(&builtin[0], fastrand::u64(..));
        let path = Path::new(SAVE_PATH);
        let restored = match trainer.load(path) {
            Ok(()) => true,
            Err(error) => {
                if error.kind() != io::ErrorKind::NotFound {
                    status = storage::set_aside(path, error);
                }
                false
            }
        };
        let mut app = Self {
            trainer,
            builtin,
            custom,
            drawing: None,
            champions,
            entrants: BTreeSet::new(),
            trial: None,
            track_texture: None,
            camera: view::Camera::default(),
            speed: 1,
            paused: false,
            show_sensors: true,
            pending_ticks: 0.0,
            status,
        };
        let layout = app.layout(app.trainer.track_name());
        app.trainer.set_track(&layout);
        if restored {
            app.status = format!("Продовжуємо з покоління {}", app.trainer.generation());
        }
        app
    }

    fn layouts(&self) -> impl Iterator<Item = &Layout> {
        self.builtin.iter().chain(&self.custom)
    }

    fn layout(&self, name: &str) -> Layout {
        let found = self.layouts().find(|l| l.name == name);
        found.unwrap_or(&self.builtin[0]).clone()
    }

    fn select(&mut self, layout: &Layout) {
        self.trainer.set_track(layout);
        self.reset_view();
        self.status = String::new();
        self.save();
    }

    fn save(&mut self) {
        if let Err(error) = self.trainer.save(Path::new(SAVE_PATH)) {
            self.status = format!("Не вдалося зберегти: {error}");
        }
    }

    fn save_tracks(&mut self) {
        if let Err(error) = storage::write(Path::new(TRACKS_PATH), &self.custom) {
            self.status = format!("Не вдалося зберегти траси: {error}");
        }
    }

    fn save_champions(&mut self) {
        if let Err(error) = storage::write(Path::new(CHAMPIONS_PATH), &self.champions) {
            self.status = format!("Не вдалося зберегти чемпіонів: {error}");
        }
    }

    fn crown_champion(&mut self) {
        let Some(brain) = self.trainer.champion() else {
            return;
        };
        let id = self.champions.iter().map(|c| c.id).max().unwrap_or(0) + 1;
        self.champions.push(Champion {
            id,
            name: format!("Чемпіон {id}"),
            trained_on: self.trainer.track_name().to_owned(),
            brain,
        });
        self.entrants.insert(id);
        self.save_champions();
    }

    fn start_trial(&mut self, layout: &Layout) {
        let drivers = self
            .champions
            .iter()
            .filter(|c| self.entrants.contains(&c.id))
            .cloned()
            .collect();
        let trial = TimeTrial::new(layout.build(), drivers);
        self.trial = Some((layout.name.clone(), trial));
        self.reset_view();
        self.pending_ticks = 0.0;
    }

    fn stop_trial(&mut self) {
        self.trial = None;
        self.reset_view();
    }

    fn reset_view(&mut self) {
        self.track_texture = None;
        self.camera.new_track();
    }

    fn finish_drawing(&mut self, stroke: &[egui::Pos2]) {
        let name = (1..)
            .map(|n| format!("Моя траса {n}"))
            .find(|name| self.layouts().all(|l| &l.name != name))
            .unwrap_or_default();
        let Some(layout) = Layout::from_stroke(name, stroke) else {
            self.status = "Замала траса, намалюй більшу".to_owned();
            return;
        };
        self.drawing = None;
        self.custom.push(layout.clone());
        self.select(&layout);
        self.save_tracks();
    }

    fn simulate(&mut self, seconds: f32) {
        self.pending_ticks += seconds.min(0.05) / DT * self.speed as f32;
        while self.pending_ticks >= 1.0 {
            self.pending_ticks -= 1.0;
            if let Some((_, trial)) = &mut self.trial {
                trial.step();
            } else if self.trainer.step() {
                self.save();
            }
        }
    }

    fn world(&mut self, ui: &mut egui::Ui) {
        if let Some(stroke) = &mut self.drawing {
            if view::sketch(ui, stroke) {
                let stroke = std::mem::take(stroke);
                self.finish_drawing(&stroke);
            }
            return;
        }
        let track = match &self.trial {
            Some((_, trial)) => &trial.track,
            None => &self.trainer.track,
        };
        let texture = self
            .track_texture
            .get_or_insert_with(|| view::track_texture(ui.ctx(), track));
        let (racers, focus): (Vec<view::Racer>, usize) = match &self.trial {
            Some((_, trial)) => {
                let racers = trial.entries.iter().map(|entry| view::Racer {
                    car: &entry.car,
                    color: view::color(entry.driver.id as usize),
                    name: Some(&entry.driver.name),
                });
                let first = trial.standings().first().copied().unwrap_or(0);
                (racers.collect(), first)
            }
            None => {
                let racers = self.trainer.cars.iter().enumerate();
                let racers = racers.map(|(index, car)| view::Racer {
                    car,
                    color: view::color(index),
                    name: None,
                });
                (racers.collect(), self.trainer.leader())
            }
        };
        view::draw(
            ui,
            texture,
            track,
            &racers,
            focus,
            self.show_sensors,
            &mut self.camera,
        );
    }
}

fn load_list<T: serde::de::DeserializeOwned>(path: &str, status: &mut String) -> Vec<T> {
    let path = Path::new(path);
    storage::read(path).unwrap_or_else(|error| {
        if error.kind() != io::ErrorKind::NotFound {
            *status = storage::set_aside(path, error);
        }
        Vec::new()
    })
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let running = self.trial.as_ref().is_none_or(|(_, trial)| !trial.over());
        if !self.paused && self.drawing.is_none() && running {
            let seconds = ui.input(|i| i.stable_dt);
            self.simulate(seconds);
            ui.ctx().request_repaint();
        }
        egui::Panel::right("controls")
            .exact_size(260.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| self.controls(ui))
            });
        egui::CentralPanel::default().show(ui, |ui| self.world(ui));
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1340.0, 760.0]),
        ..Default::default()
    };
    eframe::run_native("Motio", options, Box::new(|_| Ok(Box::new(App::new()))))
}
