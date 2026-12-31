use crate::layout::{HAND_MADE, Layout};
use crate::track::WORLD;
use crate::{App, Screen, main_panel, side_panel, theme, view};
use eframe::egui::{self, Align2, Pos2, Rect, Stroke, Ui, vec2};

const CARD_SIZE: egui::Vec2 = vec2(200.0, 164.0);

/// A small picture of the road, scaled to fill the rectangle whatever the circuit's size.
pub fn preview(painter: &egui::Painter, area: Rect, layout: &Layout, road: f32) {
    painter.rect_filled(area, theme::RADIUS, theme::GRASS);
    let outline = layout.outline();
    let bounds = Rect::from_points(&outline);
    let (fitted, scale) = view::fit(area.shrink(road + 6.0), bounds.size().max(WORLD * 0.2));
    let offset = fitted.center() - (bounds.center().to_vec2() * scale).to_pos2();
    let mut screen: Vec<Pos2> = outline
        .iter()
        .map(|p| (p.to_vec2() * scale).to_pos2() + offset)
        .collect();
    // The outline has thousands of points, far more than a small picture can show.
    screen.dedup_by(|next, kept| next.distance(*kept) < 3.0);
    view::road(painter, &screen, road, true);
    painter.circle_filled(screen[0], road * 0.6, theme::SUNNY);
}

impl App {
    pub fn tracks_screen(&mut self, ui: &mut Ui) {
        if self.drawing.is_some() {
            self.drawing_screen(ui);
            return;
        }
        side_panel(ui, 404.0, |ui| {
            theme::card(ui, |ui| self.browsed_track(ui));
            theme::card(ui, |ui| {
                ui.label(theme::bold("Your own track", 17.0));
                ui.label("Trace a closed loop with the mouse and it becomes a road.");
                if ui.button("Draw a track").clicked() {
                    self.drawing = Some(Vec::new());
                    self.status = String::new();
                }
            });
        });
        main_panel(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| self.gallery(ui));
        });
    }

    fn gallery(&mut self, ui: &mut Ui) {
        let (hand_made, circuits) = self.builtin.split_at(HAND_MADE);
        let groups = [
            ("My tracks", self.custom.iter().collect::<Vec<_>>()),
            ("Practice", hand_made.iter().collect()),
            ("Formula 1 circuits", circuits.iter().collect()),
        ];
        let mut clicked = None;
        for (title, layouts) in groups {
            if layouts.is_empty() {
                continue;
            }
            ui.label(theme::bold(title, 22.0));
            ui.horizontal_wrapped(|ui| {
                for layout in layouts {
                    let (area, response) = ui.allocate_exact_size(CARD_SIZE, egui::Sense::click());
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, true, &layout.name)
                    });
                    if response.clicked() {
                        clicked = Some(layout.name.clone());
                    }
                    if !ui.is_rect_visible(area) {
                        continue;
                    }
                    let painter = ui.painter_at(area);
                    let browsed = layout.name == self.browsed;
                    let fill = if browsed { theme::SUNNY } else { theme::CARD };
                    painter.rect_filled(area, theme::RADIUS, fill);
                    if response.hovered() || response.has_focus() {
                        let ring = Stroke::new(2.0, theme::COBALT);
                        painter.rect_stroke(area, theme::RADIUS, ring, egui::StrokeKind::Inside);
                    }
                    let picture = Rect::from_min_size(area.min, vec2(area.width(), 126.0));
                    preview(&painter, picture.shrink(8.0), layout, 6.0);
                    let name = area.left_bottom() + vec2(12.0, -20.0);
                    let font = theme::bold_font(15.0);
                    painter.text(name, Align2::LEFT_CENTER, &layout.name, font, theme::INK);
                    if layout.name == self.trainer.track_name() {
                        let at = picture.left_top() + vec2(14.0, 14.0);
                        let tag = Rect::from_min_size(at, vec2(92.0, 22.0));
                        painter.rect_filled(tag, theme::RADIUS, theme::COBALT);
                        painter.text(
                            tag.center(),
                            Align2::CENTER_CENTER,
                            "training here",
                            egui::FontId::proportional(13.0),
                            theme::CARD,
                        );
                    }
                }
            });
            ui.add_space(12.0);
        }
        if let Some(name) = clicked {
            self.browsed = name;
        }
    }

    fn browsed_track(&mut self, ui: &mut Ui) {
        let layout = self.layout(&self.browsed);
        ui.label(theme::bold(&layout.name, 24.0));
        let size = vec2(ui.available_width(), 240.0);
        let (area, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        preview(ui.painter(), area, &layout, 11.0);
        ui.add_space(4.0);

        let current = layout.name == self.trainer.track_name();
        let action = if current {
            "Back to training"
        } else {
            "Train here"
        };
        if theme::primary(ui, true, action).clicked() {
            if !current {
                self.select(&layout);
            }
            self.open(Screen::Training);
        }
        if !current {
            ui.small("The networks move to this track; the chart and best lap start over.");
        }
        if ui.button("Race champions here").clicked() {
            self.race_track = layout.name.clone();
            self.stop_trial();
            self.open(Screen::Races);
        }
        if let Some(index) = self.custom.iter().position(|l| l.name == layout.name) {
            ui.add_space(12.0);
            ui.separator();
            ui.menu_button("Delete track", |ui| {
                if ui.button(format!("Yes, delete {}", layout.name)).clicked() {
                    self.custom.remove(index);
                    if current {
                        let fallback = self.builtin[0].clone();
                        self.select(&fallback);
                    }
                    if self.race_track == layout.name {
                        self.race_track = self.trainer.track_name().to_owned();
                        self.stop_trial();
                    }
                    self.browsed = self.trainer.track_name().to_owned();
                    self.save_tracks();
                }
            });
        }
    }

    fn drawing_screen(&mut self, ui: &mut Ui) {
        side_panel(ui, 404.0, |ui| {
            theme::card(ui, |ui| {
                ui.label(theme::bold("Drawing a track", 22.0));
                ui.label("Hold the left button and trace a loop in one stroke.");
                ui.label("The yellow dot becomes the start line, and cars race the way you draw.");
                let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));
                if ui.button("Cancel (Esc)").clicked() || escape {
                    self.drawing = None;
                    self.status = String::new();
                }
            });
        });
        main_panel(ui, |ui| {
            let Some(stroke) = &mut self.drawing else {
                return;
            };
            if view::sketch(ui, stroke) {
                let stroke = std::mem::take(stroke);
                self.finish_drawing(&stroke);
            }
        });
    }
}
