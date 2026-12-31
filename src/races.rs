use crate::race::{LAPS, TimeTrial};
use crate::{App, Screen, main_panel, side_panel, theme, tracks, view};
use eframe::egui::{self, Color32, Ui};

fn dot(ui: &mut Ui, color: Color32) {
    let (area, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
    ui.painter()
        .circle(area.center(), 8.0, color, (1.0, theme::INK));
}

/// Who won, once nobody is still driving.
fn verdict(trial: &TimeTrial) -> String {
    let standings = trial.standings();
    let Some(winner) = standings.first().map(|&i| &trial.entries[i]) else {
        return String::new();
    };
    if !winner.finished() {
        return "Race over, nobody finished".to_owned();
    }
    let time = winner.car.age();
    let level = trial
        .entries
        .iter()
        .filter(|e| e.finished() && e.car.age() == time);
    if level.count() > 1 {
        "Race over, a dead heat".to_owned()
    } else {
        format!("{} wins", winner.driver.name)
    }
}

impl App {
    pub fn races_screen(&mut self, ui: &mut Ui) {
        if self.trial.is_some() {
            self.trial_screen(ui);
        } else {
            self.garage(ui);
        }
    }

    fn track_picker(&mut self, ui: &mut Ui) -> bool {
        let label = ui.label("Track");
        let mut chosen = None;
        let combo = egui::ComboBox::from_id_salt("race track")
            .selected_text(&self.race_track)
            .width(220.0)
            .height(400.0)
            .show_ui(ui, |ui| {
                for layout in self.custom.iter().chain(&self.builtin) {
                    let selected = layout.name == self.race_track;
                    if ui.selectable_label(selected, &layout.name).clicked() {
                        chosen = Some(layout.name.clone());
                    }
                }
            });
        combo.response.labelled_by(label.id);
        let changed = chosen.is_some();
        if let Some(name) = chosen {
            self.race_track = name;
        }
        changed
    }

    fn garage(&mut self, ui: &mut Ui) {
        if !self.champions.is_empty() {
            side_panel(ui, 404.0, |ui| {
                theme::card(ui, |ui| {
                    ui.label(theme::bold("Time trial", 22.0));
                    ui.label(format!(
                        "{LAPS} laps. Cars start together and pass through each other."
                    ));
                    self.track_picker(ui);
                    self.race_preview(ui, 180.0);
                    let count = self.entrants.len();
                    let start = format!("Start, entrants: {count}");
                    if theme::primary(ui, count > 0, &start)
                        .on_disabled_hover_text("Tick at least one champion")
                        .clicked()
                    {
                        self.start_trial();
                    }
                });
            });
        }
        main_panel(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| self.champion_list(ui));
        });
    }

    fn race_preview(&self, ui: &mut Ui, height: f32) {
        let width = ui.available_width().min(height * 1.6);
        let (area, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
        tracks::preview(ui.painter(), area, &self.layout(&self.race_track), 9.0);
    }

    fn champion_list(&mut self, ui: &mut Ui) {
        ui.label(theme::bold("Champions", 22.0));
        if self.champions.is_empty() {
            theme::card(ui, |ui| {
                ui.label(theme::bold("Nothing here yet", 18.0));
                ui.label(
                    "A champion is a copy of a generation's best driver. \
                     Save one on the training screen, then race it here.",
                );
                if theme::primary(ui, true, "Go to training").clicked() {
                    self.open(Screen::Training);
                }
            });
            self.race_preview(ui, 360.0);
            return;
        }
        let mut renamed = false;
        let mut removed = None;
        for champion in &mut self.champions {
            theme::card(ui, |ui| {
                ui.horizontal(|ui| {
                    dot(ui, view::color(champion.id as usize));
                    let name = egui::TextEdit::singleline(&mut champion.name)
                        .desired_width(220.0)
                        .font(theme::bold_font(17.0));
                    renamed |= ui.add(name).on_hover_text("Click to rename").lost_focus();
                    ui.label(format!("trained on {}", champion.trained_on));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.menu_button("Delete", |ui| {
                            if ui.button("Yes, delete").clicked() {
                                removed = Some(champion.id);
                            }
                        });
                        let mut entered = self.entrants.contains(&champion.id);
                        if ui.checkbox(&mut entered, "Race").changed() {
                            if entered {
                                self.entrants.insert(champion.id);
                            } else {
                                self.entrants.remove(&champion.id);
                            }
                        }
                    });
                });
            });
        }
        if let Some(id) = removed {
            self.champions.retain(|c| c.id != id);
            self.entrants.remove(&id);
        }
        if renamed || removed.is_some() {
            self.save_champions();
        }
    }

    fn trial_screen(&mut self, ui: &mut Ui) {
        side_panel(ui, 404.0, |ui| {
            theme::card(ui, |ui| self.standings(ui));
        });
        main_panel(ui, |ui| {
            let area = ui.available_rect_before_wrap();
            self.trial_track(ui);
            self.playback_bar(ui, area);
        });
    }

    fn standings(&mut self, ui: &mut Ui) {
        ui.label(theme::bold(format!("{LAPS}-lap race"), 22.0));
        if self.track_picker(ui) {
            self.start_trial();
        }
        let Some(trial) = &mut self.trial else {
            return;
        };
        if trial.over() {
            ui.label(theme::bold(verdict(trial), 18.0));
        }
        ui.separator();
        let mut place = 0;
        let mut previous = None;
        for (position, index) in trial.standings().into_iter().enumerate() {
            let entry = &trial.entries[index];
            let time = entry.finished().then(|| entry.car.age());
            if time.is_none() || time != previous {
                place = position + 1;
            }
            previous = time;
            ui.horizontal(|ui| {
                ui.label(theme::bold(format!("{place}."), 20.0));
                dot(ui, view::color(entry.driver.id as usize));
                ui.label(theme::bold(&entry.driver.name, 18.0));
            });
            let state = if entry.finished() {
                format!("Finished in {:.2} s", entry.car.age())
            } else if entry.car.alive {
                format!("Lap {} of {LAPS}", entry.car.laps() + 1)
            } else {
                "Out of the race".to_owned()
            };
            let lap = match entry.car.best_lap {
                Some(lap) => format!(", best lap {lap:.2} s"),
                None => String::new(),
            };
            ui.label(format!("{state}{lap}"));
            ui.separator();
        }
        let mut back = false;
        ui.horizontal(|ui| {
            if theme::primary(ui, true, "Again").clicked() {
                trial.restart();
            }
            back = ui.button("Back to champions").clicked();
        });
        if back {
            self.stop_trial();
        }
    }

    fn trial_track(&mut self, ui: &mut Ui) {
        let Some(trial) = &self.trial else {
            return;
        };
        let texture = self
            .track_texture
            .get_or_insert_with(|| view::track_texture(ui.ctx(), &trial.track));
        let racers: Vec<view::Racer> = trial
            .entries
            .iter()
            .map(|entry| view::Racer {
                car: &entry.car,
                color: view::color(entry.driver.id as usize),
                name: Some(&entry.driver.name),
            })
            .collect();
        let scene = view::Scene {
            texture,
            track: &trial.track,
            racers: &racers,
            focus: trial.standings().first().copied().unwrap_or(0),
            picked: false,
            sensors: self.show_sensors,
        };
        view::draw(ui, scene, &mut self.camera);
    }
}
