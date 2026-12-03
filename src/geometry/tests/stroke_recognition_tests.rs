use super::*;
use crate::geometry::*;
use crate::model::{DrawObject, FontFamilyPreset, ShapeKind, StrokePoint, StrokeStyle, TextAlign};
use eframe::egui::{Color32, Pos2, Rect};

#[test]
fn test_selection_frame_rotation_and_handles() {
    let shape = DrawObject::Shape {
        id: "rot_shape".into(),
        shape_type: ShapeKind::Rectangle,
        x: 150.0,
        y: 100.0,
        width: 100.0,
        height: 60.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: std::f32::consts::FRAC_PI_4, // 45 deg
        corner_radius: 0.0,
        curve_points: Vec::new(),
        locked: false,
        label: None,
    };

    let frame = SelectionFrame::from_objects(&[&shape], 20.0).expect("selection frame");
    assert!((frame.pivot.x - 200.0).abs() < 1e-3);
    assert!((frame.pivot.y - 130.0).abs() < 1e-3);
    assert!((frame.local_size.x - 100.0).abs() < 1e-3);
    assert!((frame.local_size.y - 60.0).abs() < 1e-3);
    assert!((frame.rotation - std::f32::consts::FRAC_PI_4).abs() < 1e-3);
    assert_eq!(frame.handles.len(), 9);

    // Sticky note selection frame preserves rotation
    let sticky = DrawObject::StickyNote {
        id: "rot_sticky".into(),
        x: 50.0,
        y: 50.0,
        width: 80.0,
        height: 80.0,
        text: "Hi".into(),
        color: dummy_color(),
        text_color: dummy_color(),
        font_size: 14.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
        rotation: 0.5,
    };
    let s_frame = SelectionFrame::from_objects(&[&sticky], 20.0).expect("sticky frame");
    assert!((s_frame.pivot.x - 90.0).abs() < 1e-3);
    assert!((s_frame.pivot.y - 90.0).abs() < 1e-3);
    assert!((s_frame.rotation - 0.5).abs() < 1e-3);

    // Multi-selection produces unified axis-aligned frame
    let multi = SelectionFrame::from_objects(&[&shape, &sticky], 20.0).expect("multi frame");
    assert_eq!(multi.rotation, 0.0);
    assert!(multi.local_size.x > 100.0);
}

#[test]
fn test_sticky_note_rotation_and_page_rotation() {
    let mut sticky = DrawObject::StickyNote {
        id: "sn_rot".into(),
        x: 100.0,
        y: 100.0,
        width: 200.0,
        height: 100.0,
        text: "Rotated Note".into(),
        color: dummy_color(),
        text_color: dummy_color(),
        font_size: 14.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
        rotation: 0.0,
    };

    // Initial bounds
    let b0 = object_bounds(&sticky);
    assert_eq!(b0.width(), 200.0);
    assert_eq!(b0.height(), 100.0);

    // Rotate 90 degrees around center (200.0, 150.0)
    let center = Pos2::new(200.0, 150.0);
    rotate_object(&mut sticky, center, std::f32::consts::FRAC_PI_2);

    if let DrawObject::StickyNote {
        width,
        height,
        rotation,
        ..
    } = &sticky
    {
        assert_eq!(*width, 200.0);
        assert_eq!(*height, 100.0);
        assert!((*rotation - std::f32::consts::FRAC_PI_2).abs() < 1e-3);
    } else {
        panic!("Expected StickyNote");
    }

    // Rotated bounds width and height are swapped in world AABB
    let b1 = object_bounds(&sticky);
    assert!((b1.width() - 100.0).abs() < 1e-2);
    assert!((b1.height() - 200.0).abs() < 1e-2);

    // Rotate page 90 degrees clockwise
    let mut page = crate::model::Page::new(crate::model::PageTemplate::Blank);
    page.width = 1000.0;
    page.height = 800.0;
    page.objects.push(sticky);
    rotate_page_content(&mut page, 90);
    if let DrawObject::StickyNote { rotation, .. } = &page.objects[0] {
        assert!((*rotation - std::f32::consts::PI).abs() < 1e-3);
    }
}

#[test]
fn test_smooth_stroke_points() {
    let pts = vec![
        StrokePoint {
            x: 0.0,
            y: 0.0,
            pressure: 0.5,
        },
        StrokePoint {
            x: 10.0,
            y: 20.0,
            pressure: 0.7,
        },
        StrokePoint {
            x: 30.0,
            y: 25.0,
            pressure: 0.9,
        },
        StrokePoint {
            x: 60.0,
            y: 10.0,
            pressure: 0.4,
        },
    ];

    let smoothed = smooth_stroke_points(&pts, 4);
    assert!(smoothed.len() > pts.len());

    // First point must match exactly
    assert_eq!(smoothed[0].x, pts[0].x);
    assert_eq!(smoothed[0].y, pts[0].y);

    // Last point must match exactly
    let last_idx = smoothed.len() - 1;
    assert_eq!(smoothed[last_idx].x, pts[pts.len() - 1].x);
    assert_eq!(smoothed[last_idx].y, pts[pts.len() - 1].y);

    // No NaNs
    for p in &smoothed {
        assert!(p.x.is_finite());
        assert!(p.y.is_finite());
        assert!(p.pressure.is_finite());
    }
}

#[test]
fn test_tessellate_stroke() {
    let pts = vec![
        StrokePoint {
            x: 0.0,
            y: 0.0,
            pressure: 0.5,
        },
        StrokePoint {
            x: 50.0,
            y: 50.0,
            pressure: 1.0,
        },
    ];

    let mesh = tessellate_stroke(&pts, 4.0, Color32::RED, |p| p);
    assert!(!mesh.vertices.is_empty());
    assert!(!mesh.indices.is_empty());
    assert_eq!(mesh.indices.len() % 3, 0); // Must be valid triangles
}

#[test]
fn test_tessellate_single_point_stroke_dot() {
    let single_pt = vec![StrokePoint {
        x: 100.0,
        y: 150.0,
        pressure: 0.8,
    }];

    // Test tessellation with different stroke styles
    for style in StrokeStyle::ALL {
        let mesh = tessellate_stroke_styled(&single_pt, 6.0, Color32::BLUE, false, style, |p| p);
        // Harus menghasilkan mesh dot melingkar
        assert!(
            !mesh.vertices.is_empty(),
            "Mesh vertices should not be empty for {style:?}"
        );
        assert!(
            !mesh.indices.is_empty(),
            "Mesh indices should not be empty for {style:?}"
        );
        assert_eq!(
            mesh.indices.len() % 3,
            0,
            "Indices must form valid triangles for {style:?}"
        );
    }
}

#[test]
fn test_tessellate_stroke_styles_continuous() {
    let pts = vec![
        StrokePoint {
            x: 0.0,
            y: 0.0,
            pressure: 0.5,
        },
        StrokePoint {
            x: 30.0,
            y: 0.0,
            pressure: 0.7,
        },
        StrokePoint {
            x: 60.0,
            y: 20.0,
            pressure: 0.9,
        },
        StrokePoint {
            x: 100.0,
            y: 40.0,
            pressure: 1.0,
        },
    ];

    for style in [
        StrokeStyle::Solid,
        StrokeStyle::Dashed,
        StrokeStyle::DashDot,
        StrokeStyle::Dotted,
    ] {
        let mesh = tessellate_stroke_styled(&pts, 4.0, Color32::BLACK, false, style, |p| p);
        assert!(
            !mesh.vertices.is_empty(),
            "Vertices should be generated for {style:?}"
        );
        assert!(
            !mesh.indices.is_empty(),
            "Indices should be generated for {style:?}"
        );
        assert_eq!(mesh.indices.len() % 3, 0);
    }
}

#[test]
fn test_single_point_stroke_bounds_and_hit_test() {
    let dot_obj = DrawObject::Stroke {
        id: "dot1".into(),
        points: vec![StrokePoint {
            x: 200.0,
            y: 300.0,
            pressure: 1.0,
        }],
        color: dummy_color(),
        width: 8.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };

    let b = object_bounds(&dot_obj);
    assert_ne!(b, Rect::NOTHING);
    assert_eq!(b.min, Pos2::new(196.0, 296.0));
    assert_eq!(b.max, Pos2::new(204.0, 304.0));

    // Hit test tepat di titik tengah
    assert!(hit_test_object(&dot_obj, Pos2::new(200.0, 300.0), 2.0));
    // Hit test di tepi lingkaran radius
    assert!(hit_test_object(&dot_obj, Pos2::new(203.0, 300.0), 2.0));
    // Miss jauh dari titik
    assert!(!hit_test_object(&dot_obj, Pos2::new(220.0, 300.0), 2.0));
}

#[test]
fn test_spatial_grid_matches_brute_force() {
    let objects = vec![
        DrawObject::Shape {
            id: "1".into(),
            shape_type: ShapeKind::Rectangle,
            x: 10.0,
            y: 10.0,
            width: 30.0,
            height: 30.0,
            color: dummy_color(),
            stroke_width: 2.0,
            fill: None,
            rotation: 0.0,
            corner_radius: 0.0,
            label: None,
            locked: false,
            curve_points: Vec::new(),
        },
        DrawObject::Shape {
            id: "2".into(),
            shape_type: ShapeKind::Rectangle,
            x: 250.0,
            y: 250.0,
            width: 40.0,
            height: 40.0,
            color: dummy_color(),
            stroke_width: 2.0,
            fill: None,
            rotation: 0.0,
            corner_radius: 0.0,
            label: None,
            locked: false,
            curve_points: Vec::new(),
        },
        DrawObject::Shape {
            id: "3".into(),
            shape_type: ShapeKind::Rectangle,
            x: 500.0,
            y: 500.0,
            width: 20.0,
            height: 20.0,
            color: dummy_color(),
            stroke_width: 2.0,
            fill: None,
            rotation: 0.0,
            corner_radius: 0.0,
            label: None,
            locked: false,
            curve_points: Vec::new(),
        },
    ];

    let mut grid = SpatialGrid::new(100.0);
    grid.rebuild(&objects);

    // Query point near object 1
    let query_pt = Pos2::new(25.0, 25.0);
    let tol = 10.0;
    let candidates = grid.query_point(query_pt, tol);

    // Brute force candidates
    let mut brute_force = Vec::new();
    for (i, obj) in objects.iter().enumerate() {
        let b = object_bounds(obj);
        if b.expand(tol).contains(query_pt) {
            brute_force.push(i);
        }
    }

    for idx in brute_force {
        assert!(
            candidates.contains(&idx),
            "SpatialGrid candidate query must include candidate {idx}"
        );
    }
}

#[test]
fn test_smooth_stroke_points_edge_cases() {
    let empty: Vec<StrokePoint> = Vec::new();
    assert_eq!(smooth_stroke_points(&empty, 4).len(), 0);

    let single = vec![StrokePoint {
        x: 10.0,
        y: 10.0,
        pressure: 1.0,
    }];
    assert_eq!(smooth_stroke_points(&single, 4).len(), 1);

    let pair = vec![
        StrokePoint {
            x: 0.0,
            y: 0.0,
            pressure: 0.5,
        },
        StrokePoint {
            x: 10.0,
            y: 10.0,
            pressure: 0.8,
        },
    ];
    assert_eq!(smooth_stroke_points(&pair, 4).len(), 2);
}

#[test]
fn test_spatial_grid_empty_query() {
    let objects: Vec<DrawObject> = Vec::new();
    let mut grid = SpatialGrid::new(100.0);
    grid.rebuild(&objects);
    let res = grid.query_point(Pos2::new(100.0, 100.0), 10.0);
    assert!(res.is_empty());
}

#[test]
fn test_continuous_coordinate_conversion() {
    // Page 1 origin at screen (100, 50), zoom = 1.5
    let origin_p1 = Pos2::new(100.0, 50.0);
    let zoom = 1.5;
    let screen_pt = Pos2::new(250.0, 200.0);
    let page_pt = screen_to_page_point(screen_pt, origin_p1, zoom);
    // rel_x = 150 / 1.5 = 100, rel_y = 150 / 1.5 = 100
    assert_eq!(page_pt, Pos2::new(100.0, 100.0));
    let roundtrip_screen = page_to_screen_point(page_pt, origin_p1, zoom);
    assert_eq!(roundtrip_screen, screen_pt);

    // Page 2 stacked vertically below page 1 (height 800 * 1.5 + 24 margin = 1224)
    let origin_p2 = Pos2::new(100.0, 50.0 + 1224.0);
    let screen_pt_p2 = Pos2::new(100.0 + 75.0, origin_p2.y + 150.0);
    let page_pt_p2 = screen_to_page_point(screen_pt_p2, origin_p2, zoom);
    assert_eq!(page_pt_p2, Pos2::new(50.0, 100.0));
}

#[test]
fn test_recognize_shape_line() {
    // Line from (10, 10) to (110, 10) with minor jitter
    let points = vec![
        StrokePoint::from(Pos2::new(10.0, 10.0)),
        StrokePoint::from(Pos2::new(30.0, 10.5)),
        StrokePoint::from(Pos2::new(50.0, 9.8)),
        StrokePoint::from(Pos2::new(70.0, 10.2)),
        StrokePoint::from(Pos2::new(90.0, 10.0)),
        StrokePoint::from(Pos2::new(100.0, 10.1)),
        StrokePoint::from(Pos2::new(105.0, 10.0)),
        StrokePoint::from(Pos2::new(110.0, 10.0)),
    ];

    let shape = recognize_shape(&points).expect("Should recognize straight line");
    assert_eq!(shape.kind, ShapeKind::Line);
}

#[test]
fn test_recognize_shape_circle() {
    // Circle around (100, 100) with radius 40
    let center = Pos2::new(100.0, 100.0);
    let radius = 40.0;
    let mut points = Vec::new();
    for i in 0..24 {
        let angle = (i as f32) * std::f32::consts::TAU / 24.0;
        let pt = Pos2::new(
            center.x + radius * angle.cos(),
            center.y + radius * angle.sin(),
        );
        points.push(StrokePoint::from(pt));
    }
    // close the loop
    points.push(points[0].clone());

    let shape = recognize_shape(&points).expect("Should recognize circle");
    assert_eq!(shape.kind, ShapeKind::Ellipse);
}

#[test]
fn test_recognize_shape_rectangle() {
    // Rectangle from (50, 50) to (150, 110)
    let mut points = Vec::new();
    // Top edge
    for x in [50.0, 75.0, 100.0, 125.0, 150.0] {
        points.push(StrokePoint::from(Pos2::new(x, 50.0)));
    }
    // Right edge
    for y in [65.0, 80.0, 95.0, 110.0] {
        points.push(StrokePoint::from(Pos2::new(150.0, y)));
    }
    // Bottom edge
    for x in [125.0, 100.0, 75.0, 50.0] {
        points.push(StrokePoint::from(Pos2::new(x, 110.0)));
    }
    // Left edge & close
    for y in [95.0, 80.0, 65.0, 50.0] {
        points.push(StrokePoint::from(Pos2::new(50.0, y)));
    }

    let shape = recognize_shape(&points).expect("Should recognize rectangle");
    assert_eq!(shape.kind, ShapeKind::Rectangle);
}

#[test]
fn test_recognize_shape_triangle() {
    // Triangle: (100, 20), (40, 120), (160, 120)
    let mut points = Vec::new();
    // Edge 1: top to bottom-left
    for t in 0..6 {
        let frac = t as f32 / 5.0;
        points.push(StrokePoint::from(Pos2::new(
            100.0 - 60.0 * frac,
            20.0 + 100.0 * frac,
        )));
    }
    // Edge 2: bottom-left to bottom-right
    for t in 1..6 {
        let frac = t as f32 / 5.0;
        points.push(StrokePoint::from(Pos2::new(40.0 + 120.0 * frac, 120.0)));
    }
    // Edge 3: bottom-right to top
    for t in 1..=5 {
        let frac = t as f32 / 5.0;
        points.push(StrokePoint::from(Pos2::new(
            160.0 - 60.0 * frac,
            120.0 - 100.0 * frac,
        )));
    }

    let shape = recognize_shape(&points).expect("Should recognize triangle");
    assert_eq!(shape.kind, ShapeKind::Triangle);
}

#[test]
fn test_recognize_shape_random_squiggle_none() {
    // Random squiggle points should NOT be recognized as clean shape
    let points = vec![
        StrokePoint::from(Pos2::new(10.0, 10.0)),
        StrokePoint::from(Pos2::new(20.0, 80.0)),
        StrokePoint::from(Pos2::new(60.0, 15.0)),
        StrokePoint::from(Pos2::new(30.0, 110.0)),
        StrokePoint::from(Pos2::new(90.0, 45.0)),
        StrokePoint::from(Pos2::new(15.0, 95.0)),
        StrokePoint::from(Pos2::new(80.0, 85.0)),
        StrokePoint::from(Pos2::new(40.0, 40.0)),
    ];

    let res = recognize_shape(&points);
    assert!(res.is_none());
}

#[test]
fn test_split_stroke_by_eraser_middle_split() {
    // Garis horizontal dari x=0 ke x=100 pada y=50
    let points: Vec<StrokePoint> = (0..=10)
        .map(|i| StrokePoint {
            x: i as f32 * 10.0,
            y: 50.0,
            pressure: 0.5,
        })
        .collect();

    // Penghapus di (50, 50) dengan radius 12 -> memotong sekitar x=38..62
    let split = split_stroke_by_eraser(&points, Pos2::new(50.0, 50.0), 12.0)
        .expect("Should hit and split stroke");
    assert_eq!(split.len(), 2);

    // Segmen pertama berakhir tepat di tepi kiri lingkaran (x ~ 38)
    let first_end = split[0].last().unwrap();
    assert!((first_end.x - 38.0).abs() < 0.1);

    // Segmen kedua dimulai tepat di tepi kanan lingkaran (x ~ 62)
    let second_start = split[1].first().unwrap();
    assert!((second_start.x - 62.0).abs() < 0.1);
}

#[test]
fn test_split_stroke_by_eraser_long_single_segment() {
    // Satu segmen panjang dari (0, 0) ke (100, 0)
    let points = vec![
        StrokePoint {
            x: 0.0,
            y: 0.0,
            pressure: 0.4,
        },
        StrokePoint {
            x: 100.0,
            y: 0.0,
            pressure: 0.8,
        },
    ];

    // Penghapus di tengah (50, 0) radius 10 -> memotong 1 segmen menjadi 2 segmen: [0..40] dan [60..100]
    let split = split_stroke_by_eraser(&points, Pos2::new(50.0, 0.0), 10.0)
        .expect("Should split single long segment");
    assert_eq!(split.len(), 2);
    assert!((split[0].last().unwrap().x - 40.0).abs() < 0.1);
    assert!((split[1].first().unwrap().x - 60.0).abs() < 0.1);
}

#[test]
fn test_split_stroke_by_eraser_miss_and_full_erase() {
    let points = vec![
        StrokePoint {
            x: 10.0,
            y: 10.0,
            pressure: 0.5,
        },
        StrokePoint {
            x: 20.0,
            y: 10.0,
            pressure: 0.5,
        },
        StrokePoint {
            x: 30.0,
            y: 10.0,
            pressure: 0.5,
        },
    ];

    // Jauh di luar goresan -> None
    assert!(split_stroke_by_eraser(&points, Pos2::new(100.0, 100.0), 10.0).is_none());

    // Radius besar menutupi seluruh goresan -> Some(vec![])
    let full =
        split_stroke_by_eraser(&points, Pos2::new(20.0, 10.0), 50.0).expect("Should hit stroke");
    assert!(full.is_empty());
}

#[test]
fn test_palm_rejection_filter() {
    let existing = vec![StrokePoint {
        x: 100.0,
        y: 100.0,
        pressure: 0.6,
    }];

    // Gerakan normal pena dekat titik sebelumnya -> diterima (false)
    assert!(!should_reject_palm_input(
        &existing,
        Pos2::new(105.0, 104.0),
        0.016,
        false
    ));

    // Multi-touch aktif saat menulis -> ditolak sebagai sentuhan telapak tangan (true)
    assert!(should_reject_palm_input(
        &existing,
        Pos2::new(105.0, 104.0),
        0.016,
        true
    ));

    // Lompatan jarak ekstrem (> 180pt) dalam waktu sangat singkat (< 80ms) -> ditolak (true)
    assert!(should_reject_palm_input(
        &existing,
        Pos2::new(400.0, 450.0),
        0.010,
        false
    ));
}

#[test]
fn test_handwriting_ocr_recognition() {
    // Buat goresan tulisan tangan untuk huruf "H" (2 garis vertikal + 1 garis horizontal)
    // diikuti huruf "I" (1 garis vertikal)
    let h_left = DrawObject::Stroke {
        id: "h1".into(),
        points: vec![
            StrokePoint::from(Pos2::new(20.0, 20.0)),
            StrokePoint::from(Pos2::new(20.0, 70.0)),
        ],
        color: dummy_color(),
        width: 3.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    let h_right = DrawObject::Stroke {
        id: "h2".into(),
        points: vec![
            StrokePoint::from(Pos2::new(45.0, 20.0)),
            StrokePoint::from(Pos2::new(45.0, 70.0)),
        ],
        color: dummy_color(),
        width: 3.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    let h_bar = DrawObject::Stroke {
        id: "h3".into(),
        points: vec![
            StrokePoint::from(Pos2::new(20.0, 45.0)),
            StrokePoint::from(Pos2::new(45.0, 45.0)),
        ],
        color: dummy_color(),
        width: 3.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    let i_vert = DrawObject::Stroke {
        id: "i1".into(),
        points: vec![
            StrokePoint::from(Pos2::new(65.0, 20.0)),
            StrokePoint::from(Pos2::new(65.0, 70.0)),
        ],
        color: dummy_color(),
        width: 3.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };

    let objects = vec![h_left, h_right, h_bar, i_vert];
    let ocr = recognize_handwriting_from_strokes(&objects);
    assert_eq!(ocr, "HI");
}

#[test]
fn test_recognize_shape_right_triangle_and_scalene_triangle() {
    // 1. Segitiga Siku-Siku (RightTriangle) dengan sudut siku di kiri-bawah: (40, 20) -> (40, 120) -> (160, 120)
    let mut right_pts = Vec::new();
    for t in 0..=6 {
        let f = t as f32 / 6.0;
        right_pts.push(StrokePoint::from(Pos2::new(40.0, 20.0 + 100.0 * f)));
    }
    for t in 1..=6 {
        let f = t as f32 / 6.0;
        right_pts.push(StrokePoint::from(Pos2::new(40.0 + 120.0 * f, 120.0)));
    }
    for t in 1..=6 {
        let f = t as f32 / 6.0;
        right_pts.push(StrokePoint::from(Pos2::new(
            160.0 - 120.0 * f,
            120.0 - 100.0 * f,
        )));
    }
    let rec_right = recognize_shape(&right_pts).expect("Should recognize right triangle");
    assert_eq!(rec_right.kind, ShapeKind::RightTriangle);

    // 2. Segitiga Sembarang (ScaleneTriangle): (30, 25) -> (180, 60) -> (75, 140)
    let v0 = Pos2::new(30.0, 25.0);
    let v1 = Pos2::new(180.0, 60.0);
    let v2 = Pos2::new(75.0, 140.0);
    let mut scalene_pts = Vec::new();
    for (a, b) in [(v0, v1), (v1, v2), (v2, v0)] {
        for t in 0..6 {
            let f = t as f32 / 6.0;
            scalene_pts.push(StrokePoint::from(Pos2::new(
                a.x + (b.x - a.x) * f,
                a.y + (b.y - a.y) * f,
            )));
        }
    }
    scalene_pts.push(StrokePoint::from(v0));
    let rec_scalene = recognize_shape(&scalene_pts).expect("Should recognize scalene triangle");
    assert!(matches!(
        rec_scalene.kind,
        ShapeKind::ScaleneTriangle { .. }
    ));
}

#[test]
fn test_recognize_shape_parallelogram() {
    // Jajar Genjang (Parallelogram): (70, 40) -> (190, 40) -> (150, 110) -> (30, 110)
    let c0 = Pos2::new(70.0, 40.0);
    let c1 = Pos2::new(190.0, 40.0);
    let c2 = Pos2::new(150.0, 110.0);
    let c3 = Pos2::new(30.0, 110.0);
    let mut para_pts = Vec::new();
    for (a, b) in [(c0, c1), (c1, c2), (c2, c3), (c3, c0)] {
        for t in 0..6 {
            let f = t as f32 / 6.0;
            para_pts.push(StrokePoint::from(Pos2::new(
                a.x + (b.x - a.x) * f,
                a.y + (b.y - a.y) * f,
            )));
        }
    }
    para_pts.push(StrokePoint::from(c0));

    let rec_para = recognize_shape(&para_pts).expect("Should recognize parallelogram");
    assert_eq!(rec_para.kind, ShapeKind::Parallelogram);
}
