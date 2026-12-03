use super::equation_raster::render_equation_to_image;
use super::primitives::{blend_pixel, draw_capsule_segment, draw_egui_text, is_stroke_dash_on};
use crate::model::Page;
use crate::storage::notebook_store::load_asset_from_notebook;
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_page_objects_to_image(
    dir: &Path,
    notebook_id: &str,
    page: &Page,
    fonts: &eframe::egui::text::Fonts,
    img: &mut image::RgbaImage,
    scale: f32,
    width_px: u32,
    height_px: u32,
) {
    // 3. Two-Pass Layering:
    // Pass 1: Highlighters (Underlay Layer) — sits beneath ink handwriting, text, and diagrams.
    // Overlapping strokes of the same color are composited via shared coverage mask (max alpha)
    // so turns, overlaps, and repeated highlighting do not create dark accumulation spots.
    let highlighter_inputs: Vec<crate::geometry::HighlighterStrokeInput<'_>> = page
        .objects
        .iter()
        .filter_map(|obj| {
            if let crate::model::DrawObject::Stroke {
                points,
                color,
                width,
                is_highlighter: true,
                style,
                ..
            } = obj
            {
                if !points.is_empty() {
                    Some(crate::geometry::HighlighterStrokeInput {
                        points,
                        rgb: (color.r, color.g, color.b),
                        width: *width,
                        alpha: crate::geometry::resolve_highlighter_alpha(color.a, None),
                        style: *style,
                    })
                } else {
                    None
                }
            } else {
                None
            }
        })
        .collect();

    if !highlighter_inputs.is_empty() {
        let color_groups = crate::geometry::group_highlighters_by_rgb(highlighter_inputs);
        let mut mask = vec![0u8; (width_px * height_px) as usize];
        let transform = crate::geometry::MaskTransform {
            origin_x: 0.0,
            origin_y: 0.0,
            scale,
        };

        for (group_idx, group) in color_groups.iter().enumerate() {
            if group_idx > 0 {
                mask.fill(0);
            }
            crate::geometry::rasterize_highlighter_group_mask(
                &mut mask,
                width_px as usize,
                height_px as usize,
                group,
                transform,
                3,
            );
            let (r, g, b) = group.rgb;

            // Blend mask ke gambar sekali jalan
            for py in 0..height_px {
                let row_off = (py * width_px) as usize;
                for px in 0..width_px {
                    let a = mask[row_off + px as usize];
                    if a > 0 {
                        blend_pixel(img, px as i32, py as i32, [r, g, b, a]);
                    }
                }
            }
        }
    }

    // Pass 2: Content Layer (pen strokes, shapes, images, sticky notes, text, connectors)
    for obj in &page.objects {
        match obj {
            crate::model::DrawObject::Stroke {
                points,
                color,
                width,
                is_highlighter,
                style,
                ..
            } => {
                if *is_highlighter || points.is_empty() {
                    continue;
                }
                let smoothed = crate::geometry::smooth_stroke_points(points, 3);
                let rgba = [color.r, color.g, color.b, color.a];
                if smoothed.len() == 1 {
                    let p = eframe::egui::Pos2::new(smoothed[0].x * scale, smoothed[0].y * scale);
                    let r = (width * scale * 0.5 * smoothed[0].pressure).max(1.0);
                    draw_capsule_segment(img, p, p, r, rgba);
                } else if *style == crate::model::StrokeStyle::Solid {
                    for w in smoothed.windows(2) {
                        let a = eframe::egui::Pos2::new(w[0].x * scale, w[0].y * scale);
                        let b = eframe::egui::Pos2::new(w[1].x * scale, w[1].y * scale);
                        let avg_p = ((w[0].pressure + w[1].pressure) * 0.5).clamp(0.1, 1.0);
                        let r = (width * scale * 0.5 * (0.4 + 0.6 * avg_p)).max(0.8);
                        draw_capsule_segment(img, a, b, r, rgba);
                    }
                } else {
                    let eff_w = width * scale;
                    let mut cum_dist = 0.0_f32;
                    for w in smoothed.windows(2) {
                        let a = eframe::egui::Pos2::new(w[0].x * scale, w[0].y * scale);
                        let b = eframe::egui::Pos2::new(w[1].x * scale, w[1].y * scale);
                        let seg_len = (b - a).length();
                        if seg_len < 0.001 {
                            continue;
                        }
                        let avg_p = ((w[0].pressure + w[1].pressure) * 0.5).clamp(0.1, 1.0);
                        let r = (eff_w * 0.5 * (0.4 + 0.6 * avg_p)).max(0.8);
                        let step_size = (r * 0.8).max(1.5);
                        let mut t = 0.0_f32;
                        while t < seg_len {
                            let next_t = (t + step_size).min(seg_len);
                            let mid = cum_dist + (t + next_t) * 0.5;
                            if is_stroke_dash_on(mid, *style, eff_w) {
                                let pa = a + (b - a) * (t / seg_len);
                                let pb = a + (b - a) * (next_t / seg_len);
                                draw_capsule_segment(img, pa, pb, r, rgba);
                            }
                            t = next_t;
                        }
                        cum_dist += seg_len;
                    }
                }
            }
            crate::model::DrawObject::Shape {
                shape_type,
                x,
                y,
                width,
                height,
                color,
                stroke_width,
                fill,
                rotation,
                corner_radius,
                label,
                ..
            } => {
                let stroke_rgba = [color.r, color.g, color.b, color.a];
                let r_stroke = (stroke_width * scale * 0.5).max(1.0);
                let p1 = eframe::egui::Pos2::new(x * scale, y * scale);
                let p2 = eframe::egui::Pos2::new((x + width) * scale, (y + height) * scale);
                let rect = eframe::egui::Rect::from_two_pos(p1, p2);

                match shape_type {
                    crate::model::ShapeKind::Line => {
                        draw_capsule_segment(img, p1, p2, r_stroke, stroke_rgba);
                    }
                    crate::model::ShapeKind::Ellipse => {
                        let center = rect.center();
                        let rx = (rect.width() * 0.5).max(1.0);
                        let ry = (rect.height() * 0.5).max(1.0);
                        let rot_rad = *rotation;
                        let cos_t = rot_rad.cos();
                        let sin_t = rot_rad.sin();
                        let max_r = rx.max(ry);
                        let px_min = (center.x - max_r - r_stroke - 1.0).floor().max(0.0) as i32;
                        let px_max = (center.x + max_r + r_stroke + 1.0)
                            .ceil()
                            .min(width_px as f32 - 1.0) as i32;
                        let py_min = (center.y - max_r - r_stroke - 1.0).floor().max(0.0) as i32;
                        let py_max = (center.y + max_r + r_stroke + 1.0)
                            .ceil()
                            .min(height_px as f32 - 1.0)
                            as i32;

                        let avg_r = (rx + ry) * 0.5;
                        for py in py_min..=py_max {
                            for px in px_min..=px_max {
                                let p = eframe::egui::Pos2::new(px as f32 + 0.5, py as f32 + 0.5);
                                let dx = p.x - center.x;
                                let dy = p.y - center.y;
                                let lx = dx * cos_t + dy * sin_t;
                                let ly = -dx * sin_t + dy * cos_t;
                                let norm_d = ((lx / rx).powi(2) + (ly / ry).powi(2)).sqrt();
                                if let Some(f) = fill
                                    && norm_d <= 1.0
                                {
                                    blend_pixel(img, px, py, [f.r, f.g, f.b, f.a]);
                                }
                                let dist_to_edge = (norm_d - 1.0).abs() * avg_r;
                                if dist_to_edge <= r_stroke {
                                    blend_pixel(img, px, py, stroke_rgba);
                                }
                            }
                        }
                    }
                    _ => {
                        let center = rect.center();
                        let verts: Vec<eframe::egui::Pos2> = if rotation.abs() > 0.001 {
                            let raw = crate::geometry::shape_vertices(
                                *shape_type,
                                *x * scale,
                                *y * scale,
                                *width * scale,
                                *height * scale,
                            );
                            let rot_rad = *rotation;
                            let cos_t = rot_rad.cos();
                            let sin_t = rot_rad.sin();
                            raw.into_iter()
                                .map(|v| {
                                    let dx = v.x - center.x;
                                    let dy = v.y - center.y;
                                    eframe::egui::Pos2::new(
                                        center.x + dx * cos_t - dy * sin_t,
                                        center.y + dx * sin_t + dy * cos_t,
                                    )
                                })
                                .collect()
                        } else {
                            crate::geometry::shape_vertices(
                                *shape_type,
                                *x * scale,
                                *y * scale,
                                *width * scale,
                                *height * scale,
                            )
                        };

                        if let Some(f) = fill
                            && verts.len() >= 3
                        {
                            let (mut min_x, mut max_x) = (f32::INFINITY, f32::NEG_INFINITY);
                            let (mut min_y, mut max_y) = (f32::INFINITY, f32::NEG_INFINITY);
                            for v in &verts {
                                min_x = min_x.min(v.x);
                                max_x = max_x.max(v.x);
                                min_y = min_y.min(v.y);
                                max_y = max_y.max(v.y);
                            }
                            let px_min = min_x.floor().max(0.0) as i32;
                            let px_max = max_x.ceil().min(width_px as f32 - 1.0) as i32;
                            let py_min = min_y.floor().max(0.0) as i32;
                            let py_max = max_y.ceil().min(height_px as f32 - 1.0) as i32;
                            let fill_rgba = [f.r, f.g, f.b, f.a];
                            for py in py_min..=py_max {
                                for px in px_min..=px_max {
                                    let p =
                                        eframe::egui::Pos2::new(px as f32 + 0.5, py as f32 + 0.5);
                                    if crate::geometry::point_in_polygon(p, &verts) {
                                        blend_pixel(img, px, py, fill_rgba);
                                    }
                                }
                            }
                        }
                        for i in 0..verts.len() {
                            draw_capsule_segment(
                                img,
                                verts[i],
                                verts[(i + 1) % verts.len()],
                                r_stroke,
                                stroke_rgba,
                            );
                        }
                    }
                }
                if let Some(lbl) = label
                    && !lbl.text.trim().is_empty()
                {
                    let (safe_w, safe_h) = crate::geometry::calculate_shape_text_bounds(
                        *shape_type,
                        *width,
                        *height,
                        *corner_radius,
                        *stroke_width,
                    );
                    let auto_font = crate::geometry::calculate_auto_fit_font_size(
                        lbl.font_size,
                        &lbl.text,
                        safe_w,
                        safe_h,
                        8.0,
                    );
                    let center_x = *x + *width / 2.0;
                    let center_y = *y + *height / 2.0;
                    let char_w = auto_font * 0.55;
                    let max_line_len = lbl
                        .text
                        .lines()
                        .map(|l| l.chars().count())
                        .max()
                        .unwrap_or(1)
                        .max(1) as f32;
                    let lines_cnt = lbl.text.lines().count().max(1) as f32;
                    let text_w = max_line_len * char_w;
                    let text_h = lines_cnt * auto_font * 1.25;
                    let tx = (center_x - text_w / 2.0).max(*x);
                    let ty = (center_y - text_h / 2.0).max(*y);

                    draw_egui_text(
                        img,
                        fonts,
                        tx,
                        ty,
                        &lbl.text,
                        auto_font,
                        [lbl.color.r, lbl.color.g, lbl.color.b, lbl.color.a],
                        scale,
                        *rotation,
                        crate::model::FontFamilyPreset::SansSerif,
                        false,
                        false,
                        crate::model::TextAlign::Left,
                        None,
                    );
                }
            }
            crate::model::DrawObject::Image {
                asset_id,
                x,
                y,
                width,
                height,
                rotation,
                ..
            } => {
                if let Ok(bytes) = load_asset_from_notebook(dir, notebook_id, asset_id)
                    && let Ok(obj_img) = image::load_from_memory(&bytes)
                {
                    let rot_deg = (rotation.to_degrees().round() as i32).rem_euclid(360);
                    let rotated = match rot_deg {
                        90 => obj_img.rotate90(),
                        180 => obj_img.rotate180(),
                        270 => obj_img.rotate270(),
                        _ => obj_img,
                    };
                    let cx = *x + *width / 2.0;
                    let cy = *y + *height / 2.0;
                    let (bb_w, bb_h) = if rot_deg == 90 || rot_deg == 270 {
                        (*height, *width)
                    } else {
                        (*width, *height)
                    };
                    let ox = ((cx - bb_w / 2.0) * scale).round() as i64;
                    let oy = ((cy - bb_h / 2.0) * scale).round() as i64;
                    let ow = (bb_w * scale).round().max(1.0) as u32;
                    let oh = (bb_h * scale).round().max(1.0) as u32;
                    let resized =
                        rotated.resize_exact(ow, oh, image::imageops::FilterType::Lanczos3);
                    image::imageops::overlay(img, &resized, ox, oy);
                }
            }
            crate::model::DrawObject::StickyNote {
                x,
                y,
                width,
                height,
                text,
                color,
                text_color,
                font_size,
                font_family,
                bold,
                italic,
                alignment,
                rotation,
                ..
            } => {
                let rot = *rotation;
                let cx = *x + *width * 0.5;
                let cy = *y + *height * 0.5;
                let hw = *width * 0.5;
                let hh = *height * 0.5;

                let border_col = [235, 208, 116, 255];
                let r_border = (1.2 * scale).max(1.0);
                let fill_rgba = [color.r, color.g, color.b, color.a];

                let (text_x, text_y) = if rot.abs() <= 1e-4 {
                    let x0 = (*x * scale).round().max(0.0) as i32;
                    let y0 = (*y * scale).round().max(0.0) as i32;
                    let x1 = ((*x + *width) * scale).round().min(width_px as f32 - 1.0) as i32;
                    let y1 = ((*y + *height) * scale).round().min(height_px as f32 - 1.0) as i32;
                    for py in y0..=y1 {
                        for px in x0..=x1 {
                            blend_pixel(img, px, py, fill_rgba);
                        }
                    }
                    let tl = eframe::egui::Pos2::new(x0 as f32, y0 as f32);
                    let tr = eframe::egui::Pos2::new(x1 as f32, y0 as f32);
                    let br = eframe::egui::Pos2::new(x1 as f32, y1 as f32);
                    let bl = eframe::egui::Pos2::new(x0 as f32, y1 as f32);
                    draw_capsule_segment(img, tl, tr, r_border, border_col);
                    draw_capsule_segment(img, tr, br, r_border, border_col);
                    draw_capsule_segment(img, br, bl, r_border, border_col);
                    draw_capsule_segment(img, bl, tl, r_border, border_col);

                    let tx = match alignment {
                        crate::model::TextAlign::Left => *x + 10.0,
                        crate::model::TextAlign::Center => cx,
                        crate::model::TextAlign::Right => *x + *width - 10.0,
                    };
                    (tx, *y + 10.0)
                } else {
                    let cos_a = rot.cos();
                    let sin_a = rot.sin();
                    let rot_pt = |lx: f32, ly: f32| {
                        eframe::egui::Pos2::new(
                            (cx + lx * cos_a - ly * sin_a) * scale,
                            (cy + lx * sin_a + ly * cos_a) * scale,
                        )
                    };
                    let tl = rot_pt(-hw, -hh);
                    let tr = rot_pt(hw, -hh);
                    let br = rot_pt(hw, hh);
                    let bl = rot_pt(-hw, hh);
                    let verts = vec![tl, tr, br, bl];

                    let px_min = tl.x.min(tr.x).min(br.x).min(bl.x).floor().max(0.0) as i32;
                    let px_max =
                        tl.x.max(tr.x)
                            .max(br.x)
                            .max(bl.x)
                            .ceil()
                            .min(width_px as f32 - 1.0) as i32;
                    let py_min = tl.y.min(tr.y).min(br.y).min(bl.y).floor().max(0.0) as i32;
                    let py_max =
                        tl.y.max(tr.y)
                            .max(br.y)
                            .max(bl.y)
                            .ceil()
                            .min(height_px as f32 - 1.0) as i32;

                    for py in py_min..=py_max {
                        for px in px_min..=px_max {
                            let p = eframe::egui::Pos2::new(px as f32 + 0.5, py as f32 + 0.5);
                            if crate::geometry::point_in_polygon(p, &verts) {
                                blend_pixel(img, px, py, fill_rgba);
                            }
                        }
                    }

                    draw_capsule_segment(img, tl, tr, r_border, border_col);
                    draw_capsule_segment(img, tr, br, r_border, border_col);
                    draw_capsule_segment(img, br, bl, r_border, border_col);
                    draw_capsule_segment(img, bl, tl, r_border, border_col);

                    let pad = 10.0;
                    let local_pos = match alignment {
                        crate::model::TextAlign::Left => {
                            eframe::egui::Vec2::new(-hw + pad, -hh + pad)
                        }
                        crate::model::TextAlign::Center => eframe::egui::Vec2::new(0.0, -hh + pad),
                        crate::model::TextAlign::Right => {
                            eframe::egui::Vec2::new(hw - pad, -hh + pad)
                        }
                    };
                    (
                        cx + local_pos.x * cos_a - local_pos.y * sin_a,
                        cy + local_pos.x * sin_a + local_pos.y * cos_a,
                    )
                };

                draw_egui_text(
                    img,
                    fonts,
                    text_x,
                    text_y,
                    text,
                    *font_size,
                    [text_color.r, text_color.g, text_color.b, text_color.a],
                    scale,
                    rot,
                    *font_family,
                    *bold,
                    *italic,
                    *alignment,
                    None,
                );
            }
            crate::model::DrawObject::Text {
                x,
                y,
                text,
                font_size,
                color,
                rotation,
                font_family,
                bold,
                italic,
                alignment,
                ..
            } => {
                let (approx_w, _) = crate::geometry::text_approx_size(text, *font_size);
                draw_egui_text(
                    img,
                    fonts,
                    *x,
                    *y,
                    text,
                    *font_size,
                    [color.r, color.g, color.b, color.a],
                    scale,
                    *rotation,
                    *font_family,
                    *bold,
                    *italic,
                    *alignment,
                    Some(approx_w),
                );
            }
            crate::model::DrawObject::Equation {
                x,
                y,
                latex,
                font_size,
                scale: eq_scale,
                color,
                rotation,
                ..
            } => {
                render_equation_to_image(
                    latex, *font_size, *eq_scale, *x, *y, *rotation, color, scale, fonts, img,
                    width_px, height_px,
                );
            }
            crate::model::DrawObject::Connector { style, .. } => {
                if let Some(poly) = crate::geometry::connector_polyline(obj, &page.objects)
                    && poly.len() >= 2
                {
                    let stroke_rgba = [
                        style.stroke_color.r,
                        style.stroke_color.g,
                        style.stroke_color.b,
                        style.stroke_color.a,
                    ];
                    let r_stroke = (style.stroke_width * scale * 0.5).max(1.0);
                    for i in 0..poly.len() - 1 {
                        let p1 = eframe::egui::Pos2::new(poly[i].x * scale, poly[i].y * scale);
                        let p2 =
                            eframe::egui::Pos2::new(poly[i + 1].x * scale, poly[i + 1].y * scale);
                        draw_capsule_segment(img, p1, p2, r_stroke, stroke_rgba);
                    }
                    let mut draw_arrow =
                        |tip_pt: crate::model::Point2D, tail_pt: crate::model::Point2D| {
                            let dir = crate::model::Point2D::new(
                                (tip_pt.x - tail_pt.x) * scale,
                                (tip_pt.y - tail_pt.y) * scale,
                            );
                            if dir.x * dir.x + dir.y * dir.y > 1e-6 {
                                let arrow_len = (style.stroke_width * 3.5 * scale).max(8.0 * scale);
                                let [t, l, r] = crate::geometry::arrowhead_geometry(
                                    crate::model::Point2D::new(tip_pt.x * scale, tip_pt.y * scale),
                                    dir,
                                    arrow_len,
                                    arrow_len,
                                );
                                let tp = eframe::egui::Pos2::new(t.x, t.y);
                                let lp = eframe::egui::Pos2::new(l.x, l.y);
                                let rp = eframe::egui::Pos2::new(r.x, r.y);
                                draw_capsule_segment(img, tp, lp, r_stroke, stroke_rgba);
                                draw_capsule_segment(img, tp, rp, r_stroke, stroke_rgba);
                                draw_capsule_segment(img, lp, rp, r_stroke, stroke_rgba);
                            }
                        };
                    if style.end_marker == crate::model::MarkerKind::Arrow {
                        draw_arrow(poly[poly.len() - 1], poly[poly.len() - 2]);
                    }
                    if style.start_marker == crate::model::MarkerKind::Arrow {
                        draw_arrow(poly[0], poly[1]);
                    }
                }
            }
        }
    }
}
