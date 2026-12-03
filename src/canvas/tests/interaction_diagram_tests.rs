use crate::canvas::*;
use crate::model::{
    ColorData, ConnectionSite, ConnectorEnd, ConnectorRoute, ConnectorStyle, DrawObject, Page,
    PageTemplate, Point2D, ShapeKind,
};
use eframe::egui::{Color32, Pos2, Vec2};

#[test]
fn test_quick_diagram_drag_and_stationary_click_through_canvas() {
    fn step_canvas(
        ctx: &eframe::egui::Context,
        page: &mut Page,
        state: &mut CanvasState,
        events: Vec<eframe::egui::Event>,
    ) -> Pos2 {
        let mut origin = Pos2::ZERO;
        let input = eframe::egui::RawInput {
            screen_rect: Some(eframe::egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1000.0, 1000.0),
            )),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            eframe::egui::CentralPanel::default()
                .frame(eframe::egui::Frame::NONE)
                .show(ctx, |ui| {
                    origin = ui.next_widget_position();
                    let _ = render_page_canvas(ui, page, state);
                });
        });
        origin
    }

    let ctx = eframe::egui::Context::default();
    let mut state = CanvasState {
        current_tool: ActiveTool::Lasso,
        zoom: 1.0,
        ..Default::default()
    };
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "qd-canvas".to_string();
    page.objects.push(DrawObject::Shape {
        id: "s1".to_string(),
        shape_type: ShapeKind::Rectangle,
        x: 100.0,
        y: 100.0,
        width: 80.0,
        height: 60.0,
        color: ColorData::from(Color32::BLACK),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    });
    page.objects.push(DrawObject::Shape {
        id: "s2".to_string(),
        shape_type: ShapeKind::Rectangle,
        x: 340.0,
        y: 100.0,
        width: 80.0,
        height: 60.0,
        color: ColorData::from(Color32::BLUE),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    });
    state.selected_ids = vec!["s1".to_string()];

    // Frame 0: establish layout origin; Frame 1: hover at start_pos; Frame 2: press; Frame 3: drag past threshold
    let origin = step_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |x: f32, y: f32| origin + Vec2::new(x, y);

    // 1. Drag from s1's Right dot (192, 130) to s2's Left snap point (340, 130)
    let start_pos = to_screen(192.0, 130.0);
    let mid_pos = to_screen(250.0, 130.0);
    let target_pos = to_screen(340.0, 130.0);
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(start_pos)],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: start_pos,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        }],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(mid_pos)],
    );
    assert!(
        matches!(
            state.resize_corner,
            Some(ResizeCorner::QuickDiagramDot(ConnectionSite::Right))
        ),
        "Drag must engage QuickDiagramDot(Right), got {:?}",
        state.resize_corner
    );
    assert_eq!(state.active_stroke_page_id.as_deref(), Some("qd-canvas"));

    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(target_pos)],
    );
    assert!(
        state
            .connector_snap_candidate
            .as_ref()
            .is_some_and(|(id, site, _)| id == "s2" && *site == ConnectionSite::Left),
        "Dragging near s2's Left anchor must produce snap candidate"
    );

    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: target_pos,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    assert_eq!(
        page.objects.len(),
        3,
        "Drag-to-connect must add 1 connector"
    );
    match &page.objects[2] {
        DrawObject::Connector { start, end, .. } => {
            assert_eq!(
                start,
                &ConnectorEnd::Attached {
                    shape_id: "s1".to_string(),
                    site: ConnectionSite::Right
                }
            );
            assert_eq!(
                end,
                &ConnectorEnd::Attached {
                    shape_id: "s2".to_string(),
                    site: ConnectionSite::Left
                }
            );
        }
        other => panic!("Expected Connector object, got {other:?}"),
    }
    assert_eq!(state.drag_start_pos, None);
    assert_eq!(state.draft_connector_start, None);
    assert_eq!(state.active_stroke_page_id, None);

    // 2. Drag from s1's Bottom dot (140, 172) into empty space (140, 320) -> new shape at drop pos
    state.selected_ids = vec!["s1".to_string()];
    state.editing_text_id = None;
    let bot_dot = to_screen(140.0, 172.0);
    let drop_empty = to_screen(140.0, 320.0);
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(bot_dot)],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: bot_dot,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        }],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(drop_empty)],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: drop_empty,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    assert_eq!(
        page.objects.len(),
        5,
        "Drag-to-empty must create new shape + connector"
    );
    let created_shape_id = page.objects[3].id().to_string();
    match &page.objects[3] {
        DrawObject::Shape {
            x,
            y,
            width,
            height,
            ..
        } => {
            let center_x = *x + *width * 0.5;
            let center_y = *y + *height * 0.5;
            assert!(
                (center_x - 140.0).abs() < 2.0 && (center_y - 320.0).abs() < 2.0,
                "New shape must be placed around drop position (140, 320), got ({center_x}, {center_y})"
            );
        }
        other => panic!("Expected Shape object, got {other:?}"),
    }
    match &page.objects[4] {
        DrawObject::Connector { start, end, .. } => {
            assert_eq!(
                start,
                &ConnectorEnd::Attached {
                    shape_id: "s1".to_string(),
                    site: ConnectionSite::Bottom
                }
            );
            assert_eq!(
                end,
                &ConnectorEnd::Attached {
                    shape_id: created_shape_id,
                    site: ConnectionSite::Auto
                }
            );
        }
        other => panic!("Expected Connector object, got {other:?}"),
    }

    // 3. Stationary click (tap without drag) on s2's Right dot (432, 130) -> directional connected shape
    state.selected_ids = vec!["s2".to_string()];
    state.editing_text_id = None;
    let s2_right_dot = to_screen(432.0, 130.0);
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(s2_right_dot)],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: s2_right_dot,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        }],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: s2_right_dot,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    assert_eq!(
        page.objects.len(),
        7,
        "Stationary click on quick dot must create directional connected shape + connector instead of deselecting"
    );
    assert_eq!(state.selected_ids, vec![page.objects[5].id().to_string()]);
}

#[test]
fn test_handle_drag_start_preserves_canvas_updates_and_last_interacted_page() {
    fn step_two_pages(
        ctx: &eframe::egui::Context,
        page1: &mut Page,
        page2: &mut Page,
        state: &mut CanvasState,
        events: Vec<eframe::egui::Event>,
    ) -> Pos2 {
        let mut page2_origin = Pos2::ZERO;
        let input = eframe::egui::RawInput {
            screen_rect: Some(eframe::egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1000.0, 2000.0),
            )),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            eframe::egui::CentralPanel::default()
                .frame(eframe::egui::Frame::NONE)
                .show(ctx, |ui| {
                    let _ = render_page_canvas(ui, page1, state);
                    page2_origin = ui.next_widget_position();
                    let _ = render_page_canvas(ui, page2, state);
                });
        });
        page2_origin
    }

    let ctx = eframe::egui::Context::default();
    let mut state = CanvasState {
        current_tool: ActiveTool::Lasso,
        zoom: 1.0,
        last_interacted_page_id: Some("page-1".to_string()),
        ..Default::default()
    };
    let mut page1 = Page::new(PageTemplate::Blank);
    page1.id = "page-1".to_string();
    let mut page2 = Page::new(PageTemplate::Blank);
    page2.id = "page-2".to_string();
    page2.objects.push(DrawObject::Shape {
        id: "s2".to_string(),
        shape_type: ShapeKind::Rectangle,
        x: 100.0,
        y: 100.0,
        width: 80.0,
        height: 60.0,
        color: ColorData::from(Color32::BLACK),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    });
    state.selected_ids = vec!["s2".to_string()];

    // Frame 0: layout
    let page2_origin = step_two_pages(&ctx, &mut page1, &mut page2, &mut state, vec![]);
    let to_screen_p2 = |x: f32, y: f32| page2_origin + Vec2::new(x, y);

    // East handle of s2 is at (180, 130)
    let handle_pos = to_screen_p2(180.0, 130.0);
    let drag_start_move = to_screen_p2(205.0, 130.0);
    let drag_release = to_screen_p2(230.0, 130.0);

    step_two_pages(
        &ctx,
        &mut page1,
        &mut page2,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(handle_pos)],
    );
    step_two_pages(
        &ctx,
        &mut page1,
        &mut page2,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: handle_pos,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        }],
    );
    // Frame where drag_started() fires on page-2's East handle
    step_two_pages(
        &ctx,
        &mut page1,
        &mut page2,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(drag_start_move)],
    );

    assert_eq!(state.resize_corner, Some(ResizeCorner::East));
    assert_eq!(
        state.last_interacted_page_id.as_deref(),
        Some("page-2"),
        "drag_started early return must no longer skip last_interacted_page_id updates"
    );
    assert_eq!(state.hovered_page_id.as_deref(), Some("page-2"));
    assert!(state.lasso_points.is_empty());
    assert!(state.active_stroke_page_id.is_none());

    // Continue drag and release
    step_two_pages(
        &ctx,
        &mut page1,
        &mut page2,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(drag_release)],
    );
    step_two_pages(
        &ctx,
        &mut page1,
        &mut page2,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: drag_release,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    assert_eq!(state.resize_corner, None);
    match &page2.objects[0] {
        DrawObject::Shape { width, .. } => {
            assert!(
                *width > 120.0,
                "Expected shape width to expand after East handle drag, got {width}"
            );
        }
        other => panic!("Expected Shape object, got {other:?}"),
    }
}

#[test]
fn test_autoshape_release_undo_depth_and_draft_cleanup() {
    fn step_canvas(
        ctx: &eframe::egui::Context,
        page: &mut Page,
        state: &mut CanvasState,
        events: Vec<eframe::egui::Event>,
    ) -> Pos2 {
        let mut origin = Pos2::ZERO;
        let input = eframe::egui::RawInput {
            screen_rect: Some(eframe::egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1000.0, 1000.0),
            )),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            eframe::egui::CentralPanel::default()
                .frame(eframe::egui::Frame::NONE)
                .show(ctx, |ui| {
                    origin = ui.next_widget_position();
                    let _ = render_page_canvas(ui, page, state);
                });
        });
        origin
    }

    let ctx = eframe::egui::Context::default();
    let mut state = CanvasState {
        current_tool: ActiveTool::Pen,
        auto_shape_enabled: true,
        zoom: 1.0,
        ..Default::default()
    };
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "autoshape-undo-test".to_string();

    let origin = step_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |x: f32, y: f32| origin + Vec2::new(x, y);

    // Gambar persegi panjang tertutup secara bertahap agar dikenali oleh recognize_shape
    let mut pts = Vec::new();
    for i in 0..=8 {
        pts.push(to_screen(100.0 + (i as f32) * 15.0, 100.0));
    }
    for i in 1..=6 {
        pts.push(to_screen(220.0, 100.0 + (i as f32) * 15.0));
    }
    for i in 1..=8 {
        pts.push(to_screen(220.0 - (i as f32) * 15.0, 190.0));
    }
    for i in 1..=6 {
        pts.push(to_screen(100.0, 190.0 - (i as f32) * 15.0));
    }

    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(pts[0])],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: pts[0],
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        }],
    );
    for &pt in &pts[1..] {
        step_canvas(
            &ctx,
            &mut page,
            &mut state,
            vec![eframe::egui::Event::PointerMoved(pt)],
        );
    }

    // Simulasikan pena diam >500ms sehingga hold-to-snap aktif
    state.last_stroke_move_time =
        Some(std::time::Instant::now() - std::time::Duration::from_millis(650));
    step_canvas(&ctx, &mut page, &mut state, vec![]);
    assert!(
        state.recognized_draft_shape.is_some(),
        "Expected hold-to-snap to recognize closed rectangle"
    );
    assert!(state.snap_initial_shape.is_some());
    assert!(state.snap_flash_time.is_some());

    // Lepaskan pointer -> commit shape & bersihkan seluruh draft state
    let last_pt = *pts.last().expect("points non-empty");
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: last_pt,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    assert_eq!(page.objects.len(), 1);
    assert!(matches!(page.objects[0], DrawObject::Shape { .. }));
    assert!(state.active_stroke_page_id.is_none());
    assert!(state.draft_stroke.is_none());
    assert!(state.last_stroke_move_time.is_none());
    assert!(state.recognized_draft_shape.is_none());
    assert!(state.snap_initial_shape.is_none());
    assert!(state.snap_flash_time.is_none());
    assert!(state.active_touch_id.is_none());

    // Undo #1 -> goresan asli sebelum snap
    state.undo(&mut page);
    assert_eq!(page.objects.len(), 1);
    assert!(matches!(page.objects[0], DrawObject::Stroke { .. }));

    // Undo #2 -> halaman kosong, tanpa langkah undo duplikat ke-3
    state.undo(&mut page);
    assert!(page.objects.is_empty());
    assert!(
        !state.can_undo(&page.id),
        "AutoShape release must produce exactly 2 undo steps, not 3"
    );
}

#[test]
fn test_connector_line_segment_drag_pushes_single_undo() {
    fn step_canvas(
        ctx: &eframe::egui::Context,
        page: &mut Page,
        state: &mut CanvasState,
        events: Vec<eframe::egui::Event>,
    ) -> Pos2 {
        let mut origin = Pos2::ZERO;
        let input = eframe::egui::RawInput {
            screen_rect: Some(eframe::egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1000.0, 1000.0),
            )),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            eframe::egui::CentralPanel::default()
                .frame(eframe::egui::Frame::NONE)
                .show(ctx, |ui| {
                    origin = ui.next_widget_position();
                    let _ = render_page_canvas(ui, page, state);
                });
        });
        origin
    }

    let ctx = eframe::egui::Context::default();
    let mut state = CanvasState {
        current_tool: ActiveTool::Lasso,
        zoom: 1.0,
        ..Default::default()
    };
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "conn-seg-undo".to_string();
    page.objects.push(DrawObject::Shape {
        id: "s1".to_string(),
        shape_type: ShapeKind::Rectangle,
        x: 100.0,
        y: 100.0,
        width: 80.0,
        height: 60.0,
        color: ColorData::from(Color32::BLACK),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    });
    page.objects.push(DrawObject::Shape {
        id: "s2".to_string(),
        shape_type: ShapeKind::Rectangle,
        x: 340.0,
        y: 100.0,
        width: 80.0,
        height: 60.0,
        color: ColorData::from(Color32::BLACK),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    });
    page.objects.push(DrawObject::Connector {
        id: "c1".to_string(),
        start: ConnectorEnd::Attached {
            shape_id: "s1".to_string(),
            site: ConnectionSite::Right,
        },
        end: ConnectorEnd::Attached {
            shape_id: "s2".to_string(),
            site: ConnectionSite::Left,
        },
        route: ConnectorRoute::Orthogonal,
        control_points: Vec::new(),
        style: ConnectorStyle::default(),
        locked: false,
    });
    state.selected_ids = vec!["c1".to_string()];

    let origin = step_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |x: f32, y: f32| origin + Vec2::new(x, y);

    // Hit pada LineSegment (220, 130) — cukup jauh dari StartHandle (180,130) maupun midpoint (260,130)
    let seg_hit = to_screen(220.0, 130.0);
    let drag_to = to_screen(220.0, 185.0);

    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(seg_hit)],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: seg_hit,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        }],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(drag_to)],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: drag_to,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    match &page.objects[2] {
        DrawObject::Connector { control_points, .. } => {
            assert!(
                !control_points.is_empty(),
                "Dragging connector LineSegment should insert a control point"
            );
        }
        other => panic!("Expected Connector, got {other:?}"),
    }

    assert!(state.can_undo(&page.id));
    state.undo(&mut page);
    match &page.objects[2] {
        DrawObject::Connector { control_points, .. } => {
            assert!(
                control_points.is_empty(),
                "Single undo must restore original straight connector"
            );
        }
        other => panic!("Expected Connector, got {other:?}"),
    }
    assert!(
        !state.can_undo(&page.id),
        "Connector LineSegment drag must push only 1 undo snapshot"
    );
}

#[test]
fn test_pen_primary_click_and_escape_clear_stale_draft_state() {
    fn step_canvas(
        ctx: &eframe::egui::Context,
        page: &mut Page,
        state: &mut CanvasState,
        events: Vec<eframe::egui::Event>,
    ) -> Pos2 {
        let mut origin = Pos2::ZERO;
        let input = eframe::egui::RawInput {
            screen_rect: Some(eframe::egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1000.0, 1000.0),
            )),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            eframe::egui::CentralPanel::default()
                .frame(eframe::egui::Frame::NONE)
                .show(ctx, |ui| {
                    origin = ui.next_widget_position();
                    let _ = render_page_canvas(ui, page, state);
                });
        });
        origin
    }

    fn seed_stale_draft(state: &mut CanvasState, page_id: &str) {
        let dummy_shape = crate::geometry::RecognizedShape {
            kind: ShapeKind::Rectangle,
            x: 10.0,
            y: 10.0,
            width: 40.0,
            height: 40.0,
        };
        state.active_stroke_page_id = Some(page_id.to_string());
        state.last_stroke_move_time = Some(std::time::Instant::now());
        state.recognized_draft_shape = Some(dummy_shape.clone());
        state.snap_initial_shape = Some(dummy_shape);
        state.snap_flash_time = Some(std::time::Instant::now());
        state.active_touch_id = Some(eframe::egui::TouchId(7));
        state.draft_connector_start = Some(ConnectorEnd::Free { x: 1.0, y: 2.0 });
        state.draft_connector_current = Some(Point2D::new(3.0, 4.0));
        state.lasso_points = vec![Pos2::new(5.0, 6.0)];
    }

    fn assert_draft_cleared(state: &CanvasState) {
        assert!(state.active_stroke_page_id.is_none());
        assert!(state.draft_stroke.is_none());
        assert!(state.draft_shape_start.is_none());
        assert!(state.draft_shape_current.is_none());
        assert!(state.last_stroke_move_time.is_none());
        assert!(state.recognized_draft_shape.is_none());
        assert!(state.snap_initial_shape.is_none());
        assert!(state.snap_flash_time.is_none());
        assert!(state.active_touch_id.is_none());
        assert!(state.draft_connector_start.is_none());
        assert!(state.draft_connector_current.is_none());
        assert!(state.connector_snap_candidate.is_none());
        assert!(state.lasso_points.is_empty());
    }

    let ctx = eframe::egui::Context::default();
    let mut state = CanvasState {
        current_tool: ActiveTool::Pen,
        zoom: 1.0,
        ..Default::default()
    };
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "draft-cleanup-test".to_string();

    let origin = step_canvas(&ctx, &mut page, &mut state, vec![]);
    let click_pos = origin + Vec2::new(140.0, 140.0);

    // 1. Klik tunggal Pen membersihkan sisa state draft lama setelah membuat titik
    seed_stale_draft(&mut state, &page.id);
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(click_pos)],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: click_pos,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        }],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: click_pos,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    assert_eq!(page.objects.len(), 1);
    assert!(matches!(page.objects[0], DrawObject::Stroke { .. }));
    assert_draft_cleared(&state);

    // 2. Escape membatalkan seleksi dan state draft yang tersisa
    seed_stale_draft(&mut state, &page.id);
    state.selected_ids = vec![page.objects[0].id().to_string()];
    state.editing_text_id = None;
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::Key {
            key: eframe::egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }],
    );

    assert!(state.selected_ids.is_empty());
    assert_draft_cleared(&state);
}

#[test]
fn test_connector_snap_orthogonal_alignment_and_collinear_prune_without_clones() {
    fn step_canvas(
        ctx: &eframe::egui::Context,
        page: &mut Page,
        state: &mut CanvasState,
        events: Vec<eframe::egui::Event>,
    ) -> Pos2 {
        let mut origin = Pos2::ZERO;
        let input = eframe::egui::RawInput {
            screen_rect: Some(eframe::egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1000.0, 1000.0),
            )),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            eframe::egui::CentralPanel::default()
                .frame(eframe::egui::Frame::NONE)
                .show(ctx, |ui| {
                    origin = ui.next_widget_position();
                    let _ = render_page_canvas(ui, page, state);
                });
        });
        origin
    }

    let ctx = eframe::egui::Context::default();
    let mut state = CanvasState {
        current_tool: ActiveTool::Lasso,
        zoom: 1.0,
        ..Default::default()
    };
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "conn-no-clone".to_string();
    page.objects.push(DrawObject::Shape {
        id: "s1".to_string(),
        shape_type: ShapeKind::Rectangle,
        x: 100.0,
        y: 100.0,
        width: 80.0,
        height: 60.0,
        color: ColorData::from(Color32::BLACK),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    });
    page.objects.push(DrawObject::Shape {
        id: "s2".to_string(),
        shape_type: ShapeKind::Rectangle,
        x: 340.0,
        y: 100.0,
        width: 80.0,
        height: 60.0,
        color: ColorData::from(Color32::BLACK),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    });
    page.objects.push(DrawObject::Connector {
        id: "c1".to_string(),
        start: ConnectorEnd::Attached {
            shape_id: "s1".to_string(),
            site: ConnectionSite::Right,
        },
        end: ConnectorEnd::Free { x: 280.0, y: 130.0 },
        route: ConnectorRoute::Orthogonal,
        control_points: Vec::new(),
        style: ConnectorStyle::default(),
        locked: false,
    });
    state.selected_ids = vec!["c1".to_string()];

    let origin = step_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |x: f32, y: f32| origin + Vec2::new(x, y);

    // 1. Seret EndHandle (280, 130) ke Left anchor s2 (340, 130) -> attach
    let end_start = to_screen(280.0, 130.0);
    let end_snap = to_screen(340.0, 130.0);
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(end_start)],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: end_start,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        }],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(end_snap)],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: end_snap,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );
    match &page.objects[2] {
        DrawObject::Connector { end, .. } => {
            assert_eq!(
                end,
                &ConnectorEnd::Attached {
                    shape_id: "s2".to_string(),
                    site: ConnectionSite::Left,
                }
            );
        }
        other => panic!("Expected Connector, got {other:?}"),
    }

    // 2. Tarik segmen garis (220, 130) ke (250, 175) -> lalu mendekati sumbu y=130 -> orthogonal snap -> prune collinear saat lepas
    let cp_start = to_screen(220.0, 130.0);
    let cp_bend = to_screen(250.0, 175.0);
    let cp_near_line = to_screen(250.0, 134.0);
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(cp_start)],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: cp_start,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        }],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(cp_bend)],
    );
    match &page.objects[2] {
        DrawObject::Connector { control_points, .. } => {
            assert_eq!(control_points.len(), 1);
            assert!((control_points[0].y - 175.0).abs() < 0.01);
        }
        other => panic!("Expected Connector, got {other:?}"),
    }
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(cp_near_line)],
    );
    match &page.objects[2] {
        DrawObject::Connector { control_points, .. } => {
            assert_eq!(control_points.len(), 1);
            assert!(
                (control_points[0].y - 130.0).abs() < 0.01,
                "Orthogonal control point drag should snap y to endpoint y=130, got {}",
                control_points[0].y
            );
        }
        other => panic!("Expected Connector, got {other:?}"),
    }
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: cp_near_line,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );
    match &page.objects[2] {
        DrawObject::Connector { control_points, .. } => {
            assert!(
                control_points.is_empty(),
                "Collinear control point should be pruned on release"
            );
        }
        other => panic!("Expected Connector, got {other:?}"),
    }
}

#[test]
fn test_moving_shape_prunes_covered_connector_control_points_through_canvas() {
    fn step_canvas(
        ctx: &eframe::egui::Context,
        page: &mut Page,
        state: &mut CanvasState,
        events: Vec<eframe::egui::Event>,
    ) -> Pos2 {
        let mut origin = Pos2::ZERO;
        let input = eframe::egui::RawInput {
            screen_rect: Some(eframe::egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1000.0, 1000.0),
            )),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            eframe::egui::CentralPanel::default()
                .frame(eframe::egui::Frame::NONE)
                .show(ctx, |ui| {
                    origin = ui.next_widget_position();
                    let _ = render_page_canvas(ui, page, state);
                });
        });
        origin
    }

    let ctx = eframe::egui::Context::default();
    let mut state = CanvasState {
        current_tool: ActiveTool::Lasso,
        zoom: 1.0,
        ..Default::default()
    };
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "prune-covered-cp".to_string();
    page.objects.push(DrawObject::Shape {
        id: "s1".to_string(),
        shape_type: ShapeKind::Rectangle,
        x: 100.0,
        y: 100.0,
        width: 80.0,
        height: 60.0,
        color: ColorData::from(Color32::BLACK),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    });
    page.objects.push(DrawObject::Shape {
        id: "s2".to_string(),
        shape_type: ShapeKind::Rectangle,
        x: 340.0,
        y: 100.0,
        width: 80.0,
        height: 60.0,
        color: ColorData::from(Color32::BLACK),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    });
    page.objects.push(DrawObject::Connector {
        id: "c1".to_string(),
        start: ConnectorEnd::Attached {
            shape_id: "s1".to_string(),
            site: ConnectionSite::Right,
        },
        end: ConnectorEnd::Attached {
            shape_id: "s2".to_string(),
            site: ConnectionSite::Left,
        },
        route: ConnectorRoute::Orthogonal,
        control_points: vec![Point2D::new(260.0, 130.0), Point2D::new(260.0, 210.0)],
        style: ConnectorStyle::default(),
        locked: false,
    });
    state.selected_ids = vec!["s2".to_string()];

    let origin = step_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |x: f32, y: f32| origin + Vec2::new(x, y);

    // Pindahkan s2 ke kiri sehingga menutupi control point pertama (260, 130) tetapi bukan (260, 210)
    let drag_start = to_screen(380.0, 130.0);
    let drag_dest = to_screen(260.0, 130.0);
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(drag_start)],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: drag_start,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        }],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(drag_dest)],
    );
    step_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: drag_dest,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    match &page.objects[2] {
        DrawObject::Connector { control_points, .. } => {
            assert_eq!(control_points, &vec![Point2D::new(260.0, 210.0)]);
        }
        other => panic!("Expected Connector, got {other:?}"),
    }
}

#[test]
fn test_diagram_starter_selection_bounds_and_drag_not_stuck_at_origin() {
    use crate::geometry::{DiagramStarterKind, generate_diagram_starter};

    let ctx = eframe::egui::Context::default();
    for kind in DiagramStarterKind::ALL {
        let mut page = Page::new(PageTemplate::GridFine);
        let new_objs = generate_diagram_starter(kind, page.width, page.height);
        let new_ids: Vec<String> = new_objs.iter().map(|o| o.id().to_string()).collect();
        page.objects = new_objs;

        let mut state = CanvasState {
            current_tool: ActiveTool::Lasso,
            selected_ids: new_ids,
            zoom: 1.0,
            ..Default::default()
        };

        let sel_before = SelectionData::compute(&page, &state);
        let rect_before = sel_before
            .rect
            .expect("Selected starter diagram must have bounds");
        let frame_before = sel_before
            .frame
            .as_ref()
            .expect("Selected starter diagram must have SelectionFrame");

        assert!(
            rect_before.min.x > 25.0 && rect_before.min.y > 25.0,
            "{kind:?} selection rect.min must not stick near (0,0), got {:?}",
            rect_before.min
        );
        assert!(
            frame_before
                .corners
                .iter()
                .all(|c| c.x > 20.0 && c.y > 20.0),
            "{kind:?} SelectionFrame corners must not pull to (0,0), got {:?}",
            frame_before.corners
        );

        let step = |ctx: &eframe::egui::Context,
                    pg: &mut Page,
                    st: &mut CanvasState,
                    events: Vec<eframe::egui::Event>|
         -> Pos2 {
            let mut origin = Pos2::ZERO;
            let input = eframe::egui::RawInput {
                screen_rect: Some(eframe::egui::Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(1000.0, 1000.0),
                )),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                eframe::egui::CentralPanel::default().show(ctx, |ui| {
                    let avail = ui.available_rect_before_wrap();
                    let page_rect = eframe::egui::Rect::from_min_size(
                        avail.min,
                        Vec2::new(pg.width * st.zoom, pg.height * st.zoom),
                    );
                    origin = page_rect.min;
                    let mut sub_ui = ui.new_child(
                        eframe::egui::UiBuilder::new()
                            .max_rect(page_rect)
                            .layout(eframe::egui::Layout::top_down(eframe::egui::Align::Min)),
                    );
                    let _ = render_page_canvas(&mut sub_ui, pg, st);
                });
            });
            origin
        };

        let origin = step(&ctx, &mut page, &mut state, vec![]);
        let drag_start = origin + rect_before.center().to_vec2();
        let delta = Vec2::new(55.0, 40.0);
        let drag_end = drag_start + delta;

        step(
            &ctx,
            &mut page,
            &mut state,
            vec![eframe::egui::Event::PointerMoved(drag_start)],
        );
        step(
            &ctx,
            &mut page,
            &mut state,
            vec![eframe::egui::Event::PointerButton {
                pos: drag_start,
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            }],
        );
        step(
            &ctx,
            &mut page,
            &mut state,
            vec![eframe::egui::Event::PointerMoved(drag_end)],
        );
        step(
            &ctx,
            &mut page,
            &mut state,
            vec![eframe::egui::Event::PointerButton {
                pos: drag_end,
                button: eframe::egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
        );

        let sel_after = SelectionData::compute(&page, &state);
        let rect_after = sel_after.rect.expect("rect after drag");
        assert!(
            (rect_after.min.x - (rect_before.min.x + delta.x)).abs() < 2.0
                && (rect_after.min.y - (rect_before.min.y + delta.y)).abs() < 2.0,
            "{kind:?} selection box must translate cleanly: before={:?} after={:?}",
            rect_before.min,
            rect_after.min
        );

        // Also ensure paste_clipboard centers pasted diagram near target_pos, not shifted by (0,0)
        state.copy_selected(&page.objects);
        let target_center = Pos2::new(420.0, 520.0);
        state.paste_clipboard(&mut page, Some(target_center));
        let sel_pasted = SelectionData::compute(&page, &state);
        let rect_pasted = sel_pasted.rect.expect("pasted rect");
        assert!(
            rect_pasted.center().distance(target_center) < 2.0,
            "{kind:?} pasted selection center {:?} must match target {:?}",
            rect_pasted.center(),
            target_center
        );
    }
}
