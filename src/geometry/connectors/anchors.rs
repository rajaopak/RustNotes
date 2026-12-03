use super::routing::{calculate_connector_path, resolve_connector_endpoints};
use crate::model::{ConnectionSite, DrawObject, Point2D, ShapeKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    pub const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Right,
        Direction::Down,
        Direction::Left,
    ];

    pub fn to_vector(self) -> Point2D {
        match self {
            Self::Up => Point2D::new(0.0, -1.0),
            Self::Right => Point2D::new(1.0, 0.0),
            Self::Down => Point2D::new(0.0, 1.0),
            Self::Left => Point2D::new(-1.0, 0.0),
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Right => Self::Left,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
        }
    }

    pub fn is_horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    pub fn is_vertical(self) -> bool {
        matches!(self, Self::Up | Self::Down)
    }

    pub fn from_vector(v: Point2D) -> Self {
        if v.x.abs() > v.y.abs() {
            if v.x >= 0.0 { Self::Right } else { Self::Left }
        } else if v.y >= 0.0 {
            Self::Down
        } else {
            Self::Up
        }
    }
}

/// Menghitung titik sambung (anchor point) dan arah normal keluar dari bentuk yang mungkin berotasi.
///
/// Jika `site == ConnectionSite::Auto`, fungsi ini akan memilih sisi (`Top`, `Right`, `Bottom`, `Left`)
/// yang memiliki jarak terdekat dengan `target_hint` (A8).
pub fn shape_connection_point(
    shape: &DrawObject,
    site: ConnectionSite,
    target_hint: Option<Point2D>,
) -> (Point2D, Direction) {
    let (x, y, width, height, rotation, shape_type) = match shape {
        DrawObject::Shape {
            x,
            y,
            width,
            height,
            rotation,
            shape_type,
            ..
        } => (*x, *y, *width, *height, *rotation, *shape_type),
        _ => return (Point2D::new(0.0, 0.0), Direction::Right),
    };

    let min_x = if width >= 0.0 { x } else { x + width };
    let min_y = if height >= 0.0 { y } else { y + height };
    let abs_w = width.abs();
    let abs_h = height.abs();
    let max_x = min_x + abs_w;
    let max_y = min_y + abs_h;
    let center = Point2D::new(min_x + abs_w * 0.5, min_y + abs_h * 0.5);

    let get_site_local = |s: ConnectionSite| -> (Point2D, Direction) {
        match shape_type {
            ShapeKind::Line => {
                let start_pt = Point2D::new(x, y);
                let end_pt = Point2D::new(x + width, y + height);
                let mid_pt =
                    Point2D::new((start_pt.x + end_pt.x) * 0.5, (start_pt.y + end_pt.y) * 0.5);
                match s {
                    ConnectionSite::Top | ConnectionSite::Left => (start_pt, Direction::Left),
                    ConnectionSite::Bottom | ConnectionSite::Right => (end_pt, Direction::Right),
                    ConnectionSite::Auto => (mid_pt, Direction::Right),
                }
            }
            ShapeKind::Diamond => match s {
                ConnectionSite::Top => (Point2D::new(center.x, min_y), Direction::Up),
                ConnectionSite::Right => (Point2D::new(max_x, center.y), Direction::Right),
                ConnectionSite::Bottom => (Point2D::new(center.x, max_y), Direction::Down),
                ConnectionSite::Left => (Point2D::new(min_x, center.y), Direction::Left),
                ConnectionSite::Auto => (Point2D::new(max_x, center.y), Direction::Right),
            },
            ShapeKind::Triangle => match s {
                ConnectionSite::Top => (Point2D::new(center.x, min_y), Direction::Up),
                ConnectionSite::Right => (
                    Point2D::new((center.x + max_x) * 0.5, (min_y + max_y) * 0.5),
                    Direction::Right,
                ),
                ConnectionSite::Bottom => (Point2D::new(center.x, max_y), Direction::Down),
                ConnectionSite::Left => (
                    Point2D::new((min_x + center.x) * 0.5, (min_y + max_y) * 0.5),
                    Direction::Left,
                ),
                ConnectionSite::Auto => (Point2D::new(center.x, min_y), Direction::Up),
            },
            _ => match s {
                ConnectionSite::Top => (Point2D::new(center.x, min_y), Direction::Up),
                ConnectionSite::Right => (Point2D::new(max_x, center.y), Direction::Right),
                ConnectionSite::Bottom => (Point2D::new(center.x, max_y), Direction::Down),
                ConnectionSite::Left => (Point2D::new(min_x, center.y), Direction::Left),
                ConnectionSite::Auto => (Point2D::new(max_x, center.y), Direction::Right),
            },
        }
    };

    let rotate_anchor = |(pt, dir): (Point2D, Direction)| -> (Point2D, Direction) {
        if rotation.abs() <= 1e-5 {
            (pt, dir)
        } else {
            let rot_pt = pt.rotate_around(center, rotation);
            let raw_dir_vec = dir
                .to_vector()
                .rotate_around(Point2D::new(0.0, 0.0), rotation);
            (rot_pt, Direction::from_vector(raw_dir_vec))
        }
    };

    if site == ConnectionSite::Auto {
        let candidates = [
            rotate_anchor(get_site_local(ConnectionSite::Top)),
            rotate_anchor(get_site_local(ConnectionSite::Right)),
            rotate_anchor(get_site_local(ConnectionSite::Bottom)),
            rotate_anchor(get_site_local(ConnectionSite::Left)),
        ];

        if let Some(target) = target_hint {
            let mut best = candidates[0];
            let mut best_dist = candidates[0].0.dist_sq(target);
            for candidate in candidates.iter().skip(1) {
                let d = candidate.0.dist_sq(target);
                if d < best_dist {
                    best_dist = d;
                    best = *candidate;
                }
            }
            best
        } else {
            candidates[1] // Default Right
        }
    } else {
        rotate_anchor(get_site_local(site))
    }
}

/// Mencari kandidat titik sambung terdekat dari seluruh bentuk di halaman dalam radius `snap_radius` (Task 7.1).
/// Mengembalikan `(shape_id, ConnectionSite, visual_snap_point)`.
pub fn find_connector_snap_site(
    objects: &[DrawObject],
    p: Point2D,
    snap_radius: f32,
    exclude_shape_id: Option<&str>,
) -> Option<(String, ConnectionSite, Point2D)> {
    let mut best: Option<(String, ConnectionSite, Point2D, f32)> = None;
    for obj in objects {
        if let DrawObject::Shape { id, .. } = obj {
            if exclude_shape_id == Some(id) {
                continue;
            }
            for &site in &[
                ConnectionSite::Top,
                ConnectionSite::Right,
                ConnectionSite::Bottom,
                ConnectionSite::Left,
            ] {
                let (anchor, _) = shape_connection_point(obj, site, None);
                let d = p.dist(anchor);
                if d <= snap_radius {
                    let is_better = best.as_ref().is_none_or(|b| d < b.3);
                    if is_better {
                        best = Some((id.clone(), site, anchor, d));
                    }
                }
            }
        }
    }
    best.map(|(id, site, anchor, _)| (id, site, anchor))
}

/// Melepaskan connector yang terikat pada bentuk yang dihapus,
/// mengubah Attached menjadi Free di koordinat terakhir titik sambung (Task 7.5, Asumsi A5).
pub fn detach_connectors_from_shapes(objects: &mut [DrawObject], deleted_shape_ids: &[String]) {
    if deleted_shape_ids.is_empty() {
        return;
    }
    let mut resolved_positions: std::collections::HashMap<(String, ConnectionSite), Point2D> =
        std::collections::HashMap::new();
    for obj in objects.iter() {
        if let DrawObject::Shape { id, .. } = obj
            && deleted_shape_ids.contains(id)
        {
            for &site in &[
                ConnectionSite::Top,
                ConnectionSite::Right,
                ConnectionSite::Bottom,
                ConnectionSite::Left,
                ConnectionSite::Auto,
            ] {
                let (pt, _) = shape_connection_point(obj, site, None);
                resolved_positions.insert((id.clone(), site), pt);
            }
        }
    }

    for obj in objects.iter_mut() {
        if let DrawObject::Connector { start, end, .. } = obj {
            if let crate::model::ConnectorEnd::Attached { shape_id, site } = start
                && deleted_shape_ids.contains(shape_id)
            {
                let last_pt = resolved_positions
                    .get(&(shape_id.clone(), *site))
                    .copied()
                    .unwrap_or(Point2D::new(0.0, 0.0));
                *start = crate::model::ConnectorEnd::Free {
                    x: last_pt.x,
                    y: last_pt.y,
                };
            }
            if let crate::model::ConnectorEnd::Attached { shape_id, site } = end
                && deleted_shape_ids.contains(shape_id)
            {
                let last_pt = resolved_positions
                    .get(&(shape_id.clone(), *site))
                    .copied()
                    .unwrap_or(Point2D::new(0.0, 0.0));
                *end = crate::model::ConnectorEnd::Free {
                    x: last_pt.x,
                    y: last_pt.y,
                };
            }
        }
    }
}

/// Memetakan ulang shape_id pada connector salinan ke bentuk salinan (Task 7.5).
/// Jika bentuk pasangannya tidak ikut disalin, ubah ujungnya menjadi Free di koordinat terakhir.
pub fn remap_connector_endpoints_on_copy(
    pasted_objects: &mut [DrawObject],
    id_map: &std::collections::HashMap<String, String>,
    original_shapes: &[DrawObject],
) {
    for obj in pasted_objects {
        if let DrawObject::Connector { start, end, .. } = obj {
            match start {
                crate::model::ConnectorEnd::Attached { shape_id, site } => {
                    if let Some(new_shape_id) = id_map.get(shape_id) {
                        *shape_id = new_shape_id.clone();
                    } else {
                        let last_pt = original_shapes
                            .iter()
                            .find(|s| s.id() == shape_id)
                            .map(|s| shape_connection_point(s, *site, None).0)
                            .unwrap_or(Point2D::new(0.0, 0.0));
                        *start = crate::model::ConnectorEnd::Free {
                            x: last_pt.x,
                            y: last_pt.y,
                        };
                    }
                }
                crate::model::ConnectorEnd::Free { .. } => {}
            }
            match end {
                crate::model::ConnectorEnd::Attached { shape_id, site } => {
                    if let Some(new_shape_id) = id_map.get(shape_id) {
                        *shape_id = new_shape_id.clone();
                    } else {
                        let last_pt = original_shapes
                            .iter()
                            .find(|s| s.id() == shape_id)
                            .map(|s| shape_connection_point(s, *site, None).0)
                            .unwrap_or(Point2D::new(0.0, 0.0));
                        *end = crate::model::ConnectorEnd::Free {
                            x: last_pt.x,
                            y: last_pt.y,
                        };
                    }
                }
                crate::model::ConnectorEnd::Free { .. } => {}
            }
        }
    }
}

/// Menghitung seluruh rangkaian titik (polyline) dari sebuah connector
/// dengan memperhitungkan posisi bentuk yang terhubung (Task 7.1, 7.3).
pub fn connector_polyline(
    connector: &DrawObject,
    all_objects: &[DrawObject],
) -> Option<Vec<Point2D>> {
    if let DrawObject::Connector {
        start,
        end,
        route,
        control_points,
        ..
    } = connector
    {
        let ((start_pt, start_dir), (end_pt, end_dir)) =
            resolve_connector_endpoints(start, end, all_objects);
        Some(calculate_connector_path(
            start_pt,
            start_dir,
            end_pt,
            end_dir,
            *route,
            control_points,
        ))
    } else {
        None
    }
}
