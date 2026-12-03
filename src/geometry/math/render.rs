use super::ast::MathLineDash;
use super::layout::{MathLayout, MathLayoutItem};
use eframe::egui::epaint::{Vertex, WHITE_UV};
use eframe::egui::{self, Color32, Mesh, Painter, Pos2, Stroke};

fn is_finite_pos(p: Pos2) -> bool {
    p.x.is_finite() && p.y.is_finite()
}

fn point_in_tri_2d(p: Pos2, a: Pos2, b: Pos2, c: Pos2) -> bool {
    let cross = |o: Pos2, u: Pos2, v: Pos2| (u.x - o.x) * (v.y - o.y) - (u.y - o.y) * (v.x - o.x);
    let c1 = cross(a, b, p);
    let c2 = cross(b, c, p);
    let c3 = cross(c, a, p);
    let has_neg = c1 < -1e-5 || c2 < -1e-5 || c3 < -1e-5;
    let has_pos = c1 > 1e-5 || c2 > 1e-5 || c3 > 1e-5;
    !(has_neg && has_pos)
}

/// Men-triangulasi isi poligon secara langsung menjadi `Mesh` tanpa *miter extrusion*,
/// sehingga quad 3D yang sangat tipis/terlipat saat zoom-out tidak memancarkan spike keluar.
fn build_polygon_fill_mesh(points: &[Pos2], fill_col: Color32) -> Option<Mesh> {
    if fill_col == Color32::TRANSPARENT || points.len() < 3 {
        return None;
    }
    let mut clean: Vec<Pos2> = Vec::with_capacity(points.len());
    for &p in points {
        if !is_finite_pos(p) {
            continue;
        }
        if clean
            .last()
            .is_none_or(|prev| (*prev - p).length_sq() > 1e-6)
        {
            clean.push(p);
        }
    }
    if clean.len() >= 2 && (clean[0] - clean[clean.len() - 1]).length_sq() <= 1e-6 {
        clean.pop();
    }
    let n = clean.len();
    if n < 3 {
        return None;
    }

    let mut mesh = Mesh::default();
    mesh.vertices.extend(clean.iter().map(|&pos| Vertex {
        pos,
        uv: WHITE_UV,
        color: fill_col,
    }));

    if n == 3 {
        mesh.indices.extend_from_slice(&[0, 1, 2]);
        return Some(mesh);
    }
    if n == 4 {
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        return Some(mesh);
    }

    // Ear-clipping aman untuk poligon umum > 4 simpul, dengan fallback fan.
    let mut area2 = 0.0_f32;
    for i in 0..n {
        let j = (i + 1) % n;
        area2 += clean[i].x * clean[j].y - clean[j].x * clean[i].y;
    }
    let ccw_sign = if area2 >= 0.0 { 1.0_f32 } else { -1.0_f32 };
    let mut rem: Vec<u32> = (0..n as u32).collect();
    while rem.len() > 3 {
        let m = rem.len();
        let mut clipped = false;
        for i in 0..m {
            let prev = rem[(i + m - 1) % m] as usize;
            let curr = rem[i] as usize;
            let next = rem[(i + 1) % m] as usize;
            let a = clean[prev];
            let b = clean[curr];
            let c = clean[next];
            let cross = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
            if cross * ccw_sign <= 1e-6 {
                continue;
            }
            let any_inside = rem.iter().any(|&idx| {
                let k = idx as usize;
                k != prev && k != curr && k != next && point_in_tri_2d(clean[k], a, b, c)
            });
            if !any_inside {
                mesh.indices
                    .extend_from_slice(&[prev as u32, curr as u32, next as u32]);
                rem.remove(i);
                clipped = true;
                break;
            }
        }
        if !clipped {
            for i in 1..(rem.len() - 1) {
                mesh.indices
                    .extend_from_slice(&[rem[0], rem[i], rem[i + 1]]);
            }
            rem.clear();
            break;
        }
    }
    if rem.len() == 3 {
        mesh.indices.extend_from_slice(&[rem[0], rem[1], rem[2]]);
    }
    Some(mesh)
}

/// Mengisi elips dengan triangle-fan langsung dari pusat tanpa ekstrusi miter.
fn build_ellipse_fill_mesh(center: Pos2, rim_pts: &[Pos2], fill_col: Color32) -> Option<Mesh> {
    if fill_col == Color32::TRANSPARENT || rim_pts.len() < 3 || !is_finite_pos(center) {
        return None;
    }
    if rim_pts.iter().any(|&p| !is_finite_pos(p)) {
        return None;
    }
    let n = rim_pts.len();
    let mut mesh = Mesh::default();
    mesh.vertices.reserve(n + 1);
    mesh.indices.reserve(n * 3);
    mesh.vertices.push(Vertex {
        pos: center,
        uv: WHITE_UV,
        color: fill_col,
    });
    for &p in rim_pts {
        mesh.vertices.push(Vertex {
            pos: p,
            uv: WHITE_UV,
            color: fill_col,
        });
    }
    for k in 0..n {
        let next = (k + 1) % n;
        mesh.indices
            .extend_from_slice(&[0, 1 + k as u32, 1 + next as u32]);
    }
    Some(mesh)
}

impl MathLayout {
    /// Render tata letak matematika, tabel, grafik, dan geometri langsung ke canvas `egui::Painter`
    pub fn render(&self, painter: &Painter, pos: Pos2, zoom: f32, rotation: f32, color: Color32) {
        let center = Pos2::new(
            pos.x + self.width * zoom * 0.5,
            pos.y + self.height * zoom * 0.5,
        );
        let cos_a = rotation.cos();
        let sin_a = rotation.sin();
        let rot_pt = |pt: Pos2| -> Pos2 {
            if rotation.abs() < 1e-4 {
                pt
            } else {
                let dx = pt.x - center.x;
                let dy = pt.y - center.y;
                Pos2::new(
                    center.x + dx * cos_a - dy * sin_a,
                    center.y + dx * sin_a + dy * cos_a,
                )
            }
        };
        let to_screen = |local: Pos2| -> Pos2 {
            rot_pt(Pos2::new(pos.x + local.x * zoom, pos.y + local.y * zoom))
        };

        let draw_styled_seg = |p1: Pos2, p2: Pos2, sw: f32, col: Color32, dash: MathLineDash| {
            if !is_finite_pos(p1) || !is_finite_pos(p2) || (p2 - p1).length_sq() <= 1e-6 {
                return;
            }
            let stroke = Stroke::new(sw, col);
            match dash {
                MathLineDash::Solid => {
                    painter.line_segment([p1, p2], stroke);
                }
                MathLineDash::Dashed | MathLineDash::Dotted => {
                    let d = p2 - p1;
                    let len = d.length();
                    if len <= 1e-3 {
                        return;
                    }
                    let (dash_len, gap_len) = if dash == MathLineDash::Dashed {
                        ((5.0 * zoom).clamp(3.0, 14.0), (3.5 * zoom).clamp(2.5, 10.0))
                    } else {
                        ((1.8 * zoom).clamp(1.2, 5.0), (3.2 * zoom).clamp(2.0, 9.0))
                    };
                    let u = d / len;
                    let mut dist = 0.0_f32;
                    while dist < len {
                        let seg_end = (dist + dash_len).min(len);
                        painter.line_segment([p1 + u * dist, p1 + u * seg_end], stroke);
                        dist += dash_len + gap_len;
                    }
                }
            }
        };

        let draw_arrowhead = |tip: Pos2, from: Pos2, sw: f32, col: Color32| {
            if !is_finite_pos(tip) || !is_finite_pos(from) {
                return;
            }
            let dir = tip - from;
            let len = dir.length();
            if len <= 1e-3 {
                return;
            }
            let u = dir / len;
            let perp = egui::Vec2::new(-u.y, u.x);
            let head_len = (7.5 * zoom).max(sw * 3.0).clamp(5.0, 14.0);
            let head_half_w = head_len * 0.42;
            let base = tip - u * head_len;
            if let Some(mesh) = build_polygon_fill_mesh(
                &[tip, base + perp * head_half_w, base - perp * head_half_w],
                col,
            ) {
                painter.add(mesh);
            }
        };

        for item in &self.items {
            match item {
                MathLayoutItem::Glyph {
                    text,
                    font_size,
                    is_italic,
                    pos: gpos,
                } => {
                    let scaled_font = crate::model::quantize_canvas_font_size(*font_size * zoom);
                    let font_id = egui::FontId::new(scaled_font, egui::FontFamily::Proportional);
                    let final_pos = to_screen(*gpos);
                    let mut job = egui::text::LayoutJob::default();
                    job.append(
                        text,
                        0.0,
                        egui::TextFormat {
                            font_id,
                            color,
                            italics: *is_italic,
                            ..Default::default()
                        },
                    );
                    let galley = painter.layout_job(job);
                    let mut text_shape = egui::epaint::TextShape::new(final_pos, galley, color);
                    if rotation.abs() > 1e-4 {
                        text_shape.angle = rotation;
                    }
                    painter.add(text_shape);
                }
                MathLayoutItem::ColoredGlyph {
                    text,
                    font_size,
                    is_italic,
                    is_bold,
                    pos: gpos,
                    color: item_col,
                } => {
                    let eff_col = item_col.unwrap_or(color);
                    let scaled_font = crate::model::quantize_canvas_font_size(*font_size * zoom);
                    let (fam, needs_faux_bold) = painter.fonts(|fonts| {
                        let reg = fonts.families();
                        crate::model::FontFamilyPreset::SansSerif
                            .resolve_egui_font_family(*is_bold, |f| reg.contains(f))
                    });
                    let font_id = egui::FontId::new(scaled_font, fam);
                    let final_pos = to_screen(*gpos);
                    let mut job = egui::text::LayoutJob::default();
                    job.append(
                        text,
                        0.0,
                        egui::TextFormat {
                            font_id,
                            color: eff_col,
                            italics: *is_italic,
                            ..Default::default()
                        },
                    );
                    let galley = painter.layout_job(job);
                    let mut text_shape =
                        egui::epaint::TextShape::new(final_pos, galley.clone(), eff_col);
                    if rotation.abs() > 1e-4 {
                        text_shape.angle = rotation;
                    }
                    painter.add(text_shape);
                    if needs_faux_bold {
                        let bd = (scaled_font * 0.035).clamp(0.5, 2.0);
                        let mut bshape = egui::epaint::TextShape::new(
                            final_pos + egui::Vec2::new(bd * cos_a, bd * sin_a),
                            galley,
                            eff_col,
                        );
                        if rotation.abs() > 1e-4 {
                            bshape.angle = rotation;
                        }
                        painter.add(bshape);
                    }
                }
                MathLayoutItem::Line {
                    start,
                    end,
                    stroke_width,
                } => {
                    let s1 = to_screen(*start);
                    let s2 = to_screen(*end);
                    if is_finite_pos(s1) && is_finite_pos(s2) && (s2 - s1).length_sq() > 1e-6 {
                        painter.line_segment(
                            [s1, s2],
                            Stroke::new((*stroke_width * zoom).max(1.0), color),
                        );
                    }
                }
                MathLayoutItem::StyledLine {
                    start,
                    end,
                    stroke_width,
                    color: item_col,
                    dash,
                    arrow_start,
                    arrow_end,
                } => {
                    let eff_col = item_col.unwrap_or(color);
                    let sw = (*stroke_width * zoom).max(0.8);
                    let p1 = to_screen(*start);
                    let p2 = to_screen(*end);
                    draw_styled_seg(p1, p2, sw, eff_col, *dash);
                    if *arrow_end {
                        draw_arrowhead(p2, p1, sw, eff_col);
                    }
                    if *arrow_start {
                        draw_arrowhead(p1, p2, sw, eff_col);
                    }
                }
                MathLayoutItem::Polyline {
                    points,
                    stroke_width,
                    color: item_col,
                    dash,
                    arrow_start,
                    arrow_end,
                } => {
                    if points.len() < 2 {
                        continue;
                    }
                    let eff_col = item_col.unwrap_or(color);
                    let sw = (*stroke_width * zoom).max(0.8);
                    let screen_pts: Vec<Pos2> = points.iter().map(|&p| to_screen(p)).collect();
                    for w in screen_pts.windows(2) {
                        draw_styled_seg(w[0], w[1], sw, eff_col, *dash);
                    }
                    if *arrow_end {
                        let n = screen_pts.len();
                        draw_arrowhead(screen_pts[n - 1], screen_pts[n - 2], sw, eff_col);
                    }
                    if *arrow_start {
                        draw_arrowhead(screen_pts[0], screen_pts[1], sw, eff_col);
                    }
                }
                MathLayoutItem::Polygon {
                    points,
                    fill,
                    stroke_color,
                    stroke_width,
                } => {
                    if points.len() < 3 {
                        continue;
                    }
                    let screen_pts: Vec<Pos2> = points.iter().map(|&p| to_screen(p)).collect();
                    if let Some(fill_col) = fill
                        && let Some(mesh) = build_polygon_fill_mesh(&screen_pts, *fill_col)
                    {
                        painter.add(mesh);
                    }
                    let stroke_opt = stroke_color
                        .map(|sc| Stroke::new((*stroke_width * zoom).max(0.4), sc))
                        .or_else(|| {
                            fill.is_none()
                                .then(|| Stroke::new((*stroke_width * zoom).max(0.4), color))
                        });
                    if let Some(stroke) = stroke_opt {
                        for i in 0..screen_pts.len() {
                            let j = (i + 1) % screen_pts.len();
                            let a = screen_pts[i];
                            let b = screen_pts[j];
                            if is_finite_pos(a) && is_finite_pos(b) && (b - a).length_sq() > 1e-6 {
                                painter.line_segment([a, b], stroke);
                            }
                        }
                    }
                }
                MathLayoutItem::Ellipse {
                    center: ec,
                    rx,
                    ry,
                    fill,
                    stroke_color,
                    stroke_width,
                } => {
                    let segs = 36;
                    let mut pts = Vec::with_capacity(segs);
                    for k in 0..segs {
                        let a = (k as f32 / segs as f32) * std::f32::consts::TAU;
                        pts.push(to_screen(Pos2::new(
                            ec.x + *rx * a.cos(),
                            ec.y + *ry * a.sin(),
                        )));
                    }
                    if let Some(fill_col) = fill
                        && let Some(mesh) = build_ellipse_fill_mesh(to_screen(*ec), &pts, *fill_col)
                    {
                        painter.add(mesh);
                    }
                    if let Some(sc) = stroke_color {
                        let stroke = Stroke::new((*stroke_width * zoom).max(0.8), *sc);
                        for i in 0..pts.len() {
                            let j = (i + 1) % pts.len();
                            painter.line_segment([pts[i], pts[j]], stroke);
                        }
                    }
                }
            }
        }
    }
}
