use crate::App;
use crate::layout::{HAND_MADE, Layout};
use crate::race::LAPS;
use crate::trainer::{POPULATION, Trainer};
use crate::view;
use eframe::egui;

impl App {
    pub fn controls(&mut self, ui: &mut egui::Ui) {
        ui.heading("Motio");
        if self.drawing.is_some() {
            self.drawing_controls(ui);
        } else if self.trial.is_some() {
            self.trial_controls(ui);
        } else {
            self.training_controls(ui);
        }
        ui.label(&self.status);
    }

    fn drawing_controls(&mut self, ui: &mut egui::Ui) {
        if ui.button("Скасувати малювання").clicked()
            || ui.input(|i| i.key_pressed(egui::Key::Escape))
        {
            self.drawing = None;
            self.status = String::new();
        }
    }

    fn track_picker(&self, ui: &mut egui::Ui, current: &str) -> Option<Layout> {
        let mut chosen = None;
        egui::ComboBox::from_label("траса")
            .selected_text(current)
            .height(400.0)
            .show_ui(ui, |ui| {
                let (hand_made, circuits) = self.builtin.split_at(HAND_MADE);
                let own = hand_made.iter().chain(&self.custom);
                for (index, layout) in own.chain(circuits).enumerate() {
                    if index == HAND_MADE + self.custom.len() {
                        ui.separator();
                    }
                    let selected = layout.name == current;
                    if ui.selectable_label(selected, &layout.name).clicked() {
                        chosen = Some(layout.clone());
                    }
                }
            });
        chosen
    }

    fn playback_controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui
                .checkbox(&mut self.camera.follow, "Стежити за лідером")
                .changed()
                && self.camera.follow
            {
                self.camera.zoom = self.camera.zoom.max(4.0);
            }
            if ui.button("Уся траса").clicked() {
                self.camera = view::Camera::default();
            }
        });
        ui.small("Коліщатко — зум, перетягування — зсув");
        ui.add(egui::Slider::new(&mut self.speed, 1..=50).text("швидкість"));
        ui.checkbox(&mut self.show_sensors, "Промені лідера");
        let pause = if self.paused {
            "Далі"
        } else {
            "Пауза"
        };
        let space =
            !ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_pressed(egui::Key::Space));
        if ui.button(pause).clicked() || space {
            self.paused = !self.paused;
        }
    }

    fn training_controls(&mut self, ui: &mut egui::Ui) {
        let current = self.trainer.track_name().to_owned();
        if let Some(layout) = self.track_picker(ui, &current) {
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
        self.playback_controls(ui);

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
            .height(140.0)
            .include_y(0.0)
            .include_y(1.0)
            .allow_drag(false)
            .allow_zoom(false)
            .allow_scroll(false)
            .show(ui, |plot| plot.line(egui_plot::Line::new("кола", points)));

        ui.separator();
        self.champion_list(ui);

        ui.separator();
        ui.menu_button("Почати заново", |ui| {
            if ui.button("Так, стерти навчання").clicked() {
                let layout = self.layout(self.trainer.track_name());
                self.trainer = Trainer::new(&layout, fastrand::u64(..));
                self.select(&layout);
            }
        });
    }

    fn champion_list(&mut self, ui: &mut egui::Ui) {
        ui.strong("Чемпіони");
        let ready = self.trainer.champion().is_some();
        let save = ui.add_enabled(ready, egui::Button::new("Зберегти чемпіона"));
        if save
            .on_disabled_hover_text("Дочекайся кінця першого покоління")
            .clicked()
        {
            self.crown_champion();
        }

        let mut renamed = false;
        let mut removed = None;
        for champion in &mut self.champions {
            ui.horizontal(|ui| {
                let mut entered = self.entrants.contains(&champion.id);
                if ui.checkbox(&mut entered, "").changed() {
                    if entered {
                        self.entrants.insert(champion.id);
                    } else {
                        self.entrants.remove(&champion.id);
                    }
                }
                let (dot, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                let color = view::color(champion.id as usize);
                ui.painter().circle_filled(dot.center(), 6.0, color);
                let name = egui::TextEdit::singleline(&mut champion.name).desired_width(140.0);
                renamed |= ui.add(name).lost_focus();
                ui.menu_button("×", |ui| {
                    if ui.button("Так, видалити").clicked() {
                        removed = Some(champion.id);
                    }
                });
            });
            ui.small(format!("вчився: {}", champion.trained_on));
        }
        if let Some(id) = removed {
            self.champions.retain(|c| c.id != id);
            self.entrants.remove(&id);
        }
        if renamed || removed.is_some() {
            self.save_champions();
        }

        if !self.champions.is_empty() {
            let count = self.entrants.len();
            let start = egui::Button::new(format!("Заїзд на час ({count})"));
            if ui.add_enabled(count > 0, start).clicked() {
                let layout = self.layout(self.trainer.track_name());
                self.start_trial(&layout);
            }
        }
    }

    fn trial_controls(&mut self, ui: &mut egui::Ui) {
        let Some((current, _)) = &self.trial else {
            return;
        };
        let current = current.clone();
        ui.strong(format!("Заїзд на час, кіл: {LAPS}"));
        if let Some(layout) = self.track_picker(ui, &current) {
            self.start_trial(&layout);
        }
        self.playback_controls(ui);
        ui.separator();

        let mut back = false;
        if let Some((_, trial)) = &mut self.trial {
            for (place, index) in trial.standings().into_iter().enumerate() {
                let entry = &trial.entries[index];
                let color = view::color(entry.driver.id as usize);
                ui.colored_label(color, format!("{}. {}", place + 1, entry.driver.name));
                let state = if entry.finished() {
                    format!("фініш: {:.2} с", entry.car.age())
                } else if entry.car.alive {
                    format!("коло {} з {LAPS}", entry.car.laps() + 1)
                } else {
                    "вибув".to_owned()
                };
                let lap = match entry.car.best_lap {
                    Some(lap) => format!(", найкраще коло {lap:.2} с"),
                    None => String::new(),
                };
                ui.label(format!("{state}{lap}"));
            }
            ui.separator();
            if ui.button("Ще раз").clicked() {
                trial.restart();
            }
            back = ui.button("Назад до навчання").clicked();
        }
        if back {
            self.stop_trial();
        }
    }
}
