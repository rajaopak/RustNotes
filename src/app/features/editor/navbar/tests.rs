use super::*;
use crate::model::{KeyBinding, LaserColorMode, ShapeKind, ShortcutAction};
use eframe::egui::Rect;

#[test]
fn test_all_tool_and_navbar_hover_tooltips_follow_custom_keybinds() {
    let mut app = RustNotesApp::default();

    let all_tools = [
        (ActiveTool::Pen, "(P)"),
        (ActiveTool::Pencil, "(B)"),
        (ActiveTool::Highlighter, "(H)"),
        (ActiveTool::Eraser, "(E)"),
        (ActiveTool::Shape(ShapeKind::Rectangle), "(S)"),
        (ActiveTool::Connector, "(C)"),
        (ActiveTool::Lasso, "(L)"),
        (ActiveTool::Text, "(T)"),
        (ActiveTool::StickyNote, "(N)"),
        (ActiveTool::Equation, "(Alt + E)"),
        (ActiveTool::Laser, "(R)"),
        (ActiveTool::Hand, "(Space)"),
    ];

    for (tool, expected_key) in all_tools {
        let tip = app.tool_hover_text(tool);
        assert!(
            tip.contains(expected_key),
            "Tooltip '{tip}' for {tool:?} must contain default keybind '{expected_key}'"
        );
    }

    // Rebind several tools and navbar actions -> hover placeholders must update immediately
    app.settings
        .shortcuts
        .set(ShortcutAction::ToolPen, KeyBinding::plain("Q"));
    app.settings
        .shortcuts
        .set(ShortcutAction::ToolPencil, KeyBinding::plain("K"));
    app.settings
        .shortcuts
        .set(ShortcutAction::ToolLaser, KeyBinding::plain("J"));
    app.settings
        .shortcuts
        .set(ShortcutAction::ToolHand, KeyBinding::plain("M"));
    app.settings
        .shortcuts
        .set(ShortcutAction::ToolEquation, KeyBinding::alt("Q"));
    app.settings
        .shortcuts
        .set(ShortcutAction::ToggleSidebar, KeyBinding::ctrl("B"));
    app.settings
        .shortcuts
        .set(ShortcutAction::Search, KeyBinding::ctrl("K"));
    app.settings
        .shortcuts
        .set(ShortcutAction::ToggleZoomWindow, KeyBinding::alt("W"));
    app.settings
        .shortcuts
        .set(ShortcutAction::ResetZoom, KeyBinding::ctrl("1"));

    let pen_tip = app.tool_hover_text(ActiveTool::Pen);
    assert!(pen_tip.contains("(Q)") && !pen_tip.contains("(P)"));

    let pencil_tip = app.tool_hover_text(ActiveTool::Pencil);
    assert!(pencil_tip.contains("(K)") && !pencil_tip.contains("(B)"));

    let laser_tip = app.tool_hover_text(ActiveTool::Laser);
    assert!(laser_tip.contains("(J)") && !laser_tip.contains("(R)"));

    let hand_tip = app.tool_hover_text(ActiveTool::Hand);
    assert!(hand_tip.contains("(M)") && !hand_tip.contains("(Space)"));

    let eq_tip = app.tool_hover_text(ActiveTool::Equation);
    assert!(eq_tip.contains("(Alt + Q)") && !eq_tip.contains("(Alt + E)"));

    let sb_tip = app.action_hover_text(ShortcutAction::ToggleSidebar, "Panel", "Sidebar");
    assert!(sb_tip.contains("(Ctrl + B)") && !sb_tip.contains("(F6)"));

    let find_tip = app.action_hover_text(ShortcutAction::Search, "Cari", "Find");
    assert!(find_tip.contains("(Ctrl + K)") && !find_tip.contains("(Ctrl + F)"));

    let zw_tip = app.action_hover_text(ShortcutAction::ToggleZoomWindow, "Zoom", "Zoom");
    assert!(zw_tip.contains("(Alt + W)") && !zw_tip.contains("(Alt + Z)"));

    let rz_tip = app.action_hover_text(ShortcutAction::ResetZoom, "Reset", "Reset");
    assert!(rz_tip.contains("(Ctrl + 1)") && !rz_tip.contains("(Ctrl + 0)"));
}

#[test]
fn test_laser_navbar_and_popup_render_for_solid_and_rainbow_modes() {
    let mut app = RustNotesApp::default();
    let nb = crate::model::Notebook::new(
        "Laser Test Notebook",
        crate::model::PageTemplate::Blank,
        Color32::WHITE,
    );
    app.active_notebook_id = Some(nb.id.clone());
    app.library.notebooks = vec![nb];
    app.canvas_state.current_tool = ActiveTool::Laser;
    app.show_tool_popup = true;

    // Solid custom color mode
    let cyan = Color32::from_rgb(0, 212, 255);
    app.settings.laser_color = cyan.into();
    app.settings.laser_color_mode = LaserColorMode::Solid;
    app.canvas_state.laser_color = cyan;
    app.canvas_state.laser_color_mode = LaserColorMode::Solid;

    let ctx = egui::Context::default();
    let _ = ctx.run(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
            ..Default::default()
        },
        |ctx| {
            assert!(app.render_editor_navbar(ctx, 0));
        },
    );
    assert_eq!(app.canvas_state.laser_color, cyan);
    assert_eq!(app.canvas_state.laser_color_mode, LaserColorMode::Solid);

    // Rainbow mode
    app.settings.laser_color_mode = LaserColorMode::Rainbow;
    app.canvas_state.laser_color_mode = LaserColorMode::Rainbow;
    let out_rb = ctx.run(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
            ..Default::default()
        },
        |ctx| {
            assert!(app.render_editor_navbar(ctx, 0));
        },
    );
    assert!(!out_rb.shapes.is_empty());
    assert_eq!(app.canvas_state.laser_color_mode, LaserColorMode::Rainbow);
}
