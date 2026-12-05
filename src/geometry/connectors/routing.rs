use super::anchors::{Direction, shape_connection_point};
use super::hit_test::hit_test_rotated_shape;
use crate::model::{DrawObject, Point2D};

/// Jalur garis lurus sederhana dari start ke end.
pub fn route_straight(start: Point2D, end: Point2D) -> Vec<Point2D> {
    vec![start, end]
}

/// Manhattan (Orthogonal) routing dengan clearance dari bentuk.
///
/// Seluruh segmen dijamin sejajar sumbu X atau Y (tidak ada garis miring diagonal).
/// Clearance stub memastikan jalur keluar tegak lurus dari tepi bentuk sebelum berbelok.
pub fn route_orthogonal(
    start: Point2D,
    start_dir: Direction,
    end: Point2D,
    end_dir: Direction,
    clearance: f32,
) -> Vec<Point2D> {
    let base_cl = clearance.max(12.0);
    let effective_cl =
        if start_dir == Direction::Right && end_dir == Direction::Left && end.x > start.x {
            ((end.x - start.x) * 0.4).clamp(4.0, base_cl)
        } else if start_dir == Direction::Left && end_dir == Direction::Right && start.x > end.x {
            ((start.x - end.x) * 0.4).clamp(4.0, base_cl)
        } else if start_dir == Direction::Down && end_dir == Direction::Up && end.y > start.y {
            ((end.y - start.y) * 0.4).clamp(4.0, base_cl)
        } else if start_dir == Direction::Up && end_dir == Direction::Down && start.y > end.y {
            ((start.y - end.y) * 0.4).clamp(4.0, base_cl)
        } else {
            base_cl
        };
    let p_start_stub = start + start_dir.to_vector() * effective_cl;
    let p_end_stub = end + end_dir.to_vector() * effective_cl;

    let mut path = vec![start, p_start_stub];

    // Hubungkan p_start_stub ke p_end_stub ortogonal
    if start_dir.is_horizontal() && end_dir.is_horizontal() {
        if (start_dir == Direction::Right && p_start_stub.x <= p_end_stub.x)
            || (start_dir == Direction::Left && p_start_stub.x >= p_end_stub.x)
        {
            let mid_x = (p_start_stub.x + p_end_stub.x) * 0.5;
            path.push(Point2D::new(mid_x, p_start_stub.y));
            path.push(Point2D::new(mid_x, p_end_stub.y));
        } else {
            let mid_y = (p_start_stub.y + p_end_stub.y) * 0.5;
            path.push(Point2D::new(p_start_stub.x, mid_y));
            path.push(Point2D::new(p_end_stub.x, mid_y));
        }
    } else if start_dir.is_vertical() && end_dir.is_vertical() {
        if (start_dir == Direction::Down && p_start_stub.y <= p_end_stub.y)
            || (start_dir == Direction::Up && p_start_stub.y >= p_end_stub.y)
        {
            let mid_y = (p_start_stub.y + p_end_stub.y) * 0.5;
            path.push(Point2D::new(p_start_stub.x, mid_y));
            path.push(Point2D::new(p_end_stub.x, mid_y));
        } else {
            let mid_x = (p_start_stub.x + p_end_stub.x) * 0.5;
            path.push(Point2D::new(mid_x, p_start_stub.y));
            path.push(Point2D::new(mid_x, p_end_stub.y));
        }
    } else if start_dir.is_horizontal() {
        // Start horizontal, End vertical
        path.push(Point2D::new(p_end_stub.x, p_start_stub.y));
    } else {
        // Start vertical, End horizontal
        path.push(Point2D::new(p_start_stub.x, p_end_stub.y));
    }

    path.push(p_end_stub);
    path.push(end);

    clean_collinear_points(&path)
}

/// Menghapus titik-titik redundant yang berada pada satu garis lurus yang sama.
pub fn clean_collinear_points(points: &[Point2D]) -> Vec<Point2D> {
    if points.len() <= 2 {
        return points.to_vec();
    }
    let mut cleaned = Vec::with_capacity(points.len());
    cleaned.push(points[0]);

    for i in 1..points.len() - 1 {
        let p_prev = cleaned[cleaned.len() - 1];
        let p_curr = points[i];
        let p_next = points[i + 1];

        // Jika jarak sangat dekat, lewati
        if p_curr.dist_sq(p_prev) < 1e-4 {
            continue;
        }

        // Cek kolinearitas horizontal atau vertikal
        let is_collinear_h =
            (p_prev.y - p_curr.y).abs() < 1e-4 && (p_curr.y - p_next.y).abs() < 1e-4;
        let is_collinear_v =
            (p_prev.x - p_curr.x).abs() < 1e-4 && (p_curr.x - p_next.x).abs() < 1e-4;

        if !is_collinear_h && !is_collinear_v {
            cleaned.push(p_curr);
        }
    }

    cleaned.push(points[points.len() - 1]);
    cleaned
}

/// Menghitung titik kontrol kurva Bézier halus untuk connector melengkung.
/// Mengembalikan 4 titik: `[start, c1, c2, end]`.
pub fn route_curved(
    start: Point2D,
    start_dir: Direction,
    end: Point2D,
    end_dir: Direction,
) -> [Point2D; 4] {
    let d = (start.dist(end) * 0.45).clamp(12.0, 300.0);
    let c1 = start + start_dir.to_vector() * d;
    let c2 = end + end_dir.to_vector() * d;
    [start, c1, c2, end]
}

/// Menghitung kurva Catmull-Rom spline yang melewati seluruh titik waypoints secara mulus (Task 8.4).
pub fn catmull_rom_spline(points: &[Point2D], samples_per_segment: usize) -> Vec<Point2D> {
    if points.len() <= 1 {
        return points.to_vec();
    }
    if points.len() == 2 {
        let p0 = points[0];
        let p1 = points[1];
        let samples = samples_per_segment.max(4);
        let mut res = Vec::with_capacity(samples + 1);
        for s in 0..=samples {
            let t = s as f32 / samples as f32;
            res.push(Point2D::new(
                p0.x + (p1.x - p0.x) * t,
                p0.y + (p1.y - p0.y) * t,
            ));
        }
        return res;
    }

    let n = points.len();
    let mut spline = Vec::new();

    for i in 0..n - 1 {
        let p0 = if i == 0 {
            points[0] - (points[1] - points[0])
        } else {
            points[i - 1]
        };
        let p1 = points[i];
        let p2 = points[i + 1];
        let p3 = if i + 2 < n {
            points[i + 2]
        } else {
            points[n - 1] + (points[n - 1] - points[n - 2])
        };

        // Tangent Catmull-Rom
        let t1 = (p2 - p0) * 0.5;
        let t2 = (p3 - p1) * 0.5;

        // Cubic Bézier control points
        let b0 = p1;
        let b1 = p1 + t1 * (1.0 / 3.0);
        let b2 = p2 - t2 * (1.0 / 3.0);
        let b3 = p2;

        let sampled =
            crate::geometry::sample_cubic_bezier(b0, b1, b2, b3, samples_per_segment.max(4));
        if i > 0 && !spline.is_empty() {
            spline.extend_from_slice(&sampled[1..]);
        } else {
            spline.extend_from_slice(&sampled);
        }
    }

    spline
}

/// Menghitung jalur orthogonal yang melewati titik-titik kontrol manual dengan tetap menjaga
/// setiap segmen tegak lurus horizontal atau vertikal (Task 8.4).
pub fn route_orthogonal_through_points(
    start: Point2D,
    start_dir: Direction,
    end: Point2D,
    end_dir: Direction,
    control_points: &[Point2D],
) -> Vec<Point2D> {
    if control_points.is_empty() {
        return route_orthogonal(start, start_dir, end, end_dir, 16.0);
    }

    let mut waypoints = Vec::with_capacity(control_points.len() + 2);
    waypoints.push(start);
    waypoints.extend_from_slice(control_points);
    waypoints.push(end);

    let mut path = Vec::new();
    path.push(waypoints[0]);

    let mut current_dir = start_dir;

    for i in 0..waypoints.len() - 1 {
        let p_curr = path[path.len() - 1];
        let p_target = waypoints[i + 1];

        let dx = (p_target.x - p_curr.x).abs();
        let dy = (p_target.y - p_curr.y).abs();

        if dx < 1.0 && dy < 1.0 {
            continue;
        }

        if dx < 1.0 {
            path.push(Point2D::new(p_curr.x, p_target.y));
            current_dir = if p_target.y >= p_curr.y {
                Direction::Down
            } else {
                Direction::Up
            };
        } else if dy < 1.0 {
            path.push(Point2D::new(p_target.x, p_curr.y));
            current_dir = if p_target.x >= p_curr.x {
                Direction::Right
            } else {
                Direction::Left
            };
        } else if current_dir.is_horizontal() {
            path.push(Point2D::new(p_target.x, p_curr.y));
            path.push(p_target);
            current_dir = if p_target.y >= p_curr.y {
                Direction::Down
            } else {
                Direction::Up
            };
        } else {
            path.push(Point2D::new(p_curr.x, p_target.y));
            path.push(p_target);
            current_dir = if p_target.x >= p_curr.x {
                Direction::Right
            } else {
                Direction::Left
            };
        }
    }

    clean_collinear_points(&path)
}

/// Menambahkan titik kontrol baru pada segmen terdekat dari connector (Task 8.2).
/// Mengembalikan indeks posisi baru di dalam `control_points`.
pub fn insert_control_point_at(
    control_points: &mut Vec<Point2D>,
    start: Point2D,
    end: Point2D,
    new_pt: Point2D,
) -> usize {
    let mut pts = Vec::with_capacity(control_points.len() + 2);
    pts.push(start);
    pts.extend_from_slice(control_points);
    pts.push(end);

    let mut best_seg = 0;
    let mut best_dist = f32::MAX;

    for i in 0..pts.len() - 1 {
        let a = pts[i];
        let b = pts[i + 1];
        let ab = b - a;
        let len_sq = ab.dist_sq(Point2D::new(0.0, 0.0));
        let dist = if len_sq < 1e-6 {
            new_pt.dist(a)
        } else {
            let t = (((new_pt.x - a.x) * ab.x + (new_pt.y - a.y) * ab.y) / len_sq).clamp(0.0, 1.0);
            let proj = Point2D::new(a.x + ab.x * t, a.y + ab.y * t);
            new_pt.dist(proj)
        };
        if dist < best_dist {
            best_dist = dist;
            best_seg = i;
        }
    }

    let insert_idx = best_seg.min(control_points.len());
    control_points.insert(insert_idx, new_pt);
    insert_idx
}

/// Menghapus titik kontrol yang hampir segaris lurus dengan tetangganya (Task 8.3).
pub fn prune_collinear_control_points(
    control_points: &mut Vec<Point2D>,
    start: Point2D,
    end: Point2D,
    tolerance: f32,
) -> bool {
    if control_points.is_empty() {
        return false;
    }
    let tol = tolerance.max(4.0);
    let mut changed = false;
    let mut i = 0;
    while i < control_points.len() {
        let prev = if i == 0 { start } else { control_points[i - 1] };
        let next = if i + 1 == control_points.len() {
            end
        } else {
            control_points[i + 1]
        };
        let curr = control_points[i];

        let ab = next - prev;
        let len_sq = ab.dist_sq(Point2D::new(0.0, 0.0));
        let dist = if len_sq < 1e-6 {
            curr.dist(prev)
        } else {
            let t =
                (((curr.x - prev.x) * ab.x + (curr.y - prev.y) * ab.y) / len_sq).clamp(0.0, 1.0);
            let proj = Point2D::new(prev.x + ab.x * t, prev.y + ab.y * t);
            curr.dist(proj)
        };

        if dist <= tol {
            control_points.remove(i);
            changed = true;
        } else {
            i += 1;
        }
    }
    changed
}

/// Memeriksa dan membuang titik kontrol yang berada di dalam bentuk terhubung saat bentuk bergerak (Task 8.5).
pub fn prune_invalid_connector_control_points(
    connector: &mut DrawObject,
    all_objects: &[DrawObject],
) -> bool {
    prune_invalid_connector_control_points_in_slices(connector, &[all_objects])
}

/// Memeriksa dan membuang titik kontrol yang berada di dalam bentuk terhubung untuk seluruh konektor
/// pada irisan objek tanpa menyalin (`clone`) objek bentuk apa pun.
pub fn prune_all_invalid_connector_control_points(objects: &mut [DrawObject]) -> bool {
    let mut changed = false;
    for i in 0..objects.len() {
        if !matches!(
            &objects[i],
            DrawObject::Connector {
                control_points, ..
            } if !control_points.is_empty()
        ) {
            continue;
        }
        let (left, mid_right) = objects.split_at_mut(i);
        let (curr_slice, right) = mid_right.split_at_mut(1);
        if prune_invalid_connector_control_points_in_slices(&mut curr_slice[0], &[left, right]) {
            changed = true;
        }
    }
    changed
}

fn prune_invalid_connector_control_points_in_slices(
    connector: &mut DrawObject,
    object_slices: &[&[DrawObject]],
) -> bool {
    let DrawObject::Connector {
        start,
        end,
        control_points,
        ..
    } = connector
    else {
        return false;
    };
    if control_points.is_empty() {
        return false;
    }

    let find_shape = |shape_id: &str| {
        object_slices
            .iter()
            .find_map(|slice| slice.iter().find(|o| o.id() == shape_id))
    };

    let start_shape = match start {
        crate::model::ConnectorEnd::Attached { shape_id, .. } => find_shape(shape_id),
        crate::model::ConnectorEnd::Free { .. } => None,
    };
    let end_shape = match end {
        crate::model::ConnectorEnd::Attached { shape_id, .. } => find_shape(shape_id),
        crate::model::ConnectorEnd::Free { .. } => None,
    };
    if start_shape.is_none() && end_shape.is_none() {
        return false;
    }

    let initial_len = control_points.len();
    control_points.retain(|cp| {
        !start_shape.is_some_and(|shape| hit_test_rotated_shape(*cp, shape, 0.0))
            && !end_shape.is_some_and(|shape| hit_test_rotated_shape(*cp, shape, 0.0))
    });

    initial_len != control_points.len()
}

/// Menghitung koordinat titik awal dan titik akhir serta arah normal connector
/// berdasarkan daftar seluruh objek pada halaman (Task 7.1).
pub fn resolve_connector_endpoints(
    start: &crate::model::ConnectorEnd,
    end: &crate::model::ConnectorEnd,
    all_objects: &[DrawObject],
) -> ((Point2D, Direction), (Point2D, Direction)) {
    let maybe_end_pt = match end {
        crate::model::ConnectorEnd::Free { x, y } => Some(Point2D::new(*x, *y)),
        crate::model::ConnectorEnd::Attached { shape_id, site } => all_objects
            .iter()
            .find(|o| o.id() == shape_id)
            .map(|s| shape_connection_point(s, *site, None).0),
    };

    let (start_pt, start_dir) = match start {
        crate::model::ConnectorEnd::Attached { shape_id, site } => {
            if let Some(shape) = all_objects.iter().find(|o| o.id() == shape_id) {
                shape_connection_point(shape, *site, maybe_end_pt)
            } else if let Some(e_pt) = maybe_end_pt {
                (Point2D::new(e_pt.x - 80.0, e_pt.y), Direction::Right)
            } else {
                (Point2D::new(100.0, 100.0), Direction::Right)
            }
        }
        crate::model::ConnectorEnd::Free { x, y } => (Point2D::new(*x, *y), Direction::Right),
    };

    let (end_pt, end_dir) = match end {
        crate::model::ConnectorEnd::Attached { shape_id, site } => {
            if let Some(shape) = all_objects.iter().find(|o| o.id() == shape_id) {
                shape_connection_point(shape, *site, Some(start_pt))
            } else {
                (Point2D::new(start_pt.x + 80.0, start_pt.y), Direction::Left)
            }
        }
        crate::model::ConnectorEnd::Free { x, y } => (Point2D::new(*x, *y), Direction::Left),
    };

    ((start_pt, start_dir), (end_pt, end_dir))
}

/// Menghitung seluruh titik jalur (polyline) connector dari start hingga end (Task 7.1, 7.4, 8.4).
pub fn calculate_connector_path(
    start_pt: Point2D,
    start_dir: Direction,
    end_pt: Point2D,
    end_dir: Direction,
    route: crate::model::ConnectorRoute,
    control_points: &[Point2D],
) -> Vec<Point2D> {
    if !control_points.is_empty() {
        match route {
            crate::model::ConnectorRoute::Straight => {
                let mut full = Vec::with_capacity(control_points.len() + 2);
                full.push(start_pt);
                full.extend_from_slice(control_points);
                full.push(end_pt);
                clean_collinear_points(&full)
            }
            crate::model::ConnectorRoute::Orthogonal => route_orthogonal_through_points(
                start_pt,
                start_dir,
                end_pt,
                end_dir,
                control_points,
            ),
            crate::model::ConnectorRoute::Curved => {
                let mut full = Vec::with_capacity(control_points.len() + 2);
                full.push(start_pt);
                full.extend_from_slice(control_points);
                full.push(end_pt);
                catmull_rom_spline(&full, 16)
            }
        }
    } else {
        match route {
            crate::model::ConnectorRoute::Straight => route_straight(start_pt, end_pt),
            crate::model::ConnectorRoute::Orthogonal => {
                route_orthogonal(start_pt, start_dir, end_pt, end_dir, 16.0)
            }
            crate::model::ConnectorRoute::Curved => {
                let ctrl = route_curved(start_pt, start_dir, end_pt, end_dir);
                crate::geometry::sample_cubic_bezier(ctrl[0], ctrl[1], ctrl[2], ctrl[3], 24)
            }
        }
    }
}
