use super::stroke_math::sanitize_pressure;
use crate::model::{StrokePoint, StrokeStyle};

/// Bagian terpisah dari goresan bergaya (`Solid`, `Dashed`, `DashDot`, `Dotted`)
/// dalam ruang koordinat input sehingga tessellator maupun rasterizer menghasilkan pola identik.
#[derive(Clone, Debug, PartialEq)]
pub enum StrokeStylePart {
    Polyline(Vec<StrokePoint>),
    Dot(StrokePoint),
}

/// Memecah rangkaian titik goresan menjadi segmen-segmen garis (`Polyline`) dan titik (`Dot`)
/// sesuai `style` dan `base_width` (dalam satuan ruang koordinat titik input).
pub fn decompose_styled_stroke(
    points: &[StrokePoint],
    base_width: f32,
    style: StrokeStyle,
) -> Vec<StrokeStylePart> {
    if points.is_empty() {
        return Vec::new();
    }
    if points.len() == 1 {
        let mut pt = points[0].clone();
        pt.pressure = sanitize_pressure(pt.pressure);
        return vec![StrokeStylePart::Dot(pt)];
    }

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
        let mut pt = points[0].clone();
        pt.pressure = max_p;
        return vec![StrokeStylePart::Dot(pt)];
    }

    let safe_w = if base_width.is_finite() {
        base_width.max(0.5)
    } else {
        1.0
    };

    let mut parts = Vec::new();
    match style {
        StrokeStyle::Solid => {
            parts.push(StrokeStylePart::Polyline(points.to_vec()));
        }
        StrokeStyle::Dotted => {
            let dot_spacing = (safe_w * 2.5).max(7.0);
            let mut s = 0.0;
            while s <= total_len {
                parts.push(StrokeStylePart::Dot(sample_point_at_dist(
                    points, &dists, s,
                )));
                s += dot_spacing;
            }
        }
        StrokeStyle::Dashed => {
            let dash_len = (safe_w * 3.5).max(10.0);
            let gap_len = (safe_w * 2.0).max(6.0);
            let cycle = dash_len + gap_len;
            let mut curr = 0.0;
            while curr < total_len {
                let s_start = curr;
                let s_end = (curr + dash_len).min(total_len);
                let sub_pts = slice_stroke_by_dist(points, &dists, s_start, s_end);
                if sub_pts.len() == 1 {
                    parts.push(StrokeStylePart::Dot(sub_pts.into_iter().next().unwrap()));
                } else if sub_pts.len() >= 2 {
                    parts.push(StrokeStylePart::Polyline(sub_pts));
                }
                curr += cycle;
            }
        }
        StrokeStyle::DashDot => {
            let dash_len = (safe_w * 3.5).max(10.0);
            let gap1 = (safe_w * 1.8).max(5.0);
            let dot_len = (safe_w * 0.8).max(3.0);
            let gap2 = (safe_w * 1.8).max(5.0);
            let cycle = dash_len + gap1 + dot_len + gap2;
            let mut curr = 0.0;
            while curr < total_len {
                let s_dash_start = curr;
                let s_dash_end = (curr + dash_len).min(total_len);
                let dash_pts = slice_stroke_by_dist(points, &dists, s_dash_start, s_dash_end);
                if dash_pts.len() == 1 {
                    parts.push(StrokeStylePart::Dot(dash_pts.into_iter().next().unwrap()));
                } else if dash_pts.len() >= 2 {
                    parts.push(StrokeStylePart::Polyline(dash_pts));
                }

                let s_dot_mid = curr + dash_len + gap1 + dot_len * 0.5;
                if s_dot_mid <= total_len {
                    parts.push(StrokeStylePart::Dot(sample_point_at_dist(
                        points, &dists, s_dot_mid,
                    )));
                }
                curr += cycle;
            }
        }
    }
    parts
}

pub(super) fn sample_point_at_dist(
    points: &[StrokePoint],
    dists: &[f32],
    target_d: f32,
) -> StrokePoint {
    if points.is_empty() {
        return StrokePoint {
            x: 0.0,
            y: 0.0,
            pressure: 1.0,
        };
    }
    if points.len() == 1 || target_d <= 0.0 {
        let mut pt = points[0].clone();
        pt.pressure = sanitize_pressure(pt.pressure);
        return pt;
    }
    let total_len = *dists.last().unwrap_or(&0.0);
    if target_d >= total_len {
        let mut pt = points.last().unwrap().clone();
        pt.pressure = sanitize_pressure(pt.pressure);
        return pt;
    }
    let idx = match dists.binary_search_by(|d| {
        d.partial_cmp(&target_d)
            .unwrap_or(std::cmp::Ordering::Equal)
    }) {
        Ok(i) => i,
        Err(i) => i,
    };
    let i = idx.clamp(1, points.len() - 1);
    let d0 = dists[i - 1];
    let d1 = dists[i];
    let seg_len = d1 - d0;
    let t = if seg_len > 1e-5 {
        ((target_d - d0) / seg_len).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let p0 = &points[i - 1];
    let p1 = &points[i];
    let pr0 = sanitize_pressure(p0.pressure);
    let pr1 = sanitize_pressure(p1.pressure);
    StrokePoint {
        x: p0.x + (p1.x - p0.x) * t,
        y: p0.y + (p1.y - p0.y) * t,
        pressure: pr0 + (pr1 - pr0) * t,
    }
}

pub(super) fn slice_stroke_by_dist(
    points: &[StrokePoint],
    dists: &[f32],
    s_start: f32,
    s_end: f32,
) -> Vec<StrokePoint> {
    if s_start >= s_end {
        return Vec::new();
    }
    let mut slice = Vec::new();
    slice.push(sample_point_at_dist(points, dists, s_start));
    for i in 0..points.len() {
        if dists[i] > s_start + 1e-3 && dists[i] < s_end - 1e-3 {
            let mut pt = points[i].clone();
            pt.pressure = sanitize_pressure(pt.pressure);
            slice.push(pt);
        }
    }
    slice.push(sample_point_at_dist(points, dists, s_end));
    slice
}

/// Penyaringan adaptif untuk data rendering goresan (derived rendering data).
/// Mempertahankan titik awal, titik akhir, detail goresan pendek, perubahan arah (sudut/belokan),
/// kelengkungan jalur, dan perubahan pressure yang signifikan, sambil menyederhanakan titik
/// kolinear yang berhimpit agar mesh tetap bersih dan bebas lipatan (ribbon folding).
pub fn filter_stroke_points_adaptive(
    points: &[StrokePoint],
    page_base_width: f32,
    is_highlighter: bool,
) -> Vec<StrokePoint> {
    if points.is_empty() {
        return Vec::new();
    }
    if points.len() == 1 {
        let mut pt = points[0].clone();
        pt.pressure = sanitize_pressure(pt.pressure);
        return vec![pt];
    }
    if points.len() == 2 {
        let p0 = StrokePoint {
            x: points[0].x,
            y: points[0].y,
            pressure: sanitize_pressure(points[0].pressure),
        };
        let p1 = StrokePoint {
            x: points[1].x,
            y: points[1].y,
            pressure: sanitize_pressure(points[1].pressure),
        };
        let dist_sq = (p1.to_pos2() - p0.to_pos2()).length_sq();
        if dist_sq <= 1e-8 {
            let mut single = p0;
            single.pressure = single.pressure.max(p1.pressure);
            return vec![single];
        }
        return vec![p0, p1];
    }

    let mut total_len = 0.0_f32;
    for i in 1..points.len() {
        let seg = (points[i].to_pos2() - points[i - 1].to_pos2()).length();
        if seg.is_finite() {
            total_len += seg;
        }
    }

    let eff_w = if page_base_width.is_finite() {
        page_base_width.max(0.5)
    } else {
        1.0
    };
    let min_collinear_dist = if is_highlighter {
        if total_len < eff_w {
            (total_len * 0.20).clamp(0.15, 1.2)
        } else {
            (eff_w * 0.18).clamp(0.5, 2.5)
        }
    } else if total_len < (eff_w * 2.0).max(4.0) {
        0.04
    } else {
        (eff_w * 0.08).clamp(0.08, 0.35)
    };
    let min_collinear_dist_sq = min_collinear_dist * min_collinear_dist;
    let curvature_tol = (eff_w * 0.02).clamp(0.015, 0.10);

    let mut filtered: Vec<StrokePoint> = Vec::with_capacity(points.len());
    filtered.push(StrokePoint {
        x: points[0].x,
        y: points[0].y,
        pressure: sanitize_pressure(points[0].pressure),
    });

    let last_idx = points.len() - 1;
    for i in 1..last_idx {
        let curr = StrokePoint {
            x: points[i].x,
            y: points[i].y,
            pressure: sanitize_pressure(points[i].pressure),
        };
        let prev = filtered.last().unwrap();
        let v_in = curr.to_pos2() - prev.to_pos2();
        let dist_sq = v_in.length_sq();
        let dp = (curr.pressure - prev.pressure).abs();

        // Titik yang tepat berhimpit secara numerik
        if dist_sq <= 1e-6 {
            if !is_highlighter && dp >= 0.01 {
                filtered.last_mut().unwrap().pressure = curr.pressure;
            }
            continue;
        }

        if dist_sq >= min_collinear_dist_sq {
            filtered.push(curr);
            continue;
        }

        // Pertahankan jika terjadi perubahan tekanan (pressure) yang signifikan
        if !is_highlighter && dp >= 0.025 {
            filtered.push(curr);
            continue;
        }

        // Pertahankan jika terdapat perubahan arah (sudut) atau kelengkungan jalur yang penting
        let next = &points[i + 1];
        let v_out = next.to_pos2() - curr.to_pos2();
        let out_len_sq = v_out.length_sq();
        if out_len_sq > 1e-6 {
            let in_dir = v_in / dist_sq.sqrt();
            let out_dir = v_out / out_len_sq.sqrt();
            let cos_turn = in_dir.dot(out_dir);
            let turn_threshold = if is_highlighter { 0.75 } else { 0.965 };
            if cos_turn < turn_threshold {
                filtered.push(curr);
                continue;
            }

            if !is_highlighter {
                let chord_dev = super::super::primitives::point_to_segment_dist(
                    curr.to_pos2(),
                    prev.to_pos2(),
                    next.to_pos2(),
                );
                if chord_dev >= curvature_tol {
                    filtered.push(curr);
                    continue;
                }
            }
        }
    }

    // Selalu pertahankan titik akhir secara akurat
    if let Some(raw_last) = points.last() {
        let last = StrokePoint {
            x: raw_last.x,
            y: raw_last.y,
            pressure: sanitize_pressure(raw_last.pressure),
        };
        if let Some(prev) = filtered.last() {
            let dist_sq = (last.to_pos2() - prev.to_pos2()).length_sq();
            if dist_sq > 1e-6 {
                filtered.push(last);
            } else if filtered.len() > 1 {
                *filtered.last_mut().unwrap() = last;
            } else if !is_highlighter {
                filtered[0].pressure = filtered[0].pressure.max(last.pressure);
            }
        } else {
            filtered.push(last);
        }
    }

    filtered
}
