use super::*;
use crate::geometry::*;
use crate::model::{ColorData, DrawObject, ShapeKind, StrokePoint, StrokeStyle};
use eframe::egui::{Color32, Pos2};

#[test]
fn test_stroke_radius_at_pressure_dynamic_range() {
    let base_width = 20.0;

    // 1. Min pressure (0.05 clamped) produces minimum radius (0.5 minimum bound)
    let r_min = stroke_radius_at_pressure(base_width, 0.05, false);
    assert!((r_min - 0.5).abs() < 1e-4);

    // 2. Mid pressure produces proportional radius
    let r_mid = stroke_radius_at_pressure(base_width, 0.5, false);
    assert!((r_mid - 5.0).abs() < 1e-4);

    // 3. Full pressure produces maximum half-width radius
    let r_max = stroke_radius_at_pressure(base_width, 1.0, false);
    assert!((r_max - 10.0).abs() < 1e-4);

    // Dynamic range is 20x (from min 0.5 up to 10.0)
    assert!((r_max / r_min - 20.0).abs() < 1e-4);

    // 4. Highlighter is completely independent of pressure
    let r_hl_light = stroke_radius_at_pressure(base_width, 0.1, true);
    let r_hl_heavy = stroke_radius_at_pressure(base_width, 1.0, true);
    assert_eq!(r_hl_light, r_hl_heavy);
    assert_eq!(r_hl_light, 10.0);
}

#[test]
fn test_tessellate_single_point_pressure_mesh() {
    let pt_light = vec![StrokePoint::new(100.0, 100.0, 0.1)];
    let pt_heavy = vec![StrokePoint::new(100.0, 100.0, 1.0)];

    let mesh_light = tessellate_stroke_styled(
        &pt_light,
        20.0,
        Color32::BLACK,
        false,
        StrokeStyle::Solid,
        |p| p,
    );
    let mesh_heavy = tessellate_stroke_styled(
        &pt_heavy,
        20.0,
        Color32::BLACK,
        false,
        StrokeStyle::Solid,
        |p| p,
    );

    let max_dist = |mesh: &eframe::egui::Mesh| {
        mesh.vertices
            .iter()
            .map(|v| (v.pos - Pos2::new(100.0, 100.0)).length())
            .fold(0.0_f32, f32::max)
    };

    let dist_light = max_dist(&mesh_light);
    let dist_heavy = max_dist(&mesh_heavy);

    // Radius light should be 20.0 * 0.1 / 2.0 = 1.0
    assert!((dist_light - 1.0).abs() < 0.1);
    // Radius heavy should be 20.0 * 1.0 / 2.0 = 10.0
    assert!((dist_heavy - 10.0).abs() < 0.1);
    // Full 10x dynamic range verified on rendered mesh vertices
    assert!(dist_heavy > dist_light * 8.0);
}

#[test]
fn test_unsupported_latex_macro_returns_parse_error() {
    // 1. Perintah tidak dikenal harus mengembalikan error, bukan diam-diam fallback ke teks mentah
    let res = parse_latex_math(r"\unknownMacro{x}");
    assert!(res.is_err());
    let err = res.unwrap_err();
    assert!(err.message.contains("tidak didukung") && err.message.contains("unknownMacro"));

    // 2. Environment/paket eksternal yang belum didukung (mis. circuitikz) ditolak secara eksplisit
    let res_env = parse_latex_math(r"\begin{circuitikz}\draw (0,0) to[R] (2,0);\end{circuitikz}");
    assert!(res_env.is_err());
    let err_env = res_env.unwrap_err();
    assert!(err_env.message.contains("tidak didukung"));

    // 3. Formula valid yang disusupi perintah tidak sah harus gagal secara utuh
    let res_mixed = parse_latex_math(r"\frac{\alpha + \beta}{\bogusCommand{x}}");
    assert!(res_mixed.is_err());
}

#[test]
fn test_standard_math_functions_accepted() {
    let res = parse_latex_math(r"\sin(x) + \cos(y) = \tan(z)");
    assert!(res.is_ok());

    let res_log = parse_latex_math(r"\ln(x) + \log(y) + \exp(z)");
    assert!(res_log.is_ok());

    let res_lim = parse_latex_math(r"\lim_{x \to 0} \frac{\sin(x)}{x} = 1");
    assert!(res_lim.is_ok());
}

#[test]
fn test_extended_unicode_symbols_in_math() {
    let res = parse_latex_math(r"\langle x \mid y \rangle");
    assert!(res.is_ok());

    let res_geom = parse_latex_math(r"A \perp B \parallel C");
    assert!(res_geom.is_ok());

    let res_logic = parse_latex_math(r"P \implies Q \iff \neg P \lor Q");
    assert!(res_logic.is_ok());
}

#[test]
fn test_math_layout_compute_from_str_checked() {
    // Valid formula returns Ok layout with positive dimensions
    let res_ok = MathLayout::compute_from_str_checked(r"E = mc^2", 20.0);
    assert!(res_ok.is_ok());
    let layout = res_ok.unwrap();
    assert!(layout.width > 0.0);
    assert!(layout.height > 0.0);

    // Invalid formula returns Err with informative error
    let res_err = MathLayout::compute_from_str_checked(r"\invalidCmd + 1", 20.0);
    assert!(res_err.is_err());
}

#[test]
fn test_lasso_containment_tight_ellipse() {
    // Ellipse 80x40 at (60, 80), center is (100, 100), rx=40, ry=20
    let ellipse = DrawObject::Shape {
        id: "ellipse-lasso".into(),
        x: 60.0,
        y: 80.0,
        width: 80.0,
        height: 40.0,
        color: dummy_color(),
        stroke_width: 2.0,
        shape_type: ShapeKind::Ellipse,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };

    // Lasso 12-gon melingkupi kurva elips secara ketat (rx=45, ry=25),
    // lasso ini memotong sudut-sudut AABB persegi luar (60, 80), (140, 80), dll.
    let mut tight_lasso = Vec::new();
    for i in 0..12 {
        let theta = (i as f32) * (std::f32::consts::TAU / 12.0);
        tight_lasso.push(Pos2::new(
            100.0 + 45.0 * theta.cos(),
            100.0 + 25.0 * theta.sin(),
        ));
    }

    // Dengan representasi perimeter kurva 16-titik, seluruh simpul elips berada di dalam lasso!
    assert!(object_contained_in_lasso(&ellipse, &tight_lasso));
    assert!(object_in_lasso(&ellipse, &tight_lasso));
}

#[test]
fn test_lasso_thick_stroke_intersection_mode() {
    // Stroke tebal (width 20 pt) horizontal dari (100, 100) ke (200, 100)
    // Pita visualnya membentang dari y=90 hingga y=110
    let thick_stroke = DrawObject::Stroke {
        id: "thick-stroke".into(),
        points: vec![
            StrokePoint {
                x: 100.0,
                y: 100.0,
                pressure: 1.0,
            },
            StrokePoint {
                x: 200.0,
                y: 100.0,
                pressure: 1.0,
            },
        ],
        color: dummy_color(),
        width: 20.0,
        is_highlighter: false,
        style: crate::model::StrokeStyle::Solid,
    };

    // Poligon lasso kecil di y=92..98 (menyentuh pita tebal stroke, tapi TIDAK memotong centerline y=100)
    let ribbon_lasso = vec![
        Pos2::new(140.0, 92.0),
        Pos2::new(160.0, 92.0),
        Pos2::new(160.0, 98.0),
        Pos2::new(140.0, 98.0),
    ];

    // Toleransi ketebalan menjamin goresan tebal terseleksi pada mode Intersection
    assert!(object_in_lasso(&thick_stroke, &ribbon_lasso));
    // Pada mode Containment, pita tebal tidak sepenuhnya di dalam lasso kecil
    assert!(!object_contained_in_lasso(&thick_stroke, &ribbon_lasso));
}

#[test]
fn test_lasso_attached_connector_selection() {
    let shape_a = DrawObject::Shape {
        id: "shape_a".into(),
        x: 100.0,
        y: 100.0,
        width: 80.0,
        height: 60.0,
        color: dummy_color(),
        stroke_width: 2.0,
        shape_type: ShapeKind::Rectangle,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };

    let shape_b = DrawObject::Shape {
        id: "shape_b".into(),
        x: 300.0,
        y: 100.0,
        width: 80.0,
        height: 60.0,
        color: dummy_color(),
        stroke_width: 2.0,
        shape_type: ShapeKind::Rectangle,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };

    // Connector Attached dari Right site shape_a (180, 130) ke Left site shape_b (300, 130)
    let conn = DrawObject::Connector {
        id: "conn-attached".into(),
        start: crate::model::ConnectorEnd::Attached {
            shape_id: "shape_a".into(),
            site: crate::model::ConnectionSite::Right,
        },
        end: crate::model::ConnectorEnd::Attached {
            shape_id: "shape_b".into(),
            site: crate::model::ConnectionSite::Left,
        },
        route: crate::model::ConnectorRoute::Straight,
        control_points: Vec::new(),
        style: crate::model::ConnectorStyle {
            stroke_color: dummy_color(),
            stroke_width: 2.0,
            start_marker: crate::model::MarkerKind::None,
            end_marker: crate::model::MarkerKind::Arrow,
        },
        locked: false,
    };

    let all_objects = vec![shape_a, shape_b, conn.clone()];

    // Lasso di antara kedua bentuk melingkupi konektor (x: 190..290, y: 110..150)
    let conn_lasso = vec![
        Pos2::new(170.0, 110.0),
        Pos2::new(310.0, 110.0),
        Pos2::new(310.0, 150.0),
        Pos2::new(170.0, 150.0),
    ];

    // Dengan context all_objects, ujung konektor attached berhasil di-resolve!
    assert!(
        crate::geometry::hit_test::object_contained_in_lasso_with_context(
            &conn,
            &conn_lasso,
            Some(&all_objects)
        )
    );
    assert!(crate::geometry::hit_test::object_in_lasso_with_context(
        &conn,
        &conn_lasso,
        Some(&all_objects)
    ));
}

#[test]
fn test_lasso_rotated_shape_containment_no_aabb_false_rejection() {
    // Persegi panjang 100x20 di (100, 100) diputar 45 derajat (center 150, 110)
    let rotated_rect = DrawObject::Shape {
        id: "rot-rect".into(),
        x: 100.0,
        y: 100.0,
        width: 100.0,
        height: 20.0,
        color: dummy_color(),
        stroke_width: 2.0,
        shape_type: ShapeKind::Rectangle,
        fill: None,
        rotation: std::f32::consts::FRAC_PI_4,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };

    let verts = crate::geometry::primitives::object_boundary_vertices(&rotated_rect);
    assert_eq!(verts.len(), 4);

    // Lasso poligon yang membungkus 4 simpul riil objek dengan margin 5 pt
    let mut poly_min_x = f32::INFINITY;
    let mut poly_max_x = f32::NEG_INFINITY;
    let mut poly_min_y = f32::INFINITY;
    let mut poly_max_y = f32::NEG_INFINITY;
    for v in &verts {
        poly_min_x = poly_min_x.min(v.x);
        poly_max_x = poly_max_x.max(v.x);
        poly_min_y = poly_min_y.min(v.y);
        poly_max_y = poly_max_y.max(v.y);
    }

    let tight_enclosing_lasso = vec![
        Pos2::new(poly_min_x - 4.0, poly_min_y - 4.0),
        Pos2::new(poly_max_x + 4.0, poly_min_y - 4.0),
        Pos2::new(poly_max_x + 4.0, poly_max_y + 4.0),
        Pos2::new(poly_min_x - 4.0, poly_max_y + 4.0),
    ];

    // Harus berhasil contained tanpa ditolak oleh broad-phase culling
    assert!(object_contained_in_lasso(
        &rotated_rect,
        &tight_enclosing_lasso
    ));
    assert!(object_in_lasso(&rotated_rect, &tight_enclosing_lasso));
}

#[test]
fn test_attached_connector_bounds_with_context_and_spatial_grid() {
    use crate::model::{ConnectionSite, ConnectorEnd, ConnectorRoute, ConnectorStyle};
    let shape_a = DrawObject::Shape {
        id: "s-a".to_string(),
        shape_type: ShapeKind::Rectangle,
        x: 400.0,
        y: 500.0,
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
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    let shape_b = DrawObject::Shape {
        id: "s-b".to_string(),
        shape_type: ShapeKind::Rectangle,
        x: 700.0,
        y: 500.0,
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
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    let conn = DrawObject::Connector {
        id: "c-attached".to_string(),
        start: ConnectorEnd::Attached {
            shape_id: "s-a".to_string(),
            site: ConnectionSite::Right,
        },
        end: ConnectorEnd::Attached {
            shape_id: "s-b".to_string(),
            site: ConnectionSite::Left,
        },
        control_points: Vec::new(),
        route: ConnectorRoute::Straight,
        style: ConnectorStyle::default(),
        locked: false,
    };

    let objects = vec![shape_a, shape_b, conn.clone()];
    let b = crate::geometry::primitives::object_bounds_with_context(&conn, &objects);
    assert!(b.min.x >= 490.0 && b.max.x <= 710.0);
    assert!(b.min.y >= 530.0 && b.max.y <= 550.0);

    let mut grid = SpatialGrid::new(100.0);
    grid.rebuild(&objects);
    let hits = grid.query_point(Pos2::new(600.0, 540.0), 10.0);
    assert!(
        hits.contains(&2),
        "Attached connector must be indexed at its actual coordinates, not (0,0)"
    );
}

#[test]
fn test_adaptive_filtering_preserves_corners_pressure_and_short_strokes() {
    // 1. Goresan sangat pendek (0.3 pt) dengan 2 titik wajib mempertahankan titik awal & akhir
    let short_pts = vec![
        StrokePoint::new(10.0, 10.0, 0.5),
        StrokePoint::new(10.3, 10.0, 0.7),
    ];
    let filtered_short = filter_stroke_points_adaptive(&short_pts, 3.0, false);
    assert_eq!(filtered_short.len(), 2);
    assert_eq!(filtered_short[0], short_pts[0]);
    assert_eq!(filtered_short[1], short_pts[1]);

    // 2. Perubahan arah tajam (sudut V kecil dalam jarak < 1.0 pt) tidak boleh terhapus
    let corner_pts = vec![
        StrokePoint::new(50.0, 50.0, 0.5),
        StrokePoint::new(50.2, 50.5, 0.5), // Puncak sudut tajam
        StrokePoint::new(50.4, 50.0, 0.5),
        StrokePoint::new(60.0, 50.0, 0.5),
    ];
    let filtered_corner = filter_stroke_points_adaptive(&corner_pts, 3.0, false);
    assert!(
        filtered_corner
            .iter()
            .any(|p| (p.x - 50.2).abs() < 1e-4 && (p.y - 50.5).abs() < 1e-4),
        "Titik sudut tajam (50.2, 50.5) wajib dipertahankan oleh adaptive filter"
    );

    // 3. Perubahan pressure signifikan pada segmen lurus pendek wajib dipertahankan
    let pressure_pts = vec![
        StrokePoint::new(20.0, 20.0, 0.2),
        StrokePoint::new(20.1, 20.0, 0.85),
        StrokePoint::new(35.0, 20.0, 0.85),
    ];
    let filtered_pressure = filter_stroke_points_adaptive(&pressure_pts, 3.0, false);
    assert!(
        filtered_pressure
            .iter()
            .any(|p| (p.x - 20.1).abs() < 1e-4 && (p.pressure - 0.85).abs() < 1e-4),
        "Titik dengan perubahan pressure signifikan wajib dipertahankan"
    );

    // 4. Titik kolinear yang sangat rapat dan bertekanan sama dapat disederhanakan tanpa menghapus ujung
    let collinear_pts = vec![
        StrokePoint::new(0.0, 0.0, 0.5),
        StrokePoint::new(0.02, 0.0, 0.5),
        StrokePoint::new(0.04, 0.0, 0.5),
        StrokePoint::new(10.0, 0.0, 0.5),
    ];
    let filtered_collinear = filter_stroke_points_adaptive(&collinear_pts, 3.0, false);
    assert_eq!(filtered_collinear.first().unwrap().x, 0.0);
    assert_eq!(filtered_collinear.last().unwrap().x, 10.0);
    assert!(filtered_collinear.len() < collinear_pts.len());
}
