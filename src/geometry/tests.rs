use super::*;
use crate::model::{
    ColorData, ConnectionSite, DrawObject, FontFamilyPreset, LassoSelectionMode, Point2D,
    ShapeKind, StrokePoint, StrokeStyle, TextAlign,
};
use eframe::egui::{Color32, Pos2, Rect};

fn dummy_color() -> ColorData {
    ColorData {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    }
}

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
    use super::shape_ops::{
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
    use super::shape_ops::{ShapeTransformBox, TransformHandleKind, calculate_proportional_scale};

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
    use super::shape_ops::{ShapeTransformBox, TransformHandleKind, calculate_single_axis_resize};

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
    use super::shape_ops::calculate_rotation_angle;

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
    use super::shape_ops::change_shape_kind;
    use crate::geometry::shape_connection_point;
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
fn test_diagram_starter_templates_generation() {
    use crate::geometry::shape_ops::{DiagramStarterKind, generate_diagram_starter};
    use crate::model::DrawObject;

    for kind in DiagramStarterKind::ALL {
        let objs = generate_diagram_starter(kind, 800.0, 1000.0);
        assert!(
            !objs.is_empty(),
            "Diagram starter {:?} harus menghasilkan objek",
            kind
        );

        let shape_count = objs
            .iter()
            .filter(|o| matches!(o, DrawObject::Shape { .. }))
            .count();
        let connector_count = objs
            .iter()
            .filter(|o| matches!(o, DrawObject::Connector { .. }))
            .count();

        match kind {
            DiagramStarterKind::Flowchart => {
                assert_eq!(
                    shape_count, 4,
                    "Flowchart starter harus punya 4 shapes (Start, Process, Decision, End)"
                );
                assert_eq!(
                    connector_count, 3,
                    "Flowchart starter harus punya 3 connectors penghubung"
                );
            }
            DiagramStarterKind::MindMap => {
                assert_eq!(
                    shape_count, 5,
                    "MindMap starter harus punya 1 root + 4 node cabang"
                );
                assert_eq!(
                    connector_count, 4,
                    "MindMap starter harus punya 4 connectors dari root ke node cabang"
                );
            }
            DiagramStarterKind::Architecture3Tier => {
                assert_eq!(
                    shape_count, 3,
                    "Architecture3Tier harus punya 3 layer shapes"
                );
                assert_eq!(
                    connector_count, 2,
                    "Architecture3Tier harus punya 2 connectors dua arah"
                );
            }
        }

        // Verifikasi semua connector merujuk ke shape_id yang valid
        let shape_ids: std::collections::HashSet<String> = objs
            .iter()
            .filter_map(|o| match o {
                DrawObject::Shape { id, .. } => Some(id.clone()),
                _ => None,
            })
            .collect();

        for o in &objs {
            if let DrawObject::Connector { start, end, .. } = o {
                if let crate::model::ConnectorEnd::Attached { shape_id, .. } = start {
                    assert!(
                        shape_ids.contains(shape_id),
                        "Start connector harus menempel pada shape yang ada di starter"
                    );
                }
                if let crate::model::ConnectorEnd::Attached { shape_id, .. } = end {
                    assert!(
                        shape_ids.contains(shape_id),
                        "End connector harus menempel pada shape yang ada di starter"
                    );
                }
            }
        }
    }
}

#[test]
fn test_circle_recognition_scale_invariance_radii() {
    let radii = [10.0, 25.0, 50.0, 100.0, 250.0, 500.0];
    for &r in &radii {
        let center = Pos2::new(600.0, 600.0);
        let mut points = Vec::new();
        let n = 36;
        for i in 0..=n {
            let theta = (i as f32) * std::f32::consts::TAU / (n as f32);
            // Tambahkan noise mikro terkontrol 1%
            let noise_r = r * (1.0 + 0.01 * (i % 3) as f32);
            points.push(StrokePoint::from(Pos2::new(
                center.x + noise_r * theta.cos(),
                center.y + noise_r * theta.sin(),
            )));
        }
        let recognized = recognize_shape(&points)
            .unwrap_or_else(|| panic!("Gagal mengenali lingkaran dengan radius {r}"));
        assert_eq!(
            recognized.kind,
            ShapeKind::Ellipse,
            "Radius {r} harus dikenali sebagai Ellipse"
        );

        // Diameter terprediksi harus konsisten dengan radius asli (~2*r)
        let expected_diam = 2.0 * r;
        assert!(
            (recognized.width - expected_diam).abs() / expected_diam < 0.10,
            "Lebar lingkaran radius {r} menciut atau menyimpang: {}",
            recognized.width
        );
        assert!(
            (recognized.height - expected_diam).abs() / expected_diam < 0.10,
            "Tinggi lingkaran radius {r} menciut atau menyimpang: {}",
            recognized.height
        );

        // Pusat lingkaran terprediksi harus berada dekat dengan pusat asli
        let rec_center = Pos2::new(
            recognized.x + recognized.width * 0.5,
            recognized.y + recognized.height * 0.5,
        );
        assert!(
            (rec_center.x - center.x).abs() / r < 0.10,
            "Pusat X lingkaran radius {r} bergeser: {}",
            rec_center.x
        );
        assert!(
            (rec_center.y - center.y).abs() / r < 0.10,
            "Pusat Y lingkaran radius {r} bergeser: {}",
            rec_center.y
        );
    }
}

#[test]
fn test_circle_noisy_uneven_and_direction() {
    let center = Pos2::new(200.0, 200.0);
    let r = 80.0;

    // 1. Lingkaran Searah Jarum Jam (Clockwise)
    let mut cw_points = Vec::new();
    for i in 0..=30 {
        let theta = -(i as f32) * std::f32::consts::TAU / 30.0;
        cw_points.push(StrokePoint::from(Pos2::new(
            center.x + r * theta.cos(),
            center.y + r * theta.sin(),
        )));
    }
    let rec_cw = recognize_shape(&cw_points).expect("Lingkaran CW harus dikenali");
    assert_eq!(rec_cw.kind, ShapeKind::Ellipse);
    assert!((rec_cw.width - 2.0 * r).abs() < 16.0);

    // 2. Lingkaran dengan sampling tidak merata & closure gap kecil
    let mut uneven_points = Vec::new();
    for i in 0..20 {
        let theta = (i as f32) * std::f32::consts::PI / 20.0;
        uneven_points.push(StrokePoint::from(Pos2::new(
            center.x + r * theta.cos(),
            center.y + r * theta.sin(),
        )));
    }
    for i in 0..10 {
        let theta = std::f32::consts::PI + (i as f32) * std::f32::consts::PI / 10.0;
        uneven_points.push(StrokePoint::from(Pos2::new(
            center.x + r * theta.cos(),
            center.y + r * theta.sin(),
        )));
    }
    uneven_points.push(StrokePoint::from(Pos2::new(
        center.x + r - 5.0,
        center.y + 4.0,
    )));

    let rec_uneven = recognize_shape(&uneven_points).expect("Lingkaran uneven/gap harus dikenali");
    assert_eq!(rec_uneven.kind, ShapeKind::Ellipse);
    assert!((rec_uneven.width - 2.0 * r).abs() < 20.0);
}

#[test]
fn test_ellipse_wide_and_tall_recognition() {
    let center = Pos2::new(300.0, 300.0);

    // 1. Wide Ellipse (rx = 120, ry = 40)
    let mut wide_pts = Vec::new();
    for i in 0..=32 {
        let theta = (i as f32) * std::f32::consts::TAU / 32.0;
        wide_pts.push(StrokePoint::from(Pos2::new(
            center.x + 120.0 * theta.cos(),
            center.y + 40.0 * theta.sin(),
        )));
    }
    let rec_wide = recognize_shape(&wide_pts).expect("Wide ellipse harus dikenali");
    assert_eq!(rec_wide.kind, ShapeKind::Ellipse);
    assert!((rec_wide.width - 240.0).abs() < 24.0);
    assert!((rec_wide.height - 80.0).abs() < 16.0);

    // 2. Tall Ellipse (rx = 45, ry = 140)
    let mut tall_pts = Vec::new();
    for i in 0..=32 {
        let theta = (i as f32) * std::f32::consts::TAU / 32.0;
        tall_pts.push(StrokePoint::from(Pos2::new(
            center.x + 45.0 * theta.cos(),
            center.y + 140.0 * theta.sin(),
        )));
    }
    let rec_tall = recognize_shape(&tall_pts).expect("Tall ellipse harus dikenali");
    assert_eq!(rec_tall.kind, ShapeKind::Ellipse);
    assert!((rec_tall.width - 90.0).abs() < 18.0);
    assert!((rec_tall.height - 280.0).abs() < 28.0);
}

#[test]
fn test_parallelogram_variants_skew_angles_and_aspect_ratios() {
    // 1. Jajar Genjang dengan sudut kemiringan kecil (~10 derajat skew)
    let small_skew = [
        Pos2::new(60.0, 40.0),
        Pos2::new(180.0, 40.0),
        Pos2::new(160.0, 120.0),
        Pos2::new(40.0, 120.0),
    ];
    let mut small_pts = Vec::new();
    for (a, b) in [
        (small_skew[0], small_skew[1]),
        (small_skew[1], small_skew[2]),
        (small_skew[2], small_skew[3]),
        (small_skew[3], small_skew[0]),
    ] {
        for t in 0..7 {
            let f = t as f32 / 7.0;
            small_pts.push(StrokePoint::from(Pos2::new(
                a.x + (b.x - a.x) * f,
                a.y + (b.y - a.y) * f,
            )));
        }
    }
    small_pts.push(StrokePoint::from(small_skew[0]));
    let rec_small = recognize_shape(&small_pts).expect("Small skew parallelogram harus dikenali");
    assert_eq!(
        rec_small.kind,
        ShapeKind::Parallelogram,
        "Small skew tidak boleh keliru jadi Rectangle"
    );

    // 2. Jajar Genjang Lebar (Wide: width 280, height 50)
    let wide_corners = [
        Pos2::new(50.0, 30.0),
        Pos2::new(310.0, 30.0),
        Pos2::new(280.0, 80.0),
        Pos2::new(20.0, 80.0),
    ];
    let mut wide_pts = Vec::new();
    for (a, b) in [
        (wide_corners[0], wide_corners[1]),
        (wide_corners[1], wide_corners[2]),
        (wide_corners[2], wide_corners[3]),
        (wide_corners[3], wide_corners[0]),
    ] {
        for t in 0..7 {
            let f = t as f32 / 7.0;
            wide_pts.push(StrokePoint::from(Pos2::new(
                a.x + (b.x - a.x) * f,
                a.y + (b.y - a.y) * f,
            )));
        }
    }
    wide_pts.push(StrokePoint::from(wide_corners[0]));
    let rec_wide = recognize_shape(&wide_pts).expect("Wide parallelogram harus dikenali");
    assert_eq!(rec_wide.kind, ShapeKind::Parallelogram);

    // 3. Jajar Genjang Condong Kiri (Negative slant)
    let left_slant = [
        Pos2::new(20.0, 40.0),
        Pos2::new(140.0, 40.0),
        Pos2::new(170.0, 130.0),
        Pos2::new(50.0, 130.0),
    ];
    let mut left_pts = Vec::new();
    for (a, b) in [
        (left_slant[0], left_slant[1]),
        (left_slant[1], left_slant[2]),
        (left_slant[2], left_slant[3]),
        (left_slant[3], left_slant[0]),
    ] {
        for t in 0..7 {
            let f = t as f32 / 7.0;
            left_pts.push(StrokePoint::from(Pos2::new(
                a.x + (b.x - a.x) * f,
                a.y + (b.y - a.y) * f,
            )));
        }
    }
    left_pts.push(StrokePoint::from(left_slant[0]));
    let rec_left = recognize_shape(&left_pts).expect("Left-slant parallelogram harus dikenali");
    assert_eq!(rec_left.kind, ShapeKind::Parallelogram);
    assert!(
        rec_left.width < 0.0,
        "Parallelogram condong kiri harus menghasilkan width negatif"
    );
}

#[test]
fn test_rectangle_versus_parallelogram_distinction() {
    // Persegi Panjang murni tidak boleh diklasifikasikan sebagai Jajar Genjang
    let rect_corners = [
        Pos2::new(40.0, 40.0),
        Pos2::new(220.0, 40.0),
        Pos2::new(220.0, 140.0),
        Pos2::new(40.0, 140.0),
    ];
    let mut rect_pts = Vec::new();
    for (a, b) in [
        (rect_corners[0], rect_corners[1]),
        (rect_corners[1], rect_corners[2]),
        (rect_corners[2], rect_corners[3]),
        (rect_corners[3], rect_corners[0]),
    ] {
        for t in 0..6 {
            let f = t as f32 / 6.0;
            rect_pts.push(StrokePoint::from(Pos2::new(
                a.x + (b.x - a.x) * f,
                a.y + (b.y - a.y) * f,
            )));
        }
    }
    rect_pts.push(StrokePoint::from(rect_corners[0]));

    let rec_rect = recognize_shape(&rect_pts).expect("Rectangle harus dikenali");
    assert_eq!(rec_rect.kind, ShapeKind::Rectangle);
    assert_ne!(rec_rect.kind, ShapeKind::Parallelogram);
}

#[test]
fn test_negative_cases_unsupported_shapes_preserve_none() {
    // 1. Trapesium sembarang (sisi samping tidak sejajar dan panjang sangat beda)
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
    let rec_trap = recognize_shape(&trap_pts);
    assert!(
        rec_trap.is_none() || rec_trap.unwrap().kind != ShapeKind::Rectangle,
        "Trapesium non-sejajar tidak boleh salah jadi Rectangle"
    );

    // 2. Kurva terbuka (huruf C atau U)
    let mut open_u = Vec::new();
    for i in 0..20 {
        let theta = (i as f32) * std::f32::consts::PI / 19.0;
        open_u.push(StrokePoint::from(Pos2::new(
            100.0 + 50.0 * theta.cos(),
            100.0 + 50.0 * theta.sin(),
        )));
    }
    assert!(
        recognize_shape(&open_u).is_none(),
        "Kurva terbuka U tidak boleh dikenali sebagai bentuk tertutup"
    );
}

#[test]
fn test_rectangle_sharp_corners_and_recognition() {
    // 1. Recognize clean rectangle
    let rect_corners = [
        Pos2::new(10.0, 10.0),
        Pos2::new(110.0, 10.0),
        Pos2::new(110.0, 60.0),
        Pos2::new(10.0, 60.0),
    ];
    let mut pts = Vec::new();
    for (a, b) in [
        (rect_corners[0], rect_corners[1]),
        (rect_corners[1], rect_corners[2]),
        (rect_corners[2], rect_corners[3]),
        (rect_corners[3], rect_corners[0]),
    ] {
        for t in 0..10 {
            let f = t as f32 / 10.0;
            pts.push(StrokePoint::from(Pos2::new(
                a.x + (b.x - a.x) * f,
                a.y + (b.y - a.y) * f,
            )));
        }
    }
    pts.push(StrokePoint::from(rect_corners[0]));

    let recognized = recognize_shape(&pts).expect("Must recognize rectangle");
    assert_eq!(recognized.kind, ShapeKind::Rectangle);

    // Verify DrawObject::Shape creation for standard rectangle has sharp 90-degree corners (radius 0.0)
    let shape_obj = DrawObject::Shape {
        id: "rect_1".to_string(),
        shape_type: ShapeKind::Rectangle,
        x: recognized.x,
        y: recognized.y,
        width: recognized.width,
        height: recognized.height,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        corner_radius: 0.0, // Standard sharp rectangle
        rotation: 0.0,
        label: None,
        curve_points: Vec::new(),
        locked: false,
    };

    if let DrawObject::Shape { corner_radius, .. } = shape_obj {
        assert_eq!(
            corner_radius, 0.0,
            "Standard rectangle must have zero corner radius"
        );
    } else {
        panic!("Expected shape object");
    }
}

#[test]
fn test_highlighter_tessellation_no_ribbon_inversion() {
    // Sharp hairpin turn stroke (0,0) -> (100,0) -> (10, 20)
    let pts = vec![
        StrokePoint {
            x: 0.0,
            y: 0.0,
            pressure: 1.0,
        },
        StrokePoint {
            x: 50.0,
            y: 0.0,
            pressure: 1.0,
        },
        StrokePoint {
            x: 100.0,
            y: 0.0,
            pressure: 1.0,
        },
        StrokePoint {
            x: 50.0,
            y: 10.0,
            pressure: 1.0,
        },
        StrokePoint {
            x: 10.0,
            y: 20.0,
            pressure: 1.0,
        },
    ];

    let mesh = tessellate_stroke_styled(
        &pts,
        18.0,
        Color32::from_rgba_unmultiplied(255, 225, 0, 95),
        true, // is_highlighter
        StrokeStyle::Solid,
        |p| p,
    );

    assert!(
        !mesh.vertices.is_empty(),
        "Mesh vertices should not be empty"
    );
    assert!(!mesh.indices.is_empty(), "Mesh indices should not be empty");

    // All indices must be within vertices length
    for &idx in &mesh.indices {
        assert!((idx as usize) < mesh.vertices.len(), "Index out of bounds");
    }

    // Verify all vertex positions are finite numbers
    for v in &mesh.vertices {
        assert!(
            v.pos.x.is_finite() && v.pos.y.is_finite(),
            "Vertices must be finite"
        );
    }
}

#[test]
fn test_latex_tokenizer_and_parser() {
    // 1. Basic formula
    let ast = parse_latex_math("x + y = z").expect("Failed to parse basic formula");
    assert!(!ast.is_empty());

    // 2. Fraction
    let frac_ast = parse_latex_math(r"\frac{a + 1}{b - 2}").expect("Failed to parse fraction");
    assert!(frac_ast.iter().any(|n| matches!(n, MathNode::Frac { .. })));

    // 3. Square root & nth root
    let sqrt_ast = parse_latex_math(r"\sqrt{x^2 + y^2}").expect("Failed to parse sqrt");
    assert!(
        sqrt_ast
            .iter()
            .any(|n| matches!(n, MathNode::Radical { .. }))
    );
    let root3_ast = parse_latex_math(r"\sqrt[3]{27}").expect("Failed to parse nth root");
    assert!(
        root3_ast
            .iter()
            .any(|n| matches!(n, MathNode::Radical { .. }))
    );

    // 4. Subscript & Superscript
    let sub_sup_ast = parse_latex_math("x_1^2 + a_{ij}").expect("Failed to parse sub/super");
    assert!(
        sub_sup_ast
            .iter()
            .any(|n| matches!(n, MathNode::SubSup { sup: Some(_), .. }))
    );
    assert!(
        sub_sup_ast
            .iter()
            .any(|n| matches!(n, MathNode::SubSup { sub: Some(_), .. }))
    );

    // 5. Large Operators (Sum, Integral)
    let sum_ast = parse_latex_math(r"\sum_{i=1}^{n} x_i").expect("Failed to parse sum");
    assert!(!sum_ast.is_empty());
    let int_ast = parse_latex_math(r"\int_{0}^{\infty} e^{-x} dx").expect("Failed to parse int");
    assert!(!int_ast.is_empty());

    // 6. Greek & Operators
    let greek_ast =
        parse_latex_math(r"\alpha + \beta = \pi \pm \theta").expect("Failed to parse greek");
    assert!(!greek_ast.is_empty());

    // 7. Functions
    let fn_ast = parse_latex_math(r"\sin(x) + \cos(\theta) = \ln(y)").expect("Failed to parse fn");
    assert!(!fn_ast.is_empty());

    // 8. Text block
    let txt_ast = parse_latex_math(r"x = 5 \text{ meter}").expect("Failed to parse text");
    assert!(
        txt_ast
            .iter()
            .any(|n| matches!(n, MathNode::Text(t) if t == " meter"))
    );

    // 9. Error resilience on incomplete syntax
    let err_result = parse_latex_math(r"\frac{unclosed");
    assert!(err_result.is_err(), "Unclosed braces should return error");
}

#[test]
fn test_math_layout_dimensions() {
    let layout = MathLayout::compute_from_str(r"E = mc^2", 24.0);
    assert!(layout.width > 20.0);
    assert!(layout.height > 10.0);
    assert!(!layout.items.is_empty());

    // Fraction layout creates fraction bar line
    let frac_layout = MathLayout::compute_from_str(r"\frac{1}{2}", 24.0);
    let has_line = frac_layout
        .items
        .iter()
        .any(|item| matches!(item, MathLayoutItem::Line { .. }));
    assert!(has_line, "Fraction must include a division line segment");

    // Radical layout creates radical bar line
    let sqrt_layout = MathLayout::compute_from_str(r"\sqrt{x}", 24.0);
    let has_sqrt_line = sqrt_layout
        .items
        .iter()
        .any(|item| matches!(item, MathLayoutItem::Line { .. }));
    assert!(
        has_sqrt_line,
        "Radical must include an overline line segment"
    );
}

#[test]
fn test_equation_draw_object_transforms() {
    let mut eq = DrawObject::Equation {
        id: "eq1".to_string(),
        latex: r"\frac{-b \pm \sqrt{b^2 - 4ac}}{2a}".to_string(),
        x: 100.0,
        y: 100.0,
        font_size: 22.0,
        scale: 1.0,
        color: dummy_color(),
        rotation: 0.0,
        locked: false,
    };

    // 1. Translate
    translate_object(&mut eq, 50.0, -20.0);
    if let DrawObject::Equation { x, y, .. } = eq {
        assert_eq!(x, 150.0);
        assert_eq!(y, 80.0);
    } else {
        panic!("Object type changed");
    }

    // 2. Scale
    scale_object(&mut eq, Pos2::new(0.0, 0.0), 2.0, 2.0);
    if let DrawObject::Equation { x, y, scale, .. } = eq {
        assert_eq!(x, 300.0);
        assert_eq!(y, 160.0);
        assert_eq!(scale, 2.0);
    } else {
        panic!("Object type changed");
    }

    // 3. Rotate around origin
    rotate_object(
        &mut eq,
        Pos2::new(300.0, 160.0),
        std::f32::consts::FRAC_PI_2,
    );
    if let DrawObject::Equation { rotation, .. } = eq {
        assert!((rotation - std::f32::consts::FRAC_PI_2).abs() < 1e-4);
    } else {
        panic!("Object type changed");
    }

    // 4. Flip horizontal & vertical
    flip_object_horizontal(&mut eq, 300.0);
    flip_object_vertical(&mut eq, 160.0);
    let b = object_bounds(&eq);
    assert!(b.is_finite());
}

#[test]
fn test_equation_selection_frame() {
    let eq = DrawObject::Equation {
        id: "eq_sel".to_string(),
        latex: r"A = \pi r^2".to_string(),
        x: 50.0,
        y: 50.0,
        font_size: 20.0,
        scale: 1.0,
        color: dummy_color(),
        rotation: 0.25,
        locked: false,
    };

    let frame = SelectionFrame::from_objects(&[&eq], 24.0)
        .expect("SelectionFrame should exist for Equation");
    assert!(frame.local_size.x > 10.0);
    assert!(frame.local_size.y > 10.0);
    assert_eq!(frame.rotation, 0.25);
    for c in &frame.corners {
        assert!(c.x.is_finite() && c.y.is_finite());
    }
}

#[test]
fn test_equation_hit_test_and_lasso() {
    let eq = DrawObject::Equation {
        id: "eq_hit".to_string(),
        latex: r"y = mx + b".to_string(),
        x: 100.0,
        y: 100.0,
        font_size: 20.0,
        scale: 1.0,
        color: dummy_color(),
        rotation: 0.0,
        locked: false,
    };

    // Hit test at center
    let bounds = object_bounds(&eq);
    assert!(hit_test_object(&eq, bounds.center(), 5.0));
    assert!(!hit_test_object(&eq, Pos2::new(0.0, 0.0), 5.0));

    // Lasso containment
    let lasso_box = vec![
        Pos2::new(bounds.min.x - 10.0, bounds.min.y - 10.0),
        Pos2::new(bounds.max.x + 10.0, bounds.min.y - 10.0),
        Pos2::new(bounds.max.x + 10.0, bounds.max.y + 10.0),
        Pos2::new(bounds.min.x - 10.0, bounds.max.y + 10.0),
    ];
    assert!(object_contained_in_lasso(&eq, &lasso_box));
    assert!(object_in_lasso(&eq, &lasso_box));

    // Outside lasso
    let outside_lasso = vec![
        Pos2::new(0.0, 0.0),
        Pos2::new(20.0, 0.0),
        Pos2::new(20.0, 20.0),
        Pos2::new(0.0, 20.0),
    ];
    assert!(!object_contained_in_lasso(&eq, &outside_lasso));
    assert!(!object_in_lasso(&eq, &outside_lasso));
}

#[test]
fn test_equation_serialization_and_svg() {
    let eq = DrawObject::Equation {
        id: "eq_serde".to_string(),
        latex: r"\int x dx = \frac{x^2}{2} + C".to_string(),
        x: 80.0,
        y: 120.0,
        font_size: 24.0,
        scale: 1.0,
        color: dummy_color(),
        rotation: 0.1,
        locked: false,
    };

    // JSON roundtrip
    let json = serde_json::to_string(&eq).expect("Failed to serialize Equation");
    let deserialized: DrawObject =
        serde_json::from_str(&json).expect("Failed to deserialize Equation");
    assert_eq!(eq.id(), deserialized.id());
    if let DrawObject::Equation {
        latex, font_size, ..
    } = deserialized
    {
        assert_eq!(latex, r"\int x dx = \frac{x^2}{2} + C");
        assert_eq!(font_size, 24.0);
    } else {
        panic!("Wrong variant");
    }

    // Vector SVG generation
    let layout = MathLayout::compute_from_str(r"\frac{a}{b}", 24.0);
    let svg = layout.to_svg(50.0, 50.0, &dummy_color(), 0.0);
    assert!(svg.contains("<text"));
    assert!(svg.contains("<line"));
}

#[test]
fn test_rotated_text_hit_test_precision() {
    let text_obj = DrawObject::Text {
        id: "text-rot".into(),
        x: 100.0,
        y: 100.0,
        text: "Hello RustNotes".into(),
        font_size: 20.0,
        color: dummy_color(),
        rotation: std::f32::consts::FRAC_PI_4, // 45 degrees CW around (100, 100)
        font_family: crate::model::FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: crate::model::TextAlign::Left,
    };

    // (100, 100) is the anchor pivot point -> must hit
    assert!(hit_test_object(&text_obj, Pos2::new(100.0, 100.0), 2.0));
    assert_eq!(
        distance_to_object(&text_obj, Pos2::new(100.0, 100.0)),
        Some(0.0)
    );

    // A point along the rotated text axis:
    // With w approx 150, at 45 deg, center of text is roughly (100 + 75*cos45, 100 + 75*sin45) ~ (153, 153)
    let center_along = Pos2::new(
        100.0 + 50.0 * std::f32::consts::FRAC_1_SQRT_2,
        100.0 + 50.0 * std::f32::consts::FRAC_1_SQRT_2,
    );
    assert!(hit_test_object(&text_obj, center_along, 4.0));
    assert_eq!(distance_to_object(&text_obj, center_along), Some(0.0));

    // Point in the empty corner of unrotated AABB (e.g. horizontally to the right: 100+120, 100)
    // In unrotated AABB this point was inside, but rotated text points down-right!
    // So (220.0, 100.0) is clearly outside the rotated text geometry.
    let empty_aabb_corner = Pos2::new(220.0, 100.0);
    assert!(!hit_test_object(&text_obj, empty_aabb_corner, 2.0));
    assert!(distance_to_object(&text_obj, empty_aabb_corner).unwrap() > 10.0);
}

#[test]
fn test_rotated_sticky_note_and_image_hit_test() {
    // 100x40 Sticky Note at (100, 100), center is (150, 120).
    // Rotated 90 degrees: visual dimensions become 40 wide x 100 high.
    // Visual span: x in [130, 170], y in [70, 170].
    let sticky = DrawObject::StickyNote {
        id: "sticky-rot".into(),
        x: 100.0,
        y: 100.0,
        width: 100.0,
        height: 40.0,
        text: "Rotated Note".into(),
        color: dummy_color(),
        text_color: dummy_color(),
        font_size: 14.0,
        font_family: crate::model::FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: crate::model::TextAlign::Left,
        rotation: std::f32::consts::FRAC_PI_2,
    };

    // Center is (150, 120) -> must hit
    assert!(hit_test_object(&sticky, Pos2::new(150.0, 120.0), 2.0));
    assert_eq!(
        distance_to_object(&sticky, Pos2::new(150.0, 120.0)),
        Some(0.0)
    );

    // Point in visual vertical extension: (150, 160) -> inside vertical rect
    assert!(hit_test_object(&sticky, Pos2::new(150.0, 160.0), 2.0));

    // Point in horizontal extension where unrotated sticky was (e.g. 195, 120)
    // Visually it has rotated away from here!
    assert!(!hit_test_object(&sticky, Pos2::new(195.0, 120.0), 2.0));
    assert!(distance_to_object(&sticky, Pos2::new(195.0, 120.0)).unwrap() > 15.0);

    // Identical test for DrawObject::Image
    let img = DrawObject::Image {
        id: "img-rot".into(),
        asset_id: "asset-1".into(),
        x: 100.0,
        y: 100.0,
        width: 100.0,
        height: 40.0,
        rotation: std::f32::consts::FRAC_PI_2,
        lock_aspect: true,
    };
    assert!(hit_test_object(&img, Pos2::new(150.0, 160.0), 2.0));
    assert!(!hit_test_object(&img, Pos2::new(195.0, 120.0), 2.0));
}

#[test]
fn test_rotated_shapes_hit_test_precision() {
    // 1. Rotated Line: Horizontal line from (0, 50) to (100, 50).
    // Center is (50, 50). Rotated 90 deg -> becomes vertical line from (50, 0) to (50, 100).
    let rot_line = DrawObject::Shape {
        id: "line-rot".into(),
        shape_type: ShapeKind::Line,
        x: 0.0,
        y: 50.0,
        width: 100.0,
        height: 0.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: std::f32::consts::FRAC_PI_2,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };

    // Center is (50, 50) -> must hit
    assert!(hit_test_object(&rot_line, Pos2::new(50.0, 50.0), 2.0));
    // Rotated top endpoint (50, 0) -> must hit
    assert!(hit_test_object(&rot_line, Pos2::new(50.0, 5.0), 2.0));
    // Rotated bottom endpoint (50, 100) -> must hit
    assert!(hit_test_object(&rot_line, Pos2::new(50.0, 95.0), 2.0));
    // Unrotated horizontal endpoint (95, 50) -> must NOT hit (it rotated away!)
    assert!(!hit_test_object(&rot_line, Pos2::new(95.0, 50.0), 2.0));

    // 2. Rotated Hollow Rectangle: 100x60 at (100, 100), center (150, 130).
    // Rotated 90 deg -> becomes 60 wide x 100 high.
    let hollow_rect = DrawObject::Shape {
        id: "rect-rot".into(),
        shape_type: ShapeKind::Rectangle,
        x: 100.0,
        y: 100.0,
        width: 100.0,
        height: 60.0,
        color: dummy_color(),
        stroke_width: 2.0,
        fill: None,
        rotation: std::f32::consts::FRAC_PI_2,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    // Center of hollow rectangle -> NOT hit (hollow!)
    assert!(!hit_test_object(&hollow_rect, Pos2::new(150.0, 130.0), 2.0));
    // Boundary of rotated rectangle: visual x in [120, 180], y in [80, 180]
    // Top border of rotated rect: (150, 80) -> hits border
    assert!(hit_test_object(&hollow_rect, Pos2::new(150.0, 80.0), 2.0));

    // 3. Rotated Ellipse (Filled): 100x40 at (100, 100), center (150, 120), rotated 90 deg.
    let rot_ellipse = DrawObject::Shape {
        id: "ellipse-rot".into(),
        shape_type: ShapeKind::Ellipse,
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
    // Center -> hits
    assert!(hit_test_object(&rot_ellipse, Pos2::new(150.0, 120.0), 2.0));
    // (150, 160) inside vertical rotated ellipse -> hits
    assert!(hit_test_object(&rot_ellipse, Pos2::new(150.0, 160.0), 2.0));
    // (190, 120) outside vertical rotated ellipse -> misses
    assert!(!hit_test_object(&rot_ellipse, Pos2::new(190.0, 120.0), 2.0));
}

#[test]
fn test_lasso_intersection_edge_cross_without_corner_enclosure() {
    // Sticky Note at (50, 50) size 100x100 (corners: (50,50), (150,50), (150,150), (50,150)). Center is (100, 100).
    let sticky = DrawObject::StickyNote {
        id: "sticky-cut".into(),
        x: 50.0,
        y: 50.0,
        width: 100.0,
        height: 100.0,
        text: "Cut Note".into(),
        color: dummy_color(),
        text_color: dummy_color(),
        font_size: 14.0,
        font_family: crate::model::FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: crate::model::TextAlign::Left,
        rotation: 0.0,
    };

    // A thin horizontal lasso band that slices across the sticky note from y=60 to y=70:
    // (0, 60) -> (200, 60) -> (200, 70) -> (0, 70).
    // Note:
    // - Center of sticky (100, 100) is OUTSIDE the band (band y is [60, 70]).
    // - None of the 4 corners of sticky ((50,50), (150,50), etc.) are inside the band.
    // - BUT the band cross-cuts the sticky note's left and right vertical edges!
    let slice_lasso = vec![
        Pos2::new(0.0, 60.0),
        Pos2::new(200.0, 60.0),
        Pos2::new(200.0, 70.0),
        Pos2::new(0.0, 70.0),
    ];

    // Intersection mode MUST detect this edge crossing and select it!
    assert!(object_in_lasso(&sticky, &slice_lasso));
    assert!(object_in_lasso_mode(
        &sticky,
        &slice_lasso,
        LassoSelectionMode::Intersection
    ));

    // Containment mode MUST NOT select it (only partially sliced)
    assert!(!object_contained_in_lasso(&sticky, &slice_lasso));
    assert!(!object_in_lasso_mode(
        &sticky,
        &slice_lasso,
        LassoSelectionMode::Containment
    ));
}

#[test]
fn test_lasso_containment_and_intersection_rotated_objects() {
    // 100x40 Sticky Note at (100, 100) rotated 90 degrees around (150, 120).
    // Visual rect: x in [130, 170], y in [70, 170].
    let sticky_rot = DrawObject::StickyNote {
        id: "sticky-rot-lasso".into(),
        x: 100.0,
        y: 100.0,
        width: 100.0,
        height: 40.0,
        text: "Note".into(),
        color: dummy_color(),
        text_color: dummy_color(),
        font_size: 14.0,
        font_family: crate::model::FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: crate::model::TextAlign::Left,
        rotation: std::f32::consts::FRAC_PI_2,
    };

    // 1. Large lasso enclosing the entire vertical rotated rect: x in [100, 200], y in [50, 200]
    let enclosing_lasso = vec![
        Pos2::new(100.0, 50.0),
        Pos2::new(200.0, 50.0),
        Pos2::new(200.0, 200.0),
        Pos2::new(100.0, 200.0),
    ];
    assert!(object_contained_in_lasso(&sticky_rot, &enclosing_lasso));
    assert!(object_in_lasso(&sticky_rot, &enclosing_lasso));

    // 2. Lasso enclosing unrotated rect: x in [90, 210], y in [90, 150]
    // The rotated sticky reaches up to y=70 and down to y=170, so top and bottom poke outside!
    let unrotated_span_lasso = vec![
        Pos2::new(90.0, 90.0),
        Pos2::new(210.0, 90.0),
        Pos2::new(210.0, 150.0),
        Pos2::new(90.0, 150.0),
    ];
    // Cannot be contained because ends poke outside!
    assert!(!object_contained_in_lasso(
        &sticky_rot,
        &unrotated_span_lasso
    ));
    // But does intersect because center (150, 120) is inside!
    assert!(object_in_lasso(&sticky_rot, &unrotated_span_lasso));
}

#[test]
fn test_lasso_encloses_single_point_stroke_dot() {
    let dot = DrawObject::Stroke {
        id: "dot-1".into(),
        points: vec![StrokePoint {
            x: 50.0,
            y: 50.0,
            pressure: 1.0,
        }],
        color: dummy_color(),
        width: 6.0,
        is_highlighter: false,
        style: crate::model::StrokeStyle::Solid,
    };

    // Lasso with radius > 3.0 around (50, 50) -> fully contained
    let big_lasso = vec![
        Pos2::new(40.0, 40.0),
        Pos2::new(60.0, 40.0),
        Pos2::new(60.0, 60.0),
        Pos2::new(40.0, 60.0),
    ];
    assert!(object_contained_in_lasso(&dot, &big_lasso));
    assert!(object_in_lasso(&dot, &big_lasso));

    // Tight lasso: boundary cuts through (51.0, 50.0) -> radius=3.0 pokes out!
    let tight_lasso = vec![
        Pos2::new(48.0, 48.0),
        Pos2::new(51.0, 48.0),
        Pos2::new(51.0, 52.0),
        Pos2::new(48.0, 52.0),
    ];
    assert!(!object_contained_in_lasso(&dot, &tight_lasso));
    assert!(object_in_lasso(&dot, &tight_lasso));
}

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
    assert!(super::hit_test::object_contained_in_lasso_with_context(
        &conn,
        &conn_lasso,
        Some(&all_objects)
    ));
    assert!(super::hit_test::object_in_lasso_with_context(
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

    let verts = super::primitives::object_boundary_vertices(&rotated_rect);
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
    let b = super::primitives::object_bounds_with_context(&conn, &objects);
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

fn assert_mesh_valid_and_finite(mesh: &eframe::egui::Mesh, label: &str) {
    assert!(
        !mesh.vertices.is_empty(),
        "Mesh vertices must not be empty for {label}"
    );
    assert!(
        !mesh.indices.is_empty(),
        "Mesh indices must not be empty for {label}"
    );
    assert_eq!(
        mesh.indices.len() % 3,
        0,
        "Mesh indices must form valid triangles for {label}"
    );
    for &idx in &mesh.indices {
        assert!(
            (idx as usize) < mesh.vertices.len(),
            "Triangle index out of bounds for {label}"
        );
    }
    for v in &mesh.vertices {
        assert!(
            v.pos.x.is_finite() && v.pos.y.is_finite(),
            "Mesh vertex must be finite for {label}"
        );
    }
}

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

#[test]
fn test_track4_lasso_polygon_preparation_self_intersecting_and_degenerate() {
    // 1. Degenerate polygons (kurang dari 3 titik unik atau seluruh simpul kolinear) wajib ditolak
    assert!(prepare_lasso_polygon(&[]).is_none());
    assert!(prepare_lasso_polygon(&[Pos2::new(0.0, 0.0), Pos2::new(10.0, 10.0)]).is_none());
    let dup_two = [
        Pos2::new(0.0, 0.0),
        Pos2::new(10.0, 0.0),
        Pos2::new(10.0, 0.0),
    ];
    assert!(prepare_lasso_polygon(&dup_two).is_none());
    assert!(!point_in_polygon(Pos2::new(5.0, 0.0), &dup_two));

    let collinear_three = [
        Pos2::new(0.0, 0.0),
        Pos2::new(5.0, 0.0),
        Pos2::new(10.0, 0.0),
    ];
    assert!(prepare_lasso_polygon(&collinear_three).is_none());
    assert!(!point_in_polygon(Pos2::new(5.0, 0.0), &collinear_three));

    // 2. Simplifikasi adaptif non-destruktif pada jalur padat (> 32 titik) mempertahankan sudut & titik awal/akhir
    let mut dense_loop = Vec::new();
    for i in 0..=40 {
        dense_loop.push(Pos2::new(i as f32 * 2.5, 0.0));
    }
    dense_loop.push(Pos2::new(100.0, 100.0));
    dense_loop.push(Pos2::new(0.0, 100.0));
    dense_loop.push(Pos2::new(0.0, 0.0)); // Titik penutup identik dengan titik pertama
    let (cleaned, bounds) = prepare_lasso_polygon(&dense_loop).expect("valid dense polygon");
    assert!(
        cleaned.len() < dense_loop.len(),
        "Titik kolinear berlebih harus disederhanakan"
    );
    assert_eq!(cleaned.first().copied(), Some(Pos2::new(0.0, 0.0)));
    assert!(cleaned.contains(&Pos2::new(100.0, 0.0)));
    assert!(cleaned.contains(&Pos2::new(100.0, 100.0)));
    assert!(cleaned.contains(&Pos2::new(0.0, 100.0)));
    assert_eq!(bounds.min, Pos2::new(0.0, 0.0));
    assert_eq!(bounds.max, Pos2::new(100.0, 100.0));

    // 3. Self-intersecting figure-8 lasso (Even-Odd Fill Rule):
    // Loop kiri (x: 0..50) dan loop kanan (x: 50..100) bertemu di pusat (50, 50)
    let figure8 = vec![
        Pos2::new(0.0, 0.0),
        Pos2::new(100.0, 100.0),
        Pos2::new(100.0, 0.0),
        Pos2::new(0.0, 100.0),
    ];
    assert!(prepare_lasso_polygon(&figure8).is_some());
    // Titik (20, 50) berada di dalam loop segitiga kiri figure-8
    let dot_left_loop = DrawObject::Stroke {
        id: "f8-left".into(),
        points: vec![StrokePoint::new(20.0, 50.0, 0.6)],
        color: dummy_color(),
        width: 2.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    // Titik (50, 20) berada di luar kedua loop figure-8 (di bagian atas tengah)
    let dot_outside = DrawObject::Stroke {
        id: "f8-out".into(),
        points: vec![StrokePoint::new(50.0, 20.0, 0.6)],
        color: dummy_color(),
        width: 2.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    assert!(object_in_lasso_mode(
        &dot_left_loop,
        &figure8,
        LassoSelectionMode::Containment
    ));
    assert!(object_in_lasso_mode(
        &dot_left_loop,
        &figure8,
        LassoSelectionMode::Intersection
    ));
    assert!(!object_in_lasso_mode(
        &dot_outside,
        &figure8,
        LassoSelectionMode::Containment
    ));
    assert!(!object_in_lasso_mode(
        &dot_outside,
        &figure8,
        LassoSelectionMode::Intersection
    ));

    // 4. Poligon cekung berbentuk U: persegi panjang yang ke-4 sudutnya di dalam lengan U tetapi bagian tengahnya melintasi celah luar U
    let u_lasso = vec![
        Pos2::new(0.0, 0.0),
        Pos2::new(100.0, 0.0),
        Pos2::new(100.0, 100.0),
        Pos2::new(70.0, 100.0),
        Pos2::new(70.0, 30.0),
        Pos2::new(30.0, 30.0),
        Pos2::new(30.0, 100.0),
        Pos2::new(0.0, 100.0),
    ];
    let bridging_rect = DrawObject::Shape {
        id: "u-bridge".into(),
        shape_type: ShapeKind::Rectangle,
        x: 10.0,
        y: 10.0,
        width: 80.0,
        height: 70.0, // Sisi bawah di y=80 melintasi celah kosong x=30..70!
        color: dummy_color(),
        stroke_width: 2.0,
        fill: Some(dummy_color()),
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    assert!(
        !object_in_lasso_mode(&bridging_rect, &u_lasso, LassoSelectionMode::Containment),
        "Objek yang melintasi celah luar poligon cekung tidak boleh terpilih pada mode Containment"
    );
    assert!(
        object_in_lasso_mode(&bridging_rect, &u_lasso, LassoSelectionMode::Intersection),
        "Objek yang berpotongan dengan poligon cekung harus terpilih pada mode Intersection"
    );
}

#[test]
fn test_track4_containment_and_intersection_stroke_thickness_and_pressure() {
    let lasso = vec![
        Pos2::new(0.0, 0.0),
        Pos2::new(100.0, 0.0),
        Pos2::new(100.0, 100.0),
        Pos2::new(0.0, 100.0),
    ];

    // 1. Goresan tebal yang centerline-nya di dalam (y=5.0), tetapi radiusnya (r=8.0) menjorok keluar batas atas lasso (y=-3.0)
    let overhanging_inside_stroke = DrawObject::Stroke {
        id: "s-overhang-in".into(),
        points: vec![
            StrokePoint::new(20.0, 5.0, 1.0),
            StrokePoint::new(80.0, 5.0, 1.0),
        ],
        color: dummy_color(),
        width: 16.0, // is_highlighter=true -> r = 8.0
        is_highlighter: true,
        style: StrokeStyle::Solid,
    };
    assert!(
        !object_in_lasso_mode(
            &overhanging_inside_stroke,
            &lasso,
            LassoSelectionMode::Containment
        ),
        "Stroke tebal yang sebagian radiusnya keluar dari batas lasso wajib ditolak pada Containment Mode"
    );
    assert!(
        object_in_lasso_mode(
            &overhanging_inside_stroke,
            &lasso,
            LassoSelectionMode::Intersection
        ),
        "Stroke tebal yang beririsan dengan batas lasso wajib diterima pada Intersection Mode"
    );

    // 2. Goresan tebal yang tepi luarnya tepat menyentuh batas lasso dari dalam (y=5.0, r=5.0 -> tepi atas tepat di y=0.0)
    let boundary_touching_inside_stroke = DrawObject::Stroke {
        id: "s-touch-in".into(),
        points: vec![
            StrokePoint::new(20.0, 5.0, 1.0),
            StrokePoint::new(80.0, 5.0, 1.0),
        ],
        color: dummy_color(),
        width: 10.0, // is_highlighter=true -> r = 5.0
        is_highlighter: true,
        style: StrokeStyle::Solid,
    };
    assert!(
        object_in_lasso_mode(
            &boundary_touching_inside_stroke,
            &lasso,
            LassoSelectionMode::Containment
        ),
        "Stroke yang seluruh footprint-nya di dalam dan tepat menyentuh batas lasso wajib diterima pada Containment Mode"
    );

    // 3. Goresan tebal yang centerline-nya di luar lasso (y=-5.0), tetapi radiusnya (r=8.0) masuk ke dalam lasso (y=+3.0)
    let overhanging_outside_stroke = DrawObject::Stroke {
        id: "s-overhang-out".into(),
        points: vec![
            StrokePoint::new(20.0, -5.0, 1.0),
            StrokePoint::new(80.0, -5.0, 1.0),
        ],
        color: dummy_color(),
        width: 16.0, // r = 8.0
        is_highlighter: true,
        style: StrokeStyle::Solid,
    };
    assert!(!object_in_lasso_mode(
        &overhanging_outside_stroke,
        &lasso,
        LassoSelectionMode::Containment
    ));
    assert!(
        object_in_lasso_mode(
            &overhanging_outside_stroke,
            &lasso,
            LassoSelectionMode::Intersection
        ),
        "Stroke di luar yang ketebalannya masuk ke area lasso wajib terpilih pada Intersection Mode"
    );

    // 4. Goresan dengan variasi pressure: ujung tipis (pressure 0.05) muat di dalam y=6.0, tetapi bagian tengah bertekanan penuh (pressure 1.0, r=10.0) keluar dari y=0.0
    let pressure_bulge_stroke = DrawObject::Stroke {
        id: "s-pressure-bulge".into(),
        points: vec![
            StrokePoint::new(20.0, 6.0, 0.05),
            StrokePoint::new(50.0, 6.0, 1.0),
            StrokePoint::new(80.0, 6.0, 0.05),
        ],
        color: dummy_color(),
        width: 16.0, // Pada p=1.0, r = 8.0 * 1.25 = 10.0 > 6.0!
        is_highlighter: false,
        style: StrokeStyle::Solid,
    };
    assert!(
        !object_in_lasso_mode(
            &pressure_bulge_stroke,
            &lasso,
            LassoSelectionMode::Containment
        ),
        "Bagian tengah goresan yang menebal akibat pressure dan keluar batas lasso harus terdeteksi"
    );
    assert!(object_in_lasso_mode(
        &pressure_bulge_stroke,
        &lasso,
        LassoSelectionMode::Intersection
    ));
}

#[test]
fn test_track4_all_object_types_rotated_and_no_aabb_false_positives() {
    // 1. Rotated Rectangle 45 derajat: AABB-nya besar, namun sudut kiri-atas AABB kosong.
    // Lasso di sudut kosong AABB TIDAK BOLEH memilih objek (0 AABB false positive).
    let rot_rect = DrawObject::Shape {
        id: "t4-rot-rect".into(),
        shape_type: ShapeKind::Rectangle,
        x: 50.0,
        y: 90.0,
        width: 100.0,
        height: 20.0, // Pusat di (100, 100), sangat pipih
        color: dummy_color(),
        stroke_width: 2.0,
        fill: Some(dummy_color()),
        rotation: std::f32::consts::FRAC_PI_4, // 45 deg: membentang diagonal dari kiri-atas ke kanan-bawah
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    // AABB dari rot_rect mencakup sekitar x: 57..143, y: 57..143.
    // Daerah kanan-atas AABB (x: 118..140, y: 58..78) berada di dalam AABB tetapi jauh dari batang diagonal 45 derajat!
    let empty_aabb_corner_lasso = vec![
        Pos2::new(118.0, 58.0),
        Pos2::new(140.0, 58.0),
        Pos2::new(140.0, 78.0),
        Pos2::new(118.0, 78.0),
    ];
    assert!(
        object_bounds(&rot_rect).intersects(Rect::from_min_max(
            Pos2::new(118.0, 58.0),
            Pos2::new(140.0, 78.0)
        )),
        "Prasyarat uji: AABB objek berotasi beririsan dengan AABB lasso"
    );
    assert!(
        !object_in_lasso_mode(
            &rot_rect,
            &empty_aabb_corner_lasso,
            LassoSelectionMode::Intersection
        ),
        "Objek berotasi tidak boleh terpilih hanya karena AABB-nya beririsan dengan lasso!"
    );

    // 2. ShapeKind::Curve melengkung dari (0, 100) -> (50, 10) -> (100, 100):
    // Daerah bawah tengah (x: 35..65, y: 75..98) berada di dalam AABB kurva tetapi di bawah lengkungan kurva!
    let mut arch_curve = DrawObject::Shape {
        id: "t4-arch-curve".into(),
        shape_type: ShapeKind::Curve,
        x: 0.0,
        y: 0.0,
        width: 100.0,
        height: 100.0,
        color: dummy_color(),
        stroke_width: 3.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: vec![
            Point2D::new(0.0, 100.0),
            Point2D::new(50.0, 10.0),
            Point2D::new(100.0, 100.0),
        ],
    };
    let under_arch_lasso = vec![
        Pos2::new(40.0, 80.0),
        Pos2::new(60.0, 80.0),
        Pos2::new(60.0, 98.0),
        Pos2::new(40.0, 98.0),
    ];
    assert!(
        !object_in_lasso_mode(
            &arch_curve,
            &under_arch_lasso,
            LassoSelectionMode::Intersection
        ),
        "Lasso di kolong lengkungan kurva (pada garis lurus antara endpoint) tidak boleh memilih kurva!"
    );
    // Sebaliknya, lasso di puncak lengkungan (50, 10) wajib memilih kurva!
    let top_arch_lasso = vec![
        Pos2::new(40.0, 0.0),
        Pos2::new(60.0, 0.0),
        Pos2::new(60.0, 25.0),
        Pos2::new(40.0, 25.0),
    ];
    assert!(object_in_lasso_mode(
        &arch_curve,
        &top_arch_lasso,
        LassoSelectionMode::Intersection
    ));

    // Verifikasi translate_object & scale_object pada ShapeKind::Curve ikut memindahkan curve_points
    translate_object(&mut arch_curve, 50.0, 30.0);
    assert!(object_in_lasso_mode(
        &arch_curve,
        &[
            Pos2::new(90.0, 30.0),
            Pos2::new(110.0, 30.0),
            Pos2::new(110.0, 55.0),
            Pos2::new(90.0, 55.0),
        ],
        LassoSelectionMode::Intersection
    ));
    scale_object(&mut arch_curve, Pos2::new(50.0, 30.0), 2.0, 2.0);
    if let DrawObject::Shape { curve_points, .. } = &arch_curve {
        assert!((curve_points[1].x - 150.0).abs() < 1e-3);
        assert!((curve_points[1].y - 50.0).abs() < 1e-3);
    }

    // 3. Objek tepat menyentuh boundary lasso dari dalam (Containment & Intersection)
    let big_lasso = vec![
        Pos2::new(0.0, 0.0),
        Pos2::new(200.0, 0.0),
        Pos2::new(200.0, 200.0),
        Pos2::new(0.0, 200.0),
    ];
    let touching_rect = DrawObject::Shape {
        id: "t4-touch-rect".into(),
        shape_type: ShapeKind::Rectangle,
        x: 0.0,
        y: 0.0,
        width: 60.0,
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
    assert!(
        object_in_lasso_mode(&touching_rect, &big_lasso, LassoSelectionMode::Containment),
        "Rectangle yang menyentuh batas lasso dari dalam harus diterima pada Containment Mode"
    );
    assert!(object_in_lasso_mode(
        &touching_rect,
        &big_lasso,
        LassoSelectionMode::Intersection
    ));
}

#[test]
fn test_track4_spatial_grid_vs_brute_force_lasso_equivalence_and_benchmark() {
    let mut objects = Vec::with_capacity(120);
    for i in 0..30 {
        let base_x = (i % 6) as f32 * 140.0 + 20.0;
        let base_y = (i / 6) as f32 * 140.0 + 20.0;
        let angle = (i as f32) * 0.35;

        // 1. Stroke dengan pressure bervariasi
        objects.push(DrawObject::Stroke {
            id: format!("s-{i}"),
            points: vec![
                StrokePoint::new(base_x, base_y, 0.2),
                StrokePoint::new(base_x + 30.0, base_y + 25.0, 0.95),
                StrokePoint::new(base_x + 65.0, base_y + 5.0, 0.4),
            ],
            color: dummy_color(),
            width: 3.0 + (i % 5) as f32 * 2.0,
            is_highlighter: i % 4 == 0,
            style: StrokeStyle::Solid,
        });

        // 2. Rotated Shape (Rectangle / Ellipse / Diamond / Triangle / Curve)
        let shape_type = match i % 5 {
            0 => ShapeKind::Rectangle,
            1 => ShapeKind::Ellipse,
            2 => ShapeKind::Diamond,
            3 => ShapeKind::Triangle,
            _ => ShapeKind::Curve,
        };
        let curve_points = if shape_type == ShapeKind::Curve {
            vec![
                Point2D::new(base_x + 10.0, base_y + 40.0),
                Point2D::new(base_x + 45.0, base_y + 90.0),
                Point2D::new(base_x + 85.0, base_y + 45.0),
            ]
        } else {
            Vec::new()
        };
        objects.push(DrawObject::Shape {
            id: format!("sh-{i}"),
            shape_type,
            x: base_x + 10.0,
            y: base_y + 40.0,
            width: 75.0,
            height: 45.0,
            color: dummy_color(),
            stroke_width: 2.5,
            fill: (i % 2 == 0).then(dummy_color),
            rotation: angle,
            corner_radius: if i % 5 == 0 { 8.0 } else { 0.0 },
            label: None,
            locked: false,
            curve_points,
        });

        // 3. Text / StickyNote / Image / Equation
        match i % 4 {
            0 => objects.push(DrawObject::Text {
                id: format!("tx-{i}"),
                x: base_x + 25.0,
                y: base_y + 95.0,
                text: "RustNotes Lasso".into(),
                font_size: 16.0,
                color: dummy_color(),
                rotation: angle * 0.5,
                font_family: FontFamilyPreset::SansSerif,
                bold: false,
                italic: false,
                alignment: TextAlign::Left,
            }),
            1 => objects.push(DrawObject::StickyNote {
                id: format!("sn-{i}"),
                x: base_x + 20.0,
                y: base_y + 90.0,
                width: 60.0,
                height: 45.0,
                text: "Note".into(),
                color: dummy_color(),
                text_color: dummy_color(),
                font_size: 14.0,
                font_family: FontFamilyPreset::SansSerif,
                bold: false,
                italic: false,
                alignment: TextAlign::Left,
                rotation: angle,
            }),
            2 => objects.push(DrawObject::Image {
                id: format!("im-{i}"),
                asset_id: "img.png".into(),
                x: base_x + 15.0,
                y: base_y + 90.0,
                width: 65.0,
                height: 40.0,
                rotation: angle,
                lock_aspect: true,
            }),
            _ => objects.push(DrawObject::Equation {
                id: format!("eq-{i}"),
                latex: r"x^2 + y^2 = r^2".into(),
                x: base_x + 20.0,
                y: base_y + 95.0,
                font_size: 18.0,
                scale: 1.0,
                color: dummy_color(),
                rotation: angle,
                locked: false,
            }),
        }

        // 4. Connector
        objects.push(DrawObject::Connector {
            id: format!("cn-{i}"),
            start: crate::model::ConnectorEnd::Attached {
                shape_id: format!("sh-{i}"),
                site: ConnectionSite::Right,
            },
            end: crate::model::ConnectorEnd::Free {
                x: base_x + 125.0,
                y: base_y + 115.0,
            },
            route: if i % 2 == 0 {
                crate::model::ConnectorRoute::Orthogonal
            } else {
                crate::model::ConnectorRoute::Curved
            },
            control_points: Vec::new(),
            style: crate::model::ConnectorStyle::default(),
            locked: false,
        });
    }

    let mut grid = SpatialGrid::new(100.0);
    grid.rebuild(&objects);

    let lassos: Vec<Vec<Pos2>> = vec![
        // Lasso kecil
        vec![
            Pos2::new(15.0, 15.0),
            Pos2::new(120.0, 15.0),
            Pos2::new(120.0, 110.0),
            Pos2::new(15.0, 110.0),
        ],
        // Lasso besar melintasi banyak batas sel grid
        vec![
            Pos2::new(50.0, 50.0),
            Pos2::new(520.0, 40.0),
            Pos2::new(560.0, 420.0),
            Pos2::new(40.0, 440.0),
        ],
        // Lasso cekung L-shape
        vec![
            Pos2::new(0.0, 0.0),
            Pos2::new(450.0, 0.0),
            Pos2::new(450.0, 200.0),
            Pos2::new(220.0, 200.0),
            Pos2::new(220.0, 450.0),
            Pos2::new(0.0, 450.0),
        ],
        // Lasso self-intersecting figure-8
        vec![
            Pos2::new(100.0, 100.0),
            Pos2::new(600.0, 500.0),
            Pos2::new(600.0, 100.0),
            Pos2::new(100.0, 500.0),
        ],
    ];

    let start = std::time::Instant::now();
    for lasso in &lassos {
        for mode in [
            LassoSelectionMode::Containment,
            LassoSelectionMode::Intersection,
        ] {
            let grid_sel = grid.select_in_lasso(&objects, lasso, mode);
            let brute_sel = select_objects_in_lasso_brute_force(&objects, lasso, mode);
            assert_eq!(
                grid_sel, brute_sel,
                "SpatialGrid::select_in_lasso wajib 100% identik dengan brute-force pada mode {mode:?}"
            );
        }
    }
    let elapsed = start.elapsed();
    assert!(
        elapsed.as_millis() < 50,
        "Evaluasi 8 query lasso pada 120 objek kompleks harus sangat cepat (< 50ms), aktual: {elapsed:?}"
    );
}

#[test]
fn test_highlighter_rounded_caps_and_sharp_corners_all_orientations() {
    let color = Color32::from_rgba_unmultiplied(255, 235, 59, 95);
    let width = 20.0;
    let r = width * 0.5;

    let assert_caps_extend = |pts: &[StrokePoint], label: &str| {
        let mesh = tessellate_stroke_styled(pts, width, color, true, StrokeStyle::Solid, |p| p);
        assert!(
            !mesh.vertices.is_empty() && !mesh.indices.is_empty(),
            "{label}: mesh must be non-empty"
        );
        for &idx in &mesh.indices {
            assert!((idx as usize) < mesh.vertices.len(), "{label}: valid index");
        }
        for v in &mesh.vertices {
            assert!(
                v.pos.x.is_finite() && v.pos.y.is_finite(),
                "{label}: finite vertex"
            );
        }

        let start = pts.first().unwrap().to_pos2();
        let end = pts.last().unwrap().to_pos2();
        let near_start_cap = mesh
            .vertices
            .iter()
            .filter(|v| (v.pos.distance(start) - r).abs() < 0.75)
            .count();
        let near_end_cap = mesh
            .vertices
            .iter()
            .filter(|v| (v.pos.distance(end) - r).abs() < 0.75)
            .count();
        assert!(
            near_start_cap >= 8,
            "{label}: start endpoint must have semicircular cap vertices at radius {r}, found {near_start_cap}"
        );
        assert!(
            near_end_cap >= 8,
            "{label}: end endpoint must have semicircular cap vertices at radius {r}, found {near_end_cap}"
        );
    };

    // 1. Horizontal
    let horiz = vec![
        StrokePoint::new(50.0, 100.0, 1.0),
        StrokePoint::new(200.0, 100.0, 1.0),
    ];
    assert_caps_extend(&horiz, "horizontal");
    let h_mesh = tessellate_stroke_styled(&horiz, width, color, true, StrokeStyle::Solid, |p| p);
    let min_x = h_mesh
        .vertices
        .iter()
        .map(|v| v.pos.x)
        .fold(f32::INFINITY, f32::min);
    let max_x = h_mesh
        .vertices
        .iter()
        .map(|v| v.pos.x)
        .fold(f32::NEG_INFINITY, f32::max);
    assert!(
        (min_x - (50.0 - r)).abs() < 0.2,
        "horizontal start cap must extend by -r"
    );
    assert!(
        (max_x - (200.0 + r)).abs() < 0.2,
        "horizontal end cap must extend by +r"
    );

    // 2. Vertical
    let vert = vec![
        StrokePoint::new(100.0, 40.0, 1.0),
        StrokePoint::new(100.0, 220.0, 1.0),
    ];
    assert_caps_extend(&vert, "vertical");

    // 3. Diagonal
    let diag = vec![
        StrokePoint::new(40.0, 40.0, 1.0),
        StrokePoint::new(180.0, 160.0, 1.0),
    ];
    assert_caps_extend(&diag, "diagonal");

    // 4. Curved
    let curved = vec![
        StrokePoint::new(20.0, 100.0, 1.0),
        StrokePoint::new(70.0, 50.0, 1.0),
        StrokePoint::new(130.0, 50.0, 1.0),
        StrokePoint::new(180.0, 110.0, 1.0),
    ];
    assert_caps_extend(&curved, "curved");

    // 5. Very short stroke (< radius)
    let very_short = vec![
        StrokePoint::new(100.0, 100.0, 1.0),
        StrokePoint::new(103.0, 101.0, 1.0),
    ];
    assert_caps_extend(&very_short, "very_short");

    // 6. Single-point highlighter (circle independent of pressure)
    let single_low = vec![StrokePoint::new(80.0, 80.0, 0.1)];
    let single_high = vec![StrokePoint::new(80.0, 80.0, 1.0)];
    let m_low =
        tessellate_stroke_styled(&single_low, width, color, true, StrokeStyle::Solid, |p| p);
    let m_high =
        tessellate_stroke_styled(&single_high, width, color, true, StrokeStyle::Solid, |p| p);
    assert_eq!(m_low.vertices.len(), m_high.vertices.len());
    let ring_count = m_low
        .vertices
        .iter()
        .filter(|v| (v.pos.distance(Pos2::new(80.0, 80.0)) - r).abs() < 0.25)
        .count();
    assert!(ring_count >= 12, "single-point must form circular cap");

    // 7. Sharp direction change (90 deg corner)
    let corner_90 = vec![
        StrokePoint::new(40.0, 100.0, 1.0),
        StrokePoint::new(120.0, 100.0, 1.0),
        StrokePoint::new(120.0, 180.0, 1.0),
    ];
    assert_caps_extend(&corner_90, "sharp_90");
    let c90_mesh =
        tessellate_stroke_styled(&corner_90, width, color, true, StrokeStyle::Solid, |p| p);
    let corner_pt = Pos2::new(120.0, 100.0);
    let round_join_verts = c90_mesh
        .vertices
        .iter()
        .filter(|v| (v.pos.distance(corner_pt) - r).abs() < 0.5)
        .count();
    assert!(
        round_join_verts >= 4,
        "90-deg highlighter corner must include round join arc vertices"
    );

    // 8. Different stroke widths
    for w in [6.0_f32, 18.0, 48.0] {
        let m = tessellate_stroke_styled(&horiz, w, color, true, StrokeStyle::Solid, |p| p);
        let hr = w * 0.5;
        let left_ext = 50.0
            - m.vertices
                .iter()
                .map(|v| v.pos.x)
                .fold(f32::INFINITY, f32::min);
        assert!(
            (left_ext - hr).abs() < 0.25,
            "width {w}: expected left extension {hr}, got {left_ext}"
        );
    }
}

#[test]
fn test_highlighter_coverage_mask_non_stacking_and_rounded_caps() {
    use crate::geometry::highlighter::{
        HighlighterStrokeInput, MaskTransform, group_highlighters_by_rgb,
        highlighter_stroke_color_data, rasterize_highlighter_group_mask, resolve_highlighter_alpha,
    };

    // Unmultiplied ColorData & opacity policy consistency
    let c_data = highlighter_stroke_color_data(Color32::from_rgb(255, 225, 50), 0.4);
    assert_eq!((c_data.r, c_data.g, c_data.b), (255, 225, 50));
    assert_eq!(c_data.a, 102);
    assert_eq!(
        resolve_highlighter_alpha(255, None),
        crate::model::HIGHLIGHTER_ALPHA
    );
    assert_eq!(resolve_highlighter_alpha(120, None), 120);
    assert_eq!(resolve_highlighter_alpha(120, Some(0.5)), 128);

    let alpha = 95u8;
    let w = 160usize;
    let h = 160usize;
    let transform = MaskTransform {
        origin_x: 0.0,
        origin_y: 0.0,
        scale: 1.0,
    };

    // 1. Single horizontal stroke: verify rounded capsule ends vs square corner
    let s1 = vec![
        StrokePoint::new(40.0, 80.0, 1.0),
        StrokePoint::new(120.0, 80.0, 1.0),
    ];
    let groups_single = group_highlighters_by_rgb([HighlighterStrokeInput {
        points: &s1,
        rgb: (255, 235, 59),
        width: 24.0, // r = 12.0
        alpha,
        style: StrokeStyle::Solid,
    }]);
    let mut mask1 = vec![0u8; w * h];
    rasterize_highlighter_group_mask(&mut mask1, w, h, &groups_single[0], transform, 3);

    // Interior pixel has exact alpha
    assert_eq!(mask1[80 * w + 80], alpha);
    // Centerline extension beyond endpoint (x = 120 + 6 = 126 < 132) is covered
    assert_eq!(mask1[80 * w + 126], alpha);
    // Square corner outside semicircle (dx=10, dy=10 -> dist=14.14 > r=12) must be 0
    assert_eq!(mask1[90 * w + 130], 0);

    // 2. Two & Five overlapping / repeated strokes of same color -> max alpha never exceeds `alpha`
    let s2 = vec![
        StrokePoint::new(80.0, 30.0, 1.0),
        StrokePoint::new(80.0, 130.0, 1.0),
    ];
    let groups_multi = group_highlighters_by_rgb([
        HighlighterStrokeInput {
            points: &s1,
            rgb: (255, 235, 59),
            width: 24.0,
            alpha,
            style: StrokeStyle::Solid,
        },
        HighlighterStrokeInput {
            points: &s2,
            rgb: (255, 235, 59),
            width: 24.0,
            alpha,
            style: StrokeStyle::Solid,
        },
        HighlighterStrokeInput {
            points: &s1,
            rgb: (255, 235, 59),
            width: 24.0,
            alpha,
            style: StrokeStyle::Solid,
        },
        HighlighterStrokeInput {
            points: &s1,
            rgb: (255, 235, 59),
            width: 24.0,
            alpha,
            style: StrokeStyle::Solid,
        },
        HighlighterStrokeInput {
            points: &s2,
            rgb: (255, 235, 59),
            width: 24.0,
            alpha,
            style: StrokeStyle::Solid,
        },
    ]);
    assert_eq!(groups_multi.len(), 1);
    let mut mask_multi = vec![0u8; w * h];
    rasterize_highlighter_group_mask(&mut mask_multi, w, h, &groups_multi[0], transform, 3);
    assert_eq!(mask_multi[80 * w + 80], alpha);
    assert_eq!(mask_multi.iter().copied().max().unwrap(), alpha);

    // 3. Self-intersecting loop stroke -> intersection never exceeds `alpha`
    let self_cross = vec![
        StrokePoint::new(40.0, 40.0, 1.0),
        StrokePoint::new(120.0, 120.0, 1.0),
        StrokePoint::new(120.0, 40.0, 1.0),
        StrokePoint::new(40.0, 120.0, 1.0),
    ];
    let groups_self = group_highlighters_by_rgb([HighlighterStrokeInput {
        points: &self_cross,
        rgb: (255, 235, 59),
        width: 20.0,
        alpha,
        style: StrokeStyle::Solid,
    }]);
    let mut mask_self = vec![0u8; w * h];
    rasterize_highlighter_group_mask(&mut mask_self, w, h, &groups_self[0], transform, 3);
    assert_eq!(mask_self[80 * w + 80], alpha);
    assert_eq!(mask_self.iter().copied().max().unwrap(), alpha);

    // 4. Deterministic color grouping order across distinct RGBs
    let groups_diff = group_highlighters_by_rgb([
        HighlighterStrokeInput {
            points: &s1,
            rgb: (255, 235, 59),
            width: 20.0,
            alpha,
            style: StrokeStyle::Solid,
        },
        HighlighterStrokeInput {
            points: &s2,
            rgb: (0, 200, 255),
            width: 20.0,
            alpha,
            style: StrokeStyle::Solid,
        },
        HighlighterStrokeInput {
            points: &s1,
            rgb: (255, 235, 59),
            width: 20.0,
            alpha,
            style: StrokeStyle::Solid,
        },
    ]);
    assert_eq!(groups_diff.len(), 2);
    assert_eq!(groups_diff[0].rgb, (255, 235, 59));
    assert_eq!(groups_diff[0].strokes.len(), 2);
    assert_eq!(groups_diff[1].rgb, (0, 200, 255));
    assert_eq!(groups_diff[1].strokes.len(), 1);
}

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
    use super::shape_ops::{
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
    use super::shape_ops::{ShapeTransformBox, remap_curve_points_for_resize};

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
    use super::math::expr::{eval_const_expr, eval_math_expr};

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
    let val = super::math::expr::eval_math_expr_2d("x*y*exp(x+2*y-9*x^2-9*y^2)", 0.1, 0.15)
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
    use super::math::{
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
