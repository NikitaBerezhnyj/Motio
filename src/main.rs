mod brain;
mod car;
mod track;
mod trainer;
mod view;

use car::DT;
use eframe::egui;
use std::path::Path;
use track::Track;
use trainer::{POPULATION, Trainer};

const SAVE_PATH: &str = "save/training.json";

struct App {
    trainer: Trainer,
    track_texture: Option<egui::TextureHandle>,
    speed: u32,
    paused: bool,
    show_sensors: bool,
    pending_ticks: f32,
    status: String,
}

impl App {
    fn new() -> Self {
        let mut trainer = new_trainer();
        let path = Path::new(SAVE_PATH);
        let status = match trainer.load(path) {
            Ok(()) => format!("Продовжуємо з покоління {}", trainer.generation()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => {
                let backup = path.with_extension("bak");
                match std::fs::rename(path, &backup) {
                    Ok(()) => format!("Збереження не прочиталось, копія в {}", backup.display()),
                    Err(_) => format!("Збереження не прочиталось: {error}"),
                }
            }
        };
        Self {
            trainer,
            track_texture: None,
            speed: 1,
            paused: false,
            show_sensors: true,
            pending_ticks: 0.0,
            status,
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
                self.trainer = new_trainer();
                self.status = String::new();
                self.save();
            }
        });
        ui.label(&self.status);
    }
}

fn new_trainer() -> Trainer {
    Trainer::new(Track::default_circuit(), fastrand::u64(..))
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if !self.paused {
            let seconds = ui.input(|i| i.stable_dt);
            self.simulate(seconds);
            ui.ctx().request_repaint();
        }
        egui::Panel::right("controls")
            .exact_size(260.0)
            .show(ui, |ui| self.controls(ui));
        egui::CentralPanel::default().show(ui, |ui| {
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
