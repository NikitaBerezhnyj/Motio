use crate::car::{Car, SENSOR_ANGLES};
use crate::track::{CELL, Track, WORLD};
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2, pos2, vec2};

const GRASS: Color32 = Color32::from_rgb(30, 52, 38);
const ASPHALT: Color32 = Color32::from_rgb(62, 64, 70);
const EDGE: Color32 = Color32::from_rgb(215, 215, 215);

/// Which part of the track is on screen. The default shows all of it.
pub struct Camera {
    pub zoom: f32,
    center: Option<Pos2>,
    pub follow: bool,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            center: None,
            follow: false,
        }
    }
}

impl Camera {
    /// Following survives a change of track; a hand-picked spot does not.
    pub fn new_track(&mut self) {
        self.center = None;
        if !self.follow {
            self.zoom = 1.0;
        }
    }
}

const MAX_ZOOM: f32 = 16.0;
/// Cars are never drawn smaller than this, or they vanish on long circuits.
const MIN_CAR_SCALE: f32 = 0.55;

/// Painted from the same clearance field the cars collide with, so what you see is what they hit.
pub fn track_texture(ctx: &egui::Context, track: &Track) -> egui::TextureHandle {
    let size = [
        (track.size().x / CELL) as usize,
        (track.size().y / CELL) as usize,
    ];
    let pixels = (0..size[0] * size[1])
        .map(|i| {
            let cell = pos2((i % size[0]) as f32 + 0.5, (i / size[0]) as f32 + 0.5);
            let clearance = track.clearance((cell.to_vec2() * CELL).to_pos2());
            let blend = |from: f32| ((clearance - from) / CELL + 0.5).clamp(0.0, 1.0);
            GRASS
                .lerp_to_gamma(EDGE, blend(0.0))
                .lerp_to_gamma(ASPHALT, blend(4.0))
        })
        .collect();
    let image = egui::ColorImage::new(size, pixels);
    ctx.load_texture("track", image, egui::TextureOptions::LINEAR)
}

/// The whole area of the given size fitted into the window, keeping its proportions.
fn fit(area: Rect, size: Vec2) -> (Rect, f32) {
    let scale = (area.width() / size.x).min(area.height() / size.y);
    (Rect::from_center_size(area.center(), size * scale), scale)
}

/// Collects one mouse stroke in world coordinates; returns true when the button is released.
pub fn sketch(ui: &mut egui::Ui, stroke: &mut Vec<Pos2>) -> bool {
    let area = ui.available_rect_before_wrap();
    let (world, scale) = fit(area, WORLD);
    let response = ui.allocate_rect(area, egui::Sense::drag());
    if response.drag_started() {
        stroke.clear();
    }
    if response.dragged()
        && let Some(pointer) = response.interact_pointer_pos()
    {
        stroke.push(((pointer - world.min) / scale).to_pos2());
    }

    let painter = ui.painter_at(area);
    painter.rect_filled(world, 0.0, GRASS);
    let screen: Vec<Pos2> = stroke
        .iter()
        .map(|p| world.min + p.to_vec2() * scale)
        .collect();
    if let Some(&start) = screen.first() {
        painter.circle_filled(start, 7.0, Color32::WHITE);
    }
    painter.add(egui::Shape::line(screen, Stroke::new(4.0, EDGE)));
    let hint = "Затисни ліву кнопку і обведи трасу одним рухом";
    let top = world.center_top() + vec2(0.0, 24.0);
    let font = egui::FontId::proportional(18.0);
    painter.text(top, egui::Align2::CENTER_CENTER, hint, font, EDGE);
    response.drag_stopped()
}

pub struct Racer<'a> {
    pub car: &'a Car,
    pub color: Color32,
    pub name: Option<&'a str>,
}

pub fn color(index: usize) -> Color32 {
    egui::ecolor::Hsva::new(index as f32 * 0.618 % 1.0, 0.8, 0.95, 1.0).into()
}

pub fn draw(
    ui: &mut egui::Ui,
    texture: &egui::TextureHandle,
    track: &Track,
    racers: &[Racer],
    focus: usize,
    sensors: bool,
    camera: &mut Camera,
) {
    let area = ui.available_rect_before_wrap();
    let response = ui.allocate_rect(area, egui::Sense::drag());
    let size = track.size();
    let (_, whole) = fit(area, size);
    let middle = (size / 2.0).to_pos2();
    let mut center = camera.center.unwrap_or(middle);

    if let Some(pointer) = response.hover_pos() {
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll != 0.0 {
            // keep what is under the pointer where it is
            let offset = pointer - area.center();
            let held = center + offset / (whole * camera.zoom);
            camera.zoom = (camera.zoom * (scroll * 0.004).exp()).clamp(1.0, MAX_ZOOM);
            center = held - offset / (whole * camera.zoom);
        }
    }
    if response.dragged() {
        camera.follow = false;
        center -= response.drag_delta() / (whole * camera.zoom);
    }
    if camera.follow
        && let Some(racer) = racers.get(focus)
    {
        center = racer.car.position;
    }
    camera.center = (camera.zoom > 1.0 || camera.follow).then_some(center);
    let center = camera.center.unwrap_or(middle);

    let scale = whole * camera.zoom;
    let screen = |p: Pos2| area.center() + (p - center) * scale;
    let world = Rect::from_min_max(screen(Pos2::ZERO), screen(size.to_pos2()));
    let car_scale = scale.max(MIN_CAR_SCALE);
    let painter = ui.painter_at(area);
    painter.rect_filled(area, 0.0, GRASS);
    let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
    painter.image(texture.id(), world, uv, Color32::WHITE);

    let (start, heading) = track.start();
    let across = Vec2::angled(heading).rot90() * (track.start_half_width() - 2.0);
    let line = [screen(start - across), screen(start + across)];
    painter.line_segment(line, Stroke::new(3.0 * scale, Color32::WHITE));

    let draw_car = |racer: &Racer| {
        let car = racer.car;
        let forward = Vec2::angled(car.heading);
        let side = forward.rot90();
        let origin = screen(car.position);
        let at = |x: f32, y: f32| origin + (forward * x + side * y) * car_scale;
        let mut color = racer.color;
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

    for alive in [false, true] {
        for (index, racer) in racers.iter().enumerate() {
            if racer.car.alive == alive && index != focus {
                draw_car(racer);
            }
        }
    }

    if let Some(racer) = racers.get(focus) {
        let car = racer.car;
        if sensors && car.alive {
            for (angle, reading) in SENSOR_ANGLES.iter().zip(car.sensors(track)) {
                let end = car.position + Vec2::angled(car.heading + angle) * reading;
                let ray = [screen(car.position), screen(end)];
                painter.line_segment(ray, Stroke::new(1.0, Color32::from_white_alpha(110)));
                painter.circle_filled(screen(end), 2.0, Color32::WHITE);
            }
        }
        draw_car(racer);
        painter.circle_stroke(
            screen(car.position),
            13.0 * car_scale,
            Stroke::new(1.5, Color32::WHITE),
        );
    }
    for racer in racers {
        if let Some(name) = racer.name {
            let at = screen(racer.car.position) - vec2(0.0, 18.0 * car_scale);
            let font = egui::FontId::proportional(13.0);
            painter.text(at, egui::Align2::CENTER_BOTTOM, name, font, racer.color);
        }
    }
}
