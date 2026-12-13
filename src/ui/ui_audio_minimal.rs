use crate::ui_theme;
use egui::RichText;
pub fn test() {
    let _ = RichText::new("test").color(ui_theme::TEXT);
}
