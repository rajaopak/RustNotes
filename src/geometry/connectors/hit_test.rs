use crate::model::{DrawObject, Point2D};

/// Menguji apakah titik `p` mendekati titik tengah salah satu segmen jalur connector
/// untuk menambahkan tikungan baru (Task 8.2).
pub fn hit_test_connector_midpoint(
    p: Point2D,
    poly: &[Point2D],
    tolerance: f32,
) -> Option<(usize, Point2D)> {
    if poly.len() < 2 {
        return None;
    }
    let handle_radius = (tolerance + 4.0).max(7.0);
    for i in 0..poly.len() - 1 {
        let mid = (poly[i] + poly[i + 1]) * 0.5;
        if p.dist(mid) <= handle_radius {
            return Some((i, mid));
        }
    }
    None
}

/// Mengembalikan dimensi standar `(arrow_len, arrow_width)` dalam satuan koordinat halaman (pt)
/// berdasarkan ketebalan garis konektor agar tampilan Canvas, Hit-Test, SVG, PNG, dan PDF konsisten.
pub fn connector_arrowhead_dimensions(stroke_width: f32) -> (f32, f32) {
    let sw = stroke_width.max(0.5);
    let arrow_len = (sw * 4.5).clamp(7.5, 22.0);
    let arrow_width = (arrow_len * 0.72).clamp(5.5, 16.0);
    (arrow_len, arrow_width)
}

/// Menghasilkan 3 titik poligon panah simetris `[tip, left_wing, right_wing]`
/// berdasarkan arah datang garis ke titik tujuan.
pub fn arrowhead_geometry(
    tip: Point2D,
    incoming_dir: Point2D,
    arrow_len: f32,
    arrow_width: f32,
) -> [Point2D; 3] {
    let d = incoming_dir.normalized().unwrap_or(Point2D::new(1.0, 0.0));
    let perp = Point2D::new(-d.y, d.x);
    let base = tip - d * arrow_len;
    let left = base + perp * (arrow_width * 0.5);
    let right = base - perp * (arrow_width * 0.5);
    [tip, left, right]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectorHitTarget {
    StartHandle,
    EndHandle,
    ControlPoint(usize),
    LineSegment(usize),
}

/// Hit-testing rinci pada elemen connector untuk manipulasi interaktif.
pub fn hit_test_connector_details(
    p: Point2D,
    points: &[Point2D],
    tolerance: f32,
) -> Option<ConnectorHitTarget> {
    if points.is_empty() {
        return None;
    }

    let handle_radius = (tolerance + 5.0).max(8.0);
    let line_tol = (tolerance + 2.0).max(4.0);

    // 1. Cek start handle
    if p.dist(points[0]) <= handle_radius {
        return Some(ConnectorHitTarget::StartHandle);
    }

    // 2. Cek end handle
    let last_idx = points.len() - 1;
    if p.dist(points[last_idx]) <= handle_radius {
        return Some(ConnectorHitTarget::EndHandle);
    }

    // 3. Cek intermediate control points (tikungan)
    for (i, &cp) in points.iter().enumerate().take(last_idx).skip(1) {
        if p.dist(cp) <= handle_radius {
            return Some(ConnectorHitTarget::ControlPoint(i));
        }
    }

    // 4. Cek segmen garis
    for i in 0..points.len() - 1 {
        let a = points[i];
        let b = points[i + 1];
        let ab = b - a;
        let len_sq = ab.dist_sq(Point2D::new(0.0, 0.0));
        let dist = if len_sq < 1e-6 {
            p.dist(a)
        } else {
            let t = (((p.x - a.x) * ab.x + (p.y - a.y) * ab.y) / len_sq).clamp(0.0, 1.0);
            let proj = Point2D::new(a.x + ab.x * t, a.y + ab.y * t);
            p.dist(proj)
        };

        if dist <= line_tol {
            return Some(ConnectorHitTarget::LineSegment(i));
        }
    }

    None
}

/// Hit-testing akurat pada bentuk berotasi:
/// Mentransformasi titik uji `p` ke sistem koordinat lokal bentuk (invers rotasi),
/// lalu menguji apakah titik tersebut berada di dalam batas bentuk.
pub fn hit_test_rotated_shape(p: Point2D, shape: &DrawObject, tolerance: f32) -> bool {
    let (x, y, width, height, rotation) = match shape {
        DrawObject::Shape {
            x,
            y,
            width,
            height,
            rotation,
            ..
        } => (*x, *y, *width, *height, *rotation),
        _ => return false,
    };

    let min_x = if width >= 0.0 { x } else { x + width };
    let min_y = if height >= 0.0 { y } else { y + height };
    let abs_w = width.abs();
    let abs_h = height.abs();
    let center = Point2D::new(min_x + abs_w * 0.5, min_y + abs_h * 0.5);

    // Invers rotasi titik uji mengelilingi center
    let local_p = p.rotate_around(center, -rotation);

    let tol = tolerance.max(0.0);
    local_p.x >= min_x - tol
        && local_p.x <= min_x + abs_w + tol
        && local_p.y >= min_y - tol
        && local_p.y <= min_y + abs_h + tol
}
