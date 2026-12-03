use super::*;
use crate::canvas::*;
use crate::model::{
    ColorData, DrawObject, FontFamilyPreset, Page, PageTemplate, ShapeKind, StrokePoint,
    StrokeStyle, TextAlign,
};
use eframe::egui::{Color32, Pos2, Vec2};

#[test]
fn test_continuous_vertical_eraser_on_blank_page1_preserves_objects_above() {
    for mode in [EraserMode::Partial, EraserMode::WholeStroke] {
        let ctx = eframe::egui::Context::default();
        let mut page1 = Page::new(PageTemplate::Ruled);
        page1.id = "scroll-page-1".to_string();
        page1.objects = make_box_with_diagonals("p1");

        let mut page2 = Page::new(PageTemplate::Blank);
        page2.id = "scroll-page-2".to_string();
        page2.objects = make_box_with_diagonals("p2");

        let mut state = CanvasState {
            current_tool: ActiveTool::Eraser,
            eraser_mode: mode,
            zoom: 1.0,
            ..Default::default()
        };

        let (orig1, _, _) =
            step_two_pages_vertical(&ctx, &mut page1, &mut page2, &mut state, vec![]);

        // Geser penghapus di area kertas kosong bawah Halaman 1 (y = 620..640) jauh dari objek (y = 80..180)
        let start = orig1 + Vec2::new(280.0, 620.0);
        step_two_pages_vertical(
            &ctx,
            &mut page1,
            &mut page2,
            &mut state,
            vec![
                eframe::egui::Event::PointerMoved(start),
                eframe::egui::Event::PointerButton {
                    pos: start,
                    button: eframe::egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ],
        );

        for dx in [20.0_f32, 40.0, 60.0] {
            let p = start + Vec2::new(dx, dx * 0.25);
            step_two_pages_vertical(
                &ctx,
                &mut page1,
                &mut page2,
                &mut state,
                vec![eframe::egui::Event::PointerMoved(p)],
            );
        }

        let end = start + Vec2::new(60.0, 15.0);
        step_two_pages_vertical(
            &ctx,
            &mut page1,
            &mut page2,
            &mut state,
            vec![eframe::egui::Event::PointerButton {
                pos: end,
                button: eframe::egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
        );

        assert_eq!(
            page1.objects.len(),
            3,
            "Erasing blank bottom area on page 1 in scroll mode ({mode:?}) must preserve all top objects"
        );
        assert_eq!(
            page2.objects.len(),
            3,
            "Erasing blank area on page 1 in scroll mode ({mode:?}) must preserve all page 2 objects"
        );
        assert!(state.active_stroke_page_id.is_none());
        assert!(state.last_erase_sample_pos.is_none());
    }
}

#[test]
fn test_continuous_vertical_eraser_on_page2_does_not_corrupt_page1_and_erases_target() {
    let ctx = eframe::egui::Context::default();
    let mut page1 = Page::new(PageTemplate::Blank);
    page1.id = "scroll-p1-keep".to_string();
    page1.objects = make_box_with_diagonals("keep");

    let mut page2 = Page::new(PageTemplate::Blank);
    page2.id = "scroll-p2-erase".to_string();
    page2.objects.push(DrawObject::Stroke {
        id: "p2-stroke".to_string(),
        points: vec![
            StrokePoint {
                x: 200.0,
                y: 140.0,
                pressure: 1.0,
            },
            StrokePoint {
                x: 340.0,
                y: 140.0,
                pressure: 1.0,
            },
        ],
        color: ColorData {
            r: 0,
            g: 0,
            b: 0,
            a: 255,
        },
        width: 3.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    });

    let mut state = CanvasState {
        current_tool: ActiveTool::Eraser,
        eraser_mode: EraserMode::WholeStroke,
        zoom: 1.0,
        ..Default::default()
    };

    let (_, orig2, _) = step_two_pages_vertical(&ctx, &mut page1, &mut page2, &mut state, vec![]);
    let start = orig2 + Vec2::new(260.0, 130.0);
    let mid = orig2 + Vec2::new(270.0, 140.0);
    let end = orig2 + Vec2::new(280.0, 150.0);

    step_two_pages_vertical(
        &ctx,
        &mut page1,
        &mut page2,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(start),
            eframe::egui::Event::PointerButton {
                pos: start,
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );
    step_two_pages_vertical(
        &ctx,
        &mut page1,
        &mut page2,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(mid)],
    );
    step_two_pages_vertical(
        &ctx,
        &mut page1,
        &mut page2,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(end),
            eframe::egui::Event::PointerButton {
                pos: end,
                button: eframe::egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            },
        ],
    );

    assert_eq!(page1.objects.len(), 3, "Page 1 objects must stay intact");
    assert!(
        page2.objects.is_empty(),
        "Targeted stroke on Page 2 must be erased"
    );
}

#[test]
fn test_eraser_radius_helpers_scale_with_zoom_and_mode() {
    let mut state = CanvasState {
        eraser_mode: EraserMode::Partial,
        zoom: 1.0,
        ..Default::default()
    };
    assert!((state.eraser_page_radius() - 10.0).abs() < 1e-4);
    assert!((state.eraser_screen_radius() - 10.0).abs() < 1e-4);

    // Partial clamps page_radius to max 16.0 at 0.5x zoom -> 8.0 screen px
    state.zoom = 0.5;
    assert!((state.eraser_page_radius() - 16.0).abs() < 1e-4);
    assert!((state.eraser_screen_radius() - 8.0).abs() < 1e-4);

    // Partial clamps page_radius to min 4.0 at 4.0x zoom -> 16.0 screen px
    state.zoom = 4.0;
    assert!((state.eraser_page_radius() - 4.0).abs() < 1e-4);
    assert!((state.eraser_screen_radius() - 16.0).abs() < 1e-4);

    // WholeStroke at 1.0x -> 3.8 page & 3.8 screen px; at 2.0x -> 1.9 page & 3.8 screen px
    state.eraser_mode = EraserMode::WholeStroke;
    state.zoom = 1.0;
    assert!((state.eraser_page_radius() - 3.8).abs() < 1e-4);
    assert!((state.eraser_screen_radius() - 3.8).abs() < 1e-4);
    state.zoom = 2.0;
    assert!((state.eraser_page_radius() - 1.9).abs() < 1e-4);
    assert!((state.eraser_screen_radius() - 3.8).abs() < 1e-4);
}

#[test]
fn test_eraser_circular_cursor_renders_matching_screen_radius_on_hover() {
    let ctx = eframe::egui::Context::default();
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "eraser-cursor-preview-page".to_string();

    let mut state = CanvasState {
        current_tool: ActiveTool::Eraser,
        eraser_mode: EraserMode::Partial,
        zoom: 1.0,
        ..Default::default()
    };

    let run_hover =
        |ctx: &eframe::egui::Context, page: &mut Page, state: &mut CanvasState, hover: Pos2| {
            ctx.run(
                eframe::egui::RawInput {
                    screen_rect: Some(eframe::egui::Rect::from_min_size(
                        Pos2::ZERO,
                        Vec2::new(1000.0, 1000.0),
                    )),
                    events: vec![eframe::egui::Event::PointerMoved(hover)],
                    ..Default::default()
                },
                |ctx| {
                    eframe::egui::CentralPanel::default()
                        .frame(eframe::egui::Frame::NONE)
                        .show(ctx, |ui| {
                            let _ = render_page_canvas(ui, page, state);
                        });
                },
            )
        };

    let hover = Pos2::new(220.0, 260.0);
    let _ = run_hover(&ctx, &mut page, &mut state, hover);
    let out_partial = run_hover(&ctx, &mut page, &mut state, hover);
    assert_eq!(
        out_partial.platform_output.cursor_icon,
        eframe::egui::CursorIcon::None
    );
    let mut circles = Vec::new();
    for clipped in &out_partial.shapes {
        collect_circle_shapes(&clipped.shape, &mut circles);
    }
    assert!(
        circles
            .iter()
            .any(|c| (c.center - hover).length() < 0.1 && (c.radius - 10.0).abs() < 1e-3),
        "Partial eraser at zoom 1.0 must render circular cursor with radius 10.0px, found: {circles:?}"
    );

    // Zoom 0.5 Partial -> radius 8.0px
    state.zoom = 0.5;
    let out_zoom_half = run_hover(&ctx, &mut page, &mut state, hover);
    circles.clear();
    for clipped in &out_zoom_half.shapes {
        collect_circle_shapes(&clipped.shape, &mut circles);
    }
    assert!(
        circles
            .iter()
            .any(|c| (c.center - hover).length() < 0.1 && (c.radius - 8.0).abs() < 1e-3),
        "Partial eraser at zoom 0.5 must render circular cursor with radius 8.0px, found: {circles:?}"
    );

    // WholeStroke zoom 1.0 -> radius 3.8px
    state.zoom = 1.0;
    state.eraser_mode = EraserMode::WholeStroke;
    let out_whole = run_hover(&ctx, &mut page, &mut state, hover);
    circles.clear();
    for clipped in &out_whole.shapes {
        collect_circle_shapes(&clipped.shape, &mut circles);
    }
    assert!(
        circles
            .iter()
            .any(|c| (c.center - hover).length() < 0.1 && (c.radius - 3.8).abs() < 1e-3),
        "WholeStroke eraser at zoom 1.0 must render circular cursor with radius 3.8px, found: {circles:?}"
    );

    // Switching back to Pen hides eraser cursor circle & restores cursor icon
    state.current_tool = ActiveTool::Pen;
    let out_pen = run_hover(&ctx, &mut page, &mut state, hover);
    assert_ne!(
        out_pen.platform_output.cursor_icon,
        eframe::egui::CursorIcon::None
    );
    circles.clear();
    for clipped in &out_pen.shapes {
        collect_circle_shapes(&clipped.shape, &mut circles);
    }
    assert!(
        !circles.iter().any(|c| (c.center - hover).length() < 0.1),
        "Pen tool must not draw eraser circular cursor"
    );
}

#[test]
fn test_laser_solid_custom_color_renders_selected_color() {
    use crate::canvas::laser::render_laser_trail;
    use crate::model::LaserColorMode;

    let cyan = Color32::from_rgb(0, 212, 255);
    let mut state = CanvasState {
        current_tool: ActiveTool::Laser,
        laser_color: cyan,
        laser_color_mode: LaserColorMode::Solid,
        laser_strokes: vec![vec![
            Pos2::new(20.0, 40.0),
            Pos2::new(120.0, 40.0),
            Pos2::new(220.0, 40.0),
        ]],
        ..Default::default()
    };

    let ctx = eframe::egui::Context::default();
    let out = ctx.run(
        eframe::egui::RawInput {
            screen_rect: Some(eframe::egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(400.0, 200.0),
            )),
            ..Default::default()
        },
        |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                render_laser_trail(ui.painter(), &state, 1.0, 0.0);
            });
        },
    );

    let mut colors = Vec::new();
    for clipped in &out.shapes {
        collect_mesh_vertex_colors(&clipped.shape, &mut colors);
    }
    // Core neon vertices carry exact selected cyan Color32 (premultiplied by alpha=238), not default red
    let expected_core = Color32::from_rgba_unmultiplied(0, 212, 255, 238);
    let default_red_core = Color32::from_rgba_unmultiplied(255, 0, 35, 238);
    assert!(
        colors.contains(&expected_core),
        "Expected solid custom cyan core vertices ({expected_core:?})"
    );
    assert!(
        !colors.contains(&default_red_core),
        "Default red must not appear when custom cyan laser color is selected"
    );
    // White beam center vertices still present
    let expected_beam = Color32::from_rgba_unmultiplied(255, 255, 255, 250);
    assert!(colors.contains(&expected_beam));

    state.laser_strokes.clear();
}

#[test]
fn test_laser_rainbow_mode_produces_multi_hue_gradient_and_animates_over_time() {
    use crate::canvas::laser::{
        hsv_to_rgb, rainbow_laser_color, render_laser_trail, tessellate_laser_layer_colored,
    };
    use crate::model::LaserColorMode;

    // 1. Primary HSV checks
    assert_eq!(hsv_to_rgb(0.0, 1.0, 1.0), (255, 0, 0));
    assert_eq!(hsv_to_rgb(120.0, 1.0, 1.0), (0, 255, 0));
    assert_eq!(hsv_to_rgb(240.0, 1.0, 1.0), (0, 0, 255));

    // 2. Per-arc tessellation emits distinct hues along 300px stroke
    let pts = vec![
        Pos2::new(10.0, 50.0),
        Pos2::new(90.0, 50.0),
        Pos2::new(170.0, 50.0),
        Pos2::new(250.0, 50.0),
        Pos2::new(310.0, 50.0),
    ];
    let mesh = tessellate_laser_layer_colored(&pts, 8.0, |arc| rainbow_laser_color(arc, 0.0, 255));
    let distinct_colors: std::collections::HashSet<(u8, u8, u8)> = mesh
        .vertices
        .iter()
        .map(|v| (v.color.r(), v.color.g(), v.color.b()))
        .collect();
    assert!(
        distinct_colors.len() >= 4,
        "Rainbow tessellation must produce multiple distinct hues along stroke, got {distinct_colors:?}"
    );

    // 3. Full render_laser_trail in Rainbow mode animates hues across time_secs
    let state = CanvasState {
        current_tool: ActiveTool::Laser,
        laser_color_mode: LaserColorMode::Rainbow,
        laser_strokes: vec![pts],
        ..Default::default()
    };

    let render_at_time = |time_secs: f32| -> Vec<(u8, u8, u8)> {
        let ctx = eframe::egui::Context::default();
        let out = ctx.run(
            eframe::egui::RawInput {
                screen_rect: Some(eframe::egui::Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(400.0, 200.0),
                )),
                ..Default::default()
            },
            |ctx| {
                eframe::egui::CentralPanel::default().show(ctx, |ui| {
                    render_laser_trail(ui.painter(), &state, 1.0, time_secs);
                });
            },
        );
        let mut cols = Vec::new();
        for clipped in &out.shapes {
            collect_mesh_vertex_colors(&clipped.shape, &mut cols);
        }
        cols.into_iter()
            .filter(|c| !(c.r() == 255 && c.g() == 255 && c.b() == 255))
            .map(|c| (c.r(), c.g(), c.b()))
            .collect()
    };

    let colors_t0 = render_at_time(0.0);
    let colors_t1 = render_at_time(0.75);
    assert!(!colors_t0.is_empty());
    assert_ne!(
        colors_t0, colors_t1,
        "Advancing animation time must shift rainbow laser colors"
    );
}

#[test]
fn test_laser_sharp_turn_round_join_has_no_spikes_or_pinch() {
    use crate::canvas::laser::{
        rainbow_laser_color, tessellate_laser_layer, tessellate_laser_layer_colored,
    };

    let hairpin = vec![
        Pos2::new(20.0, 20.0),
        Pos2::new(80.0, 20.0),
        Pos2::new(80.0, 80.0), // belokan 90 deg
        Pos2::new(25.0, 74.0), // belokan tajam mendekati 170 deg
    ];
    let width = 20.0; // radius = 10.0
    let meshes = [
        tessellate_laser_layer(
            &hairpin,
            width,
            Color32::from_rgba_unmultiplied(0, 212, 255, 180),
        ),
        tessellate_laser_layer_colored(&hairpin, width, |arc| rainbow_laser_color(arc, 0.25, 220)),
    ];

    for (idx, mesh) in meshes.iter().enumerate() {
        assert!(
            !mesh.vertices.is_empty(),
            "Laser mesh {idx} must not be empty"
        );
        assert!(
            !mesh.indices.is_empty(),
            "Laser mesh {idx} must have triangles"
        );
        for &tri_idx in &mesh.indices {
            assert!((tri_idx as usize) < mesh.vertices.len());
        }
        let max_dist = mesh
            .vertices
            .iter()
            .map(|v| {
                assert!(v.pos.x.is_finite() && v.pos.y.is_finite());
                hairpin
                    .windows(2)
                    .map(|w| crate::geometry::point_to_segment_dist(v.pos, w[0], w[1]))
                    .fold(f32::INFINITY, f32::min)
            })
            .fold(0.0_f32, f32::max);
        assert!(
            max_dist <= 10.6,
            "Laser mesh {idx} must have no spikes beyond radius 10px, got max={max_dist}"
        );
        // Pastikan sisi luar sudut (80, 20) memiliki cakupan radius penuh (tidak terjepit/pinched)
        let corner_max_x = mesh
            .vertices
            .iter()
            .filter(|v| v.pos.y <= 35.0)
            .map(|v| v.pos.x)
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(
            corner_max_x >= 89.5,
            "Laser corner must preserve outer radius coverage (~90px), got {corner_max_x}"
        );
    }
}

#[test]
fn test_laser_neon_beam_has_continuous_radial_fade_to_transparent_and_white_core() {
    use crate::canvas::laser::{rainbow_laser_color, tessellate_laser_neon_beam};

    let curve = vec![
        Pos2::new(20.0, 40.0),
        Pos2::new(90.0, 30.0),
        Pos2::new(150.0, 75.0),
        Pos2::new(80.0, 95.0),
    ];

    let solid_mesh = tessellate_laser_neon_beam(&curve, 1.0, 1.0, |_| (255, 0, 35));
    let rainbow_mesh = tessellate_laser_neon_beam(&curve, 1.0, 1.0, |arc| {
        let c = rainbow_laser_color(arc, 0.3, 255);
        (c.r(), c.g(), c.b())
    });

    for (label, mesh) in [("solid", &solid_mesh), ("rainbow", &rainbow_mesh)] {
        assert!(!mesh.vertices.is_empty(), "{label} neon mesh non-empty");
        assert!(!mesh.indices.is_empty(), "{label} neon indices non-empty");
        assert!(
            mesh.vertices
                .iter()
                .any(|v| v.color == Color32::TRANSPARENT),
            "{label} neon mesh must fade smoothly to Color32::TRANSPARENT at outer edge"
        );
        assert!(
            mesh.vertices
                .iter()
                .any(|v| v.color == Color32::from_rgba_unmultiplied(255, 255, 255, 250)),
            "{label} neon mesh must preserve white hotspot core"
        );
        let distinct_alphas: std::collections::HashSet<u8> =
            mesh.vertices.iter().map(|v| v.color.a()).collect();
        assert!(
            distinct_alphas.len() >= 5,
            "{label} neon beam must have smooth multi-stop radial alpha falloff, got {distinct_alphas:?}"
        );
    }
}

#[test]
fn test_autoshape_line_always_renders_rounded_caps_even_at_thin_width() {
    use crate::canvas::primitives::draw_shape_primitive;
    use eframe::egui::Stroke;

    let ctx = eframe::egui::Context::default();
    for width in [1.5_f32, 2.5_f32, 3.0_f32] {
        let out = ctx.run(
            eframe::egui::RawInput {
                screen_rect: Some(eframe::egui::Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(400.0, 200.0),
                )),
                ..Default::default()
            },
            |ctx| {
                eframe::egui::CentralPanel::default()
                    .frame(eframe::egui::Frame::NONE)
                    .show(ctx, |ui| {
                        draw_shape_primitive(
                            ui.painter(),
                            ShapeKind::Line,
                            50.0,
                            80.0,
                            200.0,
                            0.0,
                            0.0,
                            0.0,
                            &[],
                            Color32::TRANSPARENT,
                            Stroke::new(width, Color32::BLACK),
                            |p| p,
                        );
                    });
            },
        );

        let mut meshes = Vec::new();
        for clipped in &out.shapes {
            if let eframe::egui::Shape::Mesh(m) = &clipped.shape {
                meshes.push(m);
            }
        }
        assert!(
            !meshes.is_empty(),
            "Line of width {width} must tessellate into rounded-cap Mesh instead of squared LineSegment"
        );
        let mesh = meshes[0];
        let min_x = mesh
            .vertices
            .iter()
            .map(|v| v.pos.x)
            .fold(f32::INFINITY, f32::min);
        let max_x = mesh
            .vertices
            .iter()
            .map(|v| v.pos.x)
            .fold(f32::NEG_INFINITY, f32::max);
        let expected_r = width * 0.5;
        assert!(
            min_x < 50.0 - expected_r * 0.8 && max_x > 250.0 + expected_r * 0.8,
            "Horizontal Line (50..250, width={width}) must extend past endpoints with rounded caps, got [{min_x}, {max_x}]"
        );
    }
}

#[test]
fn test_lasso_resize_text_multi_event_frame_is_stable_and_never_explodes() {
    let ctx = eframe::egui::Context::default();
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "text-resize-stability".to_string();
    page.objects.push(DrawObject::Text {
        id: "txt-1".to_string(),
        x: 150.0,
        y: 180.0,
        text: "Hello RustNotes".to_string(),
        font_size: 16.0,
        color: ColorData::from(Color32::BLACK),
        rotation: 0.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
    });
    let mut state = CanvasState {
        current_tool: ActiveTool::Lasso,
        zoom: 1.0,
        selected_ids: vec!["txt-1".to_string()],
        ..Default::default()
    };

    // Frame 0: layout canvas
    let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |x: f32, y: f32| origin + Vec2::new(x, y);

    let sel = crate::canvas::gizmo::SelectionData::compute(&page, &state);
    let init_rect = sel.rect.expect("Text object must have selection rect");

    // 1. Tarik handle SouthEast hingga 2x ukuran awal dengan 10 event PointerMoved dalam 1 frame
    let se_start = to_screen(init_rect.right(), init_rect.bottom());
    let se_2x = to_screen(
        init_rect.left() + init_rect.width() * 2.0,
        init_rect.top() + init_rect.height() * 2.0,
    );

    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(se_start),
            eframe::egui::Event::PointerButton {
                pos: se_start,
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );

    let mut enlarge_moves = Vec::new();
    for step in 1..=10 {
        let t = step as f32 / 10.0;
        enlarge_moves.push(eframe::egui::Event::PointerMoved(se_start.lerp(se_2x, t)));
    }
    step_test_canvas(&ctx, &mut page, &mut state, enlarge_moves);

    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: se_2x,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    let (x1, y1, fs1) = match &page.objects[0] {
        DrawObject::Text {
            x, y, font_size, ..
        } => (*x, *y, *font_size),
        other => panic!("Expected Text, got {other:?}"),
    };
    assert!(x1.is_finite() && y1.is_finite());
    assert!(
        (x1 - 150.0).abs() < 1e-2 && (y1 - 180.0).abs() < 1e-2,
        "Top-left anchor must remain pinned during SE resize, got ({x1}, {y1})"
    );
    assert!(
        (26.0..=38.0).contains(&fs1),
        "10 sub-frame events enlarging 2x must yield ~32pt font (no 2^10 blowup), got {fs1}"
    );

    // 2. Perkecil ekstrem via SouthEast (sampai melewati origin) dengan 10 event dalam 1 frame
    let sel_after_enlarge = crate::canvas::gizmo::SelectionData::compute(&page, &state);
    let r2 = sel_after_enlarge.rect.unwrap();
    let se_curr = to_screen(r2.right(), r2.bottom());
    let past_origin = to_screen(r2.left() - 60.0, r2.top() - 40.0);

    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(se_curr),
            eframe::egui::Event::PointerButton {
                pos: se_curr,
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );
    let mut shrink_moves = Vec::new();
    for step in 1..=10 {
        let t = step as f32 / 10.0;
        shrink_moves.push(eframe::egui::Event::PointerMoved(
            se_curr.lerp(past_origin, t),
        ));
    }
    step_test_canvas(&ctx, &mut page, &mut state, shrink_moves);
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: past_origin,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    let (x2, y2, fs2) = match &page.objects[0] {
        DrawObject::Text {
            x, y, font_size, ..
        } => (*x, *y, *font_size),
        other => panic!("Expected Text, got {other:?}"),
    };
    assert!(x2.is_finite() && y2.is_finite() && (0.0..=600.0).contains(&x2));
    assert!(
        (crate::geometry::MIN_TEXT_FONT_SIZE..=crate::geometry::MAX_TEXT_FONT_SIZE).contains(&fs2),
        "Shrunk text font_size must remain clamped cleanly above minimum, got {fs2}"
    );

    // 3. Test resize via side handle (East) dan NorthWest handle untuk memastikan tidak ada drift/hilang
    let sel_east = crate::canvas::gizmo::SelectionData::compute(&page, &state)
        .rect
        .unwrap();
    let east_h = to_screen(sel_east.right(), sel_east.center().y);
    let east_out = to_screen(
        sel_east.left() + sel_east.width() * 2.5,
        sel_east.center().y,
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(east_h),
            eframe::egui::Event::PointerButton {
                pos: east_h,
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(east_out),
            eframe::egui::Event::PointerMoved(east_out),
        ],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: east_out,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );
    let bounds_after_east = crate::geometry::object_bounds(&page.objects[0]);
    assert!(bounds_after_east.is_finite());
    assert!(
        bounds_after_east.width() > sel_east.width() * 1.5,
        "East handle resize on Text must enlarge cleanly (~2.5x), got {} vs init {}",
        bounds_after_east.width(),
        sel_east.width()
    );
    assert!(bounds_after_east.left() >= 0.0 && bounds_after_east.right() <= page.width);

    // 4. Test resize via NorthWest handle (top-left) untuk memperbesar ke kiri-atas
    let sel_nw = crate::canvas::gizmo::SelectionData::compute(&page, &state)
        .rect
        .unwrap();
    let nw_h = to_screen(sel_nw.left(), sel_nw.top());
    let nw_out = to_screen(
        sel_nw.right() - sel_nw.width() * 1.5,
        sel_nw.bottom() - sel_nw.height() * 1.5,
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(nw_h),
            eframe::egui::Event::PointerButton {
                pos: nw_h,
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(nw_out),
            eframe::egui::Event::PointerMoved(nw_out),
        ],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: nw_out,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );
    let final_bounds = crate::geometry::object_bounds(&page.objects[0]);
    assert!(final_bounds.is_finite());
    assert!(
        final_bounds.width() > sel_nw.width(),
        "NorthWest handle outward drag must enlarge Text cleanly, got {} vs {}",
        final_bounds.width(),
        sel_nw.width()
    );
    assert!(final_bounds.left() >= 0.0 && final_bounds.right() <= page.width);
}

#[test]
fn test_inline_text_editor_has_no_opaque_background_fill() {
    let ctx = eframe::egui::Context::default();
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "inline-editor-bg".to_string();
    page.objects.push(DrawObject::Text {
        id: "t-edit".to_string(),
        x: 80.0,
        y: 90.0,
        text: "Editing transparent".to_string(),
        font_size: 18.0,
        color: ColorData::from(Color32::BLACK),
        rotation: 0.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
    });
    let mut state = CanvasState {
        current_tool: ActiveTool::Text,
        zoom: 1.0,
        editing_text_id: Some("t-edit".to_string()),
        focus_text_edit: true,
        ..Default::default()
    };

    let out = ctx.run(
        eframe::egui::RawInput {
            screen_rect: Some(eframe::egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(600.0, 400.0),
            )),
            ..Default::default()
        },
        |ctx| {
            eframe::egui::CentralPanel::default()
                .frame(eframe::egui::Frame::NONE)
                .show(ctx, |ui| {
                    let painter = ui.painter().clone();
                    crate::canvas::widgets::render_inline_text_editor(
                        ui,
                        &painter,
                        &mut page,
                        &mut state,
                        |p| p,
                    );
                });
        },
    );

    fn inspect_shape_for_white_fill(shape: &eframe::egui::Shape) -> bool {
        match shape {
            eframe::egui::Shape::Rect(r) => {
                r.fill.a() > 0 && r.fill.r() >= 200 && r.fill.g() >= 200 && r.fill.b() >= 200
            }
            eframe::egui::Shape::Vec(shapes) => shapes.iter().any(inspect_shape_for_white_fill),
            _ => false,
        }
    }

    let has_opaque_white_box = out
        .shapes
        .iter()
        .any(|clipped| inspect_shape_for_white_fill(&clipped.shape));
    assert!(
        !has_opaque_white_box,
        "Inline text editor must not draw an opaque/translucent white background fill behind text"
    );
}

#[test]
fn test_text_resize_smooth_diagonal_no_jump_on_offset_grab_and_rotated() {
    let ctx = eframe::egui::Context::default();
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "smooth-text-resize".to_string();
    page.objects.push(DrawObject::Text {
        id: "t-smooth".to_string(),
        x: 120.0,
        y: 180.0,
        text: "RustNotes Flat Single Line Text".to_string(),
        font_size: 16.0,
        color: ColorData::from(Color32::BLACK),
        rotation: 0.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
    });
    let mut state = CanvasState {
        current_tool: ActiveTool::Lasso,
        zoom: 1.0,
        selected_ids: vec!["t-smooth".to_string()],
        ..Default::default()
    };

    let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |x: f32, y: f32| origin + Vec2::new(x, y);
    let sel0 = crate::canvas::gizmo::SelectionData::compute(&page, &state);
    let r0 = sel0.rect.unwrap();

    // 1. Klik meleset 8px dari pusat handle SouthEast, lalu geser 1px -> tidak boleh ada lonjakan awal
    let off_grab = to_screen(r0.right() - 6.0, r0.bottom() - 5.0);
    let tiny_move = to_screen(r0.right() - 5.0, r0.bottom() - 5.0);
    let vert_jitter = to_screen(r0.right() - 6.0, r0.bottom() + 5.0);

    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(off_grab),
            eframe::egui::Event::PointerButton {
                pos: off_grab,
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );
    // Pastikan threshold drag egui terlampaui lalu kirim delta kecil relatif terhadap grab
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(tiny_move)],
    );
    let fs_after_offset_grab = match &page.objects[0] {
        DrawObject::Text { font_size, .. } => *font_size,
        _ => panic!("Expected Text"),
    };
    assert!(
        (fs_after_offset_grab - 16.0).abs() < 1.0,
        "Off-center handle grab + 1px move must NOT snap/jump font size, got {fs_after_offset_grab}"
    );

    // 2. Jitter vertikal +10px pada teks satu baris pipih: skala harus halus, tidak licin (+50%)
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(vert_jitter)],
    );
    let fs_after_vert = match &page.objects[0] {
        DrawObject::Text { font_size, .. } => *font_size,
        _ => panic!("Expected Text"),
    };
    assert!(
        fs_after_vert < 17.5 && fs_after_vert > 15.5,
        "Vertical jitter on flat single-line text must be gentle, got {fs_after_vert}"
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: vert_jitter,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    // 3. Teks berotasi 45 derajat: sudut berlawanan (NW) tetap terkunci di posisinya saat SE ditarik
    page.objects[0] = DrawObject::Text {
        id: "t-smooth".to_string(),
        x: 200.0,
        y: 220.0,
        text: "Rotated Text".to_string(),
        font_size: 20.0,
        color: ColorData::from(Color32::BLACK),
        rotation: std::f32::consts::FRAC_PI_4,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
    };
    step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    let frame_rot = crate::canvas::gizmo::SelectionData::compute(&page, &state)
        .frame
        .unwrap();
    let nw_anchor = frame_rot.corners[0];
    let se_corner = frame_rot.corners[2];
    let se_2x = nw_anchor + (se_corner - nw_anchor) * 2.0;

    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(to_screen(se_corner.x, se_corner.y)),
            eframe::egui::Event::PointerButton {
                pos: to_screen(se_corner.x, se_corner.y),
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(to_screen(
            se_2x.x, se_2x.y,
        ))],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: to_screen(se_2x.x, se_2x.y),
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    let (rx, ry, rfs) = match &page.objects[0] {
        DrawObject::Text {
            x, y, font_size, ..
        } => (*x, *y, *font_size),
        _ => panic!("Expected Text"),
    };
    assert!((rx - nw_anchor.x).abs() < 1e-2 && (ry - nw_anchor.y).abs() < 1e-2);
    assert!(
        (36.0..=44.0).contains(&rfs),
        "Rotated text 2x SE drag must scale smoothly to ~40pt, got {rfs}"
    );
}

#[test]
fn test_render_page_canvas_updates_resized_text_in_same_frame_without_lag() {
    let ctx = eframe::egui::Context::default();
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "same-frame-parity".to_string();
    page.objects.push(DrawObject::Text {
        id: "t-lag".to_string(),
        x: 100.0,
        y: 120.0,
        text: "Zero Lag Text".to_string(),
        font_size: 16.0,
        color: ColorData::from(Color32::BLACK),
        rotation: 0.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
    });
    let mut state = CanvasState {
        current_tool: ActiveTool::Lasso,
        zoom: 1.0,
        selected_ids: vec!["t-lag".to_string()],
        ..Default::default()
    };

    let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |x: f32, y: f32| origin + Vec2::new(x, y);
    let r0 = crate::canvas::gizmo::SelectionData::compute(&page, &state)
        .rect
        .unwrap();
    let se = to_screen(r0.right(), r0.bottom());
    let se_2x = to_screen(r0.left() + r0.width() * 2.0, r0.top() + r0.height() * 2.0);

    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(se),
            eframe::egui::Event::PointerButton {
                pos: se,
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );

    let out = ctx.run(
        eframe::egui::RawInput {
            screen_rect: Some(eframe::egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1200.0, 1200.0),
            )),
            events: vec![eframe::egui::Event::PointerMoved(se_2x)],
            ..Default::default()
        },
        |ctx| {
            eframe::egui::CentralPanel::default()
                .frame(eframe::egui::Frame::NONE)
                .show(ctx, |ui| {
                    let _ = render_page_canvas(ui, &mut page, &mut state);
                });
        },
    );

    let updated_fs = match &page.objects[0] {
        DrawObject::Text { font_size, .. } => *font_size,
        _ => panic!("Expected Text"),
    };
    assert!(updated_fs > 28.0);

    fn max_text_font_size(shape: &eframe::egui::Shape) -> Option<f32> {
        match shape {
            eframe::egui::Shape::Text(ts) => ts
                .galley
                .job
                .sections
                .first()
                .map(|s| s.format.font_id.size),
            eframe::egui::Shape::Vec(v) => v.iter().filter_map(max_text_font_size).reduce(f32::max),
            _ => None,
        }
    }

    let rendered_max_fs = out
        .shapes
        .iter()
        .filter_map(|c| max_text_font_size(&c.shape))
        .reduce(f32::max)
        .expect("Must emit TextShape in same frame");
    assert!(
        (rendered_max_fs - updated_fs).abs() < 0.5,
        "Rendered TextShape font size ({rendered_max_fs}) must match resized font size ({updated_fs}) in the SAME frame"
    );
}
