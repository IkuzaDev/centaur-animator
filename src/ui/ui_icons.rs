use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};
#[derive(Clone, Copy)]
pub enum Icon {
    Move,
    Rotate,
    Avatar,
    Link,
    Fit,
    Save,
    Shape,
    Ellipse,
    Text,
    Play,
    Pause,
    Rewind,
    Chat,
}
pub fn button(ui: &mut egui::Ui, icon: Icon, label: &str, selected: bool) -> egui::Response {
    let font = egui::FontId::proportional(13.0);
    let text = ui
        .painter()
        .layout_no_wrap(label.into(), font, ui.visuals().text_color());
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(text.size().x + 42.0, 32.0), egui::Sense::click());
    let visuals = ui.style().interact_selectable(&response, selected);
    ui.painter().rect(
        rect,
        7.0,
        visuals.bg_fill,
        visuals.bg_stroke,
        egui::StrokeKind::Inside,
    );
    let center = rect.left_center() + Vec2::new(15.0, 0.0);
    paint(ui, icon, center, visuals.fg_stroke.color);
    ui.painter().galley(
        rect.min + Vec2::new(30.0, (rect.height() - text.size().y) * 0.5),
        text,
        visuals.text_color(),
    );
    response
}
fn paint(ui: &egui::Ui, icon: Icon, center: Pos2, color: Color32) {
    paint_icon(ui, icon, center, color, 16.0);
}
pub fn paint_icon(ui: &egui::Ui, icon: Icon, center: egui::Pos2, color: Color32, size: f32) {
    let p = ui.painter();
    let stroke = Stroke::new((size / 8.0).max(1.2), color);
    let point = |x: f32, y: f32| center + Vec2::new(x * size / 16.0, y * size / 16.0);
    match icon {
        Icon::Play => {
            p.add(egui::Shape::convex_polygon(
                vec![point(-4.0, -6.0), point(6.0, 0.0), point(-4.0, 6.0)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Pause => {
            p.rect_filled(
                Rect::from_center_size(point(-2.6, 0.0), Vec2::new(size * 0.22, size * 0.72)),
                2.0,
                color,
            );
            p.rect_filled(
                Rect::from_center_size(point(2.6, 0.0), Vec2::new(size * 0.22, size * 0.72)),
                2.0,
                color,
            );
        }
        Icon::Rewind => {
            p.line_segment([point(-6.0, -6.0), point(-6.0, 6.0)], stroke);
            p.add(egui::Shape::convex_polygon(
                vec![point(5.0, -6.0), point(-4.0, 0.0), point(5.0, 6.0)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Move => {
            p.line_segment([point(-6.0, 0.0), point(6.0, 0.0)], stroke);
            p.line_segment([point(0.0, -6.0), point(0.0, 6.0)], stroke);
            for (x, y) in [(-6.0, 0.0), (6.0, 0.0), (0.0, -6.0), (0.0, 6.0)] {
                p.circle_filled(point(x, y), 1.8, color);
            }
        }
        Icon::Rotate => {
            p.circle_stroke(center, size * 0.34, stroke);
            p.add(egui::Shape::convex_polygon(
                vec![point(3.0, -7.0), point(7.0, -7.0), point(7.0, -3.0)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Avatar => {
            p.circle_stroke(point(0.0, -3.0), size * 0.16, stroke);
            p.add(egui::Shape::line(
                vec![
                    point(-5.0, 6.0),
                    point(-5.0, 3.0),
                    point(-3.0, 1.0),
                    point(3.0, 1.0),
                    point(5.0, 3.0),
                    point(5.0, 6.0),
                ],
                stroke,
            ));
        }
        Icon::Link => {
            p.rect_stroke(
                Rect::from_center_size(point(-2.5, 0.0), Vec2::new(size * 0.45, size * 0.28)),
                4.0,
                stroke,
                egui::StrokeKind::Inside,
            );
            p.rect_stroke(
                Rect::from_center_size(point(2.5, 0.0), Vec2::new(size * 0.45, size * 0.28)),
                4.0,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        Icon::Fit => {
            for (x, y, sx, sy) in [
                (-6.0, -6.0, 1.0, 1.0),
                (6.0, -6.0, -1.0, 1.0),
                (-6.0, 6.0, 1.0, -1.0),
                (6.0, 6.0, -1.0, -1.0),
            ] {
                p.line_segment([point(x, y), point(x + sx * 3.0, y)], stroke);
                p.line_segment([point(x, y), point(x, y + sy * 3.0)], stroke);
            }
        }
        Icon::Save => {
            p.rect_stroke(
                Rect::from_center_size(center, Vec2::splat(size * 0.78)),
                2.0,
                stroke,
                egui::StrokeKind::Inside,
            );
            p.rect_filled(
                Rect::from_center_size(point(0.0, 2.0), Vec2::new(size * 0.38, size * 0.25)),
                1.0,
                color,
            );
            p.line_segment([point(-3.0, -5.0), point(3.0, -5.0)], stroke);
        }
        Icon::Shape => {
            p.rect_stroke(
                Rect::from_center_size(center, Vec2::new(size * 0.78, size * 0.58)),
                2.0,
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        Icon::Ellipse => {
            p.circle_stroke(center, size * 0.34, stroke);
        }
        Icon::Text => {
            p.line_segment([point(-5.0, -5.0), point(5.0, -5.0)], stroke);
            p.line_segment([point(0.0, -5.0), point(0.0, 5.0)], stroke);
            p.line_segment([point(-3.0, 5.0), point(3.0, 5.0)], stroke);
        }
        Icon::Chat => {
            p.rect_stroke(
                Rect::from_center_size(center, Vec2::new(size * 0.82, size * 0.58)),
                3.0,
                stroke,
                egui::StrokeKind::Inside,
            );
            p.line_segment([point(-3.0, 4.0), point(-5.0, 7.0)], stroke);
            p.line_segment([point(-3.0, -1.0), point(3.0, -1.0)], stroke);
            p.line_segment([point(-3.0, 2.0), point(2.0, 2.0)], stroke);
        }
    }
}
pub fn rail_button(ui: &mut egui::Ui, icon: Icon, tooltip: &str, selected: bool) -> egui::Response {
    use crate::ui_theme;
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 30.0), egui::Sense::click());
    let painter = ui.painter_at(rect);
    painter.rect_filled(
        rect,
        4.0,
        if selected {
            Color32::from_rgb(38, 48, 64)
        } else {
            Color32::TRANSPARENT
        },
    );
    if selected {
        painter.rect_filled(
            Rect::from_min_max(
                Pos2::new(rect.left(), rect.top() + 4.0),
                Pos2::new(rect.left() + 2.5, rect.bottom() - 4.0),
            ),
            1.0,
            ui_theme::ACCENT,
        );
    }
    let color = if selected {
        ui_theme::ACCENT
    } else {
        ui_theme::TEXT_SECONDARY
    };
    paint_icon(ui, icon, rect.center(), color, 15.0);
    let _ = resp.clone().on_hover_text(tooltip);
    resp
}
