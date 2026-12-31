use crate::brain::{Brain, HIDDEN, INPUTS, OUTPUTS, Thought};
use crate::theme;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Stroke, Ui, pos2, vec2};

const INPUT_NAMES: [&str; INPUTS] = ["far left", "left", "ahead", "right", "far right", "speed"];
const OUTPUT_NAMES: [&str; OUTPUTS] = ["steering", "pedal"];

/// Blue pushes one way, red the other; the stronger, the more solid.
fn signal(value: f32) -> Color32 {
    let hue = if value < 0.0 {
        theme::KERB
    } else {
        theme::COBALT
    };
    theme::LINE.lerp_to_gamma(hue, value.abs().min(1.0))
}

pub fn draw(ui: &mut Ui, brain: &Brain, thought: &Thought) {
    let size = vec2(ui.available_width(), 200.0);
    let (area, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let painter = ui.painter_at(area);
    let columns = [
        area.left() + 90.0,
        area.center().x + 30.0,
        area.right() - 76.0,
    ];
    let node = |column: usize, index: usize, count: usize| -> Pos2 {
        let step = area.height() / count as f32;
        pos2(columns[column], area.top() + step * (index as f32 + 0.5))
    };

    let layers: [(&[f32], usize); 2] = [(&thought.inputs, HIDDEN), (&thought.hidden, OUTPUTS)];
    for (layer, (values, next)) in layers.into_iter().enumerate() {
        for (from, value) in values.iter().enumerate() {
            for to in 0..next {
                let carried = value * brain.weight(layer == 1, from, to);
                let strength = carried.abs().min(1.5) / 1.5;
                if strength > 0.1 {
                    let line = [node(layer, from, values.len()), node(layer + 1, to, next)];
                    let color = signal(carried).gamma_multiply(0.15 + 0.55 * strength);
                    painter.line_segment(line, Stroke::new(0.5 + 2.0 * strength, color));
                }
            }
        }
    }

    let values: [&[f32]; 3] = [&thought.inputs, &thought.hidden, &thought.outputs];
    for (column, values) in values.into_iter().enumerate() {
        for (index, &value) in values.iter().enumerate() {
            let at = node(column, index, values.len());
            painter.circle(at, 9.0, signal(value), Stroke::new(1.0, theme::MUTED));
        }
    }

    let font = FontId::proportional(14.0);
    for (index, name) in INPUT_NAMES.iter().enumerate() {
        let at = node(0, index, INPUTS) - vec2(16.0, 0.0);
        painter.text(at, Align2::RIGHT_CENTER, name, font.clone(), theme::MUTED);
    }
    for (index, name) in OUTPUT_NAMES.iter().enumerate() {
        let at = node(2, index, OUTPUTS) + vec2(16.0, 0.0);
        painter.text(at, Align2::LEFT_CENTER, name, font.clone(), theme::INK);
    }
}

/// The two outputs in words.
pub fn decision([steering, pedal]: [f32; OUTPUTS]) -> String {
    let turn = match steering {
        s if s < -0.05 => format!("Steering left {:.2}", -s),
        s if s > 0.05 => format!("Steering right {s:.2}"),
        _ => "Steering straight".to_owned(),
    };
    let foot = if pedal > 0.0 { "throttle" } else { "brake" };
    format!("{turn}, {foot} {:.2}", pedal.abs())
}
