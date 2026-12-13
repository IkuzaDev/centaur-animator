use eframe::egui::{
    self, Button, Color32, FontId, Pos2, RichText, Slider, Stroke, TextEdit, TextStyle, Ui, Vec2,
};
pub const BG_DARK: Color32 = Color32::from_rgb(18, 20, 24);
pub const PANEL_BG: Color32 = Color32::from_rgb(26, 28, 33);
pub const PANEL_HOVER: Color32 = Color32::from_rgb(34, 37, 44);
pub const PANEL_ACTIVE: Color32 = Color32::from_rgb(42, 46, 54);
pub const BORDER: Color32 = Color32::from_rgb(48, 52, 60);
pub const BORDER_LIGHT: Color32 = Color32::from_rgb(60, 65, 75);
pub const ACCENT: Color32 = Color32::from_rgb(0, 156, 255);
pub const ACCENT_LIGHT: Color32 = Color32::from_rgb(0, 180, 255);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(235, 240, 248);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(170, 180, 195);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(120, 130, 148);
pub const SUCCESS: Color32 = Color32::from_rgb(72, 190, 130);
pub const WARNING: Color32 = Color32::from_rgb(255, 185, 50);
pub const ERROR: Color32 = Color32::from_rgb(240, 80, 80);
pub const TEXT: Color32 = TEXT_PRIMARY;
pub const MUTED: Color32 = TEXT_MUTED;
pub const BACKGROUND: Color32 = BG_DARK;
pub const ITALIC: Color32 = Color32::from_rgb(140, 150, 165);
pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style
        .text_styles
        .insert(TextStyle::Heading, FontId::proportional(16.0));
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(13.0));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::proportional(12.0));
    style
        .text_styles
        .insert(TextStyle::Small, FontId::proportional(11.0));
    style
        .text_styles
        .insert(TextStyle::Monospace, FontId::monospace(11.5));
    style.spacing.item_spacing = Vec2::new(6.0, 4.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    style.spacing.interact_size = Vec2::new(32.0, 26.0);
    style.spacing.slider_width = 120.0;
    style.spacing.combo_width = 160.0;
    style.spacing.indent = 8.0;
    style.spacing.window_margin = egui::Margin::same(6);
    let v = &mut style.visuals;
    v.panel_fill = Color32::from_rgb(25, 28, 33);
    v.window_fill = Color32::from_rgb(22, 25, 30);
    v.extreme_bg_color = Color32::from_rgb(16, 18, 22);
    v.faint_bg_color = Color32::from_rgb(30, 33, 38);
    v.code_bg_color = Color32::from_rgb(14, 16, 20);
    v.selection.bg_fill = Color32::from_rgb(30, 60, 100);
    v.selection.stroke = Stroke::new(1.0, Color32::from_rgb(100, 160, 255));
    v.window_stroke = Stroke::new(1.0, Color32::from_rgb(50, 55, 62));
    v.window_corner_radius = egui::CornerRadius::same(8);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(45, 50, 58));
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Color32::from_rgb(140, 150, 165));
    v.widgets.noninteractive.bg_fill = Color32::from_rgb(28, 31, 37);
    v.widgets.noninteractive.corner_radius = egui::CornerRadius::same(4);
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = egui::CornerRadius::same(4);
        w.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
        w.bg_stroke = Stroke::new(1.0, Color32::from_rgb(50, 55, 62));
        w.expansion = 1.0;
    }
    v.widgets.hovered.bg_fill = Color32::from_rgb(34, 38, 46);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(32, 36, 43);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(70, 140, 220));
    v.widgets.active.bg_fill = Color32::from_rgb(38, 43, 52);
    v.widgets.active.weak_bg_fill = Color32::from_rgb(36, 41, 50);
    v.widgets.active.bg_stroke = Stroke::new(1.2, ACCENT);
    v.widgets.open.bg_fill = Color32::from_rgb(32, 36, 43);
    v.widgets.open.weak_bg_fill = Color32::from_rgb(30, 34, 41);
    style.spacing.scroll.bar_width = 8.0;
    style.spacing.scroll.handle_min_length = 20.0;
    style.spacing.scroll.bar_inner_margin = 2.0;
    style.spacing.scroll.bar_outer_margin = 1.0;
    style.spacing.scroll.floating = false;
    style.spacing.scroll.dormant_background_opacity = 0.15;
    style.spacing.scroll.dormant_handle_opacity = 0.3;
    style.spacing.scroll.active_background_opacity = 0.3;
    style.spacing.scroll.active_handle_opacity = 0.7;
    ctx.set_style_of(egui::Theme::Dark, style);
}
pub fn section_with_icon(ui: &mut egui::Ui, icon: &str, title: &str, subtitle: &str) {
    ui.add_space(4.0);
    egui::Frame::new()
        .fill(Color32::from_rgb(28, 32, 38))
        .stroke(Stroke::new(1.0, Color32::from_rgb(40, 45, 52)))
        .inner_margin(egui::Margin::same(6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if !icon.is_empty() {
                    ui.label(RichText::new(icon).size(13.0).color(ITALIC));
                    ui.add_space(6.0);
                }
                ui.label(RichText::new(title).size(13.0).strong().color(TEXT_PRIMARY));
                if !subtitle.is_empty() {
                    ui.add_space(4.0);
                    ui.label(RichText::new(subtitle).size(10.5).color(ITALIC));
                }
            });
        });
    ui.add_space(6.0);
}
pub fn panel_header(ui: &mut egui::Ui, title: &str) {
    egui::Frame::new()
        .fill(Color32::from_rgb(28, 32, 38))
        .stroke(Stroke::new(1.0, Color32::from_rgb(40, 45, 52)))
        .inner_margin(egui::Margin::same(6))
        .show(ui, |ui| {
            ui.label(RichText::new(title).size(12.5).strong().color(TEXT_PRIMARY));
        });
    ui.add_space(6.0);
}
pub fn label_muted(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(10.5).color(ITALIC));
}
pub fn value(ui: &mut egui::Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .size(11.5)
            .monospace()
            .color(Color32::from_rgb(160, 180, 200)),
    );
}
pub fn label_with_value(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(11.0).color(TEXT_SECONDARY));
        ui.label(
            RichText::new(value)
                .size(11.5)
                .monospace()
                .color(Color32::from_rgb(160, 180, 200)),
        );
    });
}
pub fn tool_button(ui: &mut egui::Ui, icon: &str, tooltip: &str, active: bool) -> egui::Response {
    let resp = ui.add(
        Button::new(RichText::new(icon).size(15.0))
            .fill(if active {
                Color32::from_rgb(40, 90, 160)
            } else {
                Color32::TRANSPARENT
            })
            .stroke(if active {
                Stroke::new(1.5, ACCENT)
            } else {
                Stroke::new(1.0, Color32::from_rgb(50, 55, 62))
            })
            .corner_radius(4)
            .min_size(Vec2::new(30.0, 28.0)),
    );
    resp.clone().on_hover_text(tooltip);
    resp
}
pub fn icon_button(ui: &mut egui::Ui, icon: &str, tooltip: &str) -> egui::Response {
    ui.add(
        Button::new(RichText::new(icon).size(14.5))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0, Color32::from_rgb(50, 55, 62)))
            .corner_radius(4)
            .min_size(Vec2::new(28.0, 26.0)),
    )
    .on_hover_text(tooltip)
}
pub fn toggle_button(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    ui.add(
        Button::new(RichText::new(label).size(11.5).strong())
            .fill(if active {
                Color32::from_rgb(30, 70, 130)
            } else {
                Color32::TRANSPARENT
            })
            .stroke(if active {
                Stroke::new(1.0, ACCENT)
            } else {
                Stroke::new(1.0, Color32::from_rgb(50, 55, 62))
            })
            .corner_radius(4),
    )
}
pub fn labeled_text_edit(ui: &mut egui::Ui, label: &str, text: &mut String, hint: &str) -> bool {
    let mut changed = false;
    ui.label(RichText::new(label).size(11.5).color(TEXT_SECONDARY));
    ui.add_space(2.0);
    let resp = ui.add(
        TextEdit::singleline(text)
            .desired_width(150.0)
            .hint_text(hint),
    );
    changed |= resp.changed();
    if !hint.is_empty() {
        ui.label(RichText::new(hint).size(10.5).color(ITALIC));
    }
    changed
}
pub fn labeled_slider(ui: &mut egui::Ui, label: &str, value: &mut f32, min: f32, max: f32) -> bool {
    let mut changed = false;
    if *value < min {
        *value = min;
    }
    if *value > max {
        *value = max;
    }
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(11.5).color(TEXT_SECONDARY));
        ui.add_space(4.0);
        let resp = ui.add(Slider::new(value, min..=max).step_by(0.01).text(""));
        changed |= resp.changed();
        if *value < min {
            *value = min;
        }
        if *value > max {
            *value = max;
        }
    });
    changed
}
pub fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        Button::new(RichText::new(label).color(Color32::WHITE).strong())
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .corner_radius(6)
            .min_size(Vec2::new(100.0, 28.0)),
    )
}
pub fn secondary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        Button::new(RichText::new(label).color(TEXT_PRIMARY))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0, Color32::from_rgb(50, 55, 62)))
            .corner_radius(4),
    )
}
pub fn badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    ui.horizontal(|ui| {
        let painter = ui.painter();
        painter.circle_filled(Pos2::new(6.0, 6.0), 3.5, color);
        ui.add_space(5.0);
        ui.label(RichText::new(text).size(10.0).color(TEXT_MUTED));
    });
}
pub fn status_indicator(ui: &mut egui::Ui, active: bool, label: &str) {
    let color = if active {
        SUCCESS
    } else {
        Color32::from_rgb(100, 110, 120)
    };
    ui.horizontal(|ui| {
        let painter = ui.painter();
        painter.circle_filled(Pos2::new(6.0, 6.0), 3.5, color);
        ui.add_space(5.0);
        ui.label(RichText::new(label).size(11.0).color(TEXT_SECONDARY));
    });
}
pub fn section(
    ui: &mut egui::Ui,
    id: &str,
    title: &str,
    default_open: bool,
    body: impl FnOnce(&mut egui::Ui),
) {
    egui::CollapsingHeader::new(RichText::new(title).size(12.0).strong().color(TEXT_PRIMARY))
        .id_salt(id)
        .default_open(default_open)
        .show(ui, body);
    ui.add_space(4.0);
}
pub fn divider(ui: &mut egui::Ui) {
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(4.0);
}
pub fn small_gap(ui: &mut egui::Ui) {
    ui.add_space(2.0);
}
pub fn icon_text_button(
    ui: &mut egui::Ui,
    icon: &str,
    text: &str,
    tooltip: &str,
) -> egui::Response {
    ui.add(
        Button::new(RichText::new(format!("{}{}", icon, text)).size(11.5))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0, Color32::from_rgb(50, 55, 62)))
            .corner_radius(4),
    )
    .on_hover_text(tooltip)
}
pub fn menu_button(ui: &mut egui::Ui, label: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    ui.menu_button(label, |ui| {
        add_contents(ui);
    });
}
pub fn primary(ui: &mut egui::Ui, label: &str, enabled: bool) -> egui::Response {
    ui.add_enabled(
        enabled,
        Button::new(RichText::new(label).color(Color32::WHITE).strong())
            .fill(ACCENT)
            .stroke(Stroke::NONE)
            .corner_radius(6),
    )
}
pub fn danger(ui: &mut egui::Ui, label: &str, enabled: bool) -> egui::Response {
    ui.add_enabled(
        enabled,
        Button::new(RichText::new(label).color(Color32::WHITE).strong())
            .fill(ERROR)
            .stroke(Stroke::NONE)
            .corner_radius(6),
    )
}
pub fn ghost(ui: &mut egui::Ui, label: &str, enabled: bool) -> egui::Response {
    ui.add_enabled(
        enabled,
        Button::new(RichText::new(label).color(TEXT_SECONDARY))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE)
            .corner_radius(4),
    )
}
pub fn ghost_stroke(ui: &mut egui::Ui, label: &str, enabled: bool) -> egui::Response {
    ui.add_enabled(
        enabled,
        Button::new(RichText::new(label).color(TEXT_SECONDARY))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0, BORDER_LIGHT))
            .corner_radius(4),
    )
}
pub fn icon_only(
    ui: &mut egui::Ui,
    icon: &str,
    tooltip: &str,
    selected: bool,
    enabled: bool,
) -> egui::Response {
    let resp = ui.add_enabled(
        enabled,
        Button::new(RichText::new(icon).size(16.0).color(if selected {
            ACCENT
        } else {
            TEXT_SECONDARY
        }))
        .fill(if selected {
            Color32::from_rgb(0, 80, 160)
        } else {
            Color32::TRANSPARENT
        })
        .stroke(if selected {
            Stroke::new(1.0, ACCENT)
        } else {
            Stroke::NONE
        })
        .corner_radius(6)
        .min_size(Vec2::new(32.0, 28.0)),
    );
    resp.on_hover_text(tooltip)
}
pub fn tab_bar<T: PartialEq + Clone>(ui: &mut egui::Ui, current: &mut T, tabs: &[(&str, T)]) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for (label, value) in tabs {
            let active = *current == *value;
            let txt = RichText::new(*label).size(11.5);
            let txt = if active {
                txt.color(Color32::WHITE).strong()
            } else {
                txt.color(TEXT_SECONDARY)
            };
            let resp = ui.add(
                Button::new(txt)
                    .fill(if active {
                        Color32::from_rgb(48, 54, 64)
                    } else {
                        Color32::TRANSPARENT
                    })
                    .corner_radius(6)
                    .min_size(Vec2::new(0.0, 24.0)),
            );
            if resp.clicked() {
                *current = (*value).clone();
            }
        }
    });
}
pub fn list_item(ui: &mut egui::Ui, label: &str, hint: &str, selected: bool) -> egui::Response {
    let txt = RichText::new(label).size(12.5);
    let txt = if selected {
        txt.color(Color32::WHITE).strong()
    } else {
        txt.color(TEXT_PRIMARY)
    };
    let b = Button::new(txt)
        .fill(if selected {
            Color32::from_rgb(40, 48, 62)
        } else {
            Color32::TRANSPARENT
        })
        .stroke(if selected {
            Stroke::new(1.0, ACCENT)
        } else {
            Stroke::NONE
        })
        .corner_radius(6)
        .min_size(Vec2::new(ui.available_width().clamp(100.0, 220.0), 30.0));
    let r = ui.add(b);
    if hint.is_empty() {
        r
    } else {
        r.on_hover_text(hint)
    }
}
