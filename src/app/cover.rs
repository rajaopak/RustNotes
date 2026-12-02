use eframe::egui::{
    self, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2,
};

/// Menggambar sampul buku catatan taktil khas RustNotes dengan garis lipatan spine,
/// label kertas krem hangat, tepi halaman halus, dan pita pembatas ochre saat favorit.
pub fn draw_rustnotes_cover(
    painter: &Painter,
    rect: Rect,
    title: &str,
    cover_color: Color32,
    is_favorite: bool,
) {
    let rounding = CornerRadius {
        nw: 2,
        ne: 10,
        se: 10,
        sw: 2,
    };
    painter.rect_filled(rect, rounding, cover_color);

    // Subtle hairline border around the cover so light covers separate cleanly from warm paper surfaces
    painter.rect_stroke(
        rect,
        rounding,
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 32)),
        StrokeKind::Inside,
    );

    // Left spine strip (12px) + subtle crease
    let spine_w = 12.0_f32;
    let spine_rect = Rect::from_min_size(rect.left_top(), Vec2::new(spine_w, rect.height()));
    painter.rect_filled(
        spine_rect,
        CornerRadius {
            nw: 2,
            ne: 0,
            se: 0,
            sw: 2,
        },
        Color32::from_rgba_unmultiplied(0, 0, 0, 34),
    );
    painter.line_segment(
        [spine_rect.right_top(), spine_rect.right_bottom()],
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 55)),
    );
    painter.line_segment(
        [
            spine_rect.right_top() + Vec2::new(1.0, 0.0),
            spine_rect.right_bottom() + Vec2::new(1.0, 0.0),
        ],
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 36)),
    );

    // Subtle page edge accent along the far right
    painter.line_segment(
        [
            Pos2::new(rect.right() - 2.0, rect.top() + 8.0),
            Pos2::new(rect.right() - 2.0, rect.bottom() - 8.0),
        ],
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 32)),
    );

    // Center Label Badge (warm archival cream paper label)
    let badge_w = rect.width() * 0.74;
    let badge_h = (rect.height() * 0.24).clamp(32.0, 44.0);
    let badge_rect = Rect::from_center_size(
        Pos2::new(rect.center().x + 6.0, rect.top() + rect.height() * 0.36),
        Vec2::new(badge_w, badge_h),
    );
    painter.rect_filled(badge_rect, 4.0, Color32::from_rgb(250, 248, 243));
    painter.rect_stroke(
        badge_rect,
        4.0,
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(28, 25, 23, 45)),
        StrokeKind::Inside,
    );

    // Measure actual pixel width of title so it never touches or clips outside the badge edges
    let font_size = (rect.width() * 0.092).clamp(11.0, 12.5);
    let font_id = FontId::proportional(font_size);
    let text_color = Color32::from_rgb(28, 25, 23);
    let max_text_w = (badge_w - 16.0).max(20.0);
    let display_title = fit_title_to_width(painter, title, &font_id, text_color, max_text_w);
    painter.text(
        badge_rect.center(),
        egui::Align2::CENTER_CENTER,
        display_title,
        font_id,
        text_color,
    );

    // Subtle ruled craft lines at bottom right
    let watermark_rect = Rect::from_min_size(
        rect.right_bottom() - Vec2::new(36.0, 28.0),
        Vec2::new(24.0, 16.0),
    );
    for i in 0..3 {
        let y = watermark_rect.top() + (i as f32) * 5.0;
        painter.line_segment(
            [
                Pos2::new(watermark_rect.left(), y),
                Pos2::new(watermark_rect.right(), y),
            ],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 28)),
        );
    }

    // RustNotes Bookmark Ribbon when favorite (mirrors assets/icon.png)
    if is_favorite {
        let rib_w = 12.0_f32;
        let rib_h = 22.0_f32;
        let rib_x = rect.right() - 24.0;
        let rib_top = rect.top();
        let notch_y = rib_top + rib_h - 4.0;
        let rib_color = Color32::from_rgb(229, 182, 58);
        let rib_edge = Color32::from_rgb(176, 132, 24);
        let rib_body =
            Rect::from_min_max(Pos2::new(rib_x, rib_top), Pos2::new(rib_x + rib_w, notch_y));
        painter.rect_filled(rib_body, 0.0, rib_color);
        painter.add(egui::Shape::convex_polygon(
            vec![
                Pos2::new(rib_x, notch_y),
                Pos2::new(rib_x + rib_w * 0.5, notch_y),
                Pos2::new(rib_x, rib_top + rib_h),
            ],
            rib_color,
            Stroke::NONE,
        ));
        painter.add(egui::Shape::convex_polygon(
            vec![
                Pos2::new(rib_x + rib_w * 0.5, notch_y),
                Pos2::new(rib_x + rib_w, notch_y),
                Pos2::new(rib_x + rib_w, rib_top + rib_h),
            ],
            rib_color,
            Stroke::NONE,
        ));
        painter.add(egui::Shape::line(
            vec![
                Pos2::new(rib_x, rib_top),
                Pos2::new(rib_x, rib_top + rib_h),
                Pos2::new(rib_x + rib_w * 0.5, notch_y),
                Pos2::new(rib_x + rib_w, rib_top + rib_h),
                Pos2::new(rib_x + rib_w, rib_top),
            ],
            Stroke::new(1.0_f32, rib_edge),
        ));
    }
}

/// Memotong teks dengan elipsis `…` berdasarkan lebar piksel terukur sehingga tidak pernah meluber.
pub(crate) fn fit_title_to_width(
    painter: &Painter,
    title: &str,
    font_id: &FontId,
    color: Color32,
    max_width: f32,
) -> String {
    let full = painter.layout_no_wrap(title.to_string(), font_id.clone(), color);
    if full.size().x <= max_width {
        return title.to_string();
    }
    let chars: Vec<char> = title.chars().collect();
    if chars.is_empty() || max_width <= 8.0 {
        return "…".to_string();
    }
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let mut candidate: String = chars[..mid].iter().collect();
        candidate.push('…');
        let g = painter.layout_no_wrap(candidate, font_id.clone(), color);
        if g.size().x <= max_width {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    if lo == 0 {
        "…".to_string()
    } else {
        let mut out: String = chars[..lo].iter().collect();
        out.push('…');
        out
    }
}

/// Fase 7: Muat ikon aplikasi dari berkas PNG tertanam
pub fn load_app_icon() -> Option<egui::IconData> {
    let icon_bytes = include_bytes!("../../assets/icon.png");
    if let Ok(img) = image::load_from_memory(icon_bytes) {
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();
        Some(egui::IconData {
            rgba: rgba.into_raw(),
            width,
            height,
        })
    } else {
        None
    }
}
