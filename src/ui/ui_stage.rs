use eframe::egui;
use egui::RichText;
pub fn palette_row(ui: &mut egui::Ui, label: &str, value: &mut String, dirty: &mut bool) {
    ui.horizontal(|ui| {
        let mut col = parse_hex(value);
        if ui.color_edit_button_srgb(&mut col).changed() {
            *value = format!("#{:02X}{:02X}{:02X}", col[0], col[1], col[2]);
            *dirty = true;
        }
        ui.label(RichText::new(label).size(12.0));
    });
}
fn parse_hex(s: &str) -> [u8; 3] {
    let t = s.trim_start_matches('#');
    if t.len() >= 6 {
        let r = u8::from_str_radix(&t[0..2], 16).unwrap_or(0);
        let g = u8::from_str_radix(&t[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&t[4..6], 16).unwrap_or(0);
        [r, g, b]
    } else {
        [128, 128, 128]
    }
}
