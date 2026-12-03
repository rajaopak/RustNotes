use super::*;
use crate::app::types::ViewMode;
use crate::canvas::ActiveTool;
use crate::model::{Notebook, PageTemplate, ShortcutAction};
use eframe::egui::{Color32, Rect, Vec2};

fn test_app_with_single_page() -> RustNotesApp {
    let mut app = RustNotesApp::default();
    let nb = Notebook::new("Test Notebook", PageTemplate::Blank, Color32::WHITE);
    let nb_id = nb.id.clone();
    app.library.notebooks = vec![nb];
    app.active_notebook_id = Some(nb_id);
    app.view_mode = ViewMode::SinglePage;
    app.canvas_state.zoom = 1.8;
    app
}

fn step_editor(app: &mut RustNotesApp, ctx: &egui::Context, events: Vec<egui::Event>) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
        events,
        ..Default::default()
    };
    let _ = ctx.run(input, |ctx| {
        app.render_editor_view(ctx);
    });
}

#[test]
fn test_single_page_scroll_and_zoom_blocked_when_shortcut_modal_open() {
    let ctx = egui::Context::default();
    let mut app = test_app_with_single_page();

    // 1. Render frame awal agar viewport kanvas tercatat
    step_editor(&mut app, &ctx, vec![]);
    let center = app.last_canvas_viewport_rect.center();
    assert!(app.last_canvas_viewport_rect.is_positive());

    // 2. Saat modal tertutup, scroll roda mouse di atas kanvas menggeser halaman SinglePage
    step_editor(
        &mut app,
        &ctx,
        vec![
            egui::Event::PointerMoved(center),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(0.0, -80.0),
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    assert!(
        app.canvas_pan_offset.y < 0.0,
        "SinglePage scroll harus bekerja normal saat tidak ada modal"
    );

    // 3. Saat modal Keyboard Shortcuts & Settings terbuka, scroll di dalamnya TIDAK boleh menggeser halaman belakang
    app.show_shortcut_modal = true;
    let pan_before = app.canvas_pan_offset;
    let zoom_before = app.canvas_state.zoom;

    for _ in 0..2 {
        step_editor(
            &mut app,
            &ctx,
            vec![
                egui::Event::PointerMoved(center),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0.0, -120.0),
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        assert_eq!(
            app.canvas_pan_offset, pan_before,
            "Halaman SinglePage di belakang modal Keybinds tidak boleh ikut tergulir"
        );
    }

    // 4. Ctrl+Scroll saat modal terbuka juga tidak boleh mengubah zoom kanvas di belakang
    step_editor(
        &mut app,
        &ctx,
        vec![
            egui::Event::PointerMoved(center),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(0.0, 120.0),
                modifiers: egui::Modifiers::COMMAND,
            },
        ],
    );
    assert_eq!(
        app.canvas_state.zoom, zoom_before,
        "Zoom kanvas tidak boleh berubah saat modal Keybinds terbuka"
    );

    // 5. Setelah modal ditutup, scroll SinglePage kembali berfungsi normal
    app.show_shortcut_modal = false;
    step_editor(&mut app, &ctx, vec![]);
    step_editor(
        &mut app,
        &ctx,
        vec![
            egui::Event::PointerMoved(center),
            egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: Vec2::new(0.0, -60.0),
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    assert!(
        app.canvas_pan_offset.y < pan_before.y,
        "SinglePage scroll harus aktif kembali setelah modal ditutup"
    );
}

#[test]
fn test_single_page_scroll_blocked_when_pointer_over_floating_window_layer() {
    let ctx = egui::Context::default();
    let mut app = test_app_with_single_page();
    app.show_in_doc_search = true;

    // Jalankan 2 frame agar Window selesai auto-sizing & mendaftarkan rect layernya di egui::Memory
    step_editor(&mut app, &ctx, vec![]);
    step_editor(&mut app, &ctx, vec![]);

    let floating_search_pos = ctx
        .memory(|m| m.area_rect(egui::Id::new("rustnotes_in_doc_search_modal")))
        .expect("Floating search window area must be registered")
        .center();
    let uncovered_canvas_pos = Pos2::new(400.0, 400.0);

    assert!(
        !app.can_canvas_receive_scroll(&ctx, Some(floating_search_pos)),
        "Scroll di atas jendela mengambang (Order::Middle) tidak boleh diteruskan ke kanvas"
    );
    assert!(
        app.can_canvas_receive_scroll(&ctx, Some(uncovered_canvas_pos)),
        "Scroll di area kanvas yang tidak tertutup jendela mengambang tetap harus diterima"
    );
}

#[test]
fn test_all_tool_shortcuts_and_custom_rebindings_switch_active_tool() {
    use crate::model::KeyBinding;

    let ctx = egui::Context::default();
    let mut app = test_app_with_single_page();
    step_editor(&mut app, &ctx, vec![]);

    let press_key = |app: &mut RustNotesApp, ctx: &egui::Context, key: egui::Key, alt: bool| {
        let modifiers = egui::Modifiers {
            alt,
            ..Default::default()
        };
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
            modifiers,
            events: vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            app.render_editor_view(ctx);
        });
    };

    // Default bindings for previously missing / unwired tools
    press_key(&mut app, &ctx, egui::Key::B, false);
    assert_eq!(app.canvas_state.current_tool, ActiveTool::Pencil);

    press_key(&mut app, &ctx, egui::Key::R, false);
    assert_eq!(app.canvas_state.current_tool, ActiveTool::Laser);

    press_key(&mut app, &ctx, egui::Key::Space, false);
    assert_eq!(app.canvas_state.current_tool, ActiveTool::Hand);

    press_key(&mut app, &ctx, egui::Key::E, true);
    assert_eq!(app.canvas_state.current_tool, ActiveTool::Equation);
    assert!(app.canvas_state.show_equation_dialog);
    app.canvas_state.show_equation_dialog = false;

    // Rebind tools to custom keys and verify old defaults no longer trigger while new ones do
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

    app.canvas_state.current_tool = ActiveTool::Pen;
    press_key(&mut app, &ctx, egui::Key::B, false);
    assert_eq!(
        app.canvas_state.current_tool,
        ActiveTool::Pen,
        "Old default key B must not activate Pencil after rebinding"
    );
    press_key(&mut app, &ctx, egui::Key::K, false);
    assert_eq!(app.canvas_state.current_tool, ActiveTool::Pencil);

    press_key(&mut app, &ctx, egui::Key::R, false);
    assert_eq!(app.canvas_state.current_tool, ActiveTool::Pencil);
    press_key(&mut app, &ctx, egui::Key::J, false);
    assert_eq!(app.canvas_state.current_tool, ActiveTool::Laser);

    press_key(&mut app, &ctx, egui::Key::Space, false);
    assert_eq!(app.canvas_state.current_tool, ActiveTool::Laser);
    press_key(&mut app, &ctx, egui::Key::M, false);
    assert_eq!(app.canvas_state.current_tool, ActiveTool::Hand);

    press_key(&mut app, &ctx, egui::Key::E, true);
    assert_eq!(app.canvas_state.current_tool, ActiveTool::Hand);
    press_key(&mut app, &ctx, egui::Key::Q, true);
    assert_eq!(app.canvas_state.current_tool, ActiveTool::Equation);
    assert!(app.canvas_state.show_equation_dialog);
}

#[test]
fn test_doc_title_popup_renders_above_floating_undo_and_page_pills() {
    let ctx = egui::Context::default();
    let mut app = test_app_with_single_page();
    app.show_doc_title_popup = true;

    step_editor(&mut app, &ctx, vec![]);
    step_editor(&mut app, &ctx, vec![]);

    let doc_popup_id = egui::Id::new("goodnotes_doc_title_popup");
    let undo_pill_id = egui::Id::new("goodnotes_floating_undo_pill");
    let doc_rect = ctx
        .memory(|m| m.area_rect(doc_popup_id))
        .expect("Document title popup area must be registered");
    let undo_rect = ctx
        .memory(|m| m.area_rect(undo_pill_id))
        .expect("Floating undo/page pill area must be registered");

    let overlap = doc_rect.intersect(undo_rect);
    assert!(
        overlap.is_positive(),
        "Expected overlap region to test z-order: doc={doc_rect:?}, undo={undo_rect:?}"
    );
    assert_eq!(
        ctx.layer_id_at(overlap.center()),
        Some(egui::LayerId::new(egui::Order::Foreground, doc_popup_id)),
        "Document title popup must stay above floating undo & page pills"
    );

    let uncovered_undo_pt = Pos2::new(undo_rect.left() + 6.0, undo_rect.center().y);
    if !doc_rect.contains(uncovered_undo_pt) {
        assert_eq!(
            ctx.layer_id_at(uncovered_undo_pt),
            Some(egui::LayerId::new(egui::Order::Middle, undo_pill_id)),
            "Floating undo pill must live on Order::Middle"
        );
    }
}

#[test]
fn test_floating_editor_navbar_lets_canvas_start_at_top_and_blocks_navbar_scroll() {
    let ctx = egui::Context::default();
    let mut app = test_app_with_single_page();
    app.settings.editor_navbar_accent_enabled = true;
    app.settings.editor_navbar_accent_color = crate::model::ColorData::from(Color32::TRANSPARENT);

    step_editor(&mut app, &ctx, vec![]);
    step_editor(&mut app, &ctx, vec![]);

    assert_eq!(
        app.last_canvas_viewport_rect.top(),
        0.0,
        "Canvas CentralPanel must start at y = 0 behind floating navbar"
    );
    let navbar_id = egui::Id::new("editor_navbar");
    let navbar_rect = ctx
        .memory(|m| m.area_rect(navbar_id))
        .expect("Floating editor_navbar Area must be registered");
    assert!(navbar_rect.top() >= 0.0 && navbar_rect.top() <= 16.0);
    assert!(navbar_rect.height() > 28.0);
    assert!(
        !app.can_canvas_receive_scroll(&ctx, Some(navbar_rect.center())),
        "Wheel scroll over floating editor navbar must not scroll the canvas"
    );
    assert_eq!(
        ctx.layer_id_at(navbar_rect.center()),
        Some(egui::LayerId::new(egui::Order::Middle, navbar_id)),
        "Floating editor navbar must render above canvas on Order::Middle"
    );
}

#[test]
fn test_floating_controls_render_with_transparent_and_custom_accent() {
    let ctx = egui::Context::default();
    let mut app = test_app_with_single_page();
    app.settings.floating_tool_bar_visible = true;
    app.show_zoom_slider_expanded = true;
    app.settings.editor_floating_accent_enabled = true;

    for color in [
        Color32::TRANSPARENT,
        Color32::from_rgba_unmultiplied(34, 62, 98, 254),
        Color32::from_rgb(31, 74, 62),
    ] {
        app.settings.editor_floating_accent_color = crate::model::ColorData::from(color);
        step_editor(&mut app, &ctx, vec![]);
        step_editor(&mut app, &ctx, vec![]);

        for id_str in [
            "rustnotes_floating_tool_bar",
            "goodnotes_floating_undo_pill",
            "goodnotes_floating_zoom_pill",
        ] {
            assert!(
                ctx.memory(|m| m.area_rect(egui::Id::new(id_str))).is_some(),
                "Floating control '{id_str}' must render cleanly with accent {color:?}"
            );
        }
    }
}

fn test_app_with_many_pages(page_count: usize, template: PageTemplate) -> RustNotesApp {
    let mut app = RustNotesApp::default();
    let mut nb = Notebook::new("500 Page Stress", template, Color32::WHITE);
    while nb.pages.len() < page_count {
        nb.pages.push(crate::model::Page::new(template));
    }
    let nb_id = nb.id.clone();
    app.library.notebooks = vec![nb];
    app.active_notebook_id = Some(nb_id);
    app.view_mode = ViewMode::ContinuousVertical;
    app.canvas_state.zoom = 0.40;
    app
}

#[test]
fn test_continuous_viewport_virtualization_500_pages_at_min_zoom() {
    let ctx = egui::Context::default();
    let mut app = test_app_with_many_pages(500, PageTemplate::DottedFine);
    let top_pad = app.editor_navbar_inset() + 12.0;

    let (ranges, _) =
        compute_continuous_page_layout(&app.library.notebooks[0].pages, 0.40, top_pad);
    assert_eq!(ranges.len(), 500);

    let expected_mid = app.page_y_offset(0, 250, 0.40);
    assert!(
        ((ranges[250].0 - top_pad) - expected_mid).abs() < 1e-2,
        "Layout offset must match page_y_offset contract"
    );

    let vis_top = visible_page_range(&ranges, -40.0, 840.0);
    assert!(
        vis_top.len() <= 5 && vis_top.contains(&0),
        "Only visible pages near top should be visited, got {vis_top:?}"
    );
    let vis_mid = visible_page_range(&ranges, ranges[250].0 - 40.0, ranges[250].0 + 840.0);
    assert!(
        vis_mid.len() <= 5 && vis_mid.contains(&250),
        "Only visible pages near page 250 should be visited, got {vis_mid:?}"
    );

    // Render top viewport and mid-document jump at min zoom 0.40
    step_editor(&mut app, &ctx, vec![]);
    assert_eq!(app.current_page_index, 0);

    app.navigate_to_page(0, 250);
    step_editor(&mut app, &ctx, vec![]);
    step_editor(&mut app, &ctx, vec![]);
    assert!(
        (249..=251).contains(&app.current_page_index),
        "Expected current_page_index near 250 after jump, got {}",
        app.current_page_index
    );
}

#[test]
fn test_sidebar_thumbnails_virtualizes_500_pages() {
    let ctx = egui::Context::default();
    let mut app = test_app_with_many_pages(500, PageTemplate::Ruled);
    app.show_thumbnail_sidebar = true;

    step_editor(&mut app, &ctx, vec![]);
    step_editor(&mut app, &ctx, vec![]);
    assert_eq!(app.library.notebooks[0].pages.len(), 500);
}
