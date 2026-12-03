use crate::model::StrokePoint;

/// Menjamin nilai pressure selalu berada dalam rentang valid `[0.05, 1.0]`
/// dan menangani nilai tidak valid (`NaN`, `Infinity`, atau negatif) secara aman.
#[inline]
pub fn sanitize_pressure(pressure: f32) -> f32 {
    if !pressure.is_finite() {
        0.5
    } else {
        pressure.clamp(0.05, 1.0)
    }
}

/// Menghaluskan kanal pressure secara adaptif (edge-preserving filter):
/// meredam lonjakan noise 1-sampel tanpa menghilangkan perubahan tekanan yang nyata
/// maupun gradasi kenaikan/penurunan tekanan pena.
pub fn stabilize_stroke_pressures(points: &[StrokePoint]) -> Vec<f32> {
    let n = points.len();
    if n == 0 {
        return Vec::new();
    }
    let raw: Vec<f32> = points
        .iter()
        .map(|p| sanitize_pressure(p.pressure))
        .collect();
    if n <= 2 {
        return raw;
    }

    let mut out = Vec::with_capacity(n);
    out.push(raw[0]);
    for i in 1..(n - 1) {
        let p_prev = raw[i - 1];
        let p_curr = raw[i];
        let p_next = raw[i + 1];
        let d1 = p_curr - p_prev;
        let d2 = p_next - p_curr;

        // Jika terjadi osilasi bolak-balik (spike tunggal) dengan amplitudo kecil/menengah, redam noise
        if d1 * d2 < 0.0 && d1.abs().min(d2.abs()) < 0.25 {
            out.push((0.25 * p_prev + 0.50 * p_curr + 0.25 * p_next).clamp(0.05, 1.0));
        } else if d1.abs() >= 0.20 || d2.abs() >= 0.20 {
            // Pertahankan perubahan pressure tajam yang disengaja
            out.push(p_curr);
        } else {
            // Transisi bertahap yang halus
            out.push((0.15 * p_prev + 0.70 * p_curr + 0.15 * p_next).clamp(0.05, 1.0));
        }
    }
    out.push(raw[n - 1]);
    out
}

/// Menghaluskan titik goresan mentah menggunakan kurva Quadratic Bézier adaptif yang
/// mempertahankan sudut tajam (corner-preserving), bebas overshoot (convex-hull property),
/// mempertahankan goresan pendek, serta menjaga titik awal dan akhir tetap eksak.
pub fn smooth_stroke_points(points: &[StrokePoint], steps_per_segment: usize) -> Vec<StrokePoint> {
    if points.is_empty() {
        return Vec::new();
    }
    if points.len() == 1 {
        let mut pt = points[0].clone();
        pt.pressure = sanitize_pressure(pt.pressure);
        return vec![pt];
    }
    if points.len() == 2 || steps_per_segment <= 1 {
        return points
            .iter()
            .map(|p| StrokePoint {
                x: p.x,
                y: p.y,
                pressure: sanitize_pressure(p.pressure),
            })
            .collect();
    }

    let pressures = stabilize_stroke_pressures(points);

    // Bersihkan titik-titik berurutan yang tepat berhimpit sambil mempertahankan titik awal & akhir
    let mut clean: Vec<StrokePoint> = Vec::with_capacity(points.len());
    for (idx, pt) in points.iter().enumerate() {
        let p = StrokePoint {
            x: pt.x,
            y: pt.y,
            pressure: pressures[idx],
        };
        if let Some(last) = clean.last_mut() {
            let dist_sq = (p.to_pos2() - last.to_pos2()).length_sq();
            if dist_sq <= 1e-8 && idx + 1 < points.len() {
                if (p.pressure - last.pressure).abs() > 1e-3 {
                    last.pressure = (last.pressure + p.pressure) * 0.5;
                }
                continue;
            }
        }
        clean.push(p);
    }

    if clean.len() <= 2 {
        return clean;
    }

    // Hilangkan noise tangga piksel 1px mouse pada segmen mikro sambil menjaga sudut sengaja pada garis panjang.
    if clean.len() >= 5 {
        for _pass in 0..2 {
            let prev_snapshot = clean.clone();
            for i in 1..(clean.len() - 1) {
                let prev = prev_snapshot[i - 1].to_pos2();
                let curr = prev_snapshot[i].to_pos2();
                let next = prev_snapshot[i + 1].to_pos2();
                let len_in = (curr - prev).length();
                let len_out = (next - curr).length();
                if len_in.min(len_out) < 3.0 && len_in.max(len_out) < 7.0 {
                    clean[i].x = 0.25 * prev.x + 0.50 * curr.x + 0.25 * next.x;
                    clean[i].y = 0.25 * prev.y + 0.50 * curr.y + 0.25 * next.y;
                }
            }
        }
    }

    let n = clean.len();
    let base_steps = steps_per_segment.clamp(2, 8);
    let mut result = Vec::with_capacity(n * base_steps);
    result.push(clean[0].clone());

    // Hitung faktor pembulatan sudut (corner rounding factor) pada setiap titik interior.
    // Sudut sangat tajam (cos_turn <= -0.15, belokan > ~98 derajat) dipertahankan eksak (alpha = 0).
    // Sudut sedang dibatasi radius pembulatannya agar segmen lurus panjang tidak terpotong jauh dari sudut.
    const MAX_CORNER_ROUND_DIST: f32 = 8.0;
    let mut entry_pts = vec![clean[0].clone(); n];
    let mut exit_pts = vec![clean[0].clone(); n];
    let mut is_sharp_corner = vec![false; n];

    exit_pts[0] = clean[0].clone();
    entry_pts[n - 1] = clean[n - 1].clone();

    for i in 1..(n - 1) {
        let prev = clean[i - 1].to_pos2();
        let curr = clean[i].to_pos2();
        let next = clean[i + 1].to_pos2();

        let v_in = curr - prev;
        let v_out = next - curr;
        let len_in = v_in.length();
        let len_out = v_out.length();

        if len_in <= 1e-5 || len_out <= 1e-5 {
            entry_pts[i] = clean[i].clone();
            exit_pts[i] = clean[i].clone();
            is_sharp_corner[i] = true;
            continue;
        }

        let cos_turn = (v_in / len_in).dot(v_out / len_out).clamp(-1.0, 1.0);
        if cos_turn <= -0.15 && (len_in.min(len_out) >= 2.5 || n <= 4) {
            // Sudut lancip / balik arah tajam yang disengaja: pertahankan puncak sudut secara eksak
            entry_pts[i] = clean[i].clone();
            exit_pts[i] = clean[i].clone();
            is_sharp_corner[i] = true;
        } else if cos_turn < 0.45 {
            // Sudut belok menengah (63..98 derajat): batasi jangkauan pembulatan di sekitar sudut
            let t_norm = ((cos_turn - (-0.15)) / 0.60).clamp(0.0, 1.0);
            let alpha = 0.08 + 0.42 * (t_norm * t_norm);
            let d_in = (len_in * alpha)
                .min(MAX_CORNER_ROUND_DIST)
                .min(len_in * 0.5);
            let d_out = (len_out * alpha)
                .min(MAX_CORNER_ROUND_DIST)
                .min(len_out * 0.5);
            let t_in = (d_in / len_in).clamp(0.0, 0.5);
            let t_out = (d_out / len_out).clamp(0.0, 0.5);

            entry_pts[i] = StrokePoint {
                x: curr.x - v_in.x * t_in,
                y: curr.y - v_in.y * t_in,
                pressure: clean[i].pressure + (clean[i - 1].pressure - clean[i].pressure) * t_in,
            };
            exit_pts[i] = StrokePoint {
                x: curr.x + v_out.x * t_out,
                y: curr.y + v_out.y * t_out,
                pressure: clean[i].pressure + (clean[i + 1].pressure - clean[i].pressure) * t_out,
            };
        } else {
            // Kurva halus: gunakan midpoint Quadratic Bézier standar (C1 continuous)
            let t_in = if i == 1 { 1.0 } else { 0.5 };
            let t_out = if i + 2 == n { 1.0 } else { 0.5 };
            entry_pts[i] = StrokePoint {
                x: curr.x - v_in.x * t_in,
                y: curr.y - v_in.y * t_in,
                pressure: clean[i].pressure + (clean[i - 1].pressure - clean[i].pressure) * t_in,
            };
            exit_pts[i] = StrokePoint {
                x: curr.x + v_out.x * t_out,
                y: curr.y + v_out.y * t_out,
                pressure: clean[i].pressure + (clean[i + 1].pressure - clean[i].pressure) * t_out,
            };
        }
    }

    for i in 1..(n - 1) {
        let prev_exit = &exit_pts[i - 1];
        let p0 = &entry_pts[i];
        let p1 = &clean[i];
        let p2 = &exit_pts[i];

        // Jika terdapat segmen lurus penghubung antara exit_pts[i-1] dan entry_pts[i], tambahkan titik masuknya
        let gap_sq = (p0.to_pos2() - prev_exit.to_pos2()).length_sq();
        if gap_sq > 1e-5
            && let Some(last_out) = result.last()
            && (p0.to_pos2() - last_out.to_pos2()).length_sq() > 1e-6
        {
            result.push(p0.clone());
        }

        if is_sharp_corner[i] {
            if let Some(last_out) = result.last()
                && (p1.to_pos2() - last_out.to_pos2()).length_sq() > 1e-6
            {
                result.push(p1.clone());
            }
            continue;
        }

        // Hitung kelengkungan lokal (sagitta) untuk menentukan jumlah subdivisi secara adaptif
        let sagitta = super::super::primitives::point_to_segment_dist(
            p1.to_pos2(),
            p0.to_pos2(),
            p2.to_pos2(),
        );
        let span_len =
            (p1.to_pos2() - p0.to_pos2()).length() + (p2.to_pos2() - p1.to_pos2()).length();
        let dp = (p0.pressure - p1.pressure)
            .abs()
            .max((p2.pressure - p1.pressure).abs());

        let local_steps = if sagitta < 0.02 && dp < 0.02 && span_len < 2.0 {
            base_steps.min(2)
        } else {
            let extra = (sagitta * 1.1).round() as usize;
            (base_steps + extra).clamp(base_steps, 12)
        };

        for step in 1..=local_steps {
            let t = step as f32 / local_steps as f32;
            let one_minus_t = 1.0 - t;
            // Quadratic Bézier: B(t) = (1-t)^2 * p0 + 2*(1-t)*t * p1 + t^2 * p2
            // Selalu berada di dalam convex hull (p0, p1, p2) sehingga bebas overshoot
            let x = one_minus_t * one_minus_t * p0.x + 2.0 * one_minus_t * t * p1.x + t * t * p2.x;
            let y = one_minus_t * one_minus_t * p0.y + 2.0 * one_minus_t * t * p1.y + t * t * p2.y;
            let pressure = (one_minus_t * one_minus_t * p0.pressure
                + 2.0 * one_minus_t * t * p1.pressure
                + t * t * p2.pressure)
                .clamp(0.05, 1.0);

            result.push(StrokePoint { x, y, pressure });
        }
    }

    // Pastikan titik paling akhir sama persis dengan titik input terakhir
    if let Some(last) = clean.last() {
        if let Some(res_last) = result.last_mut() {
            if (last.to_pos2() - res_last.to_pos2()).length_sq() > 1e-6 {
                result.push(last.clone());
            } else {
                res_last.x = last.x;
                res_last.y = last.y;
                res_last.pressure = last.pressure;
            }
        } else {
            result.push(last.clone());
        }
    }

    result
}
