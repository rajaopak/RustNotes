use super::selection_frame::{ShapeTransformBox, TransformHandleKind};
use crate::model::{ConnectionSite, DrawObject, Point2D, ShapeKind};

pub const MAX_SHAPE_DIM: f32 = 10_000.0;

/// Menghitung skala proporsional bentuk dari sudut berlawanan (A1: "scale").
/// Anchor adalah sudut yang berlawanan dan tetap diam di tempatnya.
/// Menggunakan proyeksi vektor diagonal kontinu agar gerak mouse 1:1 mulus (tidak loncat/licin).
/// Hasil dijamin memiliki ukuran minimal `min_dim` (misal 4.0 pt), maksimal `MAX_SHAPE_DIM`, dan bebas NaN.
pub fn calculate_proportional_scale(
    corner: TransformHandleKind,
    cur_pos: Point2D,
    orig: ShapeTransformBox,
    min_dim: f32,
) -> (f32, f32, f32, f32) {
    let min_dim = if min_dim.is_finite() {
        min_dim.max(1.0)
    } else {
        4.0
    };
    if !cur_pos.x.is_finite()
        || !cur_pos.y.is_finite()
        || !orig.x.is_finite()
        || !orig.y.is_finite()
        || !orig.width.is_finite()
        || !orig.height.is_finite()
        || !orig.rotation.is_finite()
    {
        return (
            orig.x,
            orig.y,
            orig.width.abs().clamp(min_dim, MAX_SHAPE_DIM),
            orig.height.abs().clamp(min_dim, MAX_SHAPE_DIM),
        );
    }

    let w0 = orig.width.abs().clamp(min_dim, MAX_SHAPE_DIM);
    let h0 = orig.height.abs().clamp(min_dim, MAX_SHAPE_DIM);
    let cx0 = orig.x + orig.width * 0.5;
    let cy0 = orig.y + orig.height * 0.5;

    let cos_r = orig.rotation.cos();
    let sin_r = orig.rotation.sin();

    let to_world = |lx: f32, ly: f32| -> Point2D {
        Point2D::new(cx0 + lx * cos_r - ly * sin_r, cy0 + lx * sin_r + ly * cos_r)
    };

    // Tentukan titik jangkar (sudut berlawanan yang tidak bergerak)
    let (anchor_world, sign_x, sign_y) = match corner {
        TransformHandleKind::SouthEast => (to_world(-w0 * 0.5, -h0 * 0.5), 1.0_f32, 1.0_f32),
        TransformHandleKind::NorthWest => (to_world(w0 * 0.5, h0 * 0.5), -1.0_f32, -1.0_f32),
        TransformHandleKind::NorthEast => (to_world(-w0 * 0.5, h0 * 0.5), 1.0_f32, -1.0_f32),
        TransformHandleKind::SouthWest => (to_world(w0 * 0.5, -h0 * 0.5), -1.0_f32, 1.0_f32),
        _ => (Point2D::new(orig.x, orig.y), 1.0, 1.0),
    };

    // Vektor dari anchor ke kursor saat ini dalam koordinat lokal bentuk
    let dx = cur_pos.x - anchor_world.x;
    let dy = cur_pos.y - anchor_world.y;
    let local_x = (dx * cos_r + dy * sin_r) * sign_x;
    let local_y = (-dx * sin_r + dy * cos_r) * sign_y;

    // Proyeksi diagonal kontinu: halus dan bebas hipersensitivitas pada objek pipih
    let diag_len_sq = (w0 * w0 + h0 * h0).max(1.0);
    let min_scale = min_dim / w0.min(h0);
    let max_scale = (MAX_SHAPE_DIM / w0.max(h0)).max(min_scale);
    let scale = ((local_x * w0 + local_y * h0) / diag_len_sq).clamp(min_scale, max_scale);

    let new_w = w0 * scale;
    let new_h = h0 * scale;

    // Hitung pusat baru dari titik jangkar
    let new_cx = anchor_world.x + (sign_x * new_w * 0.5) * cos_r - (sign_y * new_h * 0.5) * sin_r;
    let new_cy = anchor_world.y + (sign_x * new_w * 0.5) * sin_r + (sign_y * new_h * 0.5) * cos_r;

    (new_cx - new_w * 0.5, new_cy - new_h * 0.5, new_w, new_h)
}

/// Menghitung resize satu sumbu (A1: "resize" handle persegi biru di tengah sisi).
/// Sisi berlawanan tetap berada di posisinya.
pub fn calculate_single_axis_resize(
    edge: TransformHandleKind,
    cur_pos: Point2D,
    orig: ShapeTransformBox,
    min_dim: f32,
) -> (f32, f32, f32, f32) {
    let min_dim = if min_dim.is_finite() {
        min_dim.max(1.0)
    } else {
        4.0
    };
    if !cur_pos.x.is_finite()
        || !cur_pos.y.is_finite()
        || !orig.x.is_finite()
        || !orig.y.is_finite()
        || !orig.width.is_finite()
        || !orig.height.is_finite()
        || !orig.rotation.is_finite()
    {
        return (
            orig.x,
            orig.y,
            orig.width.abs().clamp(min_dim, MAX_SHAPE_DIM),
            orig.height.abs().clamp(min_dim, MAX_SHAPE_DIM),
        );
    }

    let w0 = orig.width.abs().clamp(min_dim, MAX_SHAPE_DIM);
    let h0 = orig.height.abs().clamp(min_dim, MAX_SHAPE_DIM);
    let cx0 = orig.x + orig.width * 0.5;
    let cy0 = orig.y + orig.height * 0.5;

    let cos_r = orig.rotation.cos();
    let sin_r = orig.rotation.sin();

    // Proyeksikan pergeseran kursor ke sumbu lokal
    let dx = cur_pos.x - cx0;
    let dy = cur_pos.y - cy0;
    let local_x = dx * cos_r + dy * sin_r;
    let local_y = -dx * sin_r + dy * cos_r;

    let mut new_w = w0;
    let mut new_h = h0;
    let mut shift_lx = 0.0_f32;
    let mut shift_ly = 0.0_f32;

    match edge {
        TransformHandleKind::East => {
            let half_w = local_x.max(-w0 * 0.5 + min_dim);
            new_w = (half_w + w0 * 0.5).clamp(min_dim, MAX_SHAPE_DIM);
            shift_lx = (new_w - w0) * 0.5;
        }
        TransformHandleKind::West => {
            let half_w = (-local_x).max(-w0 * 0.5 + min_dim);
            new_w = (half_w + w0 * 0.5).clamp(min_dim, MAX_SHAPE_DIM);
            shift_lx = -(new_w - w0) * 0.5;
        }
        TransformHandleKind::South => {
            let half_h = local_y.max(-h0 * 0.5 + min_dim);
            new_h = (half_h + h0 * 0.5).clamp(min_dim, MAX_SHAPE_DIM);
            shift_ly = (new_h - h0) * 0.5;
        }
        TransformHandleKind::North => {
            let half_h = (-local_y).max(-h0 * 0.5 + min_dim);
            new_h = (half_h + h0 * 0.5).clamp(min_dim, MAX_SHAPE_DIM);
            shift_ly = -(new_h - h0) * 0.5;
        }
        _ => {}
    }

    let new_cx = cx0 + shift_lx * cos_r - shift_ly * sin_r;
    let new_cy = cy0 + shift_lx * sin_r + shift_ly * cos_r;

    (new_cx - new_w * 0.5, new_cy - new_h * 0.5, new_w, new_h)
}

/// Memetakan ulang `curve_points` (`ShapeKind::Curve`) mengikuti perubahan kotak batas hasil resize
/// tanpa merusak bentuk kurva relatif terhadap kotak baru.
pub fn remap_curve_points_for_resize(
    init_points: &[Point2D],
    init_box: ShapeTransformBox,
    new_x: f32,
    new_y: f32,
    new_w: f32,
    new_h: f32,
) -> Vec<Point2D> {
    if init_points.is_empty()
        || !init_box.x.is_finite()
        || !init_box.y.is_finite()
        || !init_box.width.is_finite()
        || !init_box.height.is_finite()
        || !new_x.is_finite()
        || !new_y.is_finite()
        || !new_w.is_finite()
        || !new_h.is_finite()
    {
        return init_points.to_vec();
    }
    let init_cx = init_box.x + init_box.width * 0.5;
    let init_cy = init_box.y + init_box.height * 0.5;
    let new_cx = new_x + new_w * 0.5;
    let new_cy = new_y + new_h * 0.5;
    let sx = if init_box.width.abs() > 1e-4 {
        new_w / init_box.width
    } else {
        1.0
    };
    let sy = if init_box.height.abs() > 1e-4 {
        new_h / init_box.height
    } else {
        1.0
    };
    if !sx.is_finite() || !sy.is_finite() {
        return init_points.to_vec();
    }
    init_points
        .iter()
        .map(|p| Point2D::new(new_cx + (p.x - init_cx) * sx, new_cy + (p.y - init_cy) * sy))
        .collect()
}

/// Menghitung rotasi baru dari drag handle rotasi, dengan opsi snapping 15° (Shift).
pub fn calculate_rotation_angle(cx: f32, cy: f32, cur_pos: Point2D, snap_15_deg: bool) -> f32 {
    let dx = cur_pos.x - cx;
    let dy = cur_pos.y - cy;
    // Tangkai rotasi secara default berada di atas (vektor (0, -1), angle = -PI/2)
    let raw_angle = dy.atan2(dx) + std::f32::consts::FRAC_PI_2;
    let norm_angle = raw_angle.rem_euclid(std::f32::consts::TAU);

    if snap_15_deg {
        let step = std::f32::consts::TAU / 24.0; // 15 derajat
        (norm_angle / step).round() * step
    } else {
        norm_angle
    }
}

/// Mengubah jenis bentuk (Task 5.3) dengan mempertahankan posisi bounding box,
/// rotasi, gaya garis & isi, label teks, dan relasi connector.
pub fn change_shape_kind(shape: &mut DrawObject, new_kind: ShapeKind, default_corner_radius: f32) {
    if let DrawObject::Shape {
        shape_type,
        corner_radius,
        width,
        height,
        ..
    } = shape
    {
        *shape_type = new_kind;
        if new_kind == ShapeKind::Rectangle && default_corner_radius > 0.0 {
            *corner_radius = default_corner_radius;
        } else if new_kind == ShapeKind::Rectangle && *corner_radius > 0.0 {
            // Biarkan corner radius yang ada jika sudah diset
        } else {
            *corner_radius = 0.0;
        }
        // Minimal dimensi terjaga
        if *width < 4.0 {
            *width = 4.0;
        }
        if *height < 4.0 {
            *height = 4.0;
        }
    }
}

/// Menghitung area aman di dalam bentuk (safe inset) untuk tata letak teks label (Task 6.2).
/// Memperhitungkan jenis bentuk (elips, belah ketupat, segitiga, rounded rect).
pub fn calculate_shape_text_bounds(
    shape_kind: ShapeKind,
    width: f32,
    height: f32,
    corner_radius: f32,
    stroke_width: f32,
) -> (f32, f32) {
    let abs_w = width.abs();
    let abs_h = height.abs();
    let pad = stroke_width * 0.5 + 4.0;

    match shape_kind {
        ShapeKind::Rectangle => {
            if corner_radius > 0.0 {
                let r_cut = corner_radius.min(abs_w.min(abs_h) * 0.5) * 0.2929;
                let sw = (abs_w - 2.0 * (pad + r_cut)).max(10.0);
                let sh = (abs_h - 2.0 * (pad + r_cut)).max(10.0);
                (sw, sh)
            } else {
                let sw = (abs_w - 2.0 * pad).max(10.0);
                let sh = (abs_h - 2.0 * pad).max(10.0);
                (sw, sh)
            }
        }
        ShapeKind::Ellipse => {
            let sw = (abs_w * std::f32::consts::FRAC_1_SQRT_2 - 2.0 * pad).max(10.0);
            let sh = (abs_h * std::f32::consts::FRAC_1_SQRT_2 - 2.0 * pad).max(10.0);
            (sw, sh)
        }
        ShapeKind::Diamond => {
            let sw = (abs_w * 0.5 - 2.0 * pad).max(10.0);
            let sh = (abs_h * 0.5 - 2.0 * pad).max(10.0);
            (sw, sh)
        }
        ShapeKind::Triangle | ShapeKind::RightTriangle | ShapeKind::ScaleneTriangle { .. } => {
            let sw = (abs_w * 0.55 - 2.0 * pad).max(10.0);
            let sh = (abs_h * 0.45 - 2.0 * pad).max(10.0);
            (sw, sh)
        }
        ShapeKind::Parallelogram => {
            let sw = (abs_w * 0.65 - 2.0 * pad).max(10.0);
            let sh = (abs_h * 0.85 - 2.0 * pad).max(10.0);
            (sw, sh)
        }
        ShapeKind::Line | ShapeKind::Curve => (abs_w.max(60.0), abs_h.clamp(20.0, 40.0)),
    }
}

/// Menghitung ukuran font otomatis (Auto-Fit) agar teks tetap berada di dalam bentuk (Task 6.2).
/// Font diperkecil secara proporsional sampai batas minimum `min_font_size` (misal 8.0 pt).
pub fn calculate_auto_fit_font_size(
    base_font_size: f32,
    text: &str,
    safe_width: f32,
    safe_height: f32,
    min_font_size: f32,
) -> f32 {
    let clean = text.trim();
    if clean.is_empty() {
        return base_font_size;
    }
    let lines: Vec<&str> = clean.lines().collect();
    let num_lines = lines.len().max(1) as f32;
    let max_line_chars = lines
        .iter()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(1)
        .max(1) as f32;

    let font_from_w = safe_width / (max_line_chars * 0.55);
    let font_from_h = safe_height / (num_lines * 1.35);

    let ideal_font = font_from_w.min(font_from_h);
    ideal_font.min(base_font_size).max(min_font_size)
}

/// Menghitung posisi dan dimensi bentuk baru serta titik sambung berlawanan untuk Quick Diagramming (Task 9.2, 9.5).
///
/// Menghitung kotak baru di arah `site` dengan jarak `gap`, memeriksa apakah tumpang tindih dengan
/// bentuk lain di `all_objects`, menggeser jika diperlukan (hingga `max_attempts`),
/// dan memastikan tidak keluar dari batas halaman kertas (`page_width`, `page_height`).
pub fn next_shape_rect(
    source_rect: (f32, f32, f32, f32),
    site: ConnectionSite,
    gap: f32,
    all_objects: &[DrawObject],
    page_size: (f32, f32),
) -> (f32, f32, f32, f32, ConnectionSite) {
    let (source_x, source_y, width, height) = source_rect;
    let (page_width, page_height) = page_size;
    let w = width.abs();
    let h = height.abs();
    let margin = 16.0_f32;
    let actual_gap = gap.max(20.0);

    let (opposite_site, dir_vec) = match site {
        ConnectionSite::Top => (ConnectionSite::Bottom, Point2D::new(0.0, -1.0)),
        ConnectionSite::Right | ConnectionSite::Auto => {
            (ConnectionSite::Left, Point2D::new(1.0, 0.0))
        }
        ConnectionSite::Bottom => (ConnectionSite::Top, Point2D::new(0.0, 1.0)),
        ConnectionSite::Left => (ConnectionSite::Right, Point2D::new(-1.0, 0.0)),
    };

    let step_x = if dir_vec.x > 0.0 {
        w + actual_gap
    } else if dir_vec.x < 0.0 {
        -(w + actual_gap)
    } else {
        0.0
    };

    let step_y = if dir_vec.y > 0.0 {
        h + actual_gap
    } else if dir_vec.y < 0.0 {
        -(h + actual_gap)
    } else {
        0.0
    };

    let overlaps = |cx: f32, cy: f32| -> bool {
        for obj in all_objects {
            if let DrawObject::Shape {
                x: ox,
                y: oy,
                width: ow,
                height: oh,
                ..
            } = obj
            {
                let o_min_x = if *ow >= 0.0 { *ox } else { *ox + *ow };
                let o_min_y = if *oh >= 0.0 { *oy } else { *oy + *oh };
                let o_w = ow.abs();
                let o_h = oh.abs();

                let has_overlap = cx < o_min_x + o_w + 4.0
                    && cx + w + 4.0 > o_min_x
                    && cy < o_min_y + o_h + 4.0
                    && cy + h + 4.0 > o_min_y;

                if has_overlap {
                    return true;
                }
            }
        }
        false
    };

    let mut chosen_x = source_x + step_x;
    let mut chosen_y = source_y + step_y;
    let mut found = false;

    for attempt in 0..5 {
        let test_x = source_x + step_x + (attempt as f32) * step_x * 0.5;
        let test_y = source_y + step_y + (attempt as f32) * step_y * 0.5;

        let in_bounds = test_x >= margin
            && test_x + w <= page_width - margin
            && test_y >= margin
            && test_y + h <= page_height - margin;

        if in_bounds && !overlaps(test_x, test_y) {
            chosen_x = test_x;
            chosen_y = test_y;
            found = true;
            break;
        }
    }

    if !found {
        chosen_x = chosen_x.clamp(margin, (page_width - w - margin).max(margin));
        chosen_y = chosen_y.clamp(margin, (page_height - h - margin).max(margin));
    }

    (chosen_x, chosen_y, w, h, opposite_site)
}
