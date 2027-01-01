use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Response,
    RichText, Stroke, TextStyle, Theme, Ui, epaint::text::VariationCoords,
};
use std::sync::Arc;

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

pub const TABLE: Color32 = hex(0xeef1f6);
pub const CARD: Color32 = Color32::WHITE;
pub const INK: Color32 = hex(0x14213d);
pub const MUTED: Color32 = hex(0x4a5775);
pub const LINE: Color32 = hex(0xd5dbe7);
pub const COBALT: Color32 = hex(0x1f4fd1);
pub const SUNNY: Color32 = hex(0xffcc21);
pub const KERB: Color32 = hex(0xe8432e);
pub const GRASS: Color32 = hex(0x7fbf6a);
pub const ASPHALT: Color32 = hex(0x4a4f5c);
/// Car colors: the paints of a toy set, all clear against the asphalt.
pub const PAINTS: [Color32; 8] = [
    SUNNY,
    hex(0x4f8bff),
    hex(0xff5a43),
    Color32::WHITE,
    hex(0xff8a1f),
    hex(0x2fd0bd),
    hex(0xff86b6),
    hex(0xb58cff),
];

pub const RADIUS: CornerRadius = CornerRadius::same(10);
const BOLD: &str = "bold";

pub fn apply(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let rubik = include_bytes!("../assets/Rubik.ttf");
    for (name, weight) in [("rubik", 400.0), (BOLD, 650.0)] {
        let mut data = FontData::from_static(rubik);
        data.tweak.coords = VariationCoords::new([("wght", weight)]);
        fonts.font_data.insert(name.to_owned(), Arc::new(data));
    }
    let fallbacks = fonts.families[&FontFamily::Proportional].clone();
    let family = fonts.families.entry(FontFamily::Proportional).or_default();
    family.insert(0, "rubik".to_owned());
    let bold = std::iter::once(BOLD.to_owned()).chain(fallbacks);
    fonts
        .families
        .insert(FontFamily::Name(BOLD.into()), bold.collect());
    ctx.set_fonts(fonts);

    ctx.set_theme(Theme::Light);
    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Small, FontId::proportional(14.0)),
            (TextStyle::Body, FontId::proportional(16.0)),
            (TextStyle::Button, FontId::proportional(16.0)),
            (TextStyle::Heading, bold_font(22.0)),
            (TextStyle::Monospace, FontId::monospace(14.0)),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(10.0, 8.0);
        style.spacing.button_padding = egui::vec2(14.0, 7.0);
        style.spacing.interact_size.y = 32.0;
        style.spacing.slider_width = 150.0;

        let visuals = &mut style.visuals;
        visuals.override_text_color = Some(INK);
        visuals.weak_text_color = Some(MUTED);
        visuals.panel_fill = TABLE;
        visuals.window_fill = CARD;
        visuals.window_stroke = Stroke::new(1.0, LINE);
        visuals.extreme_bg_color = CARD;
        visuals.text_edit_bg_color = Some(TABLE);
        visuals.selection.bg_fill = SUNNY.gamma_multiply(0.55);
        visuals.selection.stroke = Stroke::new(1.5, COBALT);
        visuals.text_cursor.stroke = Stroke::new(2.0, COBALT);
        visuals.slider_trailing_fill = true;
        visuals.menu_corner_radius = RADIUS;

        let widgets = &mut visuals.widgets;
        widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
        for (state, fill) in [
            (&mut widgets.inactive, hex(0xe3e8f2)),
            (&mut widgets.hovered, hex(0xd3dbec)),
            (&mut widgets.active, hex(0xc3cee6)),
            (&mut widgets.open, hex(0xd3dbec)),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.corner_radius = RADIUS;
            state.fg_stroke.color = INK;
        }
        widgets.hovered.bg_stroke = Stroke::new(1.0, COBALT);
        widgets.active.bg_stroke = Stroke::new(2.0, COBALT);
    });
}

pub fn bold_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}

pub fn bold(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(bold_font(size))
}

pub fn card<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(CARD)
        .corner_radius(RADIUS)
        .inner_margin(Margin::symmetric(18, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// The one action a screen wants pressed.
pub fn primary(ui: &mut Ui, enabled: bool, text: &str) -> Response {
    let button = egui::Button::new(bold(text, 17.0)).fill(SUNNY);
    ui.add_enabled(enabled, button)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_typeface_writes_ukrainian() {
        let ctx = egui::Context::default();
        apply(&ctx);
        ctx.run_ui(Default::default(), |_| {})
            .textures_delta
            .clear();
        for font in [FontId::proportional(16.0), bold_font(16.0)] {
            let own = ctx.fonts(|fonts| fonts.definitions().families[&font.family][0].clone());
            let data = ctx.fonts(|fonts| fonts.definitions().font_data[&own].clone());
            let mut only = FontDefinitions::empty();
            only.font_data.insert(own.clone(), data);
            only.families.insert(FontFamily::Proportional, vec![own]);
            let mut fonts = egui::epaint::text::Fonts::new(Default::default(), only);
            for letter in "АБЯабяІіЇїЄєҐґ’«»×".chars() {
                let font = FontId::proportional(16.0);
                let drawn = fonts.with_pixels_per_point(1.0).has_glyph(&font, letter);
                assert!(drawn, "{letter}");
            }
        }
    }
}
