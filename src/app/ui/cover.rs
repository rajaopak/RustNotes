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
    let icon_bytes = include_bytes!("../../../assets/icon.png");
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

/// Menghitung persegi preview halaman pertama di dalam slot kartu grid pustaka dengan menjaga
/// rasio aspek kertas asli (dibatasi `0.45..=2.2`), rata tengah secara horizontal, dan rata bawah
/// agar deretan judul buku catatan tetap sejajar.
pub fn compute_page_preview_rect(slot_rect: Rect, page_width: f32, page_height: f32) -> Rect {
    let (w, h) = if page_width.is_finite()
        && page_height.is_finite()
        && page_width > 0.0
        && page_height > 0.0
    {
        (page_width, page_height)
    } else {
        (595.0, 842.0)
    };
    let aspect = (w / h).clamp(0.45, 2.2);
    let slot_w = slot_rect.width().max(1.0);
    let slot_h = slot_rect.height().max(1.0);

    let (fit_w, fit_h) = if (slot_w / slot_h) > aspect {
        let fh = slot_h;
        (fh * aspect, fh)
    } else {
        let fw = slot_w;
        (fw, fw / aspect)
    };

    let left = slot_rect.center().x - fit_w * 0.5;
    let bottom = slot_rect.bottom();
    let top = bottom - fit_h;
    Rect::from_min_max(Pos2::new(left, top), Pos2::new(left + fit_w, bottom))
}

/// Mengembalikan area slot efektif untuk halaman depan setelah menyisihkan ruang tepi tumpukan kertas
/// apabila notebook memiliki lebih dari 1 halaman.
pub fn page_preview_inner_slot(slot_rect: Rect, page_count: usize) -> Rect {
    if page_count > 1 && slot_rect.width() > 24.0 {
        Rect::from_min_max(
            slot_rect.min,
            Pos2::new(slot_rect.right() - 6.0, slot_rect.bottom()),
        )
    } else {
        slot_rect
    }
}

/// Menggambar kartu preview halaman pertama buku catatan yang menyesuaikan rasio kertas,
/// dilengkapi bayangan lembut, tepi kertas bertumpuk saat multi-halaman, dan fallback pola halaman bersih.
#[allow(clippy::too_many_arguments)]
pub fn draw_page_preview_card(
    painter: &Painter,
    slot_rect: Rect,
    page_width: f32,
    page_height: f32,
    page_count: usize,
    texture: Option<&egui::TextureHandle>,
    fallback_paper_color: Color32,
    is_dark: bool,
) -> Rect {
    let inner_slot = page_preview_inner_slot(slot_rect, page_count);
    let preview_rect = compute_page_preview_rect(inner_slot, page_width, page_height);
    let rounding = CornerRadius::same(6);

    // Bayangan lembut di bawah halaman depan
    let shadow_alpha = if is_dark { 64 } else { 22 };
    painter.rect_filled(
        preview_rect.translate(Vec2::new(0.0, 2.0)),
        rounding,
        Color32::from_rgba_unmultiplied(0, 0, 0, shadow_alpha),
    );

    // Strip tumpukan halaman di sisi kanan saat notebook memiliki > 1 halaman
    if page_count > 1 {
        let stack_layers = if page_count > 2 { 2 } else { 1 };
        for idx in (1..=stack_layers).rev() {
            let offset_x = (idx as f32) * 3.0;
            let inset_y = (idx as f32) * 3.5;
            let back_rect = Rect::from_min_max(
                Pos2::new(
                    (preview_rect.right() - 8.0 + offset_x).max(preview_rect.left()),
                    (preview_rect.top() + inset_y).min(preview_rect.bottom() - 4.0),
                ),
                Pos2::new(
                    preview_rect.right() + offset_x,
                    (preview_rect.bottom() - inset_y * 0.4).max(preview_rect.top() + 4.0),
                ),
            );
            let shade = if idx == 1 {
                Color32::from_rgb(232, 232, 235)
            } else {
                Color32::from_rgb(212, 212, 217)
            };
            painter.rect_filled(back_rect, CornerRadius::same(5), shade);
            painter.rect_stroke(
                back_rect,
                CornerRadius::same(5),
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 28)),
                StrokeKind::Inside,
            );
        }
    }

    // Dasar kertas halaman depan
    painter.rect_filled(preview_rect, rounding, fallback_paper_color);

    if let Some(tex) = texture {
        let shape = egui::epaint::RectShape::filled(preview_rect, rounding, Color32::WHITE)
            .with_texture(
                tex.id(),
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            );
        painter.add(shape);
    } else {
        // Fallback rapi menyerupai halaman kertas bergaris halus sementara thumbnail disiapkan
        let step = (preview_rect.height() / 10.0).clamp(6.0, 14.0);
        let line_color = Color32::from_rgba_unmultiplied(150, 162, 178, 70);
        let mut y = preview_rect.top() + step * 1.4;
        while y < preview_rect.bottom() - 6.0 {
            painter.line_segment(
                [
                    Pos2::new(preview_rect.left() + 8.0, y),
                    Pos2::new(preview_rect.right() - 8.0, y),
                ],
                Stroke::new(1.0_f32, line_color),
            );
            y += step;
        }
    }

    let border_col = if is_dark {
        Color32::from_rgba_unmultiplied(255, 255, 255, 32)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 26)
    };
    painter.rect_stroke(
        preview_rect,
        rounding,
        Stroke::new(1.0_f32, border_col),
        StrokeKind::Inside,
    );

    preview_rect
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_page_preview_rect_preserves_aspect_and_bottom_aligns() {
        let slot = Rect::from_min_size(Pos2::new(20.0, 40.0), Vec2::new(160.0, 200.0));

        // Portrait A4 (~0.707) lebih tinggi daripada lebarnya dan rata bawah
        let portrait = compute_page_preview_rect(slot, 595.0, 842.0);
        assert!((portrait.bottom() - slot.bottom()).abs() < 0.01);
        assert!((portrait.center().x - slot.center().x).abs() < 0.01);
        assert!(portrait.height() > portrait.width());
        let p_ratio = portrait.width() / portrait.height();
        assert!((p_ratio - (595.0 / 842.0)).abs() < 0.01);

        // Landscape 16:9 lebih lebar daripada tingginya, rata bawah, tidak melewati lebar slot
        let landscape = compute_page_preview_rect(slot, 960.0, 540.0);
        assert!((landscape.bottom() - slot.bottom()).abs() < 0.01);
        assert!((landscape.center().x - slot.center().x).abs() < 0.01);
        assert!(landscape.width() > landscape.height());
        assert!((landscape.width() - slot.width()).abs() < 0.01);
        let l_ratio = landscape.width() / landscape.height();
        assert!((l_ratio - (960.0 / 540.0)).abs() < 0.01);

        // Persegi 1:1
        let square = compute_page_preview_rect(slot, 600.0, 600.0);
        assert!((square.bottom() - slot.bottom()).abs() < 0.01);
        assert!((square.width() - square.height()).abs() < 0.01);

        // Dimensi nol/invalid jatuh kembali ke rasio A4 standar
        let fallback = compute_page_preview_rect(slot, 0.0, 0.0);
        assert!((fallback.width() / fallback.height() - (595.0 / 842.0)).abs() < 0.01);

        // Rasio ekstrem dijepit ke 0.45..=2.2
        let ultra_wide = compute_page_preview_rect(slot, 5000.0, 100.0);
        assert!((ultra_wide.width() / ultra_wide.height() - 2.2).abs() < 0.01);
        let ultra_tall = compute_page_preview_rect(slot, 100.0, 5000.0);
        assert!((ultra_tall.width() / ultra_tall.height() - 0.45).abs() < 0.01);
    }
}
