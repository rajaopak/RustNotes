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

pub(super) fn fill_polygon_px(
    img: &mut image::RgbaImage,
    verts: &[eframe::egui::Pos2],
    fill_rgba: [u8; 4],
) {
    if verts.len() < 3 || fill_rgba[3] == 0 {
        return;
    }
    let width_px = img.width() as f32;
    let height_px = img.height() as f32;
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for v in verts {
        min_x = min_x.min(v.x);
        max_x = max_x.max(v.x);
        min_y = min_y.min(v.y);
        max_y = max_y.max(v.y);
    }
    let px_min = min_x.floor().max(0.0) as i32;
    let px_max = max_x.ceil().min(width_px - 1.0) as i32;
    let py_min = min_y.floor().max(0.0) as i32;
    let py_max = max_y.ceil().min(height_px - 1.0) as i32;
    for py in py_min..=py_max {
        for px in px_min..=px_max {
            let p = eframe::egui::Pos2::new(px as f32 + 0.5, py as f32 + 0.5);
            if crate::geometry::point_in_polygon(p, verts) {
                blend_pixel(img, px, py, fill_rgba);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn rasterize_galley_to_image(
    img: &mut image::RgbaImage,
    fonts: &eframe::egui::text::Fonts,
    galley: &eframe::egui::Galley,
    origin_x_pt: f32,
    origin_y_pt: f32,
    align_offset_pt: f32,
    pivot_x_pt: f32,
    pivot_y_pt: f32,
    color: [u8; 4],
    scale: f32,
    rotation: f32,
    needs_faux_bold: bool,
    bold_dx_pt: f32,
) {
    let ppp = fonts.pixels_per_point().max(0.1);
    let font_atlas = fonts.texture_atlas();
    let font_atlas_guard = font_atlas.lock();
    let font_image = font_atlas_guard.image();
    let atlas_w = font_image.width();
    let atlas_h = font_image.height();

    let cos_a = rotation.cos();
    let sin_a = rotation.sin();
    let is_rotated = rotation.abs() > 1e-4;
    let exact_scale = (scale - ppp).abs() <= 1e-3;
    let img_w = img.width() as i32;
    let img_h = img.height() as i32;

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
            if w == 0 || h == 0 {
                continue;
            }

            if !is_rotated && exact_scale {
                // Jalur cepat 1:1 antara texel atlas dan piksel output (tanpa double-scaling atau celah)
                let base_x = ((origin_x_pt + glyph.pos.x + align_offset_pt + uv_rect.offset.x)
                    * scale)
                    .round() as i32;
                let base_y =
                    ((origin_y_pt + glyph.pos.y + uv_rect.offset.y) * scale).round() as i32;
                let bold_dx_px = (bold_dx_pt * scale).round().max(1.0) as i32;

                for dy in 0..h {
                    let v = v_min + dy;
                    if v >= atlas_h {
                        continue;
                    }
                    let py = base_y + dy as i32;
                    if py < 0 || py >= img_h {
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
                            let px = base_x + dx as i32;
                            blend_pixel(img, px, py, [color[0], color[1], color[2], eff_alpha]);
                            if needs_faux_bold {
                                blend_pixel(
                                    img,
                                    px + bold_dx_px,
                                    py,
                                    [color[0], color[1], color[2], eff_alpha],
                                );
                            }
                        }
                    }
                }
            } else {
                // Pemetaan balik untuk teks berotasi atau perbedaan skala atlas agar raster solid tanpa retak
                let lx0 =
                    origin_x_pt + glyph.pos.x + align_offset_pt + uv_rect.offset.x - pivot_x_pt;
                let ly0 = origin_y_pt + glyph.pos.y + uv_rect.offset.y - pivot_y_pt;
                let gw_pt = w as f32 / ppp;
                let gh_pt = h as f32 / ppp;
                let extra_bold = if needs_faux_bold { bold_dx_pt } else { 0.0 };

                let corners = [
                    (lx0, ly0),
                    (lx0 + gw_pt + extra_bold, ly0),
                    (lx0 + gw_pt + extra_bold, ly0 + gh_pt),
                    (lx0, ly0 + gh_pt),
                ];
                let mut min_px = f32::INFINITY;
                let mut max_px = f32::NEG_INFINITY;
                let mut min_py = f32::INFINITY;
                let mut max_py = f32::NEG_INFINITY;
                for (cx, cy) in corners {
                    let wx = (pivot_x_pt + cx * cos_a - cy * sin_a) * scale;
                    let wy = (pivot_y_pt + cx * sin_a + cy * cos_a) * scale;
                    min_px = min_px.min(wx);
                    max_px = max_px.max(wx);
                    min_py = min_py.min(wy);
                    max_py = max_py.max(wy);
                }

                let px0 = min_px.floor().max(0.0) as i32;
                let px1 = max_px.ceil().min((img_w - 1) as f32) as i32;
                let py0 = min_py.floor().max(0.0) as i32;
                let py1 = max_py.ceil().min((img_h - 1) as f32) as i32;

                let sample_cov = |sx_pt: f32, sy_pt: f32| -> f32 {
                    let fx = (sx_pt - lx0) * ppp;
                    let fy = (sy_pt - ly0) * ppp;
                    if fx < 0.0 || fy < 0.0 {
                        return 0.0;
                    }
                    let dx = fx.floor() as usize;
                    let dy = fy.floor() as usize;
                    if dx >= w || dy >= h {
                        return 0.0;
                    }
                    let u = u_min + dx;
                    let v = v_min + dy;
                    if u < atlas_w && v < atlas_h {
                        font_image[(u, v)]
                    } else {
                        0.0
                    }
                };

                for py in py0..=py1 {
                    let wy_pt = (py as f32 + 0.5) / scale - pivot_y_pt;
                    for px in px0..=px1 {
                        let wx_pt = (px as f32 + 0.5) / scale - pivot_x_pt;
                        let lx = wx_pt * cos_a + wy_pt * sin_a;
                        let ly = -wx_pt * sin_a + wy_pt * cos_a;
                        let mut coverage = sample_cov(lx, ly);
                        if needs_faux_bold {
                            coverage = coverage.max(sample_cov(lx - bold_dx_pt, ly));
                        }
                        if coverage > 0.005 {
                            let eff_alpha = ((color[3] as f32 * coverage).clamp(0.0, 255.0)) as u8;
                            blend_pixel(img, px, py, [color[0], color[1], color[2], eff_alpha]);
                        }
                    }
                }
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
    wrap_width_pt: Option<f32>,
) {
    if text.trim().is_empty() {
        return;
    }
    let registered = fonts.families();
    let (egui_family, needs_faux_bold) =
        font_family.resolve_egui_font_family(bold, |fam| registered.contains(fam));
    // `fonts` sudah memakai `pixels_per_point = scale`, jadi ukuran font tetap dalam satuan point (pt).
    let font_id = eframe::egui::FontId::new(font_size_pt, egui_family);
    let mut job = eframe::egui::text::LayoutJob {
        halign: alignment.to_egui_align(),
        ..Default::default()
    };
    if let Some(wrap_w) = wrap_width_pt {
        job.wrap.max_width = wrap_w.max(10.0);
    }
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
    let align_offset_pt = if let Some(box_w_pt) = align_box_width_pt {
        let box_w = box_w_pt.max(galley.size().x);
        match alignment {
            crate::model::TextAlign::Left => -galley.rect.min.x,
            crate::model::TextAlign::Center => box_w * 0.5,
            crate::model::TextAlign::Right => box_w,
        }
    } else {
        0.0
    };
    let bold_dx_pt = (font_size_pt * 0.035).max(0.4);

    rasterize_galley_to_image(
        img,
        fonts,
        &galley,
        x_pt,
        y_pt,
        align_offset_pt,
        x_pt,
        y_pt,
        color,
        scale,
        rotation,
        needs_faux_bold,
        bold_dx_pt,
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_egui_shape_label(
    img: &mut image::RgbaImage,
    fonts: &eframe::egui::text::Fonts,
    center_x_pt: f32,
    center_y_pt: f32,
    safe_w_pt: f32,
    safe_h_pt: f32,
    text: &str,
    font_size_pt: f32,
    color: [u8; 4],
    scale: f32,
    rotation: f32,
    alignment: crate::model::TextAlign,
    vertical_alignment: crate::model::VerticalAlign,
) {
    if text.trim().is_empty() {
        return;
    }
    let font_id = eframe::egui::FontId::proportional(font_size_pt);
    let mut job = eframe::egui::text::LayoutJob {
        halign: alignment.to_egui_align(),
        ..Default::default()
    };
    job.wrap.max_width = safe_w_pt.max(20.0);
    job.append(
        text,
        0.0,
        eframe::egui::TextFormat {
            font_id,
            color: eframe::egui::Color32::from_rgba_unmultiplied(
                color[0], color[1], color[2], color[3],
            ),
            ..Default::default()
        },
    );
    let galley = fonts.layout_job(job);
    let galley_size = galley.size();

    let (origin_x_pt, align_offset_pt) = match alignment {
        crate::model::TextAlign::Left => (center_x_pt - safe_w_pt * 0.5, -galley.rect.min.x),
        crate::model::TextAlign::Center => (center_x_pt, 0.0),
        crate::model::TextAlign::Right => (center_x_pt + safe_w_pt * 0.5, 0.0),
    };
    let offset_y_pt = match vertical_alignment {
        crate::model::VerticalAlign::Top => -safe_h_pt * 0.5,
        crate::model::VerticalAlign::Middle => -galley_size.y * 0.5,
        crate::model::VerticalAlign::Bottom => safe_h_pt * 0.5 - galley_size.y,
    };
    let origin_y_pt = center_y_pt + offset_y_pt - galley.rect.min.y;

    rasterize_galley_to_image(
        img,
        fonts,
        &galley,
        origin_x_pt,
        origin_y_pt,
        align_offset_pt,
        center_x_pt,
        center_y_pt,
        color,
        scale,
        rotation,
        false,
        0.0,
    );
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
