use crate::trainer::POPULATION;
use crate::{App, brain_view, main_panel, side_panel, theme, view};
use eframe::egui::{self, Ui};

impl App {
    pub fn training_screen(&mut self, ui: &mut Ui) {
        side_panel(ui, 404.0, |ui| {
            theme::card(ui, |ui| self.progress_answer(ui));
            theme::card(ui, |ui| self.history_chart(ui));
            theme::card(ui, |ui| self.watched_brain(ui));
            ui.menu_button("Restart training", |ui| {
                ui.label("All networks, the chart and the best lap will be lost.");
                if ui.button("Yes, erase training").clicked() {
                    self.restart_training();
                }
            });
        });
        main_panel(ui, |ui| {
            let area = ui.available_rect_before_wrap();
            self.training_track(ui);
            self.playback_bar(ui, area);
        });
    }

    fn focused(&self) -> usize {
        self.picked.unwrap_or_else(|| self.trainer.leader())
    }

    fn training_track(&mut self, ui: &mut Ui) {
        let focus = self.focused();
        let track = &self.trainer.track;
        let texture = self
            .track_texture
            .get_or_insert_with(|| view::track_texture(ui.ctx(), track));
        let racers: Vec<view::Racer> = self
            .trainer
            .cars
            .iter()
            .enumerate()
            .map(|(index, car)| view::Racer {
                car,
                color: view::color(index),
                name: None,
            })
            .collect();
        let scene = view::Scene {
            texture,
            track,
            racers: &racers,
            focus,
            picked: self.picked.is_some(),
            sensors: self.show_sensors,
        };
        if let Some(clicked) = view::draw(ui, scene, &mut self.camera) {
            self.picked = Some(clicked);
        }
    }

    /// Whether they have learned the track, before anything else.
    fn progress_answer(&mut self, ui: &mut Ui) {
        let leader = &self.trainer.cars[self.trainer.leader()];
        let now = leader.distance / self.trainer.track.length();
        match self.trainer.best_lap() {
            Some(lap) => {
                ui.label("They can complete a lap. Fastest:");
                ui.label(theme::bold(format!("{lap:.2} s"), 40.0));
            }
            None => {
                let best = self.trainer.history().iter().copied().fold(now, f32::max);
                ui.label("No full lap yet. Furthest:");
                let share = format!("{:.0}% of a lap", (best * 100.0).clamp(0.0, 99.0));
                ui.label(theme::bold(share, 40.0));
            }
        }
        ui.label(format!(
            "Generation {}, {} of {POPULATION} still driving",
            self.trainer.generation(),
            self.trainer.alive()
        ));
        let ready = self.trainer.champion().is_some();
        if theme::primary(ui, ready, "Save champion")
            .on_hover_text("The best driver of the last generation can then enter races")
            .on_disabled_hover_text("Wait for the first generation to finish")
            .clicked()
        {
            self.crown_champion();
        }
    }

    fn history_chart(&mut self, ui: &mut Ui) {
        let Some(&latest) = self.trainer.history().last() else {
            ui.label(theme::bold("Furthest per generation", 17.0));
            ui.label("The chart appears after the first generation.");
            return;
        };
        let latest = format!("Furthest last generation: {latest:.2} laps");
        ui.label(theme::bold(latest, 16.0));
        let points: Vec<[f64; 2]> = self
            .trainer
            .history()
            .iter()
            .enumerate()
            .map(|(i, &laps)| [(i + 1) as f64, laps as f64])
            .collect();
        let top = points.iter().fold(1.0, |top, p| p[1].max(top));
        egui_plot::Plot::new("history")
            .height(96.0)
            .show_x(false)
            .show_y(false)
            .include_x(1.0)
            .include_x(10.0)
            .include_y(0.0)
            .include_y(top * 1.2)
            .show_background(false)
            .allow_drag(false)
            .allow_zoom(false)
            .allow_scroll(false)
            .show(ui, |plot| {
                let line = egui_plot::Line::new("laps", points.clone());
                plot.line(line.color(theme::COBALT).width(3.0));
                let last = egui_plot::Points::new("latest", vec![points[points.len() - 1]]);
                plot.points(last.color(theme::KERB).radius(5.0));
            });
    }

    fn watched_brain(&mut self, ui: &mut Ui) {
        let focus = self.focused();
        ui.horizontal(|ui| {
            let (dot, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
            ui.painter()
                .circle(dot.center(), 7.0, view::color(focus), (1.0, theme::INK));
            let title = if self.picked.is_some() {
                "Selected car's brain"
            } else {
                "Leader's brain"
            };
            ui.label(theme::bold(title, 17.0));
            if self.picked.is_some() && ui.button("Back to leader").clicked() {
                self.picked = None;
            }
        });
        let car = &self.trainer.cars[focus];
        let brain = self.trainer.brain(focus);
        let thought = brain.trace(car.inputs(&self.trainer.track));
        brain_view::draw(ui, brain, &thought);
        if car.alive {
            ui.label(brain_view::decision(thought.outputs));
        } else {
            ui.label("This car has already stopped.");
        }
        ui.small("Blue signals are positive, red negative.");
        ui.small("Click any car to see its brain.");
    }
}
