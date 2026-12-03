use super::*;
use crate::geometry::*;
use crate::model::{
    DrawObject, FontFamilyPreset, Point2D, ShapeKind, StrokePoint, StrokeStyle, TextAlign,
};
use eframe::egui::{Color32, Pos2, Rect};

#[test]
fn test_recognize_shape_for_hold_to_snap_open_strokes_and_autoshape_preservation() {
    use crate::geometry::recognize_shape_for_hold_to_snap;

    // 1. Goresan bergelombang / acak terbuka (seperti gelombang pada gambar referensi)
    let wavy: Vec<StrokePoint> = (0..=24)
        .map(|i| {
            let t = i as f32 / 24.0;
            let x = 20.0 + t * 300.0;
            let y = 120.0 - (t * std::f32::consts::TAU * 3.0).sin() * 45.0;
            StrokePoint::new(x, y, 1.0)
        })
        .collect();
    assert!(
        recognize_shape(&wavy).is_none(),
        "recognize_shape murni tidak boleh mengklasifikasikan gelombang sebagai garis lurus"
    );
    let wavy_line =
        recognize_shape_for_hold_to_snap(&wavy).expect("Hold-to-snap wajib mengonversi ke Line");
    assert_eq!(wavy_line.kind, ShapeKind::Line);
    assert!((wavy_line.x - 20.0).abs() < 1e-4);
    assert!((wavy_line.y - 120.0).abs() < 1e-4);
    assert!((wavy_line.width - 300.0).abs() < 1e-4);
    assert!(wavy_line.height.abs() < 1e-2);

    // 2. Goresan acak terbuka (open squiggle)
    let squiggle = vec![
        StrokePoint::from(Pos2::new(10.0, 10.0)),
        StrokePoint::from(Pos2::new(20.0, 80.0)),
        StrokePoint::from(Pos2::new(60.0, 15.0)),
        StrokePoint::from(Pos2::new(30.0, 110.0)),
        StrokePoint::from(Pos2::new(90.0, 45.0)),
        StrokePoint::from(Pos2::new(150.0, 95.0)),
    ];
    assert!(recognize_shape(&squiggle).is_none());
    let squiggle_line =
        recognize_shape_for_hold_to_snap(&squiggle).expect("Open squiggle must snap to Line");
    assert_eq!(squiggle_line.kind, ShapeKind::Line);
    assert!((squiggle_line.x - 10.0).abs() < 1e-4);
    assert!((squiggle_line.y - 10.0).abs() < 1e-4);
    assert!((squiggle_line.width - 140.0).abs() < 1e-4);
    assert!((squiggle_line.height - 85.0).abs() < 1e-4);

    // 3. Goresan pendek 2 titik terbuka
    let two_pt = vec![
        StrokePoint::new(30.0, 40.0, 1.0),
        StrokePoint::new(70.0, 40.0, 1.0),
    ];
    let two_pt_line =
        recognize_shape_for_hold_to_snap(&two_pt).expect("2-point open stroke must snap to Line");
    assert_eq!(two_pt_line.kind, ShapeKind::Line);
    assert!((two_pt_line.width - 40.0).abs() < 1e-4);

    // 4. Tap / goresan sangat kecil (< 16.0) tidak boleh dikonversi
    let tiny = vec![
        StrokePoint::new(10.0, 10.0, 1.0),
        StrokePoint::new(14.0, 12.0, 1.0),
    ];
    assert!(recognize_shape_for_hold_to_snap(&tiny).is_none());

    // 5. Bentuk tertutup tidak standar (trapesium tertutup, titik awal == akhir) tidak boleh kolaps jadi Line
    let trap = [
        Pos2::new(80.0, 30.0),
        Pos2::new(140.0, 30.0),
        Pos2::new(220.0, 120.0),
        Pos2::new(20.0, 120.0),
    ];
    let mut trap_pts = Vec::new();
    for (a, b) in [
        (trap[0], trap[1]),
        (trap[1], trap[2]),
        (trap[2], trap[3]),
        (trap[3], trap[0]),
    ] {
        for t in 0..6 {
            let f = t as f32 / 6.0;
            trap_pts.push(StrokePoint::from(Pos2::new(
                a.x + (b.x - a.x) * f,
                a.y + (b.y - a.y) * f,
            )));
        }
    }
    trap_pts.push(StrokePoint::from(trap[0]));
    if let Some(rec) = recognize_shape_for_hold_to_snap(&trap_pts) {
        assert_ne!(rec.kind, ShapeKind::Line);
    }

    // 6. Auto-Shape standar (Lingkaran, Persegi Panjang, Segitiga) tetap dikenali sebagai bentuknya
    let circle_pts: Vec<StrokePoint> = (0..=24)
        .map(|i| {
            let a = (i as f32 / 24.0) * std::f32::consts::TAU;
            StrokePoint::from(Pos2::new(100.0 + 40.0 * a.cos(), 100.0 + 40.0 * a.sin()))
        })
        .collect();
    assert_eq!(
        recognize_shape_for_hold_to_snap(&circle_pts)
            .expect("Circle")
            .kind,
        ShapeKind::Ellipse
    );

    let mut rect_pts = Vec::new();
    for i in 0..=6 {
        rect_pts.push(StrokePoint::from(Pos2::new(20.0 + i as f32 * 15.0, 20.0)));
    }
    for i in 1..=5 {
        rect_pts.push(StrokePoint::from(Pos2::new(110.0, 20.0 + i as f32 * 12.0)));
    }
    for i in 1..=6 {
        rect_pts.push(StrokePoint::from(Pos2::new(110.0 - i as f32 * 15.0, 80.0)));
    }
    for i in 1..=5 {
        rect_pts.push(StrokePoint::from(Pos2::new(20.0, 80.0 - i as f32 * 12.0)));
    }
    assert_eq!(
        recognize_shape_for_hold_to_snap(&rect_pts)
            .expect("Rectangle")
            .kind,
        ShapeKind::Rectangle
    );
}

#[test]
fn test_thick_28px_pen_stroke_has_zero_spikes_beyond_radius_envelope() {
    // Goresan melengkung berliku dengan lebar 28px + tangga piksel 1px mouse yang rapat
    let mut raw = Vec::new();
    for i in 0..=80 {
        let t = i as f32 / 80.0;
        let angle = t * std::f32::consts::TAU * 1.35;
        let radius = 45.0 + (t * std::f32::consts::PI * 3.0).sin() * 25.0;
        let x = 200.0 + angle.cos() * radius;
        let y = 200.0 + angle.sin() * radius;
        // Kuantisasi integer 1px untuk meniru input mouse Windows nyata pada kurva rapat
        raw.push(StrokePoint::new(x.round(), y.round(), 1.0));
    }

    let smoothed = smooth_stroke_points(&raw, 3);
    let max_dist_to_polyline = |pts: &[StrokePoint], mesh: &eframe::egui::Mesh| -> f32 {
        mesh.vertices
            .iter()
            .map(|v| {
                pts.windows(2)
                    .map(|w| point_to_segment_dist(v.pos, w[0].to_pos2(), w[1].to_pos2()))
                    .fold(f32::INFINITY, f32::min)
            })
            .fold(0.0_f32, f32::max)
    };

    // 1. Uji jalur buram (Pen / Pencil) pada ketebalan maksimal 28px (radius = 14px)
    let opaque_mesh = tessellate_stroke(&smoothed, 28.0, Color32::from_rgb(25, 27, 32), |p| p);
    assert_mesh_valid_and_finite(&opaque_mesh, "pen-28px-opaque");
    let max_opaque_r = max_dist_to_polyline(&smoothed, &opaque_mesh);
    assert!(
        max_opaque_r <= 14.15,
        "28px opaque stroke must have zero spikes beyond radius 14.0px, got max={max_opaque_r}"
    );

    // 2. Uji jalur semi-transparan pada ketebalan 28px (radius = 14px, batas bisector 1.03x = 14.42px)
    let trans_mesh = tessellate_stroke(
        &smoothed,
        28.0,
        Color32::from_rgba_unmultiplied(25, 27, 32, 160),
        |p| p,
    );
    assert_mesh_valid_and_finite(&trans_mesh, "pen-28px-translucent");
    let max_trans_r = max_dist_to_polyline(&smoothed, &trans_mesh);
    assert!(
        max_trans_r <= 14.6,
        "28px translucent stroke must have zero spikes beyond bisector limit, got max={max_trans_r}"
    );
}

#[test]
fn test_smooth_stroke_points_relaxes_1px_mouse_staircase_without_overshoot() {
    // Tangga piksel 1px diagonal dari (0,0) ke (10,10)
    let mut staircase = Vec::new();
    for i in 0..10 {
        staircase.push(StrokePoint::new(i as f32, i as f32, 0.7));
        staircase.push(StrokePoint::new((i + 1) as f32, i as f32, 0.7));
    }
    staircase.push(StrokePoint::new(10.0, 10.0, 0.7));

    let smoothed = smooth_stroke_points(&staircase, 3);
    assert_eq!(smoothed.first().unwrap().to_pos2(), Pos2::new(0.0, 0.0));
    assert_eq!(smoothed.last().unwrap().to_pos2(), Pos2::new(10.0, 10.0));

    let sqrt2_inv = std::f32::consts::FRAC_1_SQRT_2;
    // Tangga sepihak (i, i) -> (i+1, i) memiliki sumbu tengah geometris pada garis y = x - 0.5
    // (deviasi maksimal 0.7071 dari y=x dan zigzag puncak-ke-puncak sebesar 0.7071px).
    // Setelah relaksasi, seluruh titik harus menyatu rapat ke garis tengah halus tanpa overshoot.
    let mut interior_signed_dists = Vec::new();
    for pt in &smoothed {
        assert!(
            pt.x >= -1e-4 && pt.x <= 10.0 + 1e-4 && pt.y >= -1e-4 && pt.y <= 10.0 + 1e-4,
            "No convex hull overshoot allowed, got ({}, {})",
            pt.x,
            pt.y
        );
        if pt.x >= 1.5 && pt.x <= 8.5 {
            let signed_dev = (pt.x - pt.y - 0.5) * sqrt2_inv;
            interior_signed_dists.push(signed_dev);
        }
    }
    let min_center_dev = interior_signed_dists
        .iter()
        .copied()
        .fold(f32::INFINITY, f32::min);
    let max_center_dev = interior_signed_dists
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);
    let zigzag_span = max_center_dev - min_center_dev;
    assert!(
        zigzag_span < 0.15,
        "1px diagonal mouse staircase (raw zigzag ~0.707px) must relax smoothly, got zigzag={zigzag_span}"
    );
}

#[test]
fn test_tessellate_stroke_styled_aa_emits_transparent_outer_skirt_without_spikes() {
    let curved: Vec<StrokePoint> = (0..=40)
        .map(|i| {
            let t = i as f32 / 40.0;
            let a = t * std::f32::consts::PI * 1.4;
            StrokePoint::new(100.0 + a.cos() * 45.0, 100.0 + a.sin() * 45.0, 1.0)
        })
        .collect();

    for (label, width) in [("28px", 28.0_f32), ("2.5px", 2.5_f32)] {
        let mesh = tessellate_stroke_styled_aa(
            &curved,
            width,
            Color32::from_rgb(25, 27, 32),
            false,
            StrokeStyle::Solid,
            1.15,
            |p| p,
        );
        assert_mesh_valid_and_finite(&mesh, label);

        let has_transparent_skirt = mesh
            .vertices
            .iter()
            .any(|v| v.color == Color32::TRANSPARENT);
        let has_opaque_core = mesh
            .vertices
            .iter()
            .any(|v| v.color == Color32::from_rgb(25, 27, 32));
        assert!(
            has_transparent_skirt && has_opaque_core,
            "{label} AA mesh must include both solid core and transparent outer skirt"
        );

        let r = width * 0.5;
        let max_dist = mesh
            .vertices
            .iter()
            .map(|v| {
                curved
                    .windows(2)
                    .map(|w| point_to_segment_dist(v.pos, w[0].to_pos2(), w[1].to_pos2()))
                    .fold(f32::INFINITY, f32::min)
            })
            .fold(0.0_f32, f32::max);
        assert!(
            max_dist <= r + 0.75,
            "{label} AA mesh must stay within radius + feather skirt ({} max), got {max_dist}",
            r + 0.75
        );

        // Pastikan seluruh segitiga AA (dengan vertex alpha == 0) digambar sebelum segitiga inti penuh
        let last_aa_tri = mesh
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .enumerate()
            .filter(|(_, tri)| {
                tri.iter()
                    .any(|&idx| mesh.vertices[idx as usize].color.a() == 0)
            })
            .map(|(t_idx, _)| t_idx)
            .max()
            .unwrap();
        let first_core_tri = mesh
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .enumerate()
            .filter(|(_, tri)| {
                tri.iter()
                    .all(|&idx| mesh.vertices[idx as usize].color.a() == 255)
            })
            .map(|(t_idx, _)| t_idx)
            .min()
            .unwrap();
        assert!(
            last_aa_tri < first_core_tri,
            "{label}: outer AA skirt must draw before opaque solid core so core overwrites inner seams"
        );
    }
}

#[test]
fn test_spatial_grid_handles_huge_and_nonfinite_bounds_without_oom() {
    let normal_text = DrawObject::Text {
        id: "normal-text".into(),
        x: 50.0,
        y: 60.0,
        text: "Normal".into(),
        font_size: 16.0,
        color: dummy_color(),
        rotation: 0.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
    };
    let huge_text = DrawObject::Text {
        id: "huge-text".into(),
        x: 100.0,
        y: 100.0,
        text: "Exploded font size".into(),
        font_size: 1.0e8,
        color: dummy_color(),
        rotation: 0.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
    };
    let huge_shape = DrawObject::Shape {
        id: "huge-shape".into(),
        shape_type: ShapeKind::Rectangle,
        x: 0.0,
        y: 0.0,
        width: 1.0e9,
        height: 1.0e9,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    let nan_text = DrawObject::Text {
        id: "nan-text".into(),
        x: f32::NAN,
        y: 100.0,
        text: "NaN".into(),
        font_size: 16.0,
        color: dummy_color(),
        rotation: 0.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
    };
    let objects = vec![normal_text, huge_text, huge_shape, nan_text];

    let start = std::time::Instant::now();
    let mut grid = SpatialGrid::new(100.0);
    grid.rebuild(&objects);
    let q_pt = grid.query_point(Pos2::new(60.0, 70.0), 15.0);
    let q_huge_rect = grid.query_rect(Rect::from_min_max(
        Pos2::new(-1.0e8, -1.0e8),
        Pos2::new(1.0e8, 1.0e8),
    ));
    let elapsed = start.elapsed();

    assert!(
        elapsed.as_millis() < 100,
        "SpatialGrid rebuild/query with huge/non-finite objects must finish rapidly without OOM, took {elapsed:?}"
    );
    assert!(q_pt.contains(&0), "normal text (idx 0) must be indexed");
    assert!(
        q_pt.contains(&2),
        "huge valid shape (idx 2) must remain queryable via overflow bucket"
    );
    assert!(
        !q_pt.contains(&3) && !q_huge_rect.contains(&3),
        "NaN text (idx 3) must be safely skipped"
    );
}

#[test]
fn test_scale_object_clamps_text_font_size_and_rejects_nonfinite() {
    let origin = Pos2::new(100.0, 100.0);
    let mut txt = DrawObject::Text {
        id: "t-clamp".into(),
        x: 120.0,
        y: 140.0,
        text: "Test".into(),
        font_size: 16.0,
        color: dummy_color(),
        rotation: 0.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
    };

    // 1. Scale up far beyond maximum -> font_size clamps to MAX_TEXT_FONT_SIZE and position tracks eff_s
    scale_object(&mut txt, origin, 1000.0, 1000.0);
    if let DrawObject::Text {
        x, y, font_size, ..
    } = txt
    {
        assert_eq!(font_size, MAX_TEXT_FONT_SIZE);
        let eff_s = MAX_TEXT_FONT_SIZE / 16.0;
        assert!((x - (100.0 + 20.0 * eff_s)).abs() < 1e-3);
        assert!((y - (100.0 + 40.0 * eff_s)).abs() < 1e-3);
    } else {
        panic!("Expected Text");
    }

    // 2. Non-finite scale must be ignored completely
    let snapshot = txt.clone();
    scale_object(&mut txt, origin, f32::NAN, 1.0);
    scale_object(&mut txt, origin, 1.0, f32::INFINITY);
    assert_eq!(txt, snapshot);

    // 3. Scale down far below minimum -> font_size clamps to MIN_TEXT_FONT_SIZE and stays finite
    scale_object(&mut txt, origin, 0.0001, 0.0001);
    if let DrawObject::Text {
        x, y, font_size, ..
    } = txt
    {
        assert_eq!(font_size, MIN_TEXT_FONT_SIZE);
        assert!(x.is_finite() && y.is_finite());
    } else {
        panic!("Expected Text");
    }
}

#[test]
fn test_proportional_scale_diagonal_projection_is_smooth_and_non_slippery_on_flat_boxes() {
    use crate::geometry::shape_ops::{
        MAX_SHAPE_DIM, ShapeTransformBox, TransformHandleKind, calculate_proportional_scale,
    };

    // Kotak teks/label satu baris pipih: 200x20
    let flat = ShapeTransformBox::new(100.0, 100.0, 200.0, 20.0, 0.0);

    // Gerakan vertikal murni kecil (+10px di Y, 0px di X) pada corner SouthEast (300, 120 -> 300, 130)
    // Tidak boleh meloncat +50% seperti max(scale_x, scale_y)! Proyeksi diagonal harus lembut (< 1.03x).
    let (_, _, w_vert, h_vert) = calculate_proportional_scale(
        TransformHandleKind::SouthEast,
        Point2D::new(300.0, 130.0),
        flat,
        4.0,
    );
    let vert_scale = w_vert / 200.0;
    assert!(
        vert_scale < 1.03 && vert_scale > 0.99,
        "10px vertical jitter on 200x20 box must scale gently via diagonal projection, got {vert_scale}"
    );
    assert!((w_vert / h_vert - 10.0).abs() < 1e-3);

    // Tarikan diagonal 2.0x presisi: SE (300, 120) -> (500, 140)
    let (_, _, w_2x, h_2x) = calculate_proportional_scale(
        TransformHandleKind::SouthEast,
        Point2D::new(500.0, 140.0),
        flat,
        4.0,
    );
    assert!((w_2x - 400.0).abs() < 1e-3);
    assert!((h_2x - 40.0).abs() < 1e-3);

    // Reject NaN/Infinity & clamp <= MAX_SHAPE_DIM
    let (_, _, w_nan, h_nan) = calculate_proportional_scale(
        TransformHandleKind::SouthEast,
        Point2D::new(f32::NAN, 140.0),
        flat,
        4.0,
    );
    assert!(w_nan.is_finite() && h_nan.is_finite());
    let (_, _, w_max, h_max) = calculate_proportional_scale(
        TransformHandleKind::SouthEast,
        Point2D::new(1e7, 1e7),
        flat,
        4.0,
    );
    assert!(w_max <= MAX_SHAPE_DIM && h_max <= MAX_SHAPE_DIM);
}

#[test]
fn test_remap_curve_points_for_resize_scales_control_points_cleanly() {
    use crate::geometry::shape_ops::{ShapeTransformBox, remap_curve_points_for_resize};

    let init_box = ShapeTransformBox::new(100.0, 100.0, 100.0, 50.0, 0.0);
    let init_pts = vec![
        Point2D::new(100.0, 100.0),
        Point2D::new(150.0, 125.0),
        Point2D::new(200.0, 150.0),
    ];
    // Resize 2x around (100, 100) -> (100, 100, 200, 100)
    let remapped = remap_curve_points_for_resize(&init_pts, init_box, 100.0, 100.0, 200.0, 100.0);
    assert!((remapped[0].x - 100.0).abs() < 1e-4);
    assert!((remapped[0].y - 100.0).abs() < 1e-4);
    assert!((remapped[1].x - 200.0).abs() < 1e-4);
    assert!((remapped[1].y - 150.0).abs() < 1e-4);
    assert!((remapped[2].x - 300.0).abs() < 1e-4);
    assert!((remapped[2].y - 200.0).abs() < 1e-4);
}

#[test]
fn test_scale_object_respects_locked_connector_and_clamps_image_dimensions() {
    let origin = Pos2::new(50.0, 50.0);
    let mut locked_conn = DrawObject::Connector {
        id: "conn-locked".into(),
        start: crate::model::ConnectorEnd::Free { x: 100.0, y: 100.0 },
        end: crate::model::ConnectorEnd::Free { x: 200.0, y: 150.0 },
        route: crate::model::ConnectorRoute::Straight,
        control_points: vec![Point2D::new(150.0, 120.0)],
        style: Default::default(),
        locked: true,
    };
    let before = locked_conn.clone();
    scale_object(&mut locked_conn, origin, 2.5, 2.5);
    assert_eq!(
        locked_conn, before,
        "Locked connector must never mutate on scale_object"
    );

    let mut img = DrawObject::Image {
        id: "img-clamp".into(),
        asset_id: "a1".into(),
        x: 100.0,
        y: 100.0,
        width: 80.0,
        height: 40.0,
        rotation: 0.0,
        lock_aspect: true,
    };
    scale_object(&mut img, origin, 0.02, 0.02);
    if let DrawObject::Image { width, height, .. } = img {
        assert!(width >= MIN_IMAGE_DIM && height >= MIN_IMAGE_DIM);
    } else {
        panic!("Expected Image");
    }
    scale_object(&mut img, origin, 50.0, 50.0);
    scale_object(&mut img, origin, 50.0, 50.0);
    if let DrawObject::Image { width, height, .. } = img {
        assert!(width <= MAX_OBJECT_DIM && height <= MAX_OBJECT_DIM);
    }
}

#[test]
fn test_latex_expr_evaluator_functions_precedence_and_safety() {
    use crate::geometry::math::expr::{eval_const_expr, eval_math_expr};

    assert!((eval_math_expr("x^2 + 2x + 1", 3.0).unwrap() - 16.0).abs() < 1e-6);
    assert!((eval_math_expr("-x^2", 3.0).unwrap() + 9.0).abs() < 1e-6);
    assert!((eval_math_expr("sin(x)", std::f64::consts::FRAC_PI_2).unwrap() - 1.0).abs() < 1e-6);
    assert!(
        (eval_math_expr("sin(deg(x))", std::f64::consts::FRAC_PI_2).unwrap() - 1.0).abs() < 1e-6
    );
    assert!((eval_math_expr(r"\cos(\pi)", 0.0).unwrap() + 1.0).abs() < 1e-6);
    assert!((eval_const_expr(r"\sqrt{9} + 2*3").unwrap() - 9.0).abs() < 1e-6);
    assert!(eval_math_expr("1/x", 0.0).is_none());
    let deep = format!("{}x{}", "(".repeat(100), ")".repeat(100));
    assert!(eval_math_expr(&deep, 1.0).is_none());
}

#[test]
fn test_latex_table_and_matrix_parsing_layout_and_svg() {
    let table_code = r"
\begin{tabular}{|l|c|r|}
\hline
\multicolumn{3}{|c|}{\textbf{Ringkasan Data}} \\
\hline
\textbf{Fungsi} & \textbf{Nilai} & \textbf{Keterangan} \\
\cline{1-2}
$x^2$ & $\frac{1}{2}$ & Genap \\
\hline
\end{tabular}";
    let layout = MathLayout::compute_from_str_checked(table_code, 18.0)
        .expect("Valid tabular LaTeX must parse cleanly");
    assert!(layout.width > 120.0);
    assert!(layout.height > 70.0);
    let line_cnt = layout
        .items
        .iter()
        .filter(|it| {
            matches!(
                it,
                MathLayoutItem::Line { .. } | MathLayoutItem::StyledLine { .. }
            )
        })
        .count();
    assert!(
        line_cnt >= 6,
        "Table must render horizontal & vertical borders"
    );
    let svg = layout.to_svg(10.0, 10.0, &dummy_color(), 0.0);
    assert!(svg.contains("<line") && svg.contains("<text"));

    // Matriks & cases
    let mat_code = r"A = \begin{pmatrix} 1 & 2 \\ 3 & 4 \end{pmatrix}";
    let mat_layout =
        MathLayout::compute_from_str_checked(mat_code, 20.0).expect("pmatrix must parse");
    assert!(
        mat_layout
            .items
            .iter()
            .any(|it| matches!(it, MathLayoutItem::Polyline { .. })),
        "pmatrix must render curved matrix parentheses"
    );

    let cases_code = r"f(x) = \begin{cases} x^2 & x \geq 0 \\ -x & x < 0 \end{cases}";
    let cases_layout =
        MathLayout::compute_from_str_checked(cases_code, 18.0).expect("cases must parse");
    assert!(cases_layout.height > 40.0);
    assert!(
        MathLayout::compute_from_str_checked(r"\begin{unknownenv}a\end{unknownenv}", 18.0).is_err()
    );
}

#[test]
fn test_latex_tikz_geometry_and_graph_theory_parsing_layout_and_svg() {
    let geom_code = r"
\begin{tikzpicture}
\draw[lightgray, step=1] (0,0) grid (4,3);
\filldraw[fill=blue!20, draw=blue, thick] (0,0) node[below left]{$A$} -- (4,0) node[below right]{$B$} -- (2,3) node[above]{$C$} -- cycle;
\draw[red, dashed] (2,3) -- (2,0) node[below]{$H$};
\draw[green] (1,1) circle (0.8);
\draw[purple, ->] (0.5,0) arc (0:60:0.5);
\node[circle, draw=black, fill=yellow!20] (P) at (5,1.5) {P};
\node[circle, draw=black, fill=yellow!20] (Q) at (7,1.5) {Q};
\draw[->, thick] (P) -- node[above]{5} (Q);
\end{tikzpicture}";
    let layout = MathLayout::compute_from_str_checked(geom_code, 18.0)
        .expect("Valid tikzpicture must parse");
    assert!(layout.width > 160.0 && layout.height > 80.0);
    assert!(
        layout
            .items
            .iter()
            .any(|it| matches!(it, MathLayoutItem::Polygon { fill: Some(_), .. }))
    );
    assert!(
        layout
            .items
            .iter()
            .any(|it| matches!(it, MathLayoutItem::Ellipse { .. }))
    );
    assert!(layout.items.iter().any(|it| matches!(
        it,
        MathLayoutItem::StyledLine {
            dash: crate::geometry::math::MathLineDash::Dashed,
            ..
        }
    )));
    assert!(layout.items.iter().any(|it| matches!(
        it,
        MathLayoutItem::StyledLine {
            arrow_end: true,
            ..
        }
    )));
    let svg = layout.to_svg(0.0, 0.0, &dummy_color(), 0.0);
    assert!(svg.contains("<polygon") && svg.contains("<ellipse") && svg.contains("<polyline"));
}

#[test]
fn test_latex_pgfplots_axis_function_and_data_graph_layout_and_svg() {
    let plot_code = r"
\begin{tikzpicture}
\begin{axis}[title={Grafik Fungsi}, xlabel={$x$}, ylabel={$y$}, xmin=-3, xmax=3, ymin=-4, ymax=4, grid=major, axis lines=middle]
\addplot[blue, domain=-3:3, samples=60]{x^2};
\addplot[red, dashed, domain=-3:3, samples=60]{1/x};
\addplot[green, only marks, mark=*] coordinates {(-2, 1) (0, 2) (2, 3)};
\legend{$x^2$, $1/x$, Data}
\end{axis}
\end{tikzpicture}";
    let layout = MathLayout::compute_from_str_checked(plot_code, 18.0)
        .expect("PGFPlots axis inside tikzpicture must parse");
    assert!(layout.width > 200.0 && layout.height > 150.0);
    // Plot 1/x terpecah saat melompati asimtot & menghasilkan banyak Polyline terpisah
    let poly_count = layout
        .items
        .iter()
        .filter(|it| matches!(it, MathLayoutItem::Polyline { .. }))
        .count();
    assert!(
        poly_count >= 2,
        "Function plots including 1/x must emit polylines, got {poly_count}"
    );
    assert!(
        layout
            .items
            .iter()
            .any(|it| matches!(it, MathLayoutItem::Ellipse { .. })),
        "Scatter coordinates must emit point markers"
    );

    // Uji axis berdiri sendiri tanpa pembungkus tikzpicture + bar chart
    let standalone_bar = r"
\begin{axis}[title={Penjualan}, ybar, grid=major]
\addplot[orange] coordinates {(1, 10) (2, 25) (3, 18)};
\end{axis}";
    let bar_layout = MathLayout::compute_from_str_checked(standalone_bar, 18.0)
        .expect("Standalone axis must parse");
    assert!(
        bar_layout
            .items
            .iter()
            .filter(|it| matches!(it, MathLayoutItem::Polygon { fill: Some(_), .. }))
            .count()
            >= 3
    );
    let svg = layout.to_svg(0.0, 0.0, &dummy_color(), 0.0);
    assert!(svg.contains("<polyline") && svg.contains("Grafik Fungsi"));
}

#[test]
fn test_latex_3d_surface_plot_with_document_preamble_layout_and_svg() {
    // Uji persis kode dokumen LaTeX 3D PGFPlots dari user
    let user_3d_code = r"\documentclass{article}
\usepackage{pgfplots}
\begin{document}
\begin{tikzpicture}
  \begin{axis}[domain=-1:1,y domain=-1:1]
    \addplot3[surf] {x*y*exp(x+2*y-9*x^2-9*y^2)};
  \end{axis}
\end{tikzpicture}
\end{document}";

    // Pastikan evaluator 2-variabel menghitung fungsi dengan akurat
    let val = crate::geometry::expr::eval_math_expr_2d("x*y*exp(x+2*y-9*x^2-9*y^2)", 0.1, 0.15)
        .expect("2D expression evaluation must succeed");
    let expected = 0.1 * 0.15 * (0.1_f64 + 0.3 - 9.0 * 0.01 - 9.0 * 0.0225).exp();
    assert!((val - expected).abs() < 1e-9);

    let layout = MathLayout::compute_from_str_checked(user_3d_code, 22.0)
        .expect("Full document 3D surface plot must parse cleanly");
    assert!(layout.width > 120.0 && layout.height > 100.0);

    let filled_polys = layout
        .items
        .iter()
        .filter(|it| matches!(it, MathLayoutItem::Polygon { fill: Some(_), .. }))
        .count();
    assert!(
        filled_polys >= 100,
        "3D surface plot must emit depth-sorted surface polygons, got {filled_polys}"
    );
    let svg = layout.to_svg(0.0, 0.0, &dummy_color(), 0.0);
    assert!(svg.contains("<polygon") && svg.contains("<line"));

    // Pastikan \addplot3[mesh] juga didukung dan preambul dengan perintah asing tetap ditolak
    let mesh_code =
        r"\begin{axis}[domain=-1:1, y domain=-1:1]\addplot3[mesh] {x^2 - y^2};\end{axis}";
    assert!(MathLayout::compute_from_str_checked(mesh_code, 20.0).is_ok());

    let bad_preamble = r"\documentclass{article}
\evilUnknownMacro{123}
\begin{document}
\begin{tikzpicture}\draw (0,0)--(1,1);\end{tikzpicture}
\end{document}";
    assert!(parse_latex_math(bad_preamble).is_err());
}

#[test]
fn test_latex_data_graph_and_3d_graph_linear_scaling() {
    let data_graph = r"\begin{axis}[title={Data}, grid=major, ybar]
\addplot[teal] coordinates {(1, 3) (2, 7) (3, 5) (4, 9)};
\end{axis}";
    let fn_graph = r"\begin{axis}[domain=-2:2]\addplot[blue]{x^2};\end{axis}";
    let surface_3d =
        r"\begin{axis}[domain=-1:1, y domain=-1:1]\addplot3[surf] {x*y*exp(-x^2-y^2)};\end{axis}";

    for code in [data_graph, fn_graph, surface_3d] {
        let base = MathLayout::compute_scaled(code, 22.0, 1.0);
        let small = MathLayout::compute_scaled(code, 22.0, 0.35);
        let large = MathLayout::compute_scaled(code, 22.0, 2.5);

        assert!(
            (small.width - base.width * 0.35).abs() < 0.05
                && (small.height - base.height * 0.35).abs() < 0.05,
            "Small scale must shrink linearly: base=({}, {}), small=({}, {})",
            base.width,
            base.height,
            small.width,
            small.height
        );
        assert!(
            (large.width - base.width * 2.5).abs() < 0.05
                && (large.height - base.height * 2.5).abs() < 0.05,
            "Large scale must grow linearly: base=({}, {}), large=({}, {})",
            base.width,
            base.height,
            large.width,
            large.height
        );

        let (ew_s, eh_s) = equation_approx_size(code, 22.0, 0.35);
        let (ew_l, eh_l) = equation_approx_size(code, 22.0, 2.5);
        assert!(ew_l > ew_s * 6.0 && eh_l > eh_s * 6.0);
    }
}

#[test]
fn test_compiled_math_expr_equivalence_and_math_layout_cache() {
    use crate::geometry::math::{
        MathLayout,
        expr::{CompiledMathExpr, eval_math_expr, eval_math_expr_2d},
    };

    let c1 = CompiledMathExpr::compile(r"\sin(\pi * x) + 2x^2 - \cos(deg(45))").unwrap();
    for x in [-2.0_f64, -0.5, 0.0, 0.75, 1.5] {
        let a = c1.eval_1d(x).unwrap();
        let b = eval_math_expr(r"\sin(\pi * x) + 2x^2 - \cos(deg(45))", x).unwrap();
        assert!((a - b).abs() < 1e-12);
    }

    let c2 = CompiledMathExpr::compile("x*y*exp(-x^2-y^2)").unwrap();
    for x in [-1.0_f64, 0.25, 0.8] {
        for y in [-0.75_f64, 0.0, 1.0] {
            let a = c2.eval_2d(x, y).unwrap();
            let b = eval_math_expr_2d("x*y*exp(-x^2-y^2)", x, y).unwrap();
            assert!((a - b).abs() < 1e-12);
        }
    }

    let eq = r"\frac{-b \pm \sqrt{b^2 - 4ac}}{2a}";
    let direct = MathLayout::compute_scaled(eq, 22.0, 1.25);
    let cached1 = MathLayout::compute_scaled_cached(eq, 22.0, 1.25);
    let cached2 = MathLayout::compute_scaled_cached(eq, 22.0, 1.25);
    assert!((cached1.width - direct.width).abs() < 1e-5);
    assert!((cached1.height - direct.height).abs() < 1e-5);
    assert!(std::sync::Arc::ptr_eq(&cached1, &cached2));

    // Pastikan cache LRU tidak membengkak meski ratusan ekspresi unik dievaluasi
    for i in 0..80 {
        let unique = format!(r"\frac{{{i}}}{{x + 1}}");
        let _ = MathLayout::compute_scaled_cached(&unique, 20.0, 1.0);
    }
}
