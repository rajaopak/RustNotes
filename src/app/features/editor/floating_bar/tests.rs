use super::*;
use crate::app::ui::theme::SIDEBAR_EDITOR_WIDTH;
use crate::canvas::ActiveTool;
use crate::model::{Notebook, PageTemplate, ShapeKind};
use eframe::egui::{Pos2, Rect};

#[test]
fn test_floating_tool_bar_4_sides_never_collide_with_side_pages_undo_or_zoom_pills() {
    let side_panel_rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(SIDEBAR_EDITOR_WIDTH, 800.0));
    let cases = [
        (
            "normal",
            Rect::from_min_max(Pos2::new(0.0, 48.0), Pos2::new(1280.0, 800.0)),
            false,
        ),
        (
            "with_side_pages_and_zoom_expanded",
            Rect::from_min_max(
                Pos2::new(SIDEBAR_EDITOR_WIDTH, 48.0),
                Pos2::new(1280.0, 800.0),
            ),
            true,
        ),
        (
            "narrow_with_zoom_window",
            Rect::from_min_max(
                Pos2::new(SIDEBAR_EDITOR_WIDTH, 48.0),
                Pos2::new(720.0, 560.0),
            ),
            true,
        ),
    ];

    for (name, canvas_rect, zoom_expanded) in cases {
        let undo_pill = Rect::from_min_size(
            canvas_rect.left_top() + Vec2::new(12.0, 12.0),
            Vec2::new(208.0, 36.0),
        );
        let zoom_pill = Rect::from_min_size(
            canvas_rect.left_bottom() + Vec2::new(12.0, -48.0),
            Vec2::new(if zoom_expanded { 250.0 } else { 42.0 }, 36.0),
        );

        for dock in FloatingToolBarDock::ALL {
            let sz = if dock.is_horizontal() {
                Vec2::new(420.0, 40.0)
            } else {
                Vec2::new(62.0, 300.0)
            };
            let origin = compute_floating_tool_bar_origin(dock, canvas_rect, sz, zoom_expanded);
            let bar_rect = Rect::from_min_size(origin, sz);

            assert!(
                canvas_rect.contains_rect(bar_rect),
                "{name}/{dock:?}: bar {bar_rect:?} must stay inside canvas {canvas_rect:?}"
            );
            assert!(
                !bar_rect.intersects(undo_pill),
                "{name}/{dock:?}: bar {bar_rect:?} overlaps undo pill {undo_pill:?}"
            );
            assert!(
                !bar_rect.intersects(zoom_pill),
                "{name}/{dock:?}: bar {bar_rect:?} overlaps zoom pill {zoom_pill:?}"
            );
            if canvas_rect.left() >= SIDEBAR_EDITOR_WIDTH {
                assert!(
                    !bar_rect.intersects(side_panel_rect),
                    "{name}/{dock:?}: bar {bar_rect:?} overlaps side pages"
                );
            }
        }
    }
}

#[test]
fn test_nearest_dock_side_detects_all_four_edges() {
    let canvas = Rect::from_min_max(
        Pos2::new(SIDEBAR_EDITOR_WIDTH, 50.0),
        Pos2::new(1280.0, 800.0),
    );
    assert_eq!(
        nearest_dock_side(Pos2::new(700.0, 75.0), canvas),
        FloatingToolBarDock::Top
    );
    assert_eq!(
        nearest_dock_side(Pos2::new(700.0, 775.0), canvas),
        FloatingToolBarDock::Bottom
    );
    assert_eq!(
        nearest_dock_side(Pos2::new(SIDEBAR_EDITOR_WIDTH + 20.0, 420.0), canvas),
        FloatingToolBarDock::Left
    );
    assert_eq!(
        nearest_dock_side(Pos2::new(1255.0, 420.0), canvas),
        FloatingToolBarDock::Right
    );
}

#[test]
fn test_floating_tool_bar_renders_all_tools_toggle_and_no_popup_collision() {
    let ctx = egui::Context::default();
    let mut app = RustNotesApp::default();
    let nb = Notebook::new("Floating Bar Test", PageTemplate::Blank, Color32::WHITE);
    app.active_notebook_id = Some(nb.id.clone());
    app.library.notebooks = vec![nb];
    app.settings.floating_tool_bar_visible = true;
    app.show_thumbnail_sidebar = true;

    let all_tools = [
        ActiveTool::Pen,
        ActiveTool::Pencil,
        ActiveTool::Highlighter,
        ActiveTool::Eraser,
        ActiveTool::Shape(ShapeKind::Rectangle),
        ActiveTool::Connector,
        ActiveTool::Lasso,
        ActiveTool::Text,
        ActiveTool::StickyNote,
        ActiveTool::Equation,
        ActiveTool::Laser,
        ActiveTool::Hand,
    ];

    for dock in FloatingToolBarDock::ALL {
        app.settings.floating_tool_bar_dock = dock;
        app.floating_tool_bar_last_rect = None;
        for tool in all_tools {
            app.canvas_state.current_tool = tool;
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
                    ..Default::default()
                },
                |ctx| {
                    app.render_editor_view(ctx);
                },
            );
            let rect = app
                .floating_tool_bar_last_rect
                .expect("floating bar rect must be recorded when visible");
            assert!(
                rect.left() >= SIDEBAR_EDITOR_WIDTH,
                "{dock:?}/{tool:?}: floating bar must never overlap open Side Pages (<{}px), got left={}",
                SIDEBAR_EDITOR_WIDTH,
                rect.left()
            );
        }
    }

    // Toggle sembunyikan bar
    app.settings.floating_tool_bar_visible = false;
    let _ = ctx.run(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
            ..Default::default()
        },
        |ctx| {
            app.render_editor_view(ctx);
        },
    );
    assert!(app.floating_tool_bar_last_rect.is_none());

    // Nyalakan bar kembali bersamaan dengan pop-up & panel cari di kanan -> merender mulus tanpa tabrakan
    app.settings.floating_tool_bar_visible = true;
    app.settings.floating_tool_bar_dock = FloatingToolBarDock::Right;
    app.show_more_menu_popup = true;
    app.show_in_doc_search = true;
    let out = ctx.run(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
            ..Default::default()
        },
        |ctx| {
            app.render_editor_view(ctx);
        },
    );
    assert!(!out.shapes.is_empty());
    assert!(app.floating_tool_bar_last_rect.is_some());
}

fn scan_shapes_for_grip(
    shape: &egui::Shape,
    bar_rect: Rect,
    circle_count: &mut usize,
    has_bad_glyph: &mut bool,
) {
    match shape {
        egui::Shape::Text(text_shape) => {
            let txt = text_shape.galley.text();
            if txt.contains('⋮') || txt.contains('⋯') {
                *has_bad_glyph = true;
            }
        }
        egui::Shape::Circle(circle) => {
            if bar_rect.contains(circle.center) && circle.radius <= 2.0 {
                *circle_count += 1;
            }
        }
        egui::Shape::Vec(children) => {
            for child in children {
                scan_shapes_for_grip(child, bar_rect, circle_count, has_bad_glyph);
            }
        }
        _ => {}
    }
}

#[test]
fn test_floating_tool_bar_drag_grip_uses_vector_dots_not_missing_unicode_glyphs() {
    let ctx = egui::Context::default();
    let mut app = RustNotesApp::default();
    let nb = Notebook::new("Grip Test", PageTemplate::Blank, Color32::WHITE);
    app.active_notebook_id = Some(nb.id.clone());
    app.library.notebooks = vec![nb];
    app.settings.floating_tool_bar_visible = true;

    for dock in [FloatingToolBarDock::Top, FloatingToolBarDock::Left] {
        app.settings.floating_tool_bar_dock = dock;
        app.floating_tool_bar_last_rect = None;
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
            ..Default::default()
        };
        let _ = ctx.run(raw.clone(), |ctx| {
            app.render_editor_view(ctx);
        });
        let out = ctx.run(raw, |ctx| {
            app.render_editor_view(ctx);
        });
        let bar_rect = app
            .floating_tool_bar_last_rect
            .expect("Floating bar rect must be recorded");
        let mut circle_count = 0usize;
        let mut has_bad_glyph = false;
        for clipped in &out.shapes {
            scan_shapes_for_grip(
                &clipped.shape,
                bar_rect,
                &mut circle_count,
                &mut has_bad_glyph,
            );
        }
        assert!(
            !has_bad_glyph,
            "{dock:?}: drag grip must not use unsupported Unicode glyphs (⋮ / ⋯)"
        );
        assert!(
            circle_count >= 6,
            "{dock:?}: drag grip must draw 6 vector circles inside {bar_rect:?}, got {circle_count}"
        );
    }
}

fn collect_vertical_bar_shapes(
    shape: &egui::Shape,
    bar_rect: Rect,
    texts: &mut Vec<(String, usize, f32)>,
    button_centers_x: &mut Vec<(Rect, f32)>,
) {
    match shape {
        egui::Shape::Text(text_shape) => {
            if bar_rect.contains(text_shape.pos) {
                let txt = text_shape.galley.text().to_string();
                let visual_center_x = text_shape.visual_bounding_rect().center().x;
                texts.push((txt, text_shape.galley.rows.len(), visual_center_x));
            }
        }
        egui::Shape::Rect(rect_shape) => {
            let r = rect_shape.rect;
            if bar_rect.contains_rect(r)
                && (24.0..=42.0).contains(&r.width())
                && (20.0..=34.0).contains(&r.height())
            {
                button_centers_x.push((r, r.center().x));
            }
        }
        egui::Shape::Vec(children) => {
            for child in children {
                collect_vertical_bar_shapes(child, bar_rect, texts, button_centers_x);
            }
        }
        _ => {}
    }
}

#[test]
fn test_floating_tool_bar_vertical_pills_single_line_and_centered() {
    let ctx = egui::Context::default();
    let mut app = RustNotesApp::default();
    let nb = Notebook::new("Vertical Layout Test", PageTemplate::Blank, Color32::WHITE);
    app.active_notebook_id = Some(nb.id.clone());
    app.library.notebooks = vec![nb];
    app.settings.floating_tool_bar_visible = true;
    app.canvas_state.current_tool = ActiveTool::Pen;

    for dock in [FloatingToolBarDock::Left, FloatingToolBarDock::Right] {
        app.settings.floating_tool_bar_dock = dock;
        app.floating_tool_bar_last_rect = None;
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
            ..Default::default()
        };
        let _ = ctx.run(raw.clone(), |ctx| {
            app.render_editor_view(ctx);
        });
        let out = ctx.run(raw, |ctx| {
            app.render_editor_view(ctx);
        });
        let bar_rect = app
            .floating_tool_bar_last_rect
            .expect("vertical floating bar rect must be recorded");
        let mut texts = Vec::new();
        let mut button_centers_x = Vec::new();
        for clipped in &out.shapes {
            collect_vertical_bar_shapes(
                &clipped.shape,
                bar_rect,
                &mut texts,
                &mut button_centers_x,
            );
        }

        let expected_widths: Vec<String> = app
            .settings
            .pen_widths
            .iter()
            .copied()
            .take(4)
            .map(|w| format!("{w:.1}"))
            .collect();
        for w_lbl in &expected_widths {
            let found = texts
                .iter()
                .find(|(t, _, _)| t == w_lbl)
                .unwrap_or_else(|| panic!("{dock:?}: width pill {w_lbl} must render"));
            assert_eq!(
                found.1, 1,
                "{dock:?}: width pill {w_lbl} wrapped into {} lines instead of 1",
                found.1
            );
            assert!(
                (found.2 - bar_rect.center().x).abs() <= 2.5,
                "{dock:?}: width text {w_lbl} x={} not centered in bar center {}",
                found.2,
                bar_rect.center().x
            );
        }

        assert!(
            button_centers_x.len() >= 10,
            "{dock:?}: expected vertical control rects, got {}",
            button_centers_x.len()
        );
        for (r, cx) in &button_centers_x {
            assert!(
                (cx - bar_rect.center().x).abs() <= 2.0,
                "{dock:?}: control rect {r:?} center x={cx} is off-center from bar center {}",
                bar_rect.center().x
            );
        }
    }
}
