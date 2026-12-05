use super::*;
use crate::geometry::*;
use crate::model::{ConnectionSite, DrawObject, Point2D, ShapeKind};

#[test]
fn test_connector_snap_site_detection() {
    let shape_a = DrawObject::Shape {
        id: "shape_a".into(),
        shape_type: ShapeKind::Rectangle,
        x: 100.0,
        y: 100.0,
        width: 100.0,
        height: 100.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };

    let objects = vec![shape_a];

    // Titik kanan shape_a adalah (200.0, 150.0). Uji titik dekat (202.0, 149.0)
    let p_near_right = Point2D::new(202.0, 149.0);
    let snap = find_connector_snap_site(&objects, p_near_right, 16.0, None);
    assert!(snap.is_some());
    let (id, site, anchor) = snap.unwrap();
    assert_eq!(id, "shape_a");
    assert_eq!(site, ConnectionSite::Right);
    assert_eq!(anchor, Point2D::new(200.0, 150.0));

    // Uji titik yang jauh: tidak boleh ada snap
    let p_far = Point2D::new(500.0, 500.0);
    let snap_far = find_connector_snap_site(&objects, p_far, 16.0, None);
    assert!(snap_far.is_none());

    // Uji exclude_shape_id
    let snap_excluded = find_connector_snap_site(&objects, p_near_right, 16.0, Some("shape_a"));
    assert!(snap_excluded.is_none());
}

#[test]
fn test_detach_connectors_when_shape_deleted() {
    let shape_a = DrawObject::Shape {
        id: "shape_a".into(),
        shape_type: ShapeKind::Rectangle,
        x: 100.0,
        y: 100.0,
        width: 100.0,
        height: 100.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    let shape_b = DrawObject::Shape {
        id: "shape_b".into(),
        shape_type: ShapeKind::Rectangle,
        x: 300.0,
        y: 100.0,
        width: 100.0,
        height: 100.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    let conn = DrawObject::Connector {
        id: "conn_1".into(),
        start: crate::model::ConnectorEnd::Attached {
            shape_id: "shape_a".into(),
            site: ConnectionSite::Right,
        },
        end: crate::model::ConnectorEnd::Attached {
            shape_id: "shape_b".into(),
            site: ConnectionSite::Left,
        },
        route: crate::model::ConnectorRoute::Orthogonal,
        control_points: Vec::new(),
        style: crate::model::ConnectorStyle {
            stroke_color: dummy_color(),
            stroke_width: 2.0,
            start_marker: crate::model::MarkerKind::None,
            end_marker: crate::model::MarkerKind::Arrow,
        },
        locked: false,
    };

    let mut objects = vec![shape_a, shape_b, conn];

    // Hapus shape_a
    detach_connectors_from_shapes(&mut objects, &["shape_a".to_string()]);
    objects.retain(|o| o.id() != "shape_a");

    // Pastikan connector conn_1 tetap ada
    let conn_after = objects
        .iter()
        .find(|o| o.id() == "conn_1")
        .expect("Connector must not be deleted");
    if let DrawObject::Connector { start, end, .. } = conn_after {
        // Ujung start menjadi Free di koordinat terakhir (200.0, 150.0)
        match start {
            crate::model::ConnectorEnd::Free { x, y } => {
                assert_eq!(*x, 200.0);
                assert_eq!(*y, 150.0);
            }
            _ => panic!("Start must be detached to Free"),
        }
        // Ujung end tetap Attached ke shape_b
        match end {
            crate::model::ConnectorEnd::Attached { shape_id, site } => {
                assert_eq!(shape_id, "shape_b");
                assert_eq!(*site, ConnectionSite::Left);
            }
            _ => panic!("End must remain Attached"),
        }
    } else {
        panic!("Object must be Connector");
    }
}

#[test]
fn test_remap_connector_endpoints_on_copy_and_paste() {
    let shape_a = DrawObject::Shape {
        id: "orig_a".into(),
        shape_type: ShapeKind::Rectangle,
        x: 50.0,
        y: 50.0,
        width: 100.0,
        height: 100.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    let shape_b = DrawObject::Shape {
        id: "orig_b".into(),
        shape_type: ShapeKind::Rectangle,
        x: 250.0,
        y: 50.0,
        width: 100.0,
        height: 100.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    let conn = DrawObject::Connector {
        id: "orig_conn".into(),
        start: crate::model::ConnectorEnd::Attached {
            shape_id: "orig_a".into(),
            site: ConnectionSite::Right,
        },
        end: crate::model::ConnectorEnd::Attached {
            shape_id: "orig_b".into(),
            site: ConnectionSite::Left,
        },
        route: crate::model::ConnectorRoute::Orthogonal,
        control_points: Vec::new(),
        style: crate::model::ConnectorStyle {
            stroke_color: dummy_color(),
            stroke_width: 2.0,
            start_marker: crate::model::MarkerKind::None,
            end_marker: crate::model::MarkerKind::Arrow,
        },
        locked: false,
    };

    let original_objects = vec![shape_a.clone(), shape_b.clone(), conn.clone()];

    // Skenario 1: Copy keduanya bersamaan
    let mut cloned_together = vec![shape_a.clone(), shape_b.clone(), conn.clone()];
    let mut id_map_together = std::collections::HashMap::new();
    id_map_together.insert("orig_a".into(), "new_a".into());
    id_map_together.insert("orig_b".into(), "new_b".into());
    id_map_together.insert("orig_conn".into(), "new_conn".into());

    remap_connector_endpoints_on_copy(&mut cloned_together, &id_map_together, &original_objects);

    if let DrawObject::Connector { start, end, .. } = &cloned_together[2] {
        match start {
            crate::model::ConnectorEnd::Attached { shape_id, .. } => assert_eq!(shape_id, "new_a"),
            _ => panic!("Start should remap to new_a"),
        }
        match end {
            crate::model::ConnectorEnd::Attached { shape_id, .. } => assert_eq!(shape_id, "new_b"),
            _ => panic!("End should remap to new_b"),
        }
    }

    // Skenario 2: Hanya copy Connector tanpa bentuknya
    let mut cloned_conn_only = vec![conn.clone()];
    let mut id_map_conn_only = std::collections::HashMap::new();
    id_map_conn_only.insert("orig_conn".into(), "new_conn_only".into());

    remap_connector_endpoints_on_copy(&mut cloned_conn_only, &id_map_conn_only, &original_objects);

    if let DrawObject::Connector { start, end, .. } = &cloned_conn_only[0] {
        match start {
            crate::model::ConnectorEnd::Free { x, y } => {
                assert_eq!(*x, 150.0);
                assert_eq!(*y, 100.0);
            }
            _ => panic!("Start should detach to Free coordinate"),
        }
        match end {
            crate::model::ConnectorEnd::Free { x, y } => {
                assert_eq!(*x, 250.0);
                assert_eq!(*y, 100.0);
            }
            _ => panic!("End should detach to Free coordinate"),
        }
    }
}

#[test]
fn test_catmull_rom_spline_generation() {
    use crate::geometry::connectors::catmull_rom_spline;
    use crate::model::Point2D;

    let waypoints = vec![
        Point2D::new(0.0, 0.0),
        Point2D::new(50.0, 100.0),
        Point2D::new(100.0, 50.0),
        Point2D::new(150.0, 150.0),
    ];

    let spline = catmull_rom_spline(&waypoints, 12);
    assert!(!spline.is_empty());
    assert!((spline[0].x - 0.0).abs() < 1e-4);
    assert!((spline[0].y - 0.0).abs() < 1e-4);
    let last = spline[spline.len() - 1];
    assert!((last.x - 150.0).abs() < 1e-4);
    assert!((last.y - 150.0).abs() < 1e-4);

    // Pastikan tidak ada koordinat NaN
    for p in &spline {
        assert!(!p.x.is_nan());
        assert!(!p.y.is_nan());
    }
}

#[test]
fn test_route_orthogonal_through_points_strictly_orthogonal() {
    use crate::geometry::connectors::{Direction, route_orthogonal_through_points};
    use crate::model::Point2D;

    let start = Point2D::new(50.0, 50.0);
    let end = Point2D::new(300.0, 200.0);
    let control_points = vec![Point2D::new(150.0, 80.0), Point2D::new(200.0, 150.0)];

    let path = route_orthogonal_through_points(
        start,
        Direction::Right,
        end,
        Direction::Left,
        &control_points,
    );
    assert!(path.len() >= 3);

    // Setiap segmen harus tepat horizontal atau vertikal (tanpa garis miring)
    for i in 0..path.len() - 1 {
        let a = path[i];
        let b = path[i + 1];
        let dx = (a.x - b.x).abs();
        let dy = (a.y - b.y).abs();
        assert!(
            dx < 1e-3 || dy < 1e-3,
            "Segmen {} -> {} tidak orthogonal! dx={}, dy={}",
            i,
            i + 1,
            dx,
            dy
        );
    }
}

#[test]
fn test_insert_and_prune_collinear_control_points() {
    use crate::geometry::connectors::{insert_control_point_at, prune_collinear_control_points};
    use crate::model::Point2D;

    let start = Point2D::new(0.0, 0.0);
    let end = Point2D::new(200.0, 0.0);
    let mut control_points = Vec::new();

    // 1. Sisipkan titik di tengah segmen (100, 50)
    let idx = insert_control_point_at(&mut control_points, start, end, Point2D::new(100.0, 50.0));
    assert_eq!(idx, 0);
    assert_eq!(control_points.len(), 1);
    assert_eq!(control_points[0], Point2D::new(100.0, 50.0));

    // Sisipkan titik kedua di (50, 25)
    let idx2 = insert_control_point_at(&mut control_points, start, end, Point2D::new(50.0, 25.0));
    assert_eq!(idx2, 0);
    assert_eq!(control_points.len(), 2);
    assert_eq!(control_points[0], Point2D::new(50.0, 25.0));

    // 2. Prune titik yang segaris: buat titik (100, 1.0) yang hampir persis di garis lurus Y=0
    let mut test_cps = vec![Point2D::new(100.0, 1.5)];
    let pruned = prune_collinear_control_points(&mut test_cps, start, end, 5.0);
    assert!(pruned);
    assert!(test_cps.is_empty(), "Titik hampir segaris harus ter-prune");
}

#[test]
fn test_prune_invalid_connector_control_points_inside_shape() {
    use crate::geometry::connectors::prune_invalid_connector_control_points;
    use crate::model::{
        ColorData, ConnectionSite, ConnectorEnd, ConnectorRoute, ConnectorStyle, DrawObject,
        Point2D, ShapeKind,
    };

    let shape_a = DrawObject::Shape {
        id: "shape_a".into(),
        x: 100.0,
        y: 100.0,
        width: 100.0,
        height: 80.0,
        color: ColorData {
            r: 0,
            g: 0,
            b: 0,
            a: 255,
        },
        stroke_width: 2.0,
        fill: None,
        shape_type: ShapeKind::Rectangle,
        rotation: 0.0,
        corner_radius: 0.0,
        curve_points: Vec::new(),
        label: None,
        locked: false,
    };

    let mut conn = DrawObject::Connector {
        id: "conn_1".into(),
        start: ConnectorEnd::Attached {
            shape_id: "shape_a".into(),
            site: ConnectionSite::Right,
        },
        end: ConnectorEnd::Free { x: 400.0, y: 140.0 },
        route: ConnectorRoute::Straight,
        control_points: vec![
            Point2D::new(150.0, 140.0), // Berada di DALAM shape_a (X: 100-200, Y: 100-180)!
            Point2D::new(300.0, 140.0), // Di luar shape_a
        ],
        style: ConnectorStyle::default(),
        locked: false,
    };

    let all_objects = vec![shape_a];
    let changed = prune_invalid_connector_control_points(&mut conn, &all_objects);
    assert!(changed);

    if let DrawObject::Connector { control_points, .. } = conn {
        assert_eq!(control_points.len(), 1);
        assert_eq!(control_points[0], Point2D::new(300.0, 140.0));
    }
}

#[test]
fn test_next_shape_rect_directions_and_opposite_sites() {
    use crate::geometry::shape_ops::next_shape_rect;
    use crate::model::ConnectionSite;

    let sx = 200.0;
    let sy = 200.0;
    let sw = 100.0;
    let sh = 60.0;
    let gap = 50.0;
    let all_objects = vec![];
    let page_w = 1000.0;
    let page_h = 1000.0;

    // 1. Right -> Left
    let (rx, ry, rw, rh, ropp) = next_shape_rect(
        (sx, sy, sw, sh),
        ConnectionSite::Right,
        gap,
        &all_objects,
        (page_w, page_h),
    );
    assert_eq!(ropp, ConnectionSite::Left);
    assert_eq!(rx, sx + sw + gap);
    assert_eq!(ry, sy);
    assert_eq!(rw, sw);
    assert_eq!(rh, sh);

    // 2. Bottom -> Top
    let (bx, by, bw, bh, bopp) = next_shape_rect(
        (sx, sy, sw, sh),
        ConnectionSite::Bottom,
        gap,
        &all_objects,
        (page_w, page_h),
    );
    assert_eq!(bopp, ConnectionSite::Top);
    assert_eq!(bx, sx);
    assert_eq!(by, sy + sh + gap);
    assert_eq!(bw, sw);
    assert_eq!(bh, sh);

    // 3. Left -> Right
    let (lx, ly, _lw, _lh, lopp) = next_shape_rect(
        (sx, sy, sw, sh),
        ConnectionSite::Left,
        gap,
        &all_objects,
        (page_w, page_h),
    );
    assert_eq!(lopp, ConnectionSite::Right);
    assert_eq!(lx, sx - gap - sw);
    assert_eq!(ly, sy);

    // 4. Top -> Bottom
    let (tx, ty, _tw, _th, topp) = next_shape_rect(
        (sx, sy, sw, sh),
        ConnectionSite::Top,
        gap,
        &all_objects,
        (page_w, page_h),
    );
    assert_eq!(topp, ConnectionSite::Bottom);
    assert_eq!(tx, sx);
    assert_eq!(ty, sy - gap - sh);
}

#[test]
fn test_next_shape_rect_overlap_avoidance() {
    use crate::geometry::shape_ops::next_shape_rect;
    use crate::model::{ColorData, ConnectionSite, DrawObject, ShapeKind};

    let sx = 100.0;
    let sy = 100.0;
    let sw = 100.0;
    let sh = 60.0;
    let gap = 40.0;

    // Bentuk rintangan yang tepat berada di posisi target awal sebelah kanan: X: 240, Y: 100
    let obstacle = DrawObject::Shape {
        id: "obstacle".into(),
        x: 240.0,
        y: 100.0,
        width: 100.0,
        height: 60.0,
        color: ColorData {
            r: 0,
            g: 0,
            b: 0,
            a: 255,
        },
        stroke_width: 2.0,
        fill: None,
        shape_type: ShapeKind::Rectangle,
        rotation: 0.0,
        corner_radius: 0.0,
        curve_points: Vec::new(),
        label: None,
        locked: false,
    };

    let all_objects = vec![obstacle];
    let (rx, ry, _rw, _rh, ropp) = next_shape_rect(
        (sx, sy, sw, sh),
        ConnectionSite::Right,
        gap,
        &all_objects,
        (1000.0, 1000.0),
    );

    assert_eq!(ropp, ConnectionSite::Left);
    // Posisi target awal 240 terhalang, jadi harus digeser lebih jauh ke kanan (> 240 + 100 = 340)
    assert!(rx >= 310.0, "rx {} harus melewati rintangan di 240-340", rx);
    assert_eq!(ry, sy);
}

#[test]
fn test_next_shape_rect_clamping_to_page_bounds() {
    use crate::geometry::shape_ops::next_shape_rect;
    use crate::model::ConnectionSite;

    let page_w = 400.0;
    let page_h = 400.0;

    // Bentuk yang berada dekat dengan tepi kanan halaman
    let sx = 300.0;
    let sy = 100.0;
    let sw = 80.0;
    let sh = 50.0;
    let gap = 50.0;

    let (rx, ry, rw, rh, _) = next_shape_rect(
        (sx, sy, sw, sh),
        ConnectionSite::Right,
        gap,
        &[],
        (page_w, page_h),
    );

    // Harus ter-klem di dalam batas halaman (rx + rw <= page_w)
    assert!(
        rx + rw <= page_w,
        "rx + rw ({}) tidak boleh keluar dari page_w ({})",
        rx + rw,
        page_w
    );
    assert!(rx >= 16.0);
    assert!(ry + rh <= page_h);
}

#[test]
fn test_snap_value_and_point_to_grid() {
    use crate::geometry::snapping::{snap_point_to_grid, snap_value_to_grid};
    use crate::model::Point2D;

    let grid_size = 30.0;
    let threshold = 5.0;

    // Nilai 29.0 dekat dengan kelipatan 30.0
    let (v1, s1) = snap_value_to_grid(29.0, grid_size, threshold);
    assert!(s1);
    assert_eq!(v1, 30.0);

    // Nilai 33.0 dekat dengan kelipatan 30.0
    let (v2, s2) = snap_value_to_grid(33.0, grid_size, threshold);
    assert!(s2);
    assert_eq!(v2, 30.0);

    // Nilai 15.0 jauh dari kelipatan grid mana pun (jarak 15.0 > threshold 5.0)
    let (v3, s3) = snap_value_to_grid(15.0, grid_size, threshold);
    assert!(!s3);
    assert_eq!(v3, 15.0);

    // Point2D snap
    let pt = Point2D::new(59.0, 92.0);
    let (p_snapped, p_s) = snap_point_to_grid(pt, grid_size, threshold);
    assert!(p_s);
    assert_eq!(p_snapped.x, 60.0);
    assert_eq!(p_snapped.y, 90.0);
}

#[test]
fn test_find_alignment_guides_left_and_top_alignment() {
    use crate::geometry::snapping::{GuideOrientation, find_alignment_guides};
    use eframe::egui::Rect;

    let target_rect = Rect::from_min_size(
        eframe::egui::Pos2::new(100.0, 100.0),
        eframe::egui::Vec2::new(80.0, 60.0),
    );
    // Moving rect dengan sisi kiri di 103.0 (selisih 3.0 dari tepi kiri target)
    let moving_rect = Rect::from_min_size(
        eframe::egui::Pos2::new(103.0, 250.0),
        eframe::egui::Vec2::new(80.0, 60.0),
    );

    let (snap_adjust, guides) = find_alignment_guides(moving_rect, &[target_rect], 6.0);

    // Harus menyesuaikan dx sebesar -3.0 agar tepat sejajar di x = 100.0
    assert_eq!(snap_adjust.x, -3.0);
    assert_eq!(guides.len(), 1);
    assert_eq!(guides[0].orientation, GuideOrientation::Vertical);
    assert_eq!(guides[0].position, 100.0);
}

#[test]
fn test_find_alignment_guides_center_alignment() {
    use crate::geometry::snapping::{GuideOrientation, find_alignment_guides};
    use eframe::egui::Rect;

    // Target rect berpusat di (200.0, 150.0)
    let target_rect = Rect::from_center_size(
        eframe::egui::Pos2::new(200.0, 150.0),
        eframe::egui::Vec2::new(100.0, 80.0),
    );
    // Moving rect berpusat di (202.0, 148.5) (selisih dx = -2.0, dy = +1.5)
    let moving_rect = Rect::from_center_size(
        eframe::egui::Pos2::new(202.0, 148.5),
        eframe::egui::Vec2::new(60.0, 60.0),
    );

    let (snap_adjust, guides) = find_alignment_guides(moving_rect, &[target_rect], 6.0);

    assert_eq!(snap_adjust.x, -2.0);
    assert_eq!(snap_adjust.y, 1.5);
    assert_eq!(guides.len(), 2);
    assert!(
        guides
            .iter()
            .any(|g| g.orientation == GuideOrientation::Vertical && g.position == 200.0)
    );
    assert!(
        guides
            .iter()
            .any(|g| g.orientation == GuideOrientation::Horizontal && g.position == 150.0)
    );
}

#[test]
fn test_find_alignment_guides_far_no_snap() {
    use crate::geometry::snapping::find_alignment_guides;
    use eframe::egui::{Rect, Vec2};

    let target_rect = Rect::from_min_size(
        eframe::egui::Pos2::new(100.0, 100.0),
        eframe::egui::Vec2::new(50.0, 50.0),
    );
    let moving_rect = Rect::from_min_size(
        eframe::egui::Pos2::new(500.0, 500.0),
        eframe::egui::Vec2::new(50.0, 50.0),
    );

    let (snap_adjust, guides) = find_alignment_guides(moving_rect, &[target_rect], 8.0);

    assert_eq!(snap_adjust, Vec2::ZERO);
    assert!(guides.is_empty());
}

#[test]
fn test_curved_mindmap_connector_exits_and_enters_outside_shapes() {
    use crate::geometry::connectors::connector_polyline;
    use crate::model::{
        ColorData, ConnectionSite, ConnectorEnd, ConnectorRoute, ConnectorStyle, DrawObject,
        MarkerKind, ShapeKind,
    };

    let black = ColorData {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };
    let center_box = DrawObject::Shape {
        id: "center".into(),
        shape_type: ShapeKind::Rectangle,
        x: 100.0,
        y: 200.0,
        width: 80.0,
        height: 40.0,
        color: black.clone(),
        stroke_width: 1.5,
        fill: None,
        rotation: 0.0,
        corner_radius: 6.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    let right_branch = DrawObject::Shape {
        id: "right".into(),
        shape_type: ShapeKind::Rectangle,
        x: 240.0,
        y: 140.0,
        width: 80.0,
        height: 32.0,
        color: black.clone(),
        stroke_width: 1.5,
        fill: None,
        rotation: 0.0,
        corner_radius: 4.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    let conn = DrawObject::Connector {
        id: "conn-mindmap".into(),
        start: ConnectorEnd::Attached {
            shape_id: "center".into(),
            site: ConnectionSite::Right,
        },
        end: ConnectorEnd::Attached {
            shape_id: "right".into(),
            site: ConnectionSite::Left,
        },
        route: ConnectorRoute::Curved,
        control_points: Vec::new(),
        style: ConnectorStyle {
            stroke_color: black,
            stroke_width: 1.5,
            start_marker: MarkerKind::None,
            end_marker: MarkerKind::Arrow,
        },
        locked: false,
    };

    let objects = vec![center_box, right_branch, conn.clone()];
    let poly = connector_polyline(&conn, &objects).expect("polyline");
    assert!(poly.len() >= 10);

    let start_pt = poly[0];
    let end_pt = poly[poly.len() - 1];
    assert!((start_pt.x - 180.0).abs() < 1e-3);
    assert!((end_pt.x - 240.0).abs() < 1e-3);

    // Kurva tidak boleh masuk ke dalam box kanan (> end_pt.x) maupun menembus ke kiri box pusat (< start_pt.x)
    for pt in &poly {
        assert!(
            pt.x >= start_pt.x - 1e-2 && pt.x <= end_pt.x + 1e-2,
            "Titik kurva melampaui batas antar-anchor: pt.x={} vs [{}, {}]",
            pt.x,
            start_pt.x,
            end_pt.x
        );
    }

    // Vektor datang ke ujung panah kanan harus mengarah ke kanan (+X, memasuki tepi kiri target dari luar)
    let incoming = poly[poly.len() - 1] - poly[poly.len() - 2];
    assert!(
        incoming.x > 0.0,
        "Panah kurva harus masuk dari kiri ke kanan (dx > 0), bukan terbalik: dx={}",
        incoming.x
    );
}

#[test]
fn test_orthogonal_connector_offset_short_gap_enters_from_outside() {
    use crate::geometry::connectors::{Direction, route_orthogonal};
    use crate::model::Point2D;

    let start = Point2D::new(200.0, 100.0);
    let end = Point2D::new(260.0, 118.0);
    let path = route_orthogonal(start, Direction::Down, end, Direction::Up, 16.0);
    assert!(path.len() >= 2);
    let last = path[path.len() - 1];
    let prev = path[path.len() - 2];
    assert!(
        prev.y < last.y,
        "Segmen masuk ke anchor Up harus datang dari atas (prev.y={} < end.y={})",
        prev.y,
        last.y
    );
}
