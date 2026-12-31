use crate::car::{Car, SENSOR_ANGLES};
use crate::theme;
use crate::track::{CELL, Track, WORLD};
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2, pos2, vec2};

const KERB_WIDTH: f32 = 4.0;
/// Painted out onto the grass so the kerb reads when zoomed out; the crash line stays put.
const KERB_OUTSIDE: f32 = 3.0;
const KERB_STRIPE: f32 = 14.0;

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
const MIN_CAR_SCALE: f32 = 1.0;

/// Painted from the same clearance field the cars collide with, so what you see is what they hit:
/// a car crashes as soon as it reaches the kerb.
pub fn track_texture(ctx: &egui::Context, track: &Track) -> egui::TextureHandle {
    let size = [
        (track.size().x / CELL) as usize,
        (track.size().y / CELL) as usize,
    ];
    let pixels = (0..size[0] * size[1])
        .map(|i| {
            let cell = pos2((i % size[0]) as f32 + 0.5, (i / size[0]) as f32 + 0.5);
            let point = (cell.to_vec2() * CELL).to_pos2();
            let clearance = track.clearance(point);
            let blend = |from: f32| ((clearance - from) / CELL + 0.5).clamp(0.0, 1.0);
            let near_kerb = clearance > -KERB_OUTSIDE - CELL && clearance < KERB_WIDTH + CELL;
            let red = near_kerb && (track.along(point) / KERB_STRIPE).rem_euclid(2.0) < 1.0;
            let kerb = if red { theme::KERB } else { Color32::WHITE };
            theme::GRASS
                .lerp_to_gamma(kerb, blend(-KERB_OUTSIDE))
                .lerp_to_gamma(theme::ASPHALT, blend(KERB_WIDTH))
        })
        .collect();
    let image = egui::ColorImage::new(size, pixels);
    ctx.load_texture("track", image, egui::TextureOptions::LINEAR)
}

/// The whole area of the given size fitted into the window, keeping its proportions.
pub fn fit(area: Rect, size: Vec2) -> (Rect, f32) {
    let scale = (area.width() / size.x).min(area.height() / size.y);
    (Rect::from_center_size(area.center(), size * scale), scale)
}

/// A kerbed road along the points, for drawings too small or too rough for the real texture.
pub fn road(painter: &egui::Painter, points: &[Pos2], width: f32, closed: bool) {
    let mut line = points.to_vec();
    if closed {
        line.extend(points.first());
    }
    let edge = width + (width * 0.6).min(6.0);
    painter.add(egui::Shape::line(
        line.clone(),
        Stroke::new(edge, Color32::WHITE),
    ));
    let stripes = Stroke::new(edge, theme::KERB);
    painter.extend(egui::Shape::dashed_line(&line, stripes, 6.0, 6.0));
    painter.add(egui::Shape::line(line, Stroke::new(width, theme::ASPHALT)));
}

/// Collects one mouse stroke in world coordinates; returns true when the button is released.
pub fn sketch(ui: &mut egui::Ui, stroke: &mut Vec<Pos2>) -> bool {
    let area = ui.available_rect_before_wrap();
    let (world, scale) = fit(area.shrink(8.0), WORLD);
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
    painter.rect_filled(area, theme::RADIUS, theme::GRASS);
    let screen: Vec<Pos2> = stroke
        .iter()
        .map(|p| world.min + p.to_vec2() * scale)
        .collect();
    road(&painter, &screen, 14.0, false);
    if let Some(&start) = screen.first() {
        painter.circle(start, 9.0, theme::SUNNY, Stroke::new(2.0, theme::INK));
    }
    response.drag_stopped()
}

pub struct Racer<'a> {
    pub car: &'a Car,
    pub color: Color32,
    pub name: Option<&'a str>,
}

pub fn color(index: usize) -> Color32 {
    theme::PAINTS[index % theme::PAINTS.len()]
}

pub struct Scene<'a> {
    pub texture: &'a egui::TextureHandle,
    pub track: &'a Track,
    pub racers: &'a [Racer<'a>],
    pub focus: usize,
    /// The viewer chose the focused car, so the rest of the field steps back.
    pub picked: bool,
    pub sensors: bool,
}

/// Draws the track with its cars and returns the car that was clicked.
pub fn draw(ui: &mut egui::Ui, scene: Scene, camera: &mut Camera) -> Option<usize> {
    let Scene {
        texture,
        track,
        racers,
        focus,
        picked,
        sensors,
    } = scene;
    let area = ui.available_rect_before_wrap();
    let response = ui.allocate_rect(area, egui::Sense::click_and_drag());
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
    painter.rect_filled(area, theme::RADIUS, theme::GRASS);
    let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0));
    let visible = world.intersect(area);
    let crop = |p: Pos2| ((p - world.min) / world.size()).to_pos2();
    let shown = Rect::from_min_max(crop(visible.min), crop(visible.max)).intersect(uv);
    painter.image(texture.id(), visible, shown, Color32::WHITE);

    let (start, heading) = track.start();
    let across = Vec2::angled(heading).rot90() * (track.start_half_width() - KERB_WIDTH);
    let line = [screen(start - across), screen(start + across)];
    painter.line_segment(line, Stroke::new(4.0 * scale, Color32::WHITE));

    let draw_car = |racer: &Racer, strength: f32| {
        let car = racer.car;
        let forward = Vec2::angled(car.heading);
        let side = forward.rot90();
        let origin = screen(car.position);
        let at = |x: f32, y: f32| origin + (forward * x + side * y) * car_scale;
        let strength = if car.alive { strength } else { 0.3 };
        let color = racer.color.gamma_multiply(strength);
        let rubber = theme::INK.gamma_multiply(strength);
        for (x, y) in [(-5.0, -4.5), (-5.0, 4.5), (4.0, -4.0), (4.0, 4.0)] {
            painter.line_segment(
                [at(x - 2.0, y), at(x + 2.0, y)],
                Stroke::new(3.0 * car_scale, rubber),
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
        painter.add(egui::Shape::convex_polygon(
            body,
            color,
            Stroke::new(1.0, rubber),
        ));
        for (x, half, width) in [(9.0, 4.0, 1.5), (-8.0, 4.0, 2.0)] {
            painter.line_segment(
                [at(x, -half), at(x, half)],
                Stroke::new(width * car_scale, color),
            );
        }
        painter.circle_filled(at(-1.0, 0.0), 1.6 * car_scale, rubber);
    };

    for alive in [false, true] {
        for (index, racer) in racers.iter().enumerate() {
            if racer.car.alive == alive && index != focus {
                draw_car(racer, if picked { 0.45 } else { 1.0 });
            }
        }
    }

    if let Some(racer) = racers.get(focus) {
        let car = racer.car;
        if sensors && car.alive {
            for (angle, reading) in SENSOR_ANGLES.iter().zip(car.sensors(track)) {
                let end = car.position + Vec2::angled(car.heading + angle) * reading;
                let ray = [screen(car.position), screen(end)];
                painter.line_segment(ray, Stroke::new(1.5, theme::SUNNY));
                painter.circle_filled(screen(end), 3.0, theme::SUNNY);
            }
        }
        draw_car(racer, 1.0);
        painter.circle_stroke(
            screen(car.position),
            13.0 * car_scale,
            Stroke::new(2.5, theme::SUNNY),
        );
    }
    // The watched car's plate goes down first, so it keeps its place and the others stack above.
    let order = std::iter::once(focus).chain((0..racers.len()).filter(|&i| i != focus));
    let mut taken: Vec<Rect> = Vec::new();
    for racer in order.filter_map(|i| racers.get(i)) {
        let Some(name) = racer.name else {
            continue;
        };
        let at = screen(racer.car.position) - vec2(0.0, 20.0 * car_scale);
        let font = egui::FontId::proportional(14.0);
        let text = painter.layout_no_wrap(name.to_owned(), font, theme::INK);
        let mut label = egui::Align2::CENTER_BOTTOM.anchor_size(at, text.size());
        let plate = |label: Rect| label.expand2(vec2(14.0, 2.0)).translate(vec2(6.0, 0.0));
        while taken.iter().any(|other| other.intersects(plate(label))) {
            label = label.translate(vec2(0.0, -plate(label).height() - 2.0));
        }
        let plate = plate(label);
        taken.push(plate);
        painter.rect_filled(plate, theme::RADIUS, theme::CARD);
        painter.circle(
            plate.left_center() + vec2(9.0, 0.0),
            4.0,
            racer.color,
            Stroke::new(1.0, theme::INK),
        );
        painter.galley(label.min + vec2(8.0, 0.0), text, theme::INK);
    }

    if !response.clicked() {
        return None;
    }
    let pointer = response.interact_pointer_pos()?;
    let near = |i: &usize| screen(racers[*i].car.position).distance(pointer);
    (0..racers.len())
        .filter(|i| near(i) < 14.0 * car_scale)
        .min_by(|a, b| {
            let rank = |i: &usize| (!racers[*i].car.alive, near(i));
            rank(a)
                .partial_cmp(&rank(b))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
}
