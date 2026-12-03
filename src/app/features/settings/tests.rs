use super::*;
use crate::app::types::ToastKind;
use crate::model::{AppLanguage, AppSettings, ColorData, KeyBinding, ShortcutAction, ThemeMode};
use crate::storage::{load_settings_from_dir, save_settings_to_dir};
use eframe::egui::{Color32, Pos2, Rect, Vec2};

#[test]
fn test_reset_inking_settings_resets_all_fields_to_default_and_clears_mesh_cache() {
    let mut app = RustNotesApp::default();
    let defaults = AppSettings::default();

    // Ubah seluruh pengaturan inking menjauh dari default
    app.settings.pressure_sensitivity_enabled = !defaults.pressure_sensitivity_enabled;
    app.settings.pressure_min = 0.45;
    app.settings.pressure_multiplier = 1.85;
    app.settings.palm_rejection = !defaults.palm_rejection;
    app.settings.highlighter_opacity = 0.65;
    app.settings.highlighter_pressure_enabled = !defaults.highlighter_pressure_enabled;
    app.canvas_state.pressure_sensitivity_enabled = app.settings.pressure_sensitivity_enabled;
    app.canvas_state.pressure_min = 0.45;
    app.canvas_state.pressure_multiplier = 1.85;
    app.canvas_state.palm_rejection_enabled = app.settings.palm_rejection;
    app.canvas_state.highlighter_opacity = 0.65;
    app.canvas_state.highlighter_pressure_enabled = app.settings.highlighter_pressure_enabled;
    app.canvas_state
        .mesh_cache
        .insert(("stroke-1".to_string(), 100), egui::Mesh::default());

    // Ubah pengaturan non-inking untuk memastikan nilainya tetap terjaga
    app.settings.theme_mode = ThemeMode::Light;
    app.settings.pen_widths = vec![1.5, 9.0];
    app.settings.color_swatches = vec![ColorData::from(Color32::from_rgb(12, 34, 56))];
    app.settings.zoom_window_scale = 3.0;
    app.settings.language = AppLanguage::English;
    app.settings.auto_shape_enabled = false;
    app.settings.editor_navbar_accent_enabled = false;
    let custom_navbar_color = ColorData::from(Color32::from_rgb(31, 74, 62));
    app.settings.editor_navbar_accent_color = custom_navbar_color.clone();
    let custom_binding = KeyBinding {
        key: "K".to_string(),
        ctrl: true,
        alt: false,
        shift: true,
    };
    app.settings
        .shortcuts
        .set(ShortcutAction::ToolPen, custom_binding.clone());
    let expected_pen_widths = app.settings.pen_widths.clone();
    let expected_swatches = app.settings.color_swatches.clone();

    app.reset_inking_settings_to_defaults();

    assert_eq!(
        app.settings.pressure_sensitivity_enabled,
        defaults.pressure_sensitivity_enabled
    );
    assert_eq!(app.settings.pressure_min, defaults.pressure_min);
    assert_eq!(
        app.settings.pressure_multiplier,
        defaults.pressure_multiplier
    );
    assert_eq!(app.settings.palm_rejection, defaults.palm_rejection);
    assert_eq!(
        app.settings.highlighter_opacity,
        defaults.highlighter_opacity
    );
    assert_eq!(
        app.settings.highlighter_pressure_enabled,
        defaults.highlighter_pressure_enabled
    );

    assert_eq!(
        app.canvas_state.pressure_sensitivity_enabled,
        defaults.pressure_sensitivity_enabled
    );
    assert_eq!(app.canvas_state.pressure_min, defaults.pressure_min);
    assert_eq!(
        app.canvas_state.pressure_multiplier,
        defaults.pressure_multiplier
    );
    assert_eq!(
        app.canvas_state.palm_rejection_enabled,
        defaults.palm_rejection
    );
    assert_eq!(
        app.canvas_state.highlighter_opacity,
        defaults.highlighter_opacity
    );
    assert_eq!(
        app.canvas_state.highlighter_pressure_enabled,
        defaults.highlighter_pressure_enabled
    );
    assert!(app.canvas_state.mesh_cache.is_empty());

    // Non-inking settings harus tetap dipertahankan
    assert_eq!(app.settings.theme_mode, ThemeMode::Light);
    assert_eq!(app.settings.pen_widths, expected_pen_widths);
    assert_eq!(app.settings.color_swatches, expected_swatches);
    assert_eq!(app.settings.zoom_window_scale, 3.0);
    assert_eq!(app.settings.language, AppLanguage::English);
    assert!(!app.settings.auto_shape_enabled);
    assert!(!app.settings.editor_navbar_accent_enabled);
    assert_eq!(app.settings.editor_navbar_accent_color, custom_navbar_color);
    assert_eq!(
        app.settings.shortcuts.get(ShortcutAction::ToolPen),
        custom_binding
    );
}

#[test]
fn test_reset_inking_settings_persists_defaults_cleanly_to_dir() {
    let dir = tempfile::tempdir().expect("temp dir");
    let defaults = AppSettings::default();
    let mut app = RustNotesApp::default();

    app.settings.pressure_min = 0.4;
    app.settings.palm_rejection = false;
    app.settings.highlighter_opacity = 0.6;
    app.settings.highlighter_pressure_enabled = true;
    app.settings.theme_mode = ThemeMode::Light;

    app.reset_inking_settings_to_defaults();
    save_settings_to_dir(dir.path(), &app.settings).expect("save reset settings");

    let reloaded = load_settings_from_dir(dir.path());
    assert_eq!(reloaded.pressure_min, defaults.pressure_min);
    assert_eq!(reloaded.pressure_multiplier, defaults.pressure_multiplier);
    assert_eq!(reloaded.palm_rejection, defaults.palm_rejection);
    assert_eq!(reloaded.highlighter_opacity, defaults.highlighter_opacity);
    assert_eq!(
        reloaded.highlighter_pressure_enabled,
        defaults.highlighter_pressure_enabled
    );
    assert_eq!(reloaded.theme_mode, ThemeMode::Light);
}

#[test]
fn test_persist_settings_success_and_failure_preserves_prior_file_and_reports_toast() {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut app = RustNotesApp::default();
    app.settings.theme_mode = ThemeMode::Light;
    assert!(app.persist_settings_to_dir(dir.path()));
    assert!(app.toast_message.is_none());

    let reloaded = load_settings_from_dir(dir.path());
    assert_eq!(reloaded.theme_mode, ThemeMode::Light);

    // Gunakan file biasa sebagai base_dir agar save gagal di semua platform/izin
    let blocker_file = dir.path().join("not_a_directory");
    std::fs::write(&blocker_file, b"occupied").expect("create regular file blocker");
    app.settings.theme_mode = ThemeMode::Dark;
    assert!(!app.persist_settings_to_dir(&blocker_file));

    assert!(app.toast_message.is_some());
    assert_eq!(app.toast_kind, ToastKind::Error);

    // File settings.json lama pada dir yang valid harus tetap utuh
    assert_eq!(
        load_settings_from_dir(dir.path()).theme_mode,
        ThemeMode::Light
    );
}

#[test]
fn test_shortcut_save_and_reset_all_failure_preserve_modal_and_suppress_success_toast() {
    let dir = tempfile::tempdir().expect("temp dir");
    let blocker_file = dir.path().join("not_a_directory");
    std::fs::write(&blocker_file, b"occupied").expect("create regular file blocker");

    let custom_binding = KeyBinding {
        key: "J".to_string(),
        ctrl: true,
        alt: false,
        shift: false,
    };
    let mut app = RustNotesApp {
        show_shortcut_modal: true,
        rebinding_shortcut: Some(ShortcutAction::ToolPen),
        ..Default::default()
    };
    app.settings
        .shortcuts
        .set(ShortcutAction::ToolPen, custom_binding);

    // Kegagalan simpan tidak boleh menutup modal atau menampilkan toast sukses palsu
    assert!(!app.save_shortcut_settings_to_dir(&blocker_file));
    assert!(app.show_shortcut_modal);
    assert!(app.toast_message.is_some());
    assert_eq!(app.toast_kind, ToastKind::Error);

    // Kegagalan reset-all tidak boleh menampilkan toast sukses palsu
    app.toast_message = None;
    assert!(!app.reset_all_shortcuts_to_dir(&blocker_file));
    assert!(app.rebinding_shortcut.is_none());
    assert!(app.toast_message.is_some());
    assert_eq!(app.toast_kind, ToastKind::Error);

    // Penyimpanan ke direktori yang valid harus berhasil, menutup modal, dan memberi toast sukses
    assert!(app.save_shortcut_settings_to_dir(dir.path()));
    assert!(!app.show_shortcut_modal);
    assert!(app.toast_message.is_some());
    assert_eq!(app.toast_kind, ToastKind::Success);
}

#[test]
fn test_shortcut_modal_escape_closes_when_idle_or_cancels_rebind() {
    let esc_input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1024.0, 768.0),
        )),
        events: vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: Some(egui::Key::Escape),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        ..Default::default()
    };

    // 1. Saat sedang merekam pintasan baru, Esc hanya membatalkan capture dan modal tetap terbuka
    let ctx_rebind = egui::Context::default();
    let mut app_rebind = RustNotesApp {
        show_shortcut_modal: true,
        rebinding_shortcut: Some(ShortcutAction::ToolPen),
        ..Default::default()
    };
    let _ = ctx_rebind.run(esc_input.clone(), |ctx| {
        app_rebind.render_shortcut_modal(ctx);
    });
    assert!(app_rebind.rebinding_shortcut.is_none());
    assert!(app_rebind.show_shortcut_modal);

    // 2. Saat tidak sedang rebind, Esc menutup modal pengaturan
    let ctx_idle = egui::Context::default();
    let mut app_idle = RustNotesApp {
        show_shortcut_modal: true,
        rebinding_shortcut: None,
        ..Default::default()
    };
    let _ = ctx_idle.run(esc_input, |ctx| {
        app_idle.render_shortcut_modal(ctx);
    });
    assert!(!app_idle.show_shortcut_modal);
}

#[test]
fn test_appearance_tab_renders_and_persists_navbar_accent_settings() {
    let dir = tempfile::tempdir().expect("temp dir");
    let forest_green = ColorData {
        r: 31,
        g: 74,
        b: 62,
        a: 255,
    };
    let mut app = RustNotesApp {
        show_shortcut_modal: true,
        shortcut_modal_tab: ShortcutModalTab::Appearance,
        ..Default::default()
    };
    app.settings.editor_navbar_accent_enabled = true;
    app.settings.editor_navbar_accent_color = forest_green.clone();

    for (theme_mode, lang) in [
        (ThemeMode::Dark, AppLanguage::Indonesian),
        (ThemeMode::Light, AppLanguage::English),
    ] {
        app.settings.theme_mode = theme_mode;
        app.settings.language = lang;
        let ctx = egui::Context::default();
        let out = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1024.0, 768.0),
                )),
                ..Default::default()
            },
            |ctx| {
                app.render_shortcut_modal(ctx);
            },
        );
        assert!(
            !out.shapes.is_empty(),
            "Appearance tab should render cleanly in {theme_mode:?}/{lang:?}"
        );
    }

    assert!(app.persist_settings_to_dir(dir.path()));
    let reloaded = load_settings_from_dir(dir.path());
    assert!(reloaded.editor_navbar_accent_enabled);
    assert_eq!(reloaded.editor_navbar_accent_color, forest_green);

    app.settings.editor_navbar_accent_enabled = false;
    assert!(app.persist_settings_to_dir(dir.path()));
    let reloaded_off = load_settings_from_dir(dir.path());
    assert!(!reloaded_off.editor_navbar_accent_enabled);
    assert_eq!(reloaded_off.editor_navbar_accent_color, forest_green);

    // Warna transparan/translucent (A != 255) dan Additive (a == 0 dengan RGB > 0) tersimpan utuh
    // baik untuk navbar editor maupun aksen terpadu 4 kontrol mengambang.
    for special in [
        Color32::from_rgba_unmultiplied(34, 62, 98, 120),
        Color32::TRANSPARENT,
        Color32::from_rgba_premultiplied(40, 80, 140, 0),
    ] {
        app.settings.editor_navbar_accent_enabled = true;
        app.settings.editor_navbar_accent_color = special.into();
        app.settings.editor_floating_accent_enabled = true;
        app.settings.editor_floating_accent_color = special.into();
        assert!(app.persist_settings_to_dir(dir.path()));
        let reloaded_special = load_settings_from_dir(dir.path());
        assert_eq!(
            reloaded_special.editor_navbar_accent_color.to_color32(),
            special
        );
        assert!(reloaded_special.editor_floating_accent_enabled);
        assert_eq!(
            reloaded_special.editor_floating_accent_color.to_color32(),
            special
        );
    }
}

fn find_text_rect_in_shapes(shape: &egui::Shape, needle: &str) -> Option<Rect> {
    match shape {
        egui::Shape::Text(t) if t.galley.text() == needle => Some(t.visual_bounding_rect()),
        egui::Shape::Vec(children) => children
            .iter()
            .find_map(|c| find_text_rect_in_shapes(c, needle)),
        _ => None,
    }
}

fn find_largest_rounded_rect_in_shapes(shape: &egui::Shape) -> Option<Rect> {
    match shape {
        egui::Shape::Rect(r) if r.rect.width() >= 450.0 => Some(r.rect),
        egui::Shape::Vec(children) => children
            .iter()
            .filter_map(find_largest_rounded_rect_in_shapes)
            .max_by(|a, b| a.area().total_cmp(&b.area())),
        _ => None,
    }
}

#[test]
fn test_shortcut_keycap_click_starts_rebinding() {
    let ctx = egui::Context::default();
    let mut app = RustNotesApp {
        show_shortcut_modal: true,
        shortcut_modal_tab: ShortcutModalTab::Customize,
        ..Default::default()
    };
    let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1024.0, 768.0));
    let mut out = Default::default();
    for _ in 0..2 {
        out = ctx.run(
            egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ctx| {
                app.render_shortcut_modal(ctx);
            },
        );
    }
    let pen_key = app
        .settings
        .shortcuts
        .get(ShortcutAction::ToolPen)
        .display_string();
    let keycap_pos = out
        .shapes
        .iter()
        .find_map(|c| find_text_rect_in_shapes(&c.shape, &pen_key))
        .expect("ToolPen keycap must render")
        .center();

    for pressed in [true, false] {
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events: vec![
                    egui::Event::PointerMoved(keycap_pos),
                    egui::Event::PointerButton {
                        pos: keycap_pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
                ..Default::default()
            },
            |ctx| {
                app.render_shortcut_modal(ctx);
            },
        );
    }
    assert_eq!(app.rebinding_shortcut, Some(ShortcutAction::ToolPen));
}

#[test]
fn test_canvas_guide_tab_shrinks_without_excess_bottom_padding() {
    let ctx = egui::Context::default();
    let mut app = RustNotesApp {
        show_shortcut_modal: true,
        shortcut_modal_tab: ShortcutModalTab::Appearance,
        ..Default::default()
    };
    app.settings.language = AppLanguage::English;
    let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1024.0, 768.0));

    // Frame 1-2: render tab Appearance yang lebih tinggi
    let mut appearance_out = Default::default();
    for _ in 0..2 {
        appearance_out = ctx.run(
            egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ctx| {
                app.render_shortcut_modal(ctx);
            },
        );
    }
    let appearance_rect = appearance_out
        .shapes
        .iter()
        .filter_map(|c| find_largest_rounded_rect_in_shapes(&c.shape))
        .max_by(|a, b| a.area().total_cmp(&b.area()))
        .expect("Appearance modal rect");

    // Beralih ke Canvas Guide -> modal harus menyusut dan footer rapat
    app.shortcut_modal_tab = ShortcutModalTab::CheatSheet;
    let mut guide_out = Default::default();
    for _ in 0..2 {
        guide_out = ctx.run(
            egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ctx| {
                app.render_shortcut_modal(ctx);
            },
        );
    }
    let guide_rect = guide_out
        .shapes
        .iter()
        .filter_map(|c| find_largest_rounded_rect_in_shapes(&c.shape))
        .max_by(|a, b| a.area().total_cmp(&b.area()))
        .expect("Canvas Guide modal rect");
    let close_rect = guide_out
        .shapes
        .iter()
        .find_map(|c| find_text_rect_in_shapes(&c.shape, "Close (Esc)"))
        .expect("Close (Esc) button label in Canvas Guide");

    assert!(
        guide_rect.height() < appearance_rect.height(),
        "Canvas Guide height ({}) should shrink below tall Appearance height ({})",
        guide_rect.height(),
        appearance_rect.height()
    );
    let bottom_gap = guide_rect.bottom() - close_rect.bottom();
    assert!(
        bottom_gap <= 44.0,
        "Canvas Guide bottom gap too large: {bottom_gap} px (modal={guide_rect:?}, close={close_rect:?})"
    );
}
