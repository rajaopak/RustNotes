mod connector_toolbar;
mod equation_dialog;
mod inline_editors;
mod shape_toolbar;
mod text_toolbar;

pub use connector_toolbar::render_floating_connector_toolbar;
pub use equation_dialog::render_equation_modal_dialog;
pub use inline_editors::render_inline_text_editor;
pub use shape_toolbar::render_floating_shape_toolbar;
pub use text_toolbar::render_floating_text_toolbar;

use crate::app::theme::UiPalette;
use eframe::egui::{self, Color32, Rect, Stroke, Ui};

/// Memformat ketebalan garis (mis. `1.5 px`, `2.5 px`, `4 px`, `6 px`) tanpa kehilangan presisi desimal.
pub(crate) fn format_stroke_px(width: f32) -> String {
    if (width - width.round()).abs() < 0.05 {
        format!("{:.0} px", width)
    } else {
        format!("{width:.1} px")
    }
}

/// Menjepit koordinat X secara aman ke dalam `[bounds.left() + margin, bounds.right() - margin]`
/// tanpa pernah panic apabila `bounds.width() < margin * 2.0`.
pub(crate) fn safe_clamp_x(x: f32, bounds: Rect, margin: f32) -> f32 {
    let min_x = bounds.left() + margin;
    let max_x = bounds.right() - margin;
    if min_x <= max_x {
        x.clamp(min_x, max_x)
    } else {
        bounds.center().x
    }
}

/// Mengembalikan batas viewport layar terlihat untuk penempatan floating toolbar (`egui::Area`),
/// jatuh kembali ke `canvas_rect` bila viewport tidak positif.
pub(super) fn floating_toolbar_bounds(ui: &Ui, canvas_rect: Rect) -> Rect {
    let viewport = ui.clip_rect().intersect(ui.ctx().screen_rect());
    if viewport.is_positive() {
        viewport
    } else {
        canvas_rect
    }
}

/// Tema visual dinamis untuk bilah alat mengambang (Floating Toolbars: Connector, Shape, Text).
/// Menyesuaikan warna latar belakang, teks, border, dan tombol dengan `UiPalette` aktif (Dark / Light).
#[derive(Clone, Copy, Debug)]
pub struct FloatingToolbarStyle {
    pub bg_color: Color32,
    pub border_stroke: Stroke,
    pub primary_text_color: Color32,
    pub secondary_text_color: Color32,
    pub inactive_btn_bg: Color32,
    pub hovered_btn_bg: Color32,
    pub active_btn_bg: Color32,
    pub divider_stroke: Stroke,
    pub shadow: egui::epaint::Shadow,
    pub is_dark: bool,
}

impl FloatingToolbarStyle {
    pub fn from_ui(ui: &egui::Ui) -> Self {
        let pal = UiPalette::from_visuals(ui.visuals());
        Self {
            bg_color: pal.bg_elevated,
            border_stroke: Stroke::NONE,
            primary_text_color: pal.text_primary,
            secondary_text_color: pal.text_secondary,
            inactive_btn_bg: pal.btn_neutral_bg,
            hovered_btn_bg: pal.btn_neutral_hover,
            active_btn_bg: pal.accent,
            divider_stroke: Stroke::new(1.0_f32, pal.border_subtle),
            shadow: pal.floating_shadow(),
            is_dark: pal.is_dark,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::format_stroke_px;
    use std::collections::HashSet;

    #[test]
    fn test_format_stroke_px_distinct_subinteger_widths() {
        let labels = [
            format_stroke_px(1.5),
            format_stroke_px(2.5),
            format_stroke_px(4.0),
            format_stroke_px(6.0),
        ];
        assert_eq!(labels, ["1.5 px", "2.5 px", "4 px", "6 px"]);
        let unique: HashSet<&str> = labels.iter().map(String::as_str).collect();
        assert_eq!(unique.len(), 4);
    }
}
