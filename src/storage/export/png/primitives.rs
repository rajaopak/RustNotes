pub(super) fn blend_pixel(img: &mut image::RgbaImage, x: i32, y: i32, color: [u8; 4]) {
    if x < 0 || y < 0 || x >= img.width() as i32 || y >= img.height() as i32 {
        return;
    }
    let alpha = color[3] as f32 / 255.0;
    if alpha <= 0.0 {
        return;
    }
    let dst = img.get_pixel_mut(x as u32, y as u32);
    if alpha >= 0.999 {
        *dst = image::Rgba([color[0], color[1], color[2], 255]);
    } else {
        let inv = 1.0 - alpha;
        let r = (color[0] as f32 * alpha + dst[0] as f32 * inv)
            .round()
            .clamp(0.0, 255.0) as u8;
        let g = (color[1] as f32 * alpha + dst[1] as f32 * inv)
            .round()
            .clamp(0.0, 255.0) as u8;
        let b = (color[2] as f32 * alpha + dst[2] as f32 * inv)
            .round()
            .clamp(0.0, 255.0) as u8;
        *dst = image::Rgba([r, g, b, 255]);
    }
}

pub(super) fn draw_capsule_segment(
    img: &mut image::RgbaImage,
    a: eframe::egui::Pos2,
    b: eframe::egui::Pos2,
    radius: f32,
    color: [u8; 4],
) {
    let r = radius.max(0.6);
    let min_x = (a.x.min(b.x) - r - 1.0).floor().max(0.0) as i32;
    let max_x = (a.x.max(b.x) + r + 1.0)
        .ceil()
        .min(img.width() as f32 - 1.0) as i32;
    let min_y = (a.y.min(b.y) - r - 1.0).floor().max(0.0) as i32;
    let max_y = (a.y.max(b.y) + r + 1.0)
        .ceil()
        .min(img.height() as f32 - 1.0) as i32;

    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let p = eframe::egui::Pos2::new(px as f32 + 0.5, py as f32 + 0.5);
            let d = crate::geometry::point_to_segment_dist(p, a, b);
            if d <= r + 0.5 {
                let coverage = (r + 0.5 - d).clamp(0.0, 1.0);
                let eff_alpha = (color[3] as f32 * coverage).round() as u8;
                blend_pixel(img, px, py, [color[0], color[1], color[2], eff_alpha]);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_egui_text(
    img: &mut image::RgbaImage,
    fonts: &eframe::egui::text::Fonts,
    x_pt: f32,
    y_pt: f32,
    text: &str,
    font_size_pt: f32,
    color: [u8; 4],
    scale: f32,
    rotation: f32,
    font_family: crate::model::FontFamilyPreset,
    bold: bool,
    italic: bool,
    alignment: crate::model::TextAlign,
    align_box_width_pt: Option<f32>,
) {
    if text.trim().is_empty() {
        return;
    }
    let registered = fonts.families();
    let (egui_family, needs_faux_bold) =
        font_family.resolve_egui_font_family(bold, |fam| registered.contains(fam));
    let font_id = eframe::egui::FontId::new(font_size_pt * scale, egui_family);
    let mut job = eframe::egui::text::LayoutJob {
        halign: alignment.to_egui_align(),
        ..Default::default()
    };
    job.append(
        text,
        0.0,
        eframe::egui::TextFormat {
            font_id,
            color: eframe::egui::Color32::from_rgba_unmultiplied(
                color[0], color[1], color[2], color[3],
            ),
            italics: italic,
            ..Default::default()
        },
    );
    let galley = fonts.layout_job(job);
    let align_offset_glyph = if let Some(box_w_pt) = align_box_width_pt {
        let box_w = box_w_pt.max(galley.size().x);
        match alignment {
            crate::model::TextAlign::Left => -galley.rect.min.x,
            crate::model::TextAlign::Center => box_w * 0.5,
            crate::model::TextAlign::Right => box_w,
        }
    } else {
        0.0
    };

    let font_atlas = fonts.texture_atlas();
    let font_atlas_guard = font_atlas.lock();
    let font_image = font_atlas_guard.image();
    let atlas_w = font_image.width();
    let atlas_h = font_image.height();

    let cos_a = rotation.cos();
    let sin_a = rotation.sin();
    let is_rotated = rotation.abs() > 1e-4;

    for row in &galley.rows {
        for glyph in &row.glyphs {
            let uv_rect = glyph.uv_rect;
            if uv_rect.is_nothing() {
                continue;
            }
            let u_min = uv_rect.min[0] as usize;
            let v_min = uv_rect.min[1] as usize;
            let u_max = uv_rect.max[0] as usize;
            let v_max = uv_rect.max[1] as usize;

            let w = u_max.saturating_sub(u_min);
            let h = v_max.saturating_sub(v_min);

            for dy in 0..h {
                let v = v_min + dy;
                if v >= atlas_h {
                    continue;
                }
                for dx in 0..w {
                    let u = u_min + dx;
                    if u >= atlas_w {
                        continue;
                    }
                    let coverage = font_image[(u, v)];
                    if coverage > 0.005 {
                        let eff_alpha = ((color[3] as f32 * coverage).clamp(0.0, 255.0)) as u8;
                        let gx = glyph.pos.x + align_offset_glyph;
                        let (px, py) = if is_rotated {
                            let lx = gx + uv_rect.offset.x + dx as f32;
                            let ly = glyph.pos.y + uv_rect.offset.y + dy as f32;
                            let rx = lx * cos_a - ly * sin_a;
                            let ry = lx * sin_a + ly * cos_a;
                            (
                                ((x_pt + rx) * scale).round() as i32,
                                ((y_pt + ry) * scale).round() as i32,
                            )
                        } else {
                            (
                                ((x_pt + gx + uv_rect.offset.x + dx as f32) * scale).round() as i32,
                                ((y_pt + glyph.pos.y + uv_rect.offset.y + dy as f32) * scale)
                                    .round() as i32,
                            )
                        };
                        blend_pixel(img, px, py, [color[0], color[1], color[2], eff_alpha]);
                        if needs_faux_bold {
                            blend_pixel(img, px + 1, py, [color[0], color[1], color[2], eff_alpha]);
                        }
                    }
                }
            }
        }
    }
}

pub(super) fn is_stroke_dash_on(dist: f32, style: crate::model::StrokeStyle, w: f32) -> bool {
    match style {
        crate::model::StrokeStyle::Solid => true,
        crate::model::StrokeStyle::Dashed => {
            let dash = (w * 3.0).max(8.0);
            let gap = (w * 2.0).max(5.0);
            (dist % (dash + gap)) < dash
        }
        crate::model::StrokeStyle::DashDot => {
            let dash = (w * 3.0).max(8.0);
            let gap1 = (w * 1.5).max(4.0);
            let dot = (w * 0.8).max(2.5);
            let gap2 = gap1;
            let period = dash + gap1 + dot + gap2;
            let offset = dist % period;
            offset < dash || (offset >= (dash + gap1) && offset < (dash + gap1 + dot))
        }
        crate::model::StrokeStyle::Dotted => {
            let dot = (w * 0.6).max(2.0);
            let gap = (w * 1.5).max(4.0);
            (dist % (dot + gap)) < dot
        }
    }
}
