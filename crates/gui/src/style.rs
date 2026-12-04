use egui::{Color32, CornerRadius, FontId, Stroke, TextStyle, TextEdit, Margin, vec2};

const BG: Color32 = Color32::from_rgb(20, 22, 28);
const PANEL: Color32 = Color32::from_rgb(28, 31, 39);
const WIDGET: Color32 = Color32::from_rgb(44, 48, 60);
const HOVER: Color32 = Color32::from_rgb(64, 70, 92);
const ACTIVE: Color32 = Color32::from_rgb(84, 94, 130);
const ACCENT: Color32 = Color32::from_rgb(90, 140, 240);

pub fn field(ui: &mut egui::Ui, text: &mut String) {
    ui.add(
        TextEdit::singleline(text)
            .margin(Margin::symmetric(10, 8))
            .desired_width(280.0),
    );
}

pub fn apply_style(ctx: &egui::Context) {
    ctx.style_mut(|style| {
        // Fornts
        style.text_styles = [
            (TextStyle::Heading, FontId::proportional(22.0)),
            (TextStyle::Body, FontId::proportional(15.0)),
            (TextStyle::Button, FontId::proportional(15.0)),
            (TextStyle::Small, FontId::proportional(12.0)),
            (TextStyle::Monospace, FontId::proportional(13.0)),
        ]
        .into();

        // Spaces
        style.spacing.item_spacing = vec2(10.0, 8.0);
        style.spacing.button_padding = vec2(12.0, 6.0);
        style.spacing.interact_size.y = 28.0;
        style.spacing.window_margin = egui::Margin::same(12);

        // Motion
        style.animation_time = 0.08;

        // Colors
        let vis = &mut style.visuals;
        vis.dark_mode = true;
        vis.panel_fill = PANEL;
        vis.window_fill = PANEL;
        vis.extreme_bg_color = BG;
        vis.faint_bg_color = WIDGET;
        vis.hyperlink_color = ACCENT;
        vis.error_fg_color = Color32::from_rgb(240, 190, 80);
        vis.warn_fg_color = Color32::from_rgb(240, 190, 80);
        vis.selection.bg_fill = ACCENT.linear_multiply(0.5);
        vis.selection.stroke = Stroke::new(1.0f32, ACCENT);

        // Borders
        let rad = CornerRadius::same(6);
        vis.window_corner_radius = CornerRadius::same(10);
        vis.menu_corner_radius = rad;

        // Widgets State
        vis.widgets.noninteractive.bg_fill = PANEL;
        vis.widgets.noninteractive.bg_stroke = Stroke::new(1.0f32, WIDGET);

        vis.widgets.inactive.bg_fill = WIDGET;
        vis.widgets.inactive.weak_bg_fill = WIDGET;
        vis.widgets.inactive.corner_radius = rad;

        vis.widgets.hovered.bg_fill = HOVER;
        vis.widgets.hovered.weak_bg_fill = HOVER;
        vis.widgets.hovered.bg_stroke = Stroke::new(1.0f32, ACCENT);
        vis.widgets.hovered.corner_radius = rad;

        vis.widgets.active.bg_fill = ACTIVE;
        vis.widgets.active.weak_bg_fill = ACTIVE;
        vis.widgets.active.corner_radius = rad;

        vis.widgets.open.corner_radius = rad;
    });
}
