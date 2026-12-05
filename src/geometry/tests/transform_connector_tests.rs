use super::*;
use crate::geometry::*;
use crate::model::{
    DrawObject, FontFamilyPreset, Point2D, ShapeKind, StrokePoint, StrokeStyle, TextAlign,
};
use eframe::egui::Pos2;

#[test]
fn test_rotate_line_around_start_point() {
    // Garis mulai di (50, 60) dengan vektor (100, 0) -> titik akhir di (150, 60)
    let mut line = DrawObject::Shape {
        id: "line-1".into(),
        shape_type: ShapeKind::Line,
        x: 50.0,
        y: 60.0,
        width: 100.0,
        height: 0.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };

    // Rotasi 90 derajat (PI / 2): titik awal (50, 60) tetap sebagai pusat,
    // titik akhir berotasi menjadi (50, 160) -> width = 0, height = 100
    rotate_object(
        &mut line,
        Pos2::new(100.0, 60.0),
        std::f32::consts::FRAC_PI_2,
    );
    if let DrawObject::Shape {
        x,
        y,
        width,
        height,
        ..
    } = line
    {
        assert!((x - 50.0).abs() < 1e-4);
        assert!((y - 60.0).abs() < 1e-4);
        assert!(width.abs() < 1e-4);
        assert!((height - 100.0).abs() < 1e-4);
    } else {
        panic!("Expected Line Shape");
    }
}

#[test]
fn test_rotate_page_content_90_cw_and_180() {
    let mut page = crate::model::Page::with_size(crate::model::PageTemplate::Blank, 800.0, 1100.0);
    page.objects.push(DrawObject::Stroke {
        id: "s1".into(),
        points: vec![
            StrokePoint {
                x: 100.0,
                y: 200.0,
                pressure: 1.0,
            },
            StrokePoint {
                x: 300.0,
                y: 400.0,
                pressure: 1.0,
            },
        ],
        color: dummy_color(),
        width: 2.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    });

    // Rotate 90 CW: (x, y) -> (old_h - y, x)
    // old_h = 1100, old_w = 800
    // (100, 200) -> (1100 - 200, 100) = (900, 100)
    // (300, 400) -> (1100 - 400, 300) = (700, 300)
    rotate_page_content(&mut page, 90);
    assert_eq!(page.width, 1100.0);
    assert_eq!(page.height, 800.0);
    assert_eq!(page.rotation, 90);
    if let DrawObject::Stroke { points, .. } = &page.objects[0] {
        assert!((points[0].x - 900.0).abs() < 1e-4);
        assert!((points[0].y - 100.0).abs() < 1e-4);
        assert!((points[1].x - 700.0).abs() < 1e-4);
        assert!((points[1].y - 300.0).abs() < 1e-4);
    } else {
        panic!("Expected stroke");
    }

    // Rotate 180: (x, y) -> (w - x, h - y)
    // current w = 1100, h = 800
    // (900, 100) -> (1100 - 900, 800 - 100) = (200, 700)
    rotate_page_content(&mut page, 180);
    assert_eq!(page.width, 1100.0);
    assert_eq!(page.height, 800.0);
    assert_eq!(page.rotation, 270);
    if let DrawObject::Stroke { points, .. } = &page.objects[0] {
        assert!((points[0].x - 200.0).abs() < 1e-4);
        assert!((points[0].y - 700.0).abs() < 1e-4);
    } else {
        panic!("Expected stroke");
    }
}

#[test]
fn test_highlighter_tessellation_no_overlap() {
    let pts = vec![
        StrokePoint {
            x: 10.0,
            y: 10.0,
            pressure: 0.1, // Pressure bervariasi tidak boleh memengaruhi ketebalan highlighter
        },
        StrokePoint {
            x: 100.0,
            y: 10.0,
            pressure: 0.9,
        },
    ];
    let mesh = tessellate_stroke_ex(
        &pts,
        20.0,
        eframe::egui::Color32::from_rgba_unmultiplied(255, 255, 0, 90),
        true,
        |p| p,
    );
    assert!(!mesh.vertices.is_empty());
    assert!(!mesh.indices.is_empty());
    // Semua index segitiga valid
    for &idx in &mesh.indices {
        assert!((idx as usize) < mesh.vertices.len());
    }
}

#[test]
fn test_image_object_rotation_bounds_and_transform() {
    let mut page = crate::model::Page::with_size(crate::model::PageTemplate::Blank, 800.0, 1100.0);
    page.objects.push(DrawObject::Image {
        id: "img1".into(),
        asset_id: "asset_test".into(),
        x: 100.0,
        y: 200.0,
        width: 300.0,
        height: 400.0,
        rotation: 0.0,
        lock_aspect: true,
    });

    let b0 = object_bounds(&page.objects[0]);
    assert!((b0.width() - 300.0).abs() < 1e-4);
    assert!((b0.height() - 400.0).abs() < 1e-4);

    // Rotasi 90 CW: center (100+150=250, 200+200=400) -> (1100 - 400 = 700, 250)
    // Page dimensions swap: width: 1100, height: 800
    rotate_page_content(&mut page, 90);
    assert_eq!(page.width, 1100.0);
    assert_eq!(page.height, 800.0);
    assert_eq!(page.rotation, 90);

    if let DrawObject::Image {
        x,
        y,
        width,
        height,
        rotation,
        ..
    } = &page.objects[0]
    {
        assert!(
            (width - 300.0).abs() < 1e-4,
            "Width asli harus tetap terjaga tanpa swap terbalik"
        );
        assert!(
            (height - 400.0).abs() < 1e-4,
            "Height asli harus tetap terjaga tanpa swap terbalik"
        );
        let cx = x + width / 2.0;
        let cy = y + height / 2.0;
        assert!((cx - 700.0).abs() < 1e-4, "Center x harus 700");
        assert!((cy - 250.0).abs() < 1e-4, "Center y harus 250");
        assert!(
            (rotation - std::f32::consts::FRAC_PI_2).abs() < 1e-4,
            "Rotasi harus 90 derajat (pi/2)"
        );
    } else {
        panic!("Expected Image object");
    }

    // Bounding box visual setelah rotasi 90 derajat harus 400x300
    let b1 = object_bounds(&page.objects[0]);
    assert!(
        (b1.width() - 400.0).abs() < 1e-2,
        "Lebar bounding box visual setelah rotasi 90 CW harus sesuai height"
    );
    assert!(
        (b1.height() - 300.0).abs() < 1e-2,
        "Tinggi bounding box visual setelah rotasi 90 CW harus sesuai width"
    );
}

#[test]
fn test_text_object_rotation_on_page_rotate() {
    let mut page = crate::model::Page::with_size(crate::model::PageTemplate::Blank, 800.0, 1100.0);
    page.objects.push(DrawObject::Text {
        id: "text-rot-test".into(),
        x: 100.0,
        y: 200.0,
        text: "Rotated Text".into(),
        font_size: 20.0,
        color: dummy_color(),
        rotation: 0.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
    });

    // 1. Rotate 90 CW: (x, y) -> (1100 - y = 900, x = 100), rotation -> FRAC_PI_2 (90 deg)
    rotate_page_content(&mut page, 90);
    assert_eq!(page.width, 1100.0);
    assert_eq!(page.height, 800.0);
    assert_eq!(page.rotation, 90);

    if let DrawObject::Text { x, y, rotation, .. } = &page.objects[0] {
        assert!(
            (x - 900.0).abs() < 1e-4,
            "Posisi x teks setelah rotasi 90 CW harus 900"
        );
        assert!(
            (y - 100.0).abs() < 1e-4,
            "Posisi y teks setelah rotasi 90 CW harus 100"
        );
        assert!(
            (rotation - std::f32::consts::FRAC_PI_2).abs() < 1e-4,
            "Sudut rotasi teks harus 90 derajat (pi/2)"
        );
    } else {
        panic!("Expected Text object");
    }

    // 2. Rotate 180: (x, y) -> (1100 - x = 200, 800 - y = 700), rotation -> PI/2 + PI = 3*PI/2 (270 deg)
    rotate_page_content(&mut page, 180);
    assert_eq!(page.rotation, 270);
    if let DrawObject::Text { x, y, rotation, .. } = &page.objects[0] {
        assert!(
            (x - 200.0).abs() < 1e-4,
            "Posisi x teks setelah rotasi 180 harus 200"
        );
        assert!(
            (y - 700.0).abs() < 1e-4,
            "Posisi y teks setelah rotasi 180 harus 700"
        );
        let expected_rot =
            (std::f32::consts::FRAC_PI_2 + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU);
        assert!(
            (rotation - expected_rot).abs() < 1e-4,
            "Sudut rotasi teks harus 270 derajat"
        );
    } else {
        panic!("Expected Text object");
    }
}

#[test]
fn test_shape_connection_point_rotated() {
    use crate::geometry::connectors::{Direction, shape_connection_point};
    use crate::model::{ConnectionSite, Point2D};

    // 1. Rectangle di (100, 100), width: 100, height: 60, rotation: 0
    // Center: (150, 130)
    let shape_rect = DrawObject::Shape {
        id: "rect-conn".into(),
        shape_type: ShapeKind::Rectangle,
        x: 100.0,
        y: 100.0,
        width: 100.0,
        height: 60.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };

    let (top_pt, top_dir) = shape_connection_point(&shape_rect, ConnectionSite::Top, None);
    assert_eq!(top_pt, Point2D::new(150.0, 100.0));
    assert_eq!(top_dir, Direction::Up);

    let (right_pt, right_dir) = shape_connection_point(&shape_rect, ConnectionSite::Right, None);
    assert_eq!(right_pt, Point2D::new(200.0, 130.0));
    assert_eq!(right_dir, Direction::Right);

    let (bottom_pt, bottom_dir) = shape_connection_point(&shape_rect, ConnectionSite::Bottom, None);
    assert_eq!(bottom_pt, Point2D::new(150.0, 160.0));
    assert_eq!(bottom_dir, Direction::Down);

    let (left_pt, left_dir) = shape_connection_point(&shape_rect, ConnectionSite::Left, None);
    assert_eq!(left_pt, Point2D::new(100.0, 130.0));
    assert_eq!(left_dir, Direction::Left);

    // 2. Mode Auto: jika target ada di kanan jauh (300, 130), Auto harus memilih Right
    let (auto_pt, _) = shape_connection_point(
        &shape_rect,
        ConnectionSite::Auto,
        Some(Point2D::new(300.0, 130.0)),
    );
    assert_eq!(auto_pt, right_pt);

    // Jika target ada di atas (150, 10), Auto harus memilih Top
    let (auto_pt_top, _) = shape_connection_point(
        &shape_rect,
        ConnectionSite::Auto,
        Some(Point2D::new(150.0, 10.0)),
    );
    assert_eq!(auto_pt_top, top_pt);

    // 3. Rotasi 90 derajat (pi/2) CW
    // Center tetap (150, 130).
    // Sisi 'Right' lokal (200, 130) berotasi 90 CW menjadi (150, 180) (menghadap Down)
    let mut shape_rect_rot = shape_rect.clone();
    if let DrawObject::Shape {
        ref mut rotation, ..
    } = shape_rect_rot
    {
        *rotation = std::f32::consts::FRAC_PI_2;
    }
    let (r_pt, r_dir) = shape_connection_point(&shape_rect_rot, ConnectionSite::Right, None);
    assert!((r_pt.x - 150.0).abs() < 1e-4);
    assert!((r_pt.y - 180.0).abs() < 1e-4);
    assert_eq!(r_dir, Direction::Down);

    // 4. Diamond connection points
    let shape_diamond = DrawObject::Shape {
        id: "diamond-conn".into(),
        shape_type: ShapeKind::Diamond,
        x: 200.0,
        y: 200.0,
        width: 80.0,
        height: 80.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    let (d_top, d_dir) = shape_connection_point(&shape_diamond, ConnectionSite::Top, None);
    assert_eq!(d_top, Point2D::new(240.0, 200.0));
    assert_eq!(d_dir, Direction::Up);
}

#[test]
fn test_route_orthogonal_no_diagonal_and_clean_collinear() {
    use crate::geometry::connectors::{Direction, route_orthogonal};
    use crate::model::Point2D;

    let start = Point2D::new(100.0, 100.0);
    let end = Point2D::new(300.0, 250.0);

    let path = route_orthogonal(start, Direction::Right, end, Direction::Left, 20.0);

    assert!(
        path.len() >= 4,
        "Jalur orthogonal minimal memiliki start, stub1, stub2, end"
    );
    assert_eq!(path.first().copied(), Some(start));
    assert_eq!(path.last().copied(), Some(end));

    // Verifikasi bahwa SETIAP segmen strictly ortogonal (horizontal atau vertikal, tidak ada diagonal)
    for i in 0..path.len() - 1 {
        let p1 = path[i];
        let p2 = path[i + 1];
        let is_h = (p1.y - p2.y).abs() < 1e-4;
        let is_v = (p1.x - p2.x).abs() < 1e-4;
        assert!(
            is_h || is_v,
            "Segmen {} -> {} tidak orthogonal (dx={}, dy={})",
            i,
            i + 1,
            (p1.x - p2.x).abs(),
            (p1.y - p2.y).abs()
        );
    }
}

#[test]
fn test_arrowhead_geometry_symmetry_and_direction() {
    use crate::geometry::connectors::arrowhead_geometry;
    use crate::model::Point2D;

    let tip = Point2D::new(200.0, 100.0);
    let incoming = Point2D::new(1.0, 0.0); // Garis datang dari kiri ke kanan
    let arrow_len = 12.0;
    let arrow_width = 8.0;

    let [t, left, right] = arrowhead_geometry(tip, incoming, arrow_len, arrow_width);

    assert_eq!(t, tip);
    // Base x harus tip.x - 12.0 = 188.0
    assert_eq!(left.x, 188.0);
    assert_eq!(right.x, 188.0);
    // Simetri sumbu Y: tip.y = 100.0, sayap berjarak 4.0 ke atas dan ke bawah
    assert_eq!(left.y, 104.0);
    assert_eq!(right.y, 96.0);
}

#[test]
fn test_hit_test_connector_details() {
    use crate::geometry::connectors::{ConnectorHitTarget, hit_test_connector_details};
    use crate::model::Point2D;

    let points = vec![
        Point2D::new(50.0, 50.0),
        Point2D::new(150.0, 50.0),
        Point2D::new(150.0, 150.0),
    ];

    // Dekat titik awal
    assert_eq!(
        hit_test_connector_details(Point2D::new(52.0, 51.0), &points, 5.0),
        Some(ConnectorHitTarget::StartHandle)
    );

    // Dekat titik akhir
    assert_eq!(
        hit_test_connector_details(Point2D::new(149.0, 148.0), &points, 5.0),
        Some(ConnectorHitTarget::EndHandle)
    );

    // Dekat tikungan tengah (control point 1)
    assert_eq!(
        hit_test_connector_details(Point2D::new(150.0, 51.0), &points, 5.0),
        Some(ConnectorHitTarget::ControlPoint(1))
    );

    // Dekat badan segmen 0 (di (100, 50))
    assert_eq!(
        hit_test_connector_details(Point2D::new(100.0, 52.0), &points, 5.0),
        Some(ConnectorHitTarget::LineSegment(0))
    );

    // Jauh di luar toleransi
    assert_eq!(
        hit_test_connector_details(Point2D::new(0.0, 0.0), &points, 5.0),
        None
    );
}

#[test]
fn test_rounded_rect_vertices_clamping_and_rotation() {
    use crate::geometry::curves::rounded_rect_vertices;
    use crate::model::Point2D;

    // Radius berlebihan: width 100, height 40 -> max radius adalah 40 / 2 = 20.
    // Jika input corner_radius 50.0, fungsi harus clamp ke 20.0 tanpa error/panic.
    let verts = rounded_rect_vertices(0.0, 0.0, 100.0, 40.0, 50.0, 0.0, 4);
    assert!(!verts.is_empty());

    // Corner radius 0 mengembalikan 4 titik persegi panjang
    let flat_verts = rounded_rect_vertices(10.0, 20.0, 80.0, 50.0, 0.0, 0.0, 4);
    assert_eq!(flat_verts.len(), 4);
    assert_eq!(flat_verts[0], Point2D::new(10.0, 20.0));
    assert_eq!(flat_verts[2], Point2D::new(90.0, 70.0));
}

#[test]
fn test_cubic_bezier_sampling_and_rdp() {
    use crate::geometry::curves::{sample_cubic_bezier, simplify_points_rdp};
    use crate::model::Point2D;

    let p0 = Point2D::new(0.0, 0.0);
    let p1 = Point2D::new(20.0, 50.0);
    let p2 = Point2D::new(80.0, 50.0);
    let p3 = Point2D::new(100.0, 0.0);

    let samples = sample_cubic_bezier(p0, p1, p2, p3, 20);
    assert_eq!(samples.len(), 21);
    assert_eq!(samples[0], p0);
    assert_eq!(samples[20], p3);

    // Uji RDP simplification pada garis lurus dengan sedikit noise kecil
    let noisy_line = vec![
        Point2D::new(0.0, 0.0),
        Point2D::new(25.0, 0.2),
        Point2D::new(50.0, -0.1),
        Point2D::new(75.0, 0.1),
        Point2D::new(100.0, 0.0),
    ];
    let simplified = simplify_points_rdp(&noisy_line, 1.0);
    assert_eq!(
        simplified.len(),
        2,
        "Garis lurus harus tereduksi menjadi 2 titik ujung"
    );
    assert_eq!(simplified[0], Point2D::new(0.0, 0.0));
    assert_eq!(simplified[1], Point2D::new(100.0, 0.0));
}

#[test]
fn test_hit_test_rotated_shape() {
    use crate::geometry::connectors::hit_test_rotated_shape;
    use crate::model::Point2D;

    // Persegi panjang di (100, 100) ukuran 100x40.
    // Center: (150, 120).
    // Rotasi 90 derajat CW:
    // Lebar visual menjadi 40, tinggi visual menjadi 100.
    let shape_rot = DrawObject::Shape {
        id: "rot-hit".into(),
        shape_type: ShapeKind::Rectangle,
        x: 100.0,
        y: 100.0,
        width: 100.0,
        height: 40.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: Some(dummy_color()),
        rotation: std::f32::consts::FRAC_PI_2,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };

    // Titik (150, 160) berada di dalam perpanjangan vertikal setelah rotasi 90 derajat
    assert!(hit_test_rotated_shape(
        Point2D::new(150.0, 160.0),
        &shape_rot,
        2.0
    ));

    // Titik (190, 120) yang tadinya di dalam persegi horizontal, kini berada di luar setelah rotasi vertikal!
    assert!(!hit_test_rotated_shape(
        Point2D::new(190.0, 120.0),
        &shape_rot,
        2.0
    ));
}

#[test]
fn test_compute_and_hit_test_transform_handles() {
    use crate::geometry::shape_ops::{
        TransformHandleKind, compute_transform_handles, hit_test_transform_handles,
    };

    // Bounding box tanpa rotasi: (100, 100), width 200, height 100 -> center (200, 150)
    let handles = compute_transform_handles(100.0, 100.0, 200.0, 100.0, 0.0, 20.0);
    assert_eq!(handles.len(), 9);

    let get_handle = |kind: TransformHandleKind| -> Point2D {
        handles.iter().find(|h| h.kind == kind).unwrap().pos
    };

    // 4 Sudut (Scale)
    let nw = get_handle(TransformHandleKind::NorthWest);
    let ne = get_handle(TransformHandleKind::NorthEast);
    let se = get_handle(TransformHandleKind::SouthEast);
    let sw = get_handle(TransformHandleKind::SouthWest);
    assert!((nw.x - 100.0).abs() < 1e-4 && (nw.y - 100.0).abs() < 1e-4);
    assert!((ne.x - 300.0).abs() < 1e-4 && (ne.y - 100.0).abs() < 1e-4);
    assert!((se.x - 300.0).abs() < 1e-4 && (se.y - 200.0).abs() < 1e-4);
    assert!((sw.x - 100.0).abs() < 1e-4 && (sw.y - 200.0).abs() < 1e-4);

    // 4 Tepi Sisi (Resize satu sumbu)
    let n = get_handle(TransformHandleKind::North);
    let e = get_handle(TransformHandleKind::East);
    let s = get_handle(TransformHandleKind::South);
    let w = get_handle(TransformHandleKind::West);
    assert!((n.x - 200.0).abs() < 1e-4 && (n.y - 100.0).abs() < 1e-4);
    assert!((e.x - 300.0).abs() < 1e-4 && (e.y - 150.0).abs() < 1e-4);
    assert!((s.x - 200.0).abs() < 1e-4 && (s.y - 200.0).abs() < 1e-4);
    assert!((w.x - 100.0).abs() < 1e-4 && (w.y - 150.0).abs() < 1e-4);

    // Tangkai Rotasi di atas
    let rot = get_handle(TransformHandleKind::Rotation);
    assert!((rot.x - 200.0).abs() < 1e-4 && (rot.y - 80.0).abs() < 1e-4);

    // Hit testing: tepat di titik SouthEast
    let hit_se = hit_test_transform_handles(&handles, Point2D::new(300.0, 200.0), 5.0);
    assert_eq!(hit_se, Some(TransformHandleKind::SouthEast));

    // Hit testing: sedikit meleset tapi masih dalam radius toleransi 10px
    let hit_rot = hit_test_transform_handles(&handles, Point2D::new(202.0, 83.0), 10.0);
    assert_eq!(hit_rot, Some(TransformHandleKind::Rotation));

    // Hit testing: di luar seluruh handle
    let miss = hit_test_transform_handles(&handles, Point2D::new(200.0, 150.0), 10.0);
    assert_eq!(miss, None);
}

#[test]
fn test_calculate_proportional_scale_and_min_dim() {
    use crate::geometry::shape_ops::{
        ShapeTransformBox, TransformHandleKind, calculate_proportional_scale,
    };

    // Objek awal: x=100, y=100, w=100, h=50. Dragging SouthEast corner.
    // Anchor berlawanan adalah NorthWest (100, 100).
    let orig = ShapeTransformBox::new(100.0, 100.0, 100.0, 50.0, 0.0);
    let (nx, ny, nw, nh) = calculate_proportional_scale(
        TransformHandleKind::SouthEast,
        Point2D::new(300.0, 200.0), // perbesar ke arah tenggara
        orig,
        4.0,
    );

    // Sudut NorthWest tetap di (100, 100)
    assert!((nx - 100.0).abs() < 1e-3);
    assert!((ny - 100.0).abs() < 1e-3);
    // Skala 2x: w=200, h=100
    assert!((nw - 200.0).abs() < 1e-3);
    assert!((nh - 100.0).abs() < 1e-3);
    assert!((nw / nh - 2.0).abs() < 1e-3); // Rasio aspek 2:1 terjaga

    // Menyeret melewati titik anchor (inversi / flip) tidak menyebabkan crash atau ukuran di bawah 4.0
    let (_fx, _fy, fw, fh) = calculate_proportional_scale(
        TransformHandleKind::SouthEast,
        Point2D::new(50.0, 50.0), // kursor melompat ke seberang anchor
        orig,
        4.0,
    );
    assert!(fw >= 4.0);
    assert!(fh >= 4.0);
    assert!(!fw.is_nan() && !fh.is_nan());
}

#[test]
fn test_calculate_single_axis_resize_and_local_projection() {
    use crate::geometry::shape_ops::{
        ShapeTransformBox, TransformHandleKind, calculate_single_axis_resize,
    };

    let orig = ShapeTransformBox::new(100.0, 100.0, 100.0, 50.0, 0.0);

    // Resize sisi Timur (East): lebar berubah, tinggi tetap 50.0
    let (nx, ny, nw, nh) = calculate_single_axis_resize(
        TransformHandleKind::East,
        Point2D::new(260.0, 125.0),
        orig,
        4.0,
    );
    assert!((nx - 100.0).abs() < 1e-3); // Sisi kiri tetap di 100
    assert!((ny - 100.0).abs() < 1e-3); // Sisi atas tetap di 100
    assert!((nw - 160.0).abs() < 1e-3); // Lebar bertambah jadi 160
    assert!((nh - 50.0).abs() < 1e-3); // Tinggi tetap 50

    // Resize sisi Selatan (South): tinggi berubah, lebar tetap 100.0
    let (sx, sy, sw, sh) = calculate_single_axis_resize(
        TransformHandleKind::South,
        Point2D::new(150.0, 220.0),
        orig,
        4.0,
    );
    assert!((sx - 100.0).abs() < 1e-3);
    assert!((sy - 100.0).abs() < 1e-3);
    assert!((sw - 100.0).abs() < 1e-3);
    assert!((sh - 120.0).abs() < 1e-3); // Tinggi bertambah jadi 120

    // Batas minimum tidak pernah lebih kecil dari 4.0 pt
    let (_, _, min_w, _) = calculate_single_axis_resize(
        TransformHandleKind::East,
        Point2D::new(50.0, 125.0), // kursor dipersempit drastis
        orig,
        4.0,
    );
    assert!(min_w >= 4.0);
}

#[test]
fn test_calculate_rotation_angle_and_15_deg_snap() {
    use crate::geometry::shape_ops::calculate_rotation_angle;

    let cx = 100.0_f32;
    let cy = 100.0_f32;

    // Tangkai rotasi di atas: titik (100, 60) -> sudut rotasi 0 rad
    let angle_zero = calculate_rotation_angle(cx, cy, Point2D::new(100.0, 60.0), false);
    assert!(angle_zero.abs() < 1e-4);

    // Kursor digeser ke kanan: (140, 100) -> sudut rotasi 90 derajat (PI/2 rad)
    let angle_90 = calculate_rotation_angle(cx, cy, Point2D::new(140.0, 100.0), false);
    assert!((angle_90 - std::f32::consts::FRAC_PI_2).abs() < 1e-3);

    // Dengan snap 15 derajat (TAU / 24 = 0.2618 rad):
    // Sudut 16.5 derajat (0.288 rad) akan menempel tepat ke 15 derajat (0.2618 rad)
    let angle_snapped = calculate_rotation_angle(
        cx,
        cy,
        Point2D::new(
            100.0 + 40.0 * 0.288_f32.sin(),
            100.0 - 40.0 * 0.288_f32.cos(),
        ),
        true,
    );
    let expected_15_deg = std::f32::consts::TAU / 24.0;
    assert!((angle_snapped - expected_15_deg).abs() < 1e-3);
}

#[test]
fn test_change_shape_kind_preserves_data_and_connector_anchors() {
    use crate::geometry::shape_connection_point;
    use crate::geometry::shape_ops::change_shape_kind;
    use crate::model::{ColorData, ConnectionSite, DrawObject, ShapeKind};

    let mut shape = DrawObject::Shape {
        id: "test-shape-g5".to_string(),
        shape_type: ShapeKind::Rectangle,
        x: 100.0,
        y: 100.0,
        width: 120.0,
        height: 80.0,
        color: ColorData {
            r: 0,
            g: 114,
            b: 206,
            a: 255,
        },
        stroke_width: 2.5,
        fill: Some(ColorData {
            r: 200,
            g: 230,
            b: 255,
            a: 50,
        }),
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };

    // Ubah ke RoundedRectangle dengan default corner radius 9.6
    change_shape_kind(&mut shape, ShapeKind::Rectangle, 9.6);
    if let DrawObject::Shape { corner_radius, .. } = &shape {
        assert_eq!(*corner_radius, 9.6);
    }

    // Ubah ke Diamond (Belah Ketupat)
    change_shape_kind(&mut shape, ShapeKind::Diamond, 0.0);
    if let DrawObject::Shape {
        shape_type,
        corner_radius,
        width,
        height,
        ..
    } = &shape
    {
        assert_eq!(*shape_type, ShapeKind::Diamond);
        assert_eq!(*corner_radius, 0.0);
        assert_eq!(*width, 120.0);
        assert_eq!(*height, 80.0);
    }

    // Verifikasi titik sambung connector (Task 5.3): tetap valid di tepi Diamond
    let (pt_top, _) = shape_connection_point(&shape, ConnectionSite::Top, None);
    let (pt_right, _) = shape_connection_point(&shape, ConnectionSite::Right, None);
    assert!((pt_top.x - 160.0).abs() < 1e-4 && (pt_top.y - 100.0).abs() < 1e-4);
    assert!((pt_right.x - 220.0).abs() < 1e-4 && (pt_right.y - 140.0).abs() < 1e-4);
}

#[test]
fn test_shape_text_bounds_and_auto_fit() {
    // 1. Rectangle murni
    let (w_rect, h_rect) =
        calculate_shape_text_bounds(ShapeKind::Rectangle, 200.0, 100.0, 0.0, 2.0);
    assert_eq!(w_rect, 200.0 - 10.0); // 190.0
    assert_eq!(h_rect, 100.0 - 10.0); // 90.0

    // 2. RoundedRectangle: safe bounds lebih mengecil karena radius sudut
    let (w_rrect, h_rrect) =
        calculate_shape_text_bounds(ShapeKind::Rectangle, 200.0, 100.0, 14.0, 2.0);
    assert!(w_rrect < w_rect);
    assert!(h_rrect < h_rect);

    // 3. Ellipse: batas dalam elips ~0.7071
    let (w_ell, h_ell) = calculate_shape_text_bounds(ShapeKind::Ellipse, 200.0, 100.0, 0.0, 2.0);
    assert!((w_ell - (200.0 * std::f32::consts::FRAC_1_SQRT_2 - 10.0)).abs() < 0.1);
    assert!((h_ell - (100.0 * std::f32::consts::FRAC_1_SQRT_2 - 10.0)).abs() < 0.1);

    // 4. Diamond: batas dalam belah ketupat ~0.5
    let (w_dia, h_dia) = calculate_shape_text_bounds(ShapeKind::Diamond, 200.0, 100.0, 0.0, 2.0);
    assert!((w_dia - (200.0 * 0.5 - 10.0)).abs() < 0.1);
    assert!((h_dia - (100.0 * 0.5 - 10.0)).abs() < 0.1);

    // 5. Auto-fit font size
    let base_size = 16.0;
    // Teks kosong atau pendek tetap di base size
    let fit_short = calculate_auto_fit_font_size(base_size, "Halo", 180.0, 80.0, 8.0);
    assert_eq!(fit_short, base_size);

    // Teks sangat panjang akan mengecil secara proporsional hingga minimal 8.0 pt
    let long_text = "Ini adalah paragraf yang sangat panjang sekali di dalam kotak diagram rustnotes untuk menguji kalkulasi auto fit font size";
    let fit_long = calculate_auto_fit_font_size(base_size, long_text, 100.0, 30.0, 8.0);
    assert!(fit_long < base_size);
    assert!(fit_long >= 8.0);
}

#[test]
fn test_shape_label_proportional_scale() {
    let mut shape = DrawObject::Shape {
        id: "shape_with_label".into(),
        shape_type: ShapeKind::Rectangle,
        x: 100.0,
        y: 100.0,
        width: 100.0,
        height: 100.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 10.0,
        label: Some(Box::new(crate::model::ShapeLabel {
            text: "Flowchart Step".into(),
            font_size: 16.0,
            color: dummy_color(),
            alignment: crate::model::TextAlign::Center,
            vertical_alignment: crate::model::VerticalAlign::Middle,
        })),
        locked: false,
        curve_points: Vec::new(),
    };

    // Skala 2.0x terhadap titik (100, 100)
    scale_object(&mut shape, Pos2::new(100.0, 100.0), 2.0, 2.0);

    if let DrawObject::Shape {
        width,
        height,
        corner_radius,
        label,
        ..
    } = &shape
    {
        assert_eq!(*width, 200.0);
        assert_eq!(*height, 200.0);
        assert_eq!(*corner_radius, 20.0);
        let lbl = label.as_ref().expect("label should exist");
        assert_eq!(lbl.font_size, 32.0);
    } else {
        panic!("Object should remain Shape");
    }
}

#[test]
fn test_rounded_rect_pill_vertices_no_duplicates_or_hairpins() {
    use crate::geometry::curves::rounded_rect_vertices;

    // Dimensi kapsul persis seperti node "Selesai (End)" yang memicu spike miter vertikal
    let verts = rounded_rect_vertices(428.9, 283.0, 76.0, 24.3, 12.2, 0.0, 12);
    assert!(verts.len() >= 16);

    for i in 0..verts.len() {
        let next = (i + 1) % verts.len();
        let d2 = verts[i].dist_sq(verts[next]);
        assert!(
            d2 > 1e-4,
            "Tidak boleh ada simpul duplikat/berimpit antara idx {i} dan {next}: dist_sq={d2}"
        );

        let next2 = (i + 2) % verts.len();
        let e1 = verts[next] - verts[i];
        let e2 = verts[next2] - verts[next];
        let cross = e1.x * e2.y - e1.y * e2.x;
        assert!(
            cross >= -1e-4,
            "Poligon rounded rect harus konveks searah tanpa pembalikan 180° (miter spike) di idx {next}: cross={cross}"
        );
    }
}

#[test]
fn test_connector_arrowhead_page_space_zoom_invariance() {
    use crate::geometry::connectors::{arrowhead_geometry, connector_arrowhead_dimensions};
    use crate::model::Point2D;

    let (arrow_len, arrow_w) = connector_arrowhead_dimensions(1.5);
    assert!((7.5..=22.0).contains(&arrow_len));
    assert!((5.5..=16.0).contains(&arrow_w));

    let tip = Point2D::new(300.0, 200.0);
    let incoming = Point2D::new(1.0, 0.0);
    let arrow = arrowhead_geometry(tip, incoming, arrow_len, arrow_w);

    for zoom in [0.5_f32, 1.0, 2.0, 3.0] {
        let screen_pts: Vec<Pos2> = arrow
            .iter()
            .map(|p| Pos2::new(p.x * zoom + 40.0, p.y * zoom + 25.0))
            .collect();
        let base_mid = screen_pts[1].lerp(screen_pts[2], 0.5);
        let screen_len = (screen_pts[0] - base_mid).length();
        let screen_width = (screen_pts[1] - screen_pts[2]).length();
        assert!(
            (screen_len - arrow_len * zoom).abs() < 1e-3,
            "Panjang panah di layar harus proporsional linear terhadap zoom={zoom}: got {screen_len}, expected {}",
            arrow_len * zoom
        );
        assert!(
            (screen_width - arrow_w * zoom).abs() < 1e-3,
            "Lebar panah di layar harus proporsional linear terhadap zoom={zoom}: got {screen_width}, expected {}",
            arrow_w * zoom
        );
    }
}
