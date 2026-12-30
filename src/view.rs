use crate::car::{Car, SENSOR_ANGLES};
use crate::track::{CELL, Track, WORLD};
use crate::trainer::Trainer;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2, pos2};

const GRASS: Color32 = Color32::from_rgb(30, 52, 38);
const ASPHALT: Color32 = Color32::from_rgb(62, 64, 70);
const EDGE: Color32 = Color32::from_rgb(215, 215, 215);

/// Painted from the same clearance field the cars collide with, so what you see is what they hit.
pub fn track_texture(ctx: &egui::Context, track: &Track) -> egui::TextureHandle {
    let size = [(WORLD.x / CELL) as usize, (WORLD.y / CELL) as usize];
    let pixels = (0..size[0] * size[1])
        .map(|i| {
            let cell = pos2((i % size[0]) as f32 + 0.5, (i / size[0]) as f32 + 0.5);
            match track.clearance((cell.to_vec2() * CELL).to_pos2()) {
                c if c > 3.0 => ASPHALT,
                c if c > 0.0 => EDGE,
                _ => GRASS,
            }
        })
        .collect();
    let image = egui::ColorImage::new(size, pixels);
    ctx.load_texture("track", image, egui::TextureOptions::LINEAR)
}

pub fn draw(ui: &mut egui::Ui, texture: &egui::TextureHandle, trainer: &Trainer, sensors: bool) {
    let area = ui.available_rect_before_wrap();
    let scale = (area.width() / WORLD.x).min(area.height() / WORLD.y);
    let world = Rect::from_center_size(area.center(), WORLD * scale);
    let screen = |p: Pos2| world.min + p.to_vec2() * scale;
    let painter = ui.painter_at(area);
    let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
    painter.image(texture.id(), world, uv, Color32::WHITE);

    let (start, heading) = trainer.track.start();
    let across = Vec2::angled(heading).rot90() * 32.0;
    let line = [screen(start - across), screen(start + across)];
    painter.line_segment(line, Stroke::new(3.0 * scale, Color32::WHITE));

    let draw_car = |index: usize, car: &Car| {
        let forward = Vec2::angled(car.heading);
        let side = forward.rot90();
        let at = |x: f32, y: f32| screen(car.position + forward * x + side * y);
        let mut color: Color32 =
            egui::ecolor::Hsva::new(index as f32 * 0.618 % 1.0, 0.8, 0.95, 1.0).into();
        let mut rubber = Color32::BLACK;
        if !car.alive {
            color = color.gamma_multiply(0.25);
            rubber = rubber.gamma_multiply(0.25);
        }
        for (x, y) in [(-5.0, -4.5), (-5.0, 4.5), (4.0, -4.0), (4.0, 4.0)] {
            painter.line_segment(
                [at(x - 2.0, y), at(x + 2.0, y)],
                Stroke::new(2.5 * scale, rubber),
            );
        }
        let body = [
            (-8.0, -3.0),
            (0.0, -3.0),
            (9.0, -1.0),
            (9.0, 1.0),
            (0.0, 3.0),
            (-8.0, 3.0),
        ];
        let body = body.map(|(x, y)| at(x, y)).to_vec();
        painter.add(egui::Shape::convex_polygon(body, color, Stroke::NONE));
        painter.line_segment(
            [at(9.0, -4.0), at(9.0, 4.0)],
            Stroke::new(1.5 * scale, color),
        );
        painter.line_segment(
            [at(-8.0, -4.0), at(-8.0, 4.0)],
            Stroke::new(2.0 * scale, color),
        );
    };

    let leader = trainer.leader();
    for alive in [false, true] {
        for (index, car) in trainer.cars.iter().enumerate() {
            if car.alive == alive && index != leader {
                draw_car(index, car);
            }
        }
    }

    let car = &trainer.cars[leader];
    if sensors && car.alive {
        for (angle, reading) in SENSOR_ANGLES.iter().zip(car.sensors(&trainer.track)) {
            let end = car.position + Vec2::angled(car.heading + angle) * reading;
            let ray = [screen(car.position), screen(end)];
            painter.line_segment(ray, Stroke::new(1.0, Color32::from_white_alpha(110)));
            painter.circle_filled(screen(end), 2.0, Color32::WHITE);
        }
    }
    draw_car(leader, car);
    painter.circle_stroke(
        screen(car.position),
        13.0 * scale,
        Stroke::new(1.5, Color32::WHITE),
    );
    ui.allocate_rect(area, egui::Sense::hover());
}
