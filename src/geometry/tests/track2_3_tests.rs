use super::*;
use crate::geometry::*;
use crate::model::{
    ConnectionSite, DrawObject, FontFamilyPreset, Point2D, ShapeKind, StrokePoint, StrokeStyle,
    TextAlign,
};
use eframe::egui::{Color32, Pos2};

#[test]
fn test_track2_basic_strokes_and_dense_samples() {
    // 1. Single-point stroke
    let single = vec![StrokePoint::new(40.0, 40.0, 0.7)];
    let m_single = tessellate_stroke(&single, 4.0, Color32::BLACK, |p| p);
    assert_mesh_valid_and_finite(&m_single, "single-point");

    // 2. Very short stroke (0.15 pt)
    let very_short = vec![
        StrokePoint::new(50.0, 50.0, 0.6),
        StrokePoint::new(50.15, 50.0, 0.6),
    ];
    let m_short = tessellate_stroke(&very_short, 3.0, Color32::BLACK, |p| p);
    assert_mesh_valid_and_finite(&m_short, "very-short");

    // 3. Horizontal, Vertical, Diagonal, Long Straight
    let horiz = vec![
        StrokePoint::new(10.0, 20.0, 0.5),
        StrokePoint::new(110.0, 20.0, 0.5),
    ];
    let vert = vec![
        StrokePoint::new(20.0, 10.0, 0.5),
        StrokePoint::new(20.0, 110.0, 0.5),
    ];
    let diag = vec![
        StrokePoint::new(10.0, 10.0, 0.5),
        StrokePoint::new(90.0, 90.0, 0.5),
    ];
    let long_straight: Vec<StrokePoint> = (0..=20)
        .map(|i| StrokePoint::new(i as f32 * 25.0, 100.0, 0.6))
        .collect();

    for (name, stroke) in [
        ("horizontal", &horiz),
        ("vertical", &vert),
        ("diagonal", &diag),
        ("long-straight", &long_straight),
    ] {
        let smoothed = smooth_stroke_points(stroke, 3);
        let mesh = tessellate_stroke(&smoothed, 3.5, Color32::BLACK, |p| p);
        assert_mesh_valid_and_finite(&mesh, name);
    }

    // 4. Curved stroke & Dense input samples
    let dense_curve: Vec<StrokePoint> = (0..=200)
        .map(|i| {
            let t = i as f32 * 0.05;
            StrokePoint::new(20.0 + t * 15.0, 100.0 + (t * 2.0).sin() * 25.0, 0.6)
        })
        .collect();
    let smoothed_dense = smooth_stroke_points(&dense_curve, 3);
    let m_dense = tessellate_stroke(&smoothed_dense, 3.0, Color32::BLACK, |p| p);
    assert_mesh_valid_and_finite(&m_dense, "dense-curve");
}

#[test]
fn test_track2_adaptive_smoothing_corner_preservation_and_no_overshoot() {
    // 1. Sudut lancip tajam (V-shape) wajib mempertahankan titik puncak tanpa tumpul berlebihan
    let v_corner = vec![
        StrokePoint::new(10.0, 10.0, 0.6),
        StrokePoint::new(30.0, 60.0, 0.8), // Puncak tajam V
        StrokePoint::new(50.0, 10.0, 0.6),
    ];
    let smoothed_v = smooth_stroke_points(&v_corner, 4);
    assert_eq!(smoothed_v.first().unwrap().to_pos2(), Pos2::new(10.0, 10.0));
    assert_eq!(smoothed_v.last().unwrap().to_pos2(), Pos2::new(50.0, 10.0));
    assert!(
        smoothed_v
            .iter()
            .any(|p| (p.x - 30.0).abs() < 1e-3 && (p.y - 60.0).abs() < 1e-3),
        "Sudut lancip tajam (30, 60) tidak boleh tumpul akibat smoothing"
    );

    // 2. Sudut siku-siku 90 derajat pada garis panjang tidak boleh memotong sudut jauh dari titik belok
    let l_corner = vec![
        StrokePoint::new(0.0, 0.0, 0.5),
        StrokePoint::new(100.0, 0.0, 0.5),
        StrokePoint::new(100.0, 100.0, 0.5),
    ];
    let smoothed_l = smooth_stroke_points(&l_corner, 4);
    let min_dist_to_corner = smoothed_l
        .iter()
        .map(|p| (p.to_pos2() - Pos2::new(100.0, 0.0)).length())
        .fold(f32::INFINITY, f32::min);
    assert!(
        min_dist_to_corner < 4.5,
        "Sudut 90 derajat pada segmen panjang harus tetap dekat dengan titik sudut (100,0), aktual: {min_dist_to_corner}"
    );

    // 3. Bebas overshoot (Convex-hull property): seluruh titik hasil smoothing harus berada di dalam bounding box titik asli
    let wave = vec![
        StrokePoint::new(0.0, 50.0, 0.4),
        StrokePoint::new(25.0, 80.0, 0.7),
        StrokePoint::new(50.0, 20.0, 0.9),
        StrokePoint::new(75.0, 80.0, 0.5),
        StrokePoint::new(100.0, 50.0, 0.3),
    ];
    let smoothed_wave = smooth_stroke_points(&wave, 5);
    for pt in &smoothed_wave {
        assert!(
            pt.x >= 0.0 - 1e-4 && pt.x <= 100.0 + 1e-4,
            "Overshoot X terdeteksi: {}",
            pt.x
        );
        assert!(
            pt.y >= 20.0 - 1e-4 && pt.y <= 80.0 + 1e-4,
            "Overshoot Y terdeteksi: {}",
            pt.y
        );
    }
}

#[test]
fn test_track2_pressure_sanitization_stabilization_and_transitions() {
    // 1. Nilai pressure tidak valid (NaN, Infinity, negatif, > 1.0) harus disanitasi dengan aman
    assert!((sanitize_pressure(f32::NAN) - 0.5).abs() < 1e-4);
    assert!((sanitize_pressure(f32::INFINITY) - 0.5).abs() < 1e-4);
    assert!((sanitize_pressure(-3.0) - 0.05).abs() < 1e-4);
    assert!((sanitize_pressure(5.0) - 1.0).abs() < 1e-4);

    let r_nan = stroke_radius_at_pressure(4.0, f32::NAN, false);
    let r_neg_w = stroke_radius_at_pressure(-10.0, -2.0, false);
    assert!(r_nan.is_finite() && r_nan >= 0.5);
    assert!(r_neg_w.is_finite() && r_neg_w >= 0.5);

    // 2. Gradual pressure increase & decrease
    let ramp_up: Vec<StrokePoint> = (0..=10)
        .map(|i| StrokePoint::new(i as f32 * 10.0, 50.0, 0.1 + i as f32 * 0.09))
        .collect();
    let smoothed_up = smooth_stroke_points(&ramp_up, 3);
    assert!(
        smoothed_up.last().unwrap().pressure > smoothed_up.first().unwrap().pressure,
        "Gradual pressure increase harus tercermin pada hasil smoothing"
    );
    for w in smoothed_up.windows(2) {
        assert!(
            w[1].pressure + 1e-4 >= w[0].pressure,
            "Gradual pressure increase harus monoton naik tanpa osilasi"
        );
    }

    // 3. Peredaman spike noise 1-sampel vs pelestarian perubahan tajam
    let noisy = vec![
        StrokePoint::new(0.0, 0.0, 0.50),
        StrokePoint::new(10.0, 0.0, 0.62), // Noise spike kecil lalu langsung turun kembali
        StrokePoint::new(20.0, 0.0, 0.50),
    ];
    let stabilized = stabilize_stroke_pressures(&noisy);
    assert!(
        stabilized[1] < 0.62 && stabilized[1] > 0.50,
        "Spike noise 1-sampel harus diredam oleh stabilize_stroke_pressures"
    );

    let intentional_step = vec![
        StrokePoint::new(0.0, 0.0, 0.20),
        StrokePoint::new(10.0, 0.0, 0.90),
        StrokePoint::new(20.0, 0.0, 0.90),
    ];
    let step_stabilized = stabilize_stroke_pressures(&intentional_step);
    assert!((step_stabilized[1] - 0.90).abs() < 1e-4);
}

#[test]
fn test_track2_tessellation_round_cap_round_join_zoom_and_self_intersection() {
    // 1. Round join pada sudut tajam 90 derajat & hairpin 170 derajat tidak menghasilkan lonjakan miter berlebihan
    let sharp_turn = vec![
        StrokePoint::new(20.0, 20.0, 1.0),
        StrokePoint::new(60.0, 20.0, 1.0),
        StrokePoint::new(25.0, 24.0, 1.0), // Belokan balik tajam (~173 derajat)
    ];
    let base_width = 10.0; // Radius = 5.0
    let mesh = tessellate_stroke(&sharp_turn, base_width, Color32::BLACK, |p| p);
    assert_mesh_valid_and_finite(&mesh, "sharp-hairpin-join");

    // Tidak boleh ada vertex yang melampaui radius r = 5.0 (+ toleransi kecil) dari titik sudut (60, 20) ke arah kanan
    let max_x = mesh
        .vertices
        .iter()
        .map(|v| v.pos.x)
        .fold(f32::NEG_INFINITY, f32::max);
    assert!(
        max_x <= 60.0 + 5.0 + 0.2,
        "Round join tidak boleh menghasilkan lonjakan miter di luar radius (max_x = {max_x})"
    );
    assert!(
        max_x >= 60.0 + 4.5,
        "Round join harus mempertahankan ketebalan penuh radius pada puncak belokan (max_x = {max_x})"
    );

    // 2. Konsistensi geometri pada berbagai tingkat zoom (0.4x, 1.0x, 2.5x) untuk garis tipis & tebal
    let curve_pts = smooth_stroke_points(
        &[
            StrokePoint::new(10.0, 10.0, 0.3),
            StrokePoint::new(30.0, 40.0, 0.8),
            StrokePoint::new(50.0, 15.0, 0.4),
            StrokePoint::new(80.0, 45.0, 1.0),
        ],
        3,
    );
    for &width in &[1.0_f32, 4.0_f32, 16.0_f32] {
        let page_mesh = tessellate_stroke(&curve_pts, width, Color32::BLACK, |p| p);
        assert_mesh_valid_and_finite(&page_mesh, "page-mesh");
        for &zoom in &[0.4_f32, 1.0_f32, 2.5_f32] {
            let origin = Pos2::new(50.0, -30.0);
            let direct_mesh = tessellate_stroke(&curve_pts, width * zoom, Color32::BLACK, |p| {
                origin + eframe::egui::Vec2::new(p.x * zoom, p.y * zoom)
            });
            assert_eq!(
                page_mesh.vertices.len(),
                direct_mesh.vertices.len(),
                "Jumlah vertex harus konsisten pada width={width}, zoom={zoom}"
            );
            for (vp, vd) in page_mesh.vertices.iter().zip(direct_mesh.vertices.iter()) {
                let expected = origin + eframe::egui::Vec2::new(vp.pos.x * zoom, vp.pos.y * zoom);
                assert!((expected.x - vd.pos.x).abs() < 1e-3);
                assert!((expected.y - vd.pos.y).abs() < 1e-3);
            }
        }
    }
}

#[test]
fn test_track2_tessellation_performance_and_vertex_count_benchmark() {
    // 1. Garis lurus 50 titik
    let straight_pts: Vec<StrokePoint> = (0..50)
        .map(|i| StrokePoint::new(i as f32 * 4.0, 50.0, 0.6))
        .collect();
    // 2. Kurva gelombang kompleks 500 titik
    let complex_pts: Vec<StrokePoint> = (0..500)
        .map(|i| {
            let t = i as f32 * 0.08;
            let p = 0.25 + 0.70 * (t * 0.5).sin().abs();
            StrokePoint::new(t * 10.0, 150.0 + t.sin() * 30.0, p)
        })
        .collect();

    let start = std::time::Instant::now();
    let smoothed_straight = smooth_stroke_points(&straight_pts, 3);
    let mesh_straight = tessellate_stroke(&smoothed_straight, 3.0, Color32::BLACK, |p| p);

    let smoothed_complex = smooth_stroke_points(&complex_pts, 3);
    let mesh_complex = tessellate_stroke(&smoothed_complex, 3.5, Color32::BLACK, |p| p);
    let elapsed = start.elapsed();

    assert_mesh_valid_and_finite(&mesh_straight, "benchmark-straight");
    assert_mesh_valid_and_finite(&mesh_complex, "benchmark-complex");
    assert!(
        elapsed.as_millis() < 50,
        "Smoothing + tessellation 500-point complex stroke harus sangat cepat (< 50ms), aktual: {elapsed:?}"
    );
}

#[test]
fn test_track3_precision_stroke_hit_testing_and_pressure() {
    // 1. Single-point stroke (dot) & Short stroke
    let dot = DrawObject::Stroke {
        id: "t3-dot".into(),
        points: vec![StrokePoint::new(100.0, 100.0, 0.8)],
        color: dummy_color(),
        width: 10.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    let expected_dot_r = stroke_radius_at_pressure(10.0, 0.8, false);
    assert!(hit_test_object(&dot, Pos2::new(100.0, 100.0), 0.0));
    assert!(hit_test_object(
        &dot,
        Pos2::new(100.0 + expected_dot_r - 0.1, 100.0),
        0.0
    ));
    assert!(!hit_test_object(
        &dot,
        Pos2::new(100.0 + expected_dot_r + 1.5, 100.0),
        0.5
    ));

    // 2. Variable-pressure stroke: tipis di awal (pressure 0.05) -> tebal di akhir (pressure 1.0)
    let tapered = DrawObject::Stroke {
        id: "t3-tapered".into(),
        points: vec![
            StrokePoint::new(0.0, 50.0, 0.05),
            StrokePoint::new(100.0, 50.0, 1.0),
        ],
        color: dummy_color(),
        width: 20.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    // Pada x=5 (dekat awal, r ~ 4.5), titik y=58 (offset 8.0) berada di luar radius tipis
    assert!(!hit_test_object(&tapered, Pos2::new(5.0, 58.0), 0.5));
    // Pada x=95 (dekat akhir, r ~ 12.1), titik y=58 (offset 8.0) berada di dalam radius tebal!
    assert!(hit_test_object(&tapered, Pos2::new(95.0, 58.0), 0.5));

    // 3. Curved stroke: hit-testing mengikuti jalur kurva terhaluskan (Chaikin), bukan sekadar titik mentah
    let arch = DrawObject::Stroke {
        id: "t3-arch".into(),
        points: vec![
            StrokePoint::new(0.0, 0.0, 0.7),
            StrokePoint::new(0.0, 80.0, 0.7),
            StrokePoint::new(80.0, 80.0, 0.7),
            StrokePoint::new(80.0, 0.0, 0.7),
        ],
        color: dummy_color(),
        width: 4.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    let samples = stroke_visual_samples(match &arch {
        DrawObject::Stroke { points, .. } => points,
        _ => unreachable!(),
    });
    for sp in &samples {
        assert!(
            hit_test_object(&arch, sp.to_pos2(), 0.5),
            "Setiap titik pada sampel visual kanonik harus terdeteksi oleh hit_test_object"
        );
    }

    // 4. Konsistensi toleransi pada berbagai tingkat zoom (0.5x, 1.0x, 2.5x)
    for &zoom in &[0.5_f32, 1.0_f32, 2.5_f32] {
        let screen_tol = 6.0;
        let page_tol = screen_tol / zoom;
        assert!(hit_test_object(
            &tapered,
            Pos2::new(50.0, 50.0 + page_tol),
            page_tol
        ));
    }
}

#[test]
fn test_track3_shape_and_curve_hit_testing() {
    // 1. ShapeKind::Curve dengan curve_points melengkung ke atas (0,0) -> (50,80) -> (100,0)
    let curve_shape = DrawObject::Shape {
        id: "t3-curve".into(),
        shape_type: ShapeKind::Curve,
        x: 0.0,
        y: 0.0,
        width: 100.0,
        height: 80.0,
        color: dummy_color(),
        stroke_width: 4.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: vec![
            Point2D::new(0.0, 0.0),
            Point2D::new(50.0, 80.0),
            Point2D::new(100.0, 0.0),
        ],
    };
    // Titik puncak kurva di (50, 80) harus HIT
    assert!(hit_test_object(&curve_shape, Pos2::new(50.0, 80.0), 3.0));
    // Titik tengah garis lurus imajiner antara ujung (50, 0) jauh dari lengkungan kurva dan harus MISS!
    assert!(!hit_test_object(&curve_shape, Pos2::new(50.0, 0.0), 3.0));

    // 2. ShapeKind::Rectangle dengan corner_radius besar (40.0 pada kotak 100x100)
    let rounded_rect = DrawObject::Shape {
        id: "t3-rrect".into(),
        shape_type: ShapeKind::Rectangle,
        x: 0.0,
        y: 0.0,
        width: 100.0,
        height: 100.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: Some(dummy_color()),
        rotation: 0.0,
        corner_radius: 40.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    // Pusat dan sisi lurus harus HIT
    assert!(hit_test_object(&rounded_rect, Pos2::new(50.0, 50.0), 2.0));
    assert!(hit_test_object(&rounded_rect, Pos2::new(50.0, 0.5), 2.0));
    // Sudut lancip bounding box (99, 99) berada jauh di luar busur corner_radius=40 dan harus MISS!
    assert!(!hit_test_object(&rounded_rect, Pos2::new(99.0, 99.0), 2.0));

    // 3. Hollow Rectangle berukuran sangat kecil (4x4) dengan toleransi lebih besar (6.0) tidak boleh gagal akibat shrink inversion
    let tiny_hollow_rect = DrawObject::Shape {
        id: "t3-tiny-rect".into(),
        shape_type: ShapeKind::Rectangle,
        x: 50.0,
        y: 50.0,
        width: 4.0,
        height: 4.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    assert!(hit_test_object(
        &tiny_hollow_rect,
        Pos2::new(50.0, 52.0),
        6.0
    ));

    // 4. Ellipse dengan rasio aspek ekstrem (rx = 150, ry = 15)
    let wide_ellipse = DrawObject::Shape {
        id: "t3-wide-ellipse".into(),
        shape_type: ShapeKind::Ellipse,
        x: 50.0,
        y: 85.0,
        width: 300.0,
        height: 30.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    // Tepat di tepi kanan ekstrem (350, 100) + offset 3.0 -> HIT dengan tol 5.0
    assert!(hit_test_object(&wide_ellipse, Pos2::new(353.0, 100.0), 5.0));
    // Tepat di tepi atas (200, 85) - offset 3.0 -> HIT dengan tol 5.0
    assert!(hit_test_object(&wide_ellipse, Pos2::new(200.0, 82.0), 5.0));
    // Di bagian tengah kosong elips berongga (200, 100) -> jarak ke tepi terdekat adalah 14.0 -> MISS dengan tol 5.0
    assert!(!hit_test_object(
        &wide_ellipse,
        Pos2::new(200.0, 100.0),
        5.0
    ));
}

#[test]
fn test_track3_rotated_objects_hit_testing_and_bounds() {
    let angles = [
        0.0_f32,
        std::f32::consts::FRAC_PI_4,
        std::f32::consts::FRAC_PI_2,
        std::f32::consts::PI,
        1.15_f32,
    ];
    for &angle in &angles {
        // 1. Rotated Hollow Diamond
        let diamond = DrawObject::Shape {
            id: "t3-rot-diamond".into(),
            shape_type: ShapeKind::Diamond,
            x: 100.0,
            y: 100.0,
            width: 120.0,
            height: 60.0,
            color: dummy_color(),
            stroke_width: 3.0,
            fill: None,
            rotation: angle,
            corner_radius: 0.0,
            label: None,
            locked: false,
            curve_points: Vec::new(),
        };
        let verts = object_boundary_vertices(&diamond);
        let b = object_bounds(&diamond);
        for &v in &verts {
            assert!(
                b.contains(v),
                "Simpul batas objek berotasi ({v:?}) wajib berada di dalam object_bounds ({b:?}) pada sudut {angle}"
            );
            assert!(
                hit_test_object(&diamond, v, 1.0),
                "Simpul batas objek berotasi wajib terkena hit_test_object pada sudut {angle}"
            );
        }
        // Pusat diamond berongga (160, 130) harus MISS
        assert!(!hit_test_object(&diamond, Pos2::new(160.0, 130.0), 2.0));

        // 2. Rotated Text, StickyNote, Image, Equation
        let text_obj = DrawObject::Text {
            id: "t3-rot-text".into(),
            x: 200.0,
            y: 200.0,
            text: "Precision Geometry".into(),
            font_size: 20.0,
            color: dummy_color(),
            rotation: angle,
            font_family: FontFamilyPreset::SansSerif,
            bold: false,
            italic: false,
            alignment: TextAlign::Left,
        };
        let t_verts = object_boundary_vertices(&text_obj);
        let t_center = Pos2::new(
            (t_verts[0].x + t_verts[2].x) * 0.5,
            (t_verts[0].y + t_verts[2].y) * 0.5,
        );
        assert!(hit_test_object(&text_obj, t_center, 1.0));

        let eq_obj = DrawObject::Equation {
            id: "t3-rot-eq".into(),
            latex: r"\frac{a^2 + b^2}{c}".into(),
            x: 300.0,
            y: 250.0,
            font_size: 22.0,
            scale: 1.0,
            color: dummy_color(),
            rotation: angle,
            locked: false,
        };
        let eq_verts = object_boundary_vertices(&eq_obj);
        let eq_center = Pos2::new(
            (eq_verts[0].x + eq_verts[2].x) * 0.5,
            (eq_verts[0].y + eq_verts[2].y) * 0.5,
        );
        assert!(hit_test_object(&eq_obj, eq_center, 1.0));
    }
}

#[test]
fn test_track3_geometric_primitives_edge_cases() {
    // 1. segments_cross edge cases
    let a = Pos2::new(0.0, 0.0);
    let b = Pos2::new(10.0, 0.0);

    // Endpoint touching
    assert!(segments_cross(
        a,
        b,
        Pos2::new(10.0, 0.0),
        Pos2::new(10.0, 10.0)
    ));
    // T-junction (endpoint di tengah segmen lain)
    assert!(segments_cross(
        a,
        b,
        Pos2::new(5.0, 0.0),
        Pos2::new(5.0, 10.0)
    ));
    // Collinear overlapping
    assert!(segments_cross(
        a,
        b,
        Pos2::new(5.0, 0.0),
        Pos2::new(15.0, 0.0)
    ));
    assert!(segments_cross(
        a,
        b,
        Pos2::new(2.0, 0.0),
        Pos2::new(8.0, 0.0)
    ));
    // Collinear disjoint
    assert!(!segments_cross(
        a,
        b,
        Pos2::new(10.1, 0.0),
        Pos2::new(20.0, 0.0)
    ));
    // Degenerate zero-length segment di atas segmen lain vs di luar
    assert!(segments_cross(
        Pos2::new(4.0, 0.0),
        Pos2::new(4.0, 0.0),
        a,
        b
    ));
    assert!(!segments_cross(
        Pos2::new(4.0, 2.0),
        Pos2::new(4.0, 2.0),
        a,
        b
    ));

    // 2. point_in_polygon edge cases (boundary, vertices, repeated vertices, CW & CCW)
    let poly_with_dups = vec![
        Pos2::new(0.0, 0.0),
        Pos2::new(0.0, 0.0), // Duplikat simpul
        Pos2::new(100.0, 0.0),
        Pos2::new(100.0, 100.0),
        Pos2::new(100.0, 100.0), // Duplikat simpul
        Pos2::new(0.0, 100.0),
    ];
    // Tepat di simpul sudut
    assert!(point_in_polygon(Pos2::new(0.0, 0.0), &poly_with_dups));
    assert!(point_in_polygon(Pos2::new(100.0, 100.0), &poly_with_dups));
    // Tepat di tepi horizontal & vertikal
    assert!(point_in_polygon(Pos2::new(50.0, 0.0), &poly_with_dups));
    assert!(point_in_polygon(Pos2::new(100.0, 50.0), &poly_with_dups));
    assert!(point_in_polygon(Pos2::new(0.0, 50.0), &poly_with_dups));
    // Poligon urutan terbalik (CW vs CCW)
    let mut poly_rev = poly_with_dups.clone();
    poly_rev.reverse();
    assert!(point_in_polygon(Pos2::new(50.0, 50.0), &poly_rev));
    assert!(point_in_polygon(Pos2::new(50.0, 0.0), &poly_rev));
    assert!(!point_in_polygon(Pos2::new(150.0, 50.0), &poly_rev));

    // 3. segment_to_segment_dist & point_to_polygon_dist
    assert_eq!(
        segment_to_segment_dist(
            Pos2::new(0.0, 0.0),
            Pos2::new(10.0, 0.0),
            Pos2::new(5.0, -5.0),
            Pos2::new(5.0, 5.0)
        ),
        0.0
    );
    assert!(
        (segment_to_segment_dist(
            Pos2::new(0.0, 0.0),
            Pos2::new(10.0, 0.0),
            Pos2::new(0.0, 4.0),
            Pos2::new(10.0, 4.0)
        ) - 4.0)
            .abs()
            < 1e-4
    );
    assert_eq!(point_to_polygon_dist(Pos2::new(50.0, 50.0), &poly_rev), 0.0);
    assert!((point_to_polygon_dist(Pos2::new(106.0, 50.0), &poly_rev) - 6.0).abs() < 1e-4);
}

#[test]
fn test_track3_connector_routing_and_attached_hit_testing() {
    let shape_a = DrawObject::Shape {
        id: "t3-sa".into(),
        shape_type: ShapeKind::Rectangle,
        x: 50.0,
        y: 50.0,
        width: 80.0,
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
    let shape_b = DrawObject::Shape {
        id: "t3-sb".into(),
        shape_type: ShapeKind::Rectangle,
        x: 250.0,
        y: 170.0,
        width: 80.0,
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
    let conn = DrawObject::Connector {
        id: "t3-conn".into(),
        start: crate::model::ConnectorEnd::Attached {
            shape_id: "t3-sa".into(),
            site: ConnectionSite::Right,
        },
        end: crate::model::ConnectorEnd::Attached {
            shape_id: "t3-sb".into(),
            site: ConnectionSite::Left,
        },
        route: crate::model::ConnectorRoute::Orthogonal,
        control_points: Vec::new(),
        style: crate::model::ConnectorStyle {
            stroke_color: dummy_color(),
            stroke_width: 3.0,
            start_marker: crate::model::MarkerKind::None,
            end_marker: crate::model::MarkerKind::Arrow,
        },
        locked: false,
    };
    let objects = vec![shape_a, shape_b, conn.clone()];
    let poly = connector_polyline(&conn, &objects).expect("connector polyline");

    // Setiap titik sepanjang jalur orthogonal harus terdeteksi oleh hit_test_object_with_context
    for pt in &poly {
        assert!(
            hit_test_object_with_context(&conn, pt.to_pos2(), 2.0, Some(&objects)),
            "Titik jalur konektor {pt:?} harus terdeteksi oleh hit_test_object_with_context"
        );
    }
    // Titik jauh dari konektor harus MISS
    assert!(!hit_test_object_with_context(
        &conn,
        Pos2::new(10.0, 300.0),
        4.0,
        Some(&objects)
    ));
}

#[test]
fn test_track3_spatial_grid_equivalence_and_lifecycle() {
    let mut objects = vec![
        // 0: Horizontal line dengan height=0
        DrawObject::Shape {
            id: "sg-hline".into(),
            shape_type: ShapeKind::Line,
            x: 20.0,
            y: 40.0,
            width: 120.0,
            height: 0.0,
            color: dummy_color(),
            stroke_width: 0.0,
            fill: None,
            rotation: 0.0,
            corner_radius: 0.0,
            label: None,
            locked: false,
            curve_points: Vec::new(),
        },
        // 1: Variable-pressure curved stroke
        DrawObject::Stroke {
            id: "sg-stroke".into(),
            points: vec![
                StrokePoint::new(50.0, 50.0, 0.2),
                StrokePoint::new(120.0, 110.0, 0.9),
                StrokePoint::new(200.0, 60.0, 0.5),
            ],
            color: dummy_color(),
            width: 8.0,
            is_highlighter: false,
            style: StrokeStyle::Solid,
        },
        // 2: Rotated rounded rectangle
        DrawObject::Shape {
            id: "sg-rrect".into(),
            shape_type: ShapeKind::Rectangle,
            x: 180.0,
            y: 140.0,
            width: 110.0,
            height: 70.0,
            color: dummy_color(),
            stroke_width: 3.0,
            fill: Some(dummy_color()),
            rotation: 0.65,
            corner_radius: 16.0,
            label: None,
            locked: false,
            curve_points: Vec::new(),
        },
        // 3: Attached orthogonal connector
        DrawObject::Connector {
            id: "sg-conn".into(),
            start: crate::model::ConnectorEnd::Attached {
                shape_id: "sg-rrect".into(),
                site: ConnectionSite::Right,
            },
            end: crate::model::ConnectorEnd::Free { x: 420.0, y: 260.0 },
            route: crate::model::ConnectorRoute::Orthogonal,
            control_points: Vec::new(),
            style: crate::model::ConnectorStyle::default(),
            locked: false,
        },
    ];

    let mut grid = SpatialGrid::new(80.0);
    grid.rebuild(&objects);

    // Verifikasi ekuivalensi penuh antara SpatialGrid dan brute-force pada jaring titik uji
    let tol = 5.0;
    for gx in (0..=450).step_by(15) {
        for gy in (0..=300).step_by(15) {
            let p = Pos2::new(gx as f32, gy as f32);
            let grid_hits = grid.hit_test_all(&objects, p, tol);
            let brute_hits: Vec<usize> = objects
                .iter()
                .enumerate()
                .filter_map(|(i, obj)| {
                    hit_test_object_with_context(obj, p, tol, Some(&objects)).then_some(i)
                })
                .collect();
            assert_eq!(
                grid_hits, brute_hits,
                "SpatialGrid::hit_test_all harus identik dengan brute-force pada titik {p:?}"
            );
            let grid_top = grid.hit_test_topmost(&objects, p, tol).map(|(i, _)| i);
            let brute_top = brute_hits.last().copied();
            assert_eq!(grid_top, brute_top);
        }
    }

    // Mutasi objek (move, rotate, scale, delete) lalu rebuild
    translate_object(&mut objects[2], 60.0, 40.0);
    rotate_object(&mut objects[2], Pos2::new(250.0, 200.0), 0.4);
    scale_object(&mut objects[1], Pos2::new(50.0, 50.0), 1.3, 1.3);
    objects.remove(0);
    grid.rebuild(&objects);

    for gx in (0..=450).step_by(25) {
        for gy in (0..=300).step_by(25) {
            let p = Pos2::new(gx as f32, gy as f32);
            let grid_hits = grid.hit_test_all(&objects, p, tol);
            let brute_hits: Vec<usize> = objects
                .iter()
                .enumerate()
                .filter_map(|(i, obj)| {
                    hit_test_object_with_context(obj, p, tol, Some(&objects)).then_some(i)
                })
                .collect();
            assert_eq!(grid_hits, brute_hits);
        }
    }
}
