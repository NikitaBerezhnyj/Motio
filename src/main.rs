#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod brain;
mod brain_view;
mod car;
mod layout;
mod race;
mod races;
mod storage;
mod theme;
mod track;
mod tracks;
mod trainer;
mod training;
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

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Training,
    Tracks,
    Races,
}

struct App {
    screen: Screen,
    trainer: Trainer,
    builtin: Vec<Layout>,
    custom: Vec<Layout>,
    /// The mouse stroke while a new track is being drawn.
    drawing: Option<Vec<egui::Pos2>>,
    /// The track highlighted on the tracks screen.
    browsed: String,
    champions: Vec<Champion>,
    entrants: BTreeSet<u32>,
    race_track: String,
    /// The running time trial.
    trial: Option<TimeTrial>,
    /// The car the viewer clicked; otherwise the leader is watched.
    picked: Option<usize>,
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
            screen: Screen::Training,
            trainer,
            builtin,
            custom,
            drawing: None,
            browsed: String::new(),
            champions,
            entrants: BTreeSet::new(),
            race_track: String::new(),
            trial: None,
            picked: None,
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
        app.browsed = layout.name.clone();
        app.race_track = layout.name;
        if restored {
            app.status = format!("Resumed at generation {}", app.trainer.generation());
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

    fn open(&mut self, screen: Screen) {
        if self.screen != screen {
            self.screen = screen;
            self.drawing = None;
            self.status.clear();
            self.pending_ticks = 0.0;
            self.reset_view();
        }
    }

    /// Makes this the track the population trains on.
    fn select(&mut self, layout: &Layout) {
        self.trainer.set_track(layout);
        self.race_track = layout.name.clone();
        self.picked = None;
        self.reset_view();
        self.status = String::new();
        self.save();
    }

    fn restart_training(&mut self) {
        let layout = self.layout(self.trainer.track_name());
        self.trainer = Trainer::new(&layout, fastrand::u64(..));
        self.select(&layout);
    }

    fn save(&mut self) {
        if let Err(error) = self.trainer.save(Path::new(SAVE_PATH)) {
            self.status = format!("Could not save: {error}");
        }
    }

    fn save_tracks(&mut self) {
        if let Err(error) = storage::write(Path::new(TRACKS_PATH), &self.custom) {
            self.status = format!("Could not save tracks: {error}");
        }
    }

    fn save_champions(&mut self) {
        if let Err(error) = storage::write(Path::new(CHAMPIONS_PATH), &self.champions) {
            self.status = format!("Could not save champions: {error}");
        }
    }

    fn crown_champion(&mut self) {
        let Some(brain) = self.trainer.champion() else {
            return;
        };
        let id = self.champions.iter().map(|c| c.id).max().unwrap_or(0) + 1;
        self.champions.push(Champion {
            id,
            name: format!("Champion {id}"),
            trained_on: self.trainer.track_name().to_owned(),
            brain,
        });
        self.entrants.insert(id);
        self.status = format!("Champion {id} is waiting on the Races screen");
        self.save_champions();
    }

    fn start_trial(&mut self) {
        let drivers = self
            .champions
            .iter()
            .filter(|c| self.entrants.contains(&c.id))
            .cloned()
            .collect();
        let layout = self.layout(&self.race_track);
        self.trial = Some(TimeTrial::new(layout.build(), drivers));
        self.paused = false;
        self.pending_ticks = 0.0;
        self.reset_view();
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
            .map(|n| format!("My track {n}"))
            .find(|name| self.layouts().all(|l| &l.name != name))
            .unwrap_or_default();
        let Some(layout) = Layout::from_stroke(name, stroke) else {
            self.status = "That track is too small, draw a bigger one".to_owned();
            return;
        };
        self.drawing = None;
        self.browsed = layout.name.clone();
        self.custom.push(layout);
        self.status = String::new();
        self.save_tracks();
    }

    /// Only what is on screen moves. Returns whether anything did.
    fn simulate(&mut self, seconds: f32) -> bool {
        let active = match self.screen {
            Screen::Training => true,
            Screen::Tracks => false,
            Screen::Races => self.trial.as_ref().is_some_and(|trial| !trial.over()),
        };
        if self.paused || !active {
            return false;
        }
        self.pending_ticks += seconds.min(0.05) / DT * self.speed as f32;
        while self.pending_ticks >= 1.0 {
            self.pending_ticks -= 1.0;
            if self.screen == Screen::Races {
                if let Some(trial) = &mut self.trial {
                    trial.step();
                }
            } else if self.trainer.step() {
                // The same index is a different driver in the next generation.
                self.picked = None;
                self.save();
            }
        }
        true
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let current = self.trainer.track_name().to_owned();
        ui.horizontal_centered(|ui| {
            ui.label(theme::bold("Motio", 30.0).color(theme::CARD));
            ui.add_space(24.0);
            for (screen, name) in [
                (Screen::Training, "Training"),
                (Screen::Tracks, "Tracks"),
                (Screen::Races, "Races"),
            ] {
                let active = self.screen == screen;
                let text = theme::bold(name, 17.0);
                let button = if active {
                    egui::Button::new(text.color(theme::INK)).fill(theme::SUNNY)
                } else {
                    egui::Button::new(text.color(theme::CARD)).fill(theme::COBALT)
                };
                if ui.add(button).clicked() {
                    self.open(screen);
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let track = format!("Training on {current}");
                ui.label(theme::bold(track, 16.0).color(theme::CARD));
                if !self.status.is_empty() {
                    ui.add_space(16.0);
                    ui.label(egui::RichText::new(&self.status).color(theme::SUNNY));
                }
            });
        });
    }

    /// Camera, speed and pause, floating over the lower left corner of the track.
    fn playback_bar(&mut self, ui: &mut egui::Ui, area: egui::Rect) {
        egui::Area::new(egui::Id::unique("playback"))
            .pivot(egui::Align2::LEFT_BOTTOM)
            .fixed_pos(area.left_bottom() + egui::vec2(12.0, -12.0))
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(theme::CARD)
                    .corner_radius(theme::RADIUS)
                    .inner_margin(10)
                    .show(ui, |ui| {
                        ui.set_max_width(area.width() - 44.0);
                        ui.horizontal_wrapped(|ui| self.playback_controls(ui));
                    });
            });
    }

    fn playback_controls(&mut self, ui: &mut egui::Ui) {
        let pause = if self.paused { "Resume" } else { "Pause" };
        let space =
            !ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_pressed(egui::Key::Space));
        let pause = egui::Button::new(theme::bold(pause, 16.0))
            .fill(theme::SUNNY)
            .min_size(egui::vec2(86.0, 0.0));
        let finished =
            self.screen == Screen::Races && self.trial.as_ref().is_some_and(|trial| trial.over());
        if !finished && (ui.add(pause).on_hover_text("Space").clicked() || space) {
            self.paused = !self.paused;
        }
        let label = ui.label("Speed");
        ui.add(egui::Slider::new(&mut self.speed, 1..=50).suffix("×"))
            .labelled_by(label.id);
        ui.separator();
        let follow = egui::Button::new("Follow").selected(self.camera.follow);
        if ui
            .add(follow)
            .on_hover_text("The camera tracks the car with the yellow ring")
            .clicked()
        {
            self.camera.follow = !self.camera.follow;
            if self.camera.follow {
                self.camera.zoom = self.camera.zoom.max(4.0);
            }
        }
        if ui
            .button("Whole track")
            .on_hover_text("Scroll to zoom, drag to pan")
            .clicked()
        {
            self.camera = view::Camera::default();
        }
        let rays = egui::Button::new("Sensors").selected(self.show_sensors);
        if ui.add(rays).clicked() {
            self.show_sensors = !self.show_sensors;
        }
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
        let seconds = ui.input(|i| i.stable_dt);
        if self.simulate(seconds) {
            ui.ctx().request_repaint();
        }
        let bar = egui::Frame::new()
            .fill(theme::COBALT)
            .inner_margin(egui::Margin::symmetric(20, 0));
        egui::Panel::top("bar")
            .exact_size(64.0)
            .frame(bar)
            .show(ui, |ui| self.top_bar(ui));
        match self.screen {
            Screen::Training => self.training_screen(ui),
            Screen::Tracks => self.tracks_screen(ui),
            Screen::Races => self.races_screen(ui),
        }
    }
}

/// The column of cards beside the main area of a screen.
fn side_panel(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    let frame = egui::Frame::new().inner_margin(egui::Margin {
        left: 0,
        right: 14,
        top: 14,
        bottom: 14,
    });
    egui::Panel::right("side")
        .exact_size(width)
        .resizable(false)
        .show_separator_line(false)
        .frame(frame.fill(theme::TABLE))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, add);
        });
}

fn main_panel(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let frame = egui::Frame::new().fill(theme::TABLE).inner_margin(14);
    egui::CentralPanel::default().frame(frame).show(ui, add);
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([1100.0, 680.0])
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon/icon.png"))
                    .expect("the bundled icon is a valid PNG"),
            ),
        ..Default::default()
    };
    eframe::run_native(
        "Motio",
        options,
        Box::new(|context| {
            theme::apply(&context.egui_ctx);
            Ok(Box::new(App::new()))
        }),
    )
}
