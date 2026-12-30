mod brain;
mod car;
mod layout;
mod storage;
mod track;
mod trainer;
mod view;

use car::DT;
use eframe::egui;
use layout::Layout;
use std::{io, path::Path};
use trainer::{POPULATION, Trainer};

const SAVE_PATH: &str = "save/training.json";
const TRACKS_PATH: &str = "save/tracks.json";

struct App {
    trainer: Trainer,
    builtin: Vec<Layout>,
    custom: Vec<Layout>,
    /// The mouse stroke while a new track is being drawn.
    drawing: Option<Vec<egui::Pos2>>,
    track_texture: Option<egui::TextureHandle>,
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
        let tracks_path = Path::new(TRACKS_PATH);
        let custom = storage::read(tracks_path).unwrap_or_else(|error| {
            if error.kind() != io::ErrorKind::NotFound {
                status = storage::set_aside(tracks_path, error);
            }
            Vec::new()
        });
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
            track_texture: None,
            speed: 1,
            paused: false,
            show_sensors: true,
            pending_ticks: 0.0,
            status,
        };
        let saved = app.layouts().find(|l| l.name == app.trainer.track_name());
        let layout = saved.unwrap_or(&app.builtin[0]).clone();
        app.trainer.set_track(&layout);
        if restored {
            app.status = format!("Продовжуємо з покоління {}", app.trainer.generation());
        }
        app
    }

    fn layouts(&self) -> impl Iterator<Item = &Layout> {
        self.builtin.iter().chain(&self.custom)
    }

    fn select(&mut self, layout: &Layout) {
        self.trainer.set_track(layout);
        self.track_texture = None;
        self.status = String::new();
        self.save();
    }

    fn save_tracks(&mut self) {
        if let Err(error) = storage::write(Path::new(TRACKS_PATH), &self.custom) {
            self.status = format!("Не вдалося зберегти траси: {error}");
        }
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

    fn track_controls(&mut self, ui: &mut egui::Ui) {
        if self.drawing.is_some() {
            if ui.button("Скасувати малювання").clicked()
                || ui.input(|i| i.key_pressed(egui::Key::Escape))
            {
                self.drawing = None;
                self.status = String::new();
            }
            return;
        }

        let current = self.trainer.track_name().to_owned();
        let mut chosen = None;
        egui::ComboBox::from_label("траса")
            .selected_text(&current)
            .show_ui(ui, |ui| {
                for layout in self.layouts() {
                    if ui
                        .selectable_label(layout.name == current, &layout.name)
                        .clicked()
                    {
                        chosen = Some(layout.clone());
                    }
                }
            });
        if let Some(layout) = chosen {
            self.select(&layout);
        }

        if ui.button("Намалювати трасу").clicked() {
            self.drawing = Some(Vec::new());
            self.status = String::new();
        }
        if let Some(index) = self.custom.iter().position(|l| l.name == current) {
            ui.menu_button("Видалити трасу", |ui| {
                if ui.button(format!("Так, видалити «{current}»")).clicked() {
                    self.custom.remove(index);
                    let fallback = self.builtin[0].clone();
                    self.select(&fallback);
                    self.save_tracks();
                }
            });
        }
    }

    fn save(&mut self) {
        if let Err(error) = self.trainer.save(Path::new(SAVE_PATH)) {
            self.status = format!("Не вдалося зберегти: {error}");
        }
    }

    fn simulate(&mut self, seconds: f32) {
        self.pending_ticks += seconds.min(0.05) / DT * self.speed as f32;
        while self.pending_ticks >= 1.0 {
            self.pending_ticks -= 1.0;
            if self.trainer.step() {
                self.save();
            }
        }
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.heading("Motio");
        self.track_controls(ui);
        ui.separator();
        ui.label(format!("Покоління: {}", self.trainer.generation()));
        ui.label(format!("Їдуть: {} з {POPULATION}", self.trainer.alive()));
        let leader = &self.trainer.cars[self.trainer.leader()];
        let laps = leader.distance / self.trainer.track.length();
        ui.label(format!("Лідер: {laps:.2} кола"));
        match self.trainer.best_lap() {
            Some(lap) => ui.label(format!("Найкраще коло: {lap:.2} с")),
            None => ui.label("Найкраще коло: ще немає"),
        };

        ui.separator();
        ui.add(egui::Slider::new(&mut self.speed, 1..=50).text("швидкість"));
        ui.checkbox(&mut self.show_sensors, "Промені лідера");
        let pause = if self.paused {
            "Далі"
        } else {
            "Пауза"
        };
        if ui.button(pause).clicked() || ui.input(|i| i.key_pressed(egui::Key::Space)) {
            self.paused = !self.paused;
        }

        ui.separator();
        ui.label("Найкращий результат покоління, кіл");
        let points: Vec<[f64; 2]> = self
            .trainer
            .history()
            .iter()
            .enumerate()
            .map(|(i, &laps)| [(i + 1) as f64, laps as f64])
            .collect();
        egui_plot::Plot::new("history")
            .height(180.0)
            .include_y(0.0)
            .include_y(1.0)
            .allow_drag(false)
            .allow_zoom(false)
            .allow_scroll(false)
            .show(ui, |plot| plot.line(egui_plot::Line::new("кола", points)));

        ui.separator();
        ui.menu_button("Почати заново", |ui| {
            if ui.button("Так, стерти навчання").clicked() {
                let layout = self.layouts().find(|l| l.name == self.trainer.track_name());
                let layout = layout.unwrap_or(&self.builtin[0]).clone();
                self.trainer = Trainer::new(&layout, fastrand::u64(..));
                self.select(&layout);
            }
        });
        ui.label(&self.status);
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if !self.paused && self.drawing.is_none() {
            let seconds = ui.input(|i| i.stable_dt);
            self.simulate(seconds);
            ui.ctx().request_repaint();
        }
        egui::Panel::right("controls")
            .exact_size(260.0)
            .show(ui, |ui| self.controls(ui));
        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(stroke) = &mut self.drawing {
                if view::sketch(ui, stroke) {
                    let stroke = std::mem::take(stroke);
                    self.finish_drawing(&stroke);
                }
                return;
            }
            let texture = self
                .track_texture
                .get_or_insert_with(|| view::track_texture(ui.ctx(), &self.trainer.track));
            view::draw(ui, texture, &self.trainer, self.show_sensors);
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1340.0, 760.0]),
        ..Default::default()
    };
    eframe::run_native("Motio", options, Box::new(|_| Ok(Box::new(App::new()))))
}
