use super::{Icon, paint_icon};
use crate::app::ui::theme::{RADIUS_MD, ROW_COMPACT, SPACE_SM, TYPE_SECONDARY, UiPalette};
use eframe::egui::{self, Pos2, RichText, Stroke, StrokeKind, Vec2};

/// Tombol ikon persegi ringkas (32×32 default atau ukuran khusus).
pub fn icon_button(
    ui: &mut egui::Ui,
    palette: &UiPalette,
    icon: Icon,
    active: bool,
    size: Vec2,
    icon_px: f32,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let fill = if active {
            palette.accent_soft_bg
        } else if hovered {
            palette.btn_neutral_hover
        } else {
            palette.btn_neutral_bg
        };
        let fg = if active {
            palette.accent_text
        } else if hovered {
            palette.text_primary
        } else {
            palette.text_secondary
        };
        ui.painter()
            .rect(rect, RADIUS_MD, fill, Stroke::NONE, StrokeKind::Inside);
        paint_icon(ui.painter(), rect.center(), icon_px, fg, icon);
    }
    resp
}

/// Tombol kompak dengan ikon vektor sejajar kiri dan teks rata tengah vertikal.
pub fn icon_text_button(
    ui: &mut egui::Ui,
    palette: &UiPalette,
    icon: Icon,
    label: &str,
    active: bool,
    min_width: f32,
) -> egui::Response {
    let font_id = egui::FontId::proportional(TYPE_SECONDARY);
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_string(), font_id.clone(), palette.text_primary);
    let pad_x = 12.0_f32;
    let icon_sz = 15.0_f32;
    let gap = SPACE_SM;
    let content_w = icon_sz + gap + galley.size().x + pad_x * 2.0;
    let w = content_w.max(min_width);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, ROW_COMPACT), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let fill = if active {
            palette.accent_soft_bg
        } else if hovered {
            palette.btn_neutral_hover
        } else {
            palette.btn_neutral_bg
        };
        let fg = if active {
            palette.accent_text
        } else {
            palette.text_primary
        };
        let ic_col = if active {
            palette.accent_text
        } else if hovered {
            palette.text_primary
        } else {
            palette.text_secondary
        };
        ui.painter()
            .rect(rect, RADIUS_MD, fill, Stroke::NONE, StrokeKind::Inside);
        let total_inner_w = icon_sz + gap + galley.size().x;
        let start_x = rect.center().x - total_inner_w * 0.5;
        let ic_center = Pos2::new(start_x + icon_sz * 0.5, rect.center().y);
        paint_icon(ui.painter(), ic_center, icon_sz, ic_col, icon);
        let text_pos = Pos2::new(start_x + icon_sz + gap, rect.center().y);
        ui.painter().text(
            text_pos,
            egui::Align2::LEFT_CENTER,
            RichText::new(label).text(),
            font_id,
            fg,
        );
    }
    resp
}

/// Ilustrasi garis vektor tenang untuk kondisi kosong di Library (pengganti emoji raksasa).
pub fn paint_empty_state_illustration(
    painter: &egui::Painter,
    center: Pos2,
    palette: &UiPalette,
    icon: Icon,
) {
    let r = 32.0_f32;
    painter.circle_filled(center, r, palette.bg_raised);
    painter.circle_stroke(center, r, Stroke::new(1.0_f32, palette.border_subtle));
    let accent_color = match icon {
        Icon::BookmarkRibbon | Icon::Star => palette.ribbon,
        Icon::Trash => palette.text_muted,
        _ => palette.accent_text,
    };
    paint_icon(painter, center, 28.0_f32, accent_color, icon);
}
