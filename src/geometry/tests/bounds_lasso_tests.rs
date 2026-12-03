use super::*;
use crate::geometry::*;
use crate::model::{
    DrawObject, FontFamilyPreset, LassoSelectionMode, ShapeKind, StrokePoint, StrokeStyle,
    TextAlign,
};
use eframe::egui::{Pos2, Rect};

#[test]
fn test_point_in_polygon() {
    // Square 0,0 to 100,100
    let poly = vec![
        Pos2::new(0.0, 0.0),
        Pos2::new(100.0, 0.0),
        Pos2::new(100.0, 100.0),
        Pos2::new(0.0, 100.0),
    ];

    // Inside
    assert!(point_in_polygon(Pos2::new(50.0, 50.0), &poly));
    // Outside
    assert!(!point_in_polygon(Pos2::new(150.0, 50.0), &poly));
    assert!(!point_in_polygon(Pos2::new(-10.0, 50.0), &poly));
    assert!(!point_in_polygon(Pos2::new(50.0, 150.0), &poly));

    // Concave L-shaped polygon
    let concave = vec![
        Pos2::new(0.0, 0.0),
        Pos2::new(100.0, 0.0),
        Pos2::new(100.0, 50.0),
        Pos2::new(50.0, 50.0),
        Pos2::new(50.0, 100.0),
        Pos2::new(0.0, 100.0),
    ];
    // In the lower left arm of L
    assert!(point_in_polygon(Pos2::new(25.0, 75.0), &concave));
    // In the cutout top-right
    assert!(!point_in_polygon(Pos2::new(75.0, 75.0), &concave));

    // Fewer than 3 points
    let empty_poly: Vec<Pos2> = vec![];
    assert!(!point_in_polygon(Pos2::new(10.0, 10.0), &empty_poly));
    let two_pts = vec![Pos2::new(0.0, 0.0), Pos2::new(10.0, 10.0)];
    assert!(!point_in_polygon(Pos2::new(5.0, 5.0), &two_pts));
}

#[test]
fn test_segments_cross() {
    // Crossing lines
    let a = Pos2::new(0.0, 0.0);
    let b = Pos2::new(10.0, 10.0);
    let c = Pos2::new(0.0, 10.0);
    let d = Pos2::new(10.0, 0.0);
    assert!(segments_cross(a, b, c, d));

    // Parallel lines
    let c_par = Pos2::new(0.0, 2.0);
    let d_par = Pos2::new(10.0, 12.0);
    assert!(!segments_cross(a, b, c_par, d_par));

    // Non-intersecting disjoint lines
    let c_dis = Pos2::new(20.0, 0.0);
    let d_dis = Pos2::new(20.0, 10.0);
    assert!(!segments_cross(a, b, c_dis, d_dis));
}

#[test]
fn test_point_to_segment_dist() {
    let a = Pos2::new(0.0, 0.0);
    let b = Pos2::new(10.0, 0.0);

    // Projected directly onto segment
    assert!((point_to_segment_dist(Pos2::new(5.0, 3.0), a, b) - 3.0).abs() < 1e-4);

    // Outside endpoint A
    assert!((point_to_segment_dist(Pos2::new(-4.0, 0.0), a, b) - 4.0).abs() < 1e-4);

    // Outside endpoint B
    assert!((point_to_segment_dist(Pos2::new(13.0, 4.0), a, b) - 5.0).abs() < 1e-4);

    // Zero-length segment (a == b)
    let zero_seg = Pos2::new(2.0, 2.0);
    assert!((point_to_segment_dist(Pos2::new(5.0, 6.0), zero_seg, zero_seg) - 5.0).abs() < 1e-4);
}

#[test]
fn test_object_bounds() {
    // Empty stroke
    let empty_stroke = DrawObject::Stroke {
        id: "1".into(),
        points: vec![],
        color: dummy_color(),
        width: 4.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    assert_eq!(object_bounds(&empty_stroke), Rect::NOTHING);

    // Stroke with points and width padding
    let stroke = DrawObject::Stroke {
        id: "2".into(),
        points: vec![
            StrokePoint {
                x: 10.0,
                y: 10.0,
                pressure: 1.0,
            },
            StrokePoint {
                x: 50.0,
                y: 60.0,
                pressure: 1.0,
            },
        ],
        color: dummy_color(),
        width: 6.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    let b = object_bounds(&stroke);
    // padding = width/2 = 3.0
    assert_eq!(b.min, Pos2::new(7.0, 7.0));
    assert_eq!(b.max, Pos2::new(53.0, 63.0));

    // Shape bounds
    let shape = DrawObject::Shape {
        id: "3".into(),
        shape_type: ShapeKind::Rectangle,
        x: 20.0,
        y: 30.0,
        width: 40.0,
        height: 50.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    let sb = object_bounds(&shape);
    assert_eq!(sb.min, Pos2::new(19.0, 29.0));
    assert_eq!(sb.max, Pos2::new(61.0, 81.0));
}

#[test]
fn test_combined_bounds() {
    assert!(combined_bounds(&[]).is_none());

    let obj1 = DrawObject::Shape {
        id: "1".into(),
        shape_type: ShapeKind::Rectangle,
        x: 0.0,
        y: 0.0,
        width: 50.0,
        height: 50.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    let obj2 = DrawObject::Shape {
        id: "2".into(),
        shape_type: ShapeKind::Rectangle,
        x: 80.0,
        y: 80.0,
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
    };

    let cb = combined_bounds(&[&obj1, &obj2]).expect("Should have combined bounds");
    assert_eq!(cb.min, Pos2::new(-1.0, -1.0));
    assert_eq!(cb.max, Pos2::new(101.0, 101.0));
}

#[test]
fn test_hit_test_object() {
    let stroke = DrawObject::Stroke {
        id: "1".into(),
        points: vec![
            StrokePoint {
                x: 0.0,
                y: 0.0,
                pressure: 1.0,
            },
            StrokePoint {
                x: 100.0,
                y: 0.0,
                pressure: 1.0,
            },
        ],
        color: dummy_color(),
        width: 4.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };

    // Hit near the line
    assert!(hit_test_object(&stroke, Pos2::new(50.0, 2.0), 5.0));
    // Miss far from the line
    assert!(!hit_test_object(&stroke, Pos2::new(50.0, 30.0), 5.0));

    let rect_filled = DrawObject::Shape {
        id: "2".into(),
        shape_type: ShapeKind::Rectangle,
        x: 10.0,
        y: 10.0,
        width: 80.0,
        height: 80.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: Some(dummy_color()),
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    // Inside filled shape
    assert!(hit_test_object(&rect_filled, Pos2::new(50.0, 50.0), 5.0));
    // Outside filled shape
    assert!(!hit_test_object(&rect_filled, Pos2::new(120.0, 50.0), 5.0));
}

#[test]
fn test_translate_and_scale_object() {
    let mut obj = DrawObject::Shape {
        id: "1".into(),
        shape_type: ShapeKind::Rectangle,
        x: 10.0,
        y: 10.0,
        width: 20.0,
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

    translate_object(&mut obj, 15.0, -5.0);
    if let DrawObject::Shape { x, y, .. } = obj {
        assert_eq!(x, 25.0);
        assert_eq!(y, 5.0);
    } else {
        panic!("Expected shape");
    }

    scale_object(&mut obj, Pos2::new(0.0, 0.0), 2.0, 2.0);
    if let DrawObject::Shape {
        x,
        y,
        width,
        height,
        ..
    } = obj
    {
        assert_eq!(x, 50.0);
        assert_eq!(y, 10.0);
        assert_eq!(width, 40.0);
        assert_eq!(height, 60.0);
    } else {
        panic!("Expected shape");
    }
}

#[test]
fn test_image_object_geometry() {
    let mut img = DrawObject::Image {
        id: "img-test".to_string(),
        asset_id: "test.png".to_string(),
        x: 50.0,
        y: 60.0,
        width: 200.0,
        height: 150.0,
        rotation: 0.0,
        lock_aspect: true,
    };

    let b = object_bounds(&img);
    assert_eq!(b.min, Pos2::new(50.0, 60.0));
    assert_eq!(b.max, Pos2::new(250.0, 210.0));

    assert!(hit_test_object(&img, Pos2::new(100.0, 100.0), 5.0));
    assert!(!hit_test_object(&img, Pos2::new(300.0, 300.0), 5.0));

    translate_object(&mut img, 20.0, -10.0);
    if let DrawObject::Image { x, y, .. } = img {
        assert_eq!(x, 70.0);
        assert_eq!(y, 50.0);
    }

    scale_object(&mut img, Pos2::new(70.0, 50.0), 2.0, 2.0);
    if let DrawObject::Image { width, height, .. } = img {
        assert_eq!(width, 400.0);
        assert_eq!(height, 300.0);
    }
}

#[test]
fn test_flip_and_rotate_object() {
    let mut stroke = DrawObject::Stroke {
        id: "s1".into(),
        points: vec![
            StrokePoint {
                x: 10.0,
                y: 20.0,
                pressure: 1.0,
            },
            StrokePoint {
                x: 30.0,
                y: 40.0,
                pressure: 1.0,
            },
        ],
        color: dummy_color(),
        width: 2.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };

    // Flip horizontal around center_x = 50.0:
    // 10 -> 2*50 - 10 = 90
    // 30 -> 2*50 - 30 = 70
    flip_object_horizontal(&mut stroke, 50.0);
    if let DrawObject::Stroke { points, .. } = &stroke {
        assert_eq!(points[0].x, 90.0);
        assert_eq!(points[1].x, 70.0);
    }

    // Flip vertical around center_y = 50.0:
    // 20 -> 2*50 - 20 = 80
    // 40 -> 2*50 - 40 = 60
    flip_object_vertical(&mut stroke, 50.0);
    if let DrawObject::Stroke { points, .. } = &stroke {
        assert_eq!(points[0].y, 80.0);
        assert_eq!(points[1].y, 60.0);
    }

    // Rotate 90 degrees (pi / 2) around (0, 0):
    // (x, y) -> (-y, x)
    let mut pt_obj = DrawObject::Stroke {
        id: "s2".into(),
        points: vec![StrokePoint {
            x: 10.0,
            y: 0.0,
            pressure: 1.0,
        }],
        color: dummy_color(),
        width: 2.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    rotate_object(
        &mut pt_obj,
        Pos2::new(0.0, 0.0),
        std::f32::consts::FRAC_PI_2,
    );
    if let DrawObject::Stroke { points, .. } = &pt_obj {
        assert!((points[0].x - 0.0).abs() < 1e-4);
        assert!((points[0].y - 10.0).abs() < 1e-4);
    }
}

#[test]
fn test_object_in_lasso() {
    let poly = vec![
        Pos2::new(0.0, 0.0),
        Pos2::new(100.0, 0.0),
        Pos2::new(100.0, 100.0),
        Pos2::new(0.0, 100.0),
    ];

    let inside_stroke = DrawObject::Stroke {
        id: "1".into(),
        points: vec![
            StrokePoint {
                x: 20.0,
                y: 20.0,
                pressure: 1.0,
            },
            StrokePoint {
                x: 40.0,
                y: 40.0,
                pressure: 1.0,
            },
        ],
        color: dummy_color(),
        width: 2.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    assert!(object_in_lasso(&inside_stroke, &poly));

    let crossing_stroke = DrawObject::Stroke {
        id: "2".into(),
        points: vec![
            StrokePoint {
                x: -20.0,
                y: 50.0,
                pressure: 1.0,
            },
            StrokePoint {
                x: 120.0,
                y: 50.0,
                pressure: 1.0,
            },
        ],
        color: dummy_color(),
        width: 2.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    assert!(object_in_lasso(&crossing_stroke, &poly));

    let outside_stroke = DrawObject::Stroke {
        id: "3".into(),
        points: vec![
            StrokePoint {
                x: 200.0,
                y: 200.0,
                pressure: 1.0,
            },
            StrokePoint {
                x: 220.0,
                y: 220.0,
                pressure: 1.0,
            },
        ],
        color: dummy_color(),
        width: 2.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    assert!(!object_in_lasso(&outside_stroke, &poly));
}

#[test]
fn test_precise_lasso_containment_mode() {
    let poly = vec![
        Pos2::new(0.0, 0.0),
        Pos2::new(100.0, 0.0),
        Pos2::new(100.0, 100.0),
        Pos2::new(0.0, 100.0),
    ];

    // 1. Fully contained stroke
    let inside_stroke = DrawObject::Stroke {
        id: "s_in".into(),
        points: vec![
            StrokePoint {
                x: 20.0,
                y: 20.0,
                pressure: 1.0,
            },
            StrokePoint {
                x: 80.0,
                y: 80.0,
                pressure: 1.0,
            },
        ],
        color: dummy_color(),
        width: 2.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    assert!(object_in_lasso_mode(
        &inside_stroke,
        &poly,
        LassoSelectionMode::Containment
    ));
    assert!(object_in_lasso_mode(
        &inside_stroke,
        &poly,
        LassoSelectionMode::Intersection
    ));

    // 2. Stroke that crosses the lasso border (partially outside)
    let crossing_stroke = DrawObject::Stroke {
        id: "s_cross".into(),
        points: vec![
            StrokePoint {
                x: -20.0,
                y: 50.0,
                pressure: 1.0,
            },
            StrokePoint {
                x: 120.0,
                y: 50.0,
                pressure: 1.0,
            },
        ],
        color: dummy_color(),
        width: 2.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    // In containment mode, crossing stroke must NOT be selected
    assert!(!object_in_lasso_mode(
        &crossing_stroke,
        &poly,
        LassoSelectionMode::Containment
    ));
    // In intersection mode, crossing stroke IS selected
    assert!(object_in_lasso_mode(
        &crossing_stroke,
        &poly,
        LassoSelectionMode::Intersection
    ));

    // 3. Single point stroke (dot) inside
    let dot_stroke = DrawObject::Stroke {
        id: "s_dot".into(),
        points: vec![StrokePoint {
            x: 50.0,
            y: 50.0,
            pressure: 1.0,
        }],
        color: dummy_color(),
        width: 2.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    assert!(object_in_lasso_mode(
        &dot_stroke,
        &poly,
        LassoSelectionMode::Containment
    ));

    // 4. Shape fully inside vs crossing
    let inside_rect = DrawObject::Shape {
        id: "rect_in".into(),
        shape_type: ShapeKind::Rectangle,
        x: 10.0,
        y: 10.0,
        width: 40.0,
        height: 40.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        curve_points: Vec::new(),
        locked: false,
        label: None,
    };
    assert!(object_in_lasso_mode(
        &inside_rect,
        &poly,
        LassoSelectionMode::Containment
    ));

    let crossing_rect = DrawObject::Shape {
        id: "rect_cross".into(),
        shape_type: ShapeKind::Rectangle,
        x: 80.0,
        y: 80.0,
        width: 50.0,
        height: 50.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        curve_points: Vec::new(),
        locked: false,
        label: None,
    };
    assert!(!object_in_lasso_mode(
        &crossing_rect,
        &poly,
        LassoSelectionMode::Containment
    ));
    assert!(object_in_lasso_mode(
        &crossing_rect,
        &poly,
        LassoSelectionMode::Intersection
    ));

    // 5. Sticky note fully inside vs partially outside
    let inside_sticky = DrawObject::StickyNote {
        id: "sticky_in".into(),
        x: 15.0,
        y: 15.0,
        width: 30.0,
        height: 30.0,
        text: "Note".into(),
        color: dummy_color(),
        text_color: dummy_color(),
        font_size: 14.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
        rotation: 0.0,
    };
    assert!(object_in_lasso_mode(
        &inside_sticky,
        &poly,
        LassoSelectionMode::Containment
    ));

    let crossing_sticky = DrawObject::StickyNote {
        id: "sticky_cross".into(),
        x: 90.0,
        y: 10.0,
        width: 30.0,
        height: 30.0,
        text: "Note".into(),
        color: dummy_color(),
        text_color: dummy_color(),
        font_size: 14.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
        rotation: 0.0,
    };
    assert!(!object_in_lasso_mode(
        &crossing_sticky,
        &poly,
        LassoSelectionMode::Containment
    ));
    assert!(object_in_lasso_mode(
        &crossing_sticky,
        &poly,
        LassoSelectionMode::Intersection
    ));
}
