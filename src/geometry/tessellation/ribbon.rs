use super::joins_caps::{add_round_cap_aa, add_round_join_fan_aa, add_semicircle_cap_aa};
use super::stroke_math::sanitize_pressure;
use super::style_decompose::{
    filter_stroke_points_adaptive, sample_point_at_dist, slice_stroke_by_dist,
};
use crate::model::{StrokePoint, StrokeStyle};
use eframe::egui::{Color32, Mesh, Pos2, Vec2};

/// Builds an `egui::Mesh` with triangle strip ribbon for seamless, overlap-free inking.
pub fn tessellate_stroke(
    points: &[StrokePoint],
    base_width: f32,
    color: Color32,
    page_to_screen: impl Fn(Pos2) -> Pos2,
) -> Mesh {
    tessellate_stroke_styled(
        points,
        base_width,
        color,
        false,
        StrokeStyle::Solid,
        page_to_screen,
    )
}

/// Versi lanjutan tessellator dengan dukungan parameter `is_highlighter`
/// untuk memastikan ketebalan pita seragam dan bebas tumpang tindih (overlap-free).
pub fn tessellate_stroke_ex(
    points: &[StrokePoint],
    base_width: f32,
    color: Color32,
    is_highlighter: bool,
    page_to_screen: impl Fn(Pos2) -> Pos2,
) -> Mesh {
    tessellate_stroke_styled(
        points,
        base_width,
        color,
        is_highlighter,
        StrokeStyle::Solid,
        page_to_screen,
    )
}

/// Menghitung radius goresan berdasarkan `base_width` dan `pressure` secara aman.
#[inline]
pub fn stroke_radius_at_pressure(base_width: f32, pressure: f32, is_highlighter: bool) -> f32 {
    let safe_w = if base_width.is_finite() {
        base_width.max(0.5)
    } else {
        1.0
    };
    if is_highlighter {
        (safe_w / 2.0).max(1.0)
    } else {
        let safe_p = sanitize_pressure(pressure);
        (safe_w * safe_p / 2.0).max(0.5)
    }
}

/// Tessellator komprehensif yang mendukung gaya garis (Solid, Dashed, Dash-Dot, Dotted)
/// dengan komputasi jarak kumulatif (cumulative path distance) agar pola dash konsisten di seluruh kurva.
pub fn tessellate_stroke_styled(
    points: &[StrokePoint],
    base_width: f32,
    color: Color32,
    is_highlighter: bool,
    style: StrokeStyle,
    page_to_screen: impl Fn(Pos2) -> Pos2,
) -> Mesh {
    tessellate_stroke_styled_aa(
        points,
        base_width,
        color,
        is_highlighter,
        style,
        0.0,
        page_to_screen,
    )
}

/// Versi tessellator dengan *per-edge anti-aliasing feathering* (`aa_feather` dalam satuan koordinat target/layar)
/// agar tepi mesh mentah tampil sehalus kurva vektor tanpa efek bergerigi/pixelated.
pub fn tessellate_stroke_styled_aa(
    points: &[StrokePoint],
    base_width: f32,
    color: Color32,
    is_highlighter: bool,
    style: StrokeStyle,
    aa_feather: f32,
    page_to_screen: impl Fn(Pos2) -> Pos2,
) -> Mesh {
    let mut mesh = Mesh::default();
    if points.is_empty() {
        return mesh;
    }
    let aa_feather = if aa_feather.is_finite() {
        aa_feather.max(0.0)
    } else {
        0.0
    };

    // Dukungan goresan 1 titik (Single-point stroke / tap)
    if points.len() == 1 {
        let center = page_to_screen(points[0].to_pos2());
        let r = stroke_radius_at_pressure(base_width, points[0].pressure, is_highlighter);
        let segs = if aa_feather > 1e-4 { 20 } else { 16 };
        add_round_cap_aa(&mut mesh, center, r, color, aa_feather, segs);
        return mesh;
    }

    // Hitung jarak kumulatif di sepanjang kurva titik goresan
    let mut dists = Vec::with_capacity(points.len());
    dists.push(0.0);
    for i in 1..points.len() {
        let seg_len = (points[i].to_pos2() - points[i - 1].to_pos2()).length();
        let safe_len = if seg_len.is_finite() { seg_len } else { 0.0 };
        dists.push(dists[i - 1] + safe_len);
    }
    let total_len = *dists.last().unwrap_or(&0.0);
    if total_len < 1e-4 {
        let max_p = points
            .iter()
            .map(|p| sanitize_pressure(p.pressure))
            .fold(0.05_f32, f32::max);
        let center = page_to_screen(points[0].to_pos2());
        let r = stroke_radius_at_pressure(base_width, max_p, is_highlighter);
        let segs = if aa_feather > 1e-4 { 20 } else { 16 };
        add_round_cap_aa(&mut mesh, center, r, color, aa_feather, segs);
        return mesh;
    }

    let dot_segs = if aa_feather > 1e-4 { 16 } else { 12 };
    match style {
        StrokeStyle::Solid => {
            tessellate_single_ribbon_aa(
                points,
                base_width,
                color,
                is_highlighter,
                aa_feather,
                &page_to_screen,
                &mut mesh,
            );
        }
        StrokeStyle::Dotted => {
            let dot_spacing = (base_width * 2.5).max(7.0);
            let mut s = 0.0;
            while s <= total_len {
                let pt = sample_point_at_dist(points, &dists, s);
                let center = page_to_screen(pt.to_pos2());
                let r = stroke_radius_at_pressure(base_width, pt.pressure, is_highlighter).max(0.8);
                add_round_cap_aa(&mut mesh, center, r, color, aa_feather, dot_segs);
                s += dot_spacing;
            }
        }
        StrokeStyle::Dashed => {
            let dash_len = (base_width * 3.5).max(10.0);
            let gap_len = (base_width * 2.0).max(6.0);
            let cycle = dash_len + gap_len;
            let mut curr = 0.0;
            while curr < total_len {
                let s_start = curr;
                let s_end = (curr + dash_len).min(total_len);
                let sub_pts = slice_stroke_by_dist(points, &dists, s_start, s_end);
                if sub_pts.len() == 1 {
                    let center = page_to_screen(sub_pts[0].to_pos2());
                    let r =
                        stroke_radius_at_pressure(base_width, sub_pts[0].pressure, is_highlighter)
                            .max(1.0);
                    add_round_cap_aa(&mut mesh, center, r, color, aa_feather, dot_segs);
                } else if sub_pts.len() >= 2 {
                    tessellate_single_ribbon_aa(
                        &sub_pts,
                        base_width,
                        color,
                        is_highlighter,
                        aa_feather,
                        &page_to_screen,
                        &mut mesh,
                    );
                }
                curr += cycle;
            }
        }
        StrokeStyle::DashDot => {
            let dash_len = (base_width * 3.5).max(10.0);
            let gap1 = (base_width * 1.8).max(5.0);
            let dot_len = (base_width * 0.8).max(3.0);
            let gap2 = (base_width * 1.8).max(5.0);
            let cycle = dash_len + gap1 + dot_len + gap2;
            let mut curr = 0.0;
            while curr < total_len {
                // Dash
                let s_dash_start = curr;
                let s_dash_end = (curr + dash_len).min(total_len);
                let dash_pts = slice_stroke_by_dist(points, &dists, s_dash_start, s_dash_end);
                if dash_pts.len() == 1 {
                    let center = page_to_screen(dash_pts[0].to_pos2());
                    let r =
                        stroke_radius_at_pressure(base_width, dash_pts[0].pressure, is_highlighter)
                            .max(1.0);
                    add_round_cap_aa(&mut mesh, center, r, color, aa_feather, dot_segs);
                } else if dash_pts.len() >= 2 {
                    tessellate_single_ribbon_aa(
                        &dash_pts,
                        base_width,
                        color,
                        is_highlighter,
                        aa_feather,
                        &page_to_screen,
                        &mut mesh,
                    );
                }

                // Dot
                let s_dot_mid = curr + dash_len + gap1 + dot_len * 0.5;
                if s_dot_mid <= total_len {
                    let dot_pt = sample_point_at_dist(points, &dists, s_dot_mid);
                    let center = page_to_screen(dot_pt.to_pos2());
                    let r = stroke_radius_at_pressure(base_width, dot_pt.pressure, is_highlighter)
                        .max(0.8);
                    add_round_cap_aa(&mut mesh, center, r, color, aa_feather, dot_segs);
                }
                curr += cycle;
            }
        }
    }

    mesh
}

#[inline]
pub(super) fn aa_radii(radius: f32, aa_feather: f32) -> (f32, f32) {
    if aa_feather <= 1e-4 {
        return (radius, radius);
    }
    let half_f = (aa_feather * 0.5).min(radius * 0.65);
    ((radius - half_f).max(0.0), radius + half_f)
}

#[inline]
pub(super) fn push_quad(indices: &mut Vec<u32>, a: u32, b: u32, c: u32, d: u32) {
    indices.extend_from_slice(&[a, b, c, b, d, c]);
}

fn tessellate_single_ribbon_aa(
    points: &[StrokePoint],
    base_width: f32,
    color: Color32,
    is_highlighter: bool,
    aa_feather: f32,
    page_to_screen: &impl Fn(Pos2) -> Pos2,
    mesh: &mut Mesh,
) {
    if points.is_empty() {
        return;
    }
    if points.len() == 1 {
        let coord_scale = (page_to_screen(Pos2::new(1.0, 0.0)) - page_to_screen(Pos2::ZERO))
            .length()
            .max(1e-4);
        let page_base_width = base_width / coord_scale;
        let center = page_to_screen(points[0].to_pos2());
        let r = stroke_radius_at_pressure(page_base_width, points[0].pressure, is_highlighter)
            * coord_scale;
        let segs = if aa_feather > 1e-4 { 20 } else { 16 };
        add_round_cap_aa(mesh, center, r, color, aa_feather, segs);
        return;
    }

    let coord_scale = (page_to_screen(Pos2::new(1.0, 0.0)) - page_to_screen(Pos2::ZERO))
        .length()
        .max(1e-4);
    let page_base_width = base_width / coord_scale;

    let filtered = filter_stroke_points_adaptive(points, page_base_width, is_highlighter);
    if filtered.len() == 1 {
        let center = page_to_screen(filtered[0].to_pos2());
        let r = stroke_radius_at_pressure(page_base_width, filtered[0].pressure, is_highlighter)
            * coord_scale;
        let segs = if aa_feather > 1e-4 { 20 } else { 16 };
        add_round_cap_aa(mesh, center, r, color, aa_feather, segs);
        return;
    }
    let pts_to_use = &filtered[..];

    let mut screen_pts = Vec::with_capacity(pts_to_use.len());
    let mut radii = Vec::with_capacity(pts_to_use.len());
    for pt in pts_to_use {
        screen_pts.push(page_to_screen(pt.to_pos2()));
        let r =
            stroke_radius_at_pressure(page_base_width, pt.pressure, is_highlighter) * coord_scale;
        radii.push(r);
    }

    let m = screen_pts.len();
    let mut seg_dirs = Vec::with_capacity(m - 1);
    let mut seg_norms = Vec::with_capacity(m - 1);
    for i in 0..(m - 1) {
        let d = screen_pts[i + 1] - screen_pts[i];
        let len = d.length();
        let dir = if len > 1e-5 {
            d / len
        } else {
            Vec2::new(1.0, 0.0)
        };
        let norm = Vec2::new(-dir.y, dir.x);
        seg_dirs.push(dir);
        seg_norms.push(norm);
    }

    let has_aa = aa_feather > 1e-4;
    let mut aa_indices: Vec<u32> = if has_aa {
        Vec::with_capacity(m * 16)
    } else {
        Vec::new()
    };
    let mut core_indices: Vec<u32> = Vec::with_capacity(m * 12);

    // Start semicircle cap (untuk Pen, Pencil, dan Highlighter agar ujung membulat seperti kapsul).
    // Hitung segmen berdasarkan ketebalan dalam koordinat halaman agar tetap 100% zoom-invariant.
    let cap_segments = ((page_base_width * 0.45).ceil() as usize).clamp(12, 24);
    let is_opaque = !is_highlighter && color.a() == 255;
    let start_outward = -seg_dirs[0];
    add_semicircle_cap_aa(
        mesh,
        &mut aa_indices,
        &mut core_indices,
        screen_pts[0],
        radii[0],
        start_outward,
        color,
        aa_feather,
        cap_segments,
    );

    // Titik awal pita (i = 0)
    let p0 = screen_pts[0];
    let n0 = seg_norms[0];
    let (r0_core, r0_outer) = aa_radii(radii[0], aa_feather);
    let mut prev_left = p0 + n0 * r0_core;
    let mut prev_right = p0 - n0 * r0_core;
    let mut curr_l_idx = mesh.vertices.len() as u32;
    mesh.colored_vertex(prev_left, color);
    let mut curr_r_idx = mesh.vertices.len() as u32;
    mesh.colored_vertex(prev_right, color);

    let (mut curr_l_outer_idx, mut curr_r_outer_idx) = if has_aa {
        let l_out = mesh.vertices.len() as u32;
        mesh.colored_vertex(p0 + n0 * r0_outer, Color32::TRANSPARENT);
        let r_out = mesh.vertices.len() as u32;
        mesh.colored_vertex(p0 - n0 * r0_outer, Color32::TRANSPARENT);
        (l_out, r_out)
    } else {
        (0, 0)
    };

    // Bangun simpul pita sepanjang titik interior bebas spike (tanpa ekstrusi tangensial keluar radius).
    for i in 1..(m - 1) {
        let p = screen_pts[i];
        let r = radii[i];
        let (r_core, r_outer) = aa_radii(r, aa_feather);
        let t_in = seg_dirs[i - 1];
        let n_in = seg_norms[i - 1];
        let t_out = seg_dirs[i];
        let n_out = seg_norms[i];

        let cos_turn = t_in.dot(t_out).clamp(-1.0, 1.0);
        let cross = t_in.x * t_out.y - t_in.y * t_out.x;

        if is_opaque {
            if cos_turn >= 0.97 {
                let sum_n = n_in + n_out;
                let bisect = if sum_n.length_sq() > 1e-5 {
                    sum_n.normalized()
                } else {
                    n_out
                };
                let left = p + bisect * r_core;
                let right = p - bisect * r_core;

                let next_l_idx = mesh.vertices.len() as u32;
                mesh.colored_vertex(left, color);
                let next_r_idx = mesh.vertices.len() as u32;
                mesh.colored_vertex(right, color);
                push_quad(
                    &mut core_indices,
                    curr_l_idx,
                    curr_r_idx,
                    next_l_idx,
                    next_r_idx,
                );

                if has_aa {
                    let next_l_outer = mesh.vertices.len() as u32;
                    mesh.colored_vertex(p + bisect * r_outer, Color32::TRANSPARENT);
                    let next_r_outer = mesh.vertices.len() as u32;
                    mesh.colored_vertex(p - bisect * r_outer, Color32::TRANSPARENT);
                    push_quad(
                        &mut aa_indices,
                        curr_l_idx,
                        curr_l_outer_idx,
                        next_l_idx,
                        next_l_outer,
                    );
                    push_quad(
                        &mut aa_indices,
                        curr_r_idx,
                        curr_r_outer_idx,
                        next_r_idx,
                        next_r_outer,
                    );
                    curr_l_outer_idx = next_l_outer;
                    curr_r_outer_idx = next_r_outer;
                }

                curr_l_idx = next_l_idx;
                curr_r_idx = next_r_idx;
                prev_left = left;
                prev_right = right;
                continue;
            }
        } else if cos_turn >= 0.95 {
            let sum_n = n_in + n_out;
            let bisect = if sum_n.length_sq() > 1e-5 {
                sum_n.normalized()
            } else {
                n_out
            };
            let miter_scale = (1.0 / bisect.dot(n_in).abs().max(0.95)).clamp(1.0, 1.03);
            let eff_r = r_core * miter_scale;
            let left = p + bisect * eff_r;
            let right = p - bisect * eff_r;
            let l_proj = (left - prev_left).dot(t_in);
            let r_proj = (right - prev_right).dot(t_in);
            if l_proj >= 0.0 && r_proj >= 0.0 {
                let next_l_idx = mesh.vertices.len() as u32;
                mesh.colored_vertex(left, color);
                let next_r_idx = mesh.vertices.len() as u32;
                mesh.colored_vertex(right, color);
                push_quad(
                    &mut core_indices,
                    curr_l_idx,
                    curr_r_idx,
                    next_l_idx,
                    next_r_idx,
                );

                if has_aa {
                    let eff_outer = r_outer * miter_scale;
                    let next_l_outer = mesh.vertices.len() as u32;
                    mesh.colored_vertex(p + bisect * eff_outer, Color32::TRANSPARENT);
                    let next_r_outer = mesh.vertices.len() as u32;
                    mesh.colored_vertex(p - bisect * eff_outer, Color32::TRANSPARENT);
                    push_quad(
                        &mut aa_indices,
                        curr_l_idx,
                        curr_l_outer_idx,
                        next_l_idx,
                        next_l_outer,
                    );
                    push_quad(
                        &mut aa_indices,
                        curr_r_idx,
                        curr_r_outer_idx,
                        next_r_idx,
                        next_r_outer,
                    );
                    curr_l_outer_idx = next_l_outer;
                    curr_r_outer_idx = next_r_outer;
                }

                curr_l_idx = next_l_idx;
                curr_r_idx = next_r_idx;
                prev_left = left;
                prev_right = right;
                continue;
            }
        }

        // Sambungan tegak lurus + kipas Round Join melingkar pada belokan atau pelipatan dalam:
        // seluruh vertex berada persis pada jarak <= r dari p sehingga spike secara matematis mustahil terjadi.
        let in_left = p + n_in * r_core;
        let in_right = p - n_in * r_core;
        let in_l_idx = mesh.vertices.len() as u32;
        mesh.colored_vertex(in_left, color);
        let in_r_idx = mesh.vertices.len() as u32;
        mesh.colored_vertex(in_right, color);
        push_quad(
            &mut core_indices,
            curr_l_idx,
            curr_r_idx,
            in_l_idx,
            in_r_idx,
        );

        if has_aa {
            let in_l_outer = mesh.vertices.len() as u32;
            mesh.colored_vertex(p + n_in * r_outer, Color32::TRANSPARENT);
            let in_r_outer = mesh.vertices.len() as u32;
            mesh.colored_vertex(p - n_in * r_outer, Color32::TRANSPARENT);
            push_quad(
                &mut aa_indices,
                curr_l_idx,
                curr_l_outer_idx,
                in_l_idx,
                in_l_outer,
            );
            push_quad(
                &mut aa_indices,
                curr_r_idx,
                curr_r_outer_idx,
                in_r_idx,
                in_r_outer,
            );
        }

        let out_left = p + n_out * r_core;
        let out_right = p - n_out * r_core;
        let out_l_idx = mesh.vertices.len() as u32;
        mesh.colored_vertex(out_left, color);
        let out_r_idx = mesh.vertices.len() as u32;
        mesh.colored_vertex(out_right, color);

        let (out_l_outer, out_r_outer) = if has_aa {
            let l_out = mesh.vertices.len() as u32;
            mesh.colored_vertex(p + n_out * r_outer, Color32::TRANSPARENT);
            let r_out = mesh.vertices.len() as u32;
            mesh.colored_vertex(p - n_out * r_outer, Color32::TRANSPARENT);
            (l_out, r_out)
        } else {
            (0, 0)
        };

        let center_idx = mesh.vertices.len() as u32;
        mesh.colored_vertex(p, color);

        if !is_opaque {
            if cross >= 0.0 {
                core_indices.extend_from_slice(&[center_idx, in_l_idx, out_l_idx]);
            } else {
                core_indices.extend_from_slice(&[center_idx, in_r_idx, out_r_idx]);
            }
        } else {
            core_indices.extend_from_slice(&[
                center_idx, in_l_idx, out_l_idx, center_idx, in_r_idx, out_r_idx,
            ]);
        }

        let (start_norm, end_norm) = if cross >= 0.0 {
            (-n_in, -n_out)
        } else {
            (n_in, n_out)
        };
        add_round_join_fan_aa(
            mesh,
            &mut aa_indices,
            &mut core_indices,
            center_idx,
            p,
            r,
            start_norm,
            end_norm,
            cross,
            color,
            aa_feather,
        );

        curr_l_idx = out_l_idx;
        curr_r_idx = out_r_idx;
        curr_l_outer_idx = out_l_outer;
        curr_r_outer_idx = out_r_outer;
        prev_left = out_left;
        prev_right = out_right;
    }

    // Titik akhir pita (i = m - 1)
    let last_idx = m - 1;
    let p_last = screen_pts[last_idx];
    let r_last = radii[last_idx];
    let (r_last_core, r_last_outer) = aa_radii(r_last, aa_feather);
    let t_last = seg_dirs[last_idx - 1];
    let n_last = seg_norms[last_idx - 1];

    let left_last = p_last + n_last * r_last_core;
    let right_last = p_last - n_last * r_last_core;

    let end_l_idx = mesh.vertices.len() as u32;
    mesh.colored_vertex(left_last, color);
    let end_r_idx = mesh.vertices.len() as u32;
    mesh.colored_vertex(right_last, color);
    push_quad(
        &mut core_indices,
        curr_l_idx,
        curr_r_idx,
        end_l_idx,
        end_r_idx,
    );

    if has_aa {
        let end_l_outer = mesh.vertices.len() as u32;
        mesh.colored_vertex(p_last + n_last * r_last_outer, Color32::TRANSPARENT);
        let end_r_outer = mesh.vertices.len() as u32;
        mesh.colored_vertex(p_last - n_last * r_last_outer, Color32::TRANSPARENT);
        push_quad(
            &mut aa_indices,
            curr_l_idx,
            curr_l_outer_idx,
            end_l_idx,
            end_l_outer,
        );
        push_quad(
            &mut aa_indices,
            curr_r_idx,
            curr_r_outer_idx,
            end_r_idx,
            end_r_outer,
        );
    }

    // End semicircle cap
    add_semicircle_cap_aa(
        mesh,
        &mut aa_indices,
        &mut core_indices,
        p_last,
        r_last,
        t_last,
        color,
        aa_feather,
        cap_segments,
    );

    mesh.indices.extend_from_slice(&aa_indices);
    mesh.indices.extend_from_slice(&core_indices);
}
