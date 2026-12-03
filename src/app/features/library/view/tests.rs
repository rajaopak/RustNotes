use super::*;
use crate::model::{AppLanguage, PageTemplate, ThemeMode};
use eframe::egui::{Pos2, Rect};

#[test]
fn test_library_view_renders_cleanly_in_light_and_dark_themes_and_both_languages() {
    for theme in [ThemeMode::Light, ThemeMode::Dark] {
        for lang in [AppLanguage::Indonesian, AppLanguage::English] {
            for style in [LibraryViewStyle::Grid, LibraryViewStyle::List] {
                let mut app = RustNotesApp::default();
                app.settings.theme_mode = theme;
                app.settings.language = lang;
                app.library_view_style = style;
                app.library.notebooks.push(Notebook::new(
                    "Very Long Notebook Title For Responsive Check",
                    PageTemplate::Ruled,
                    Color32::from_rgb(49, 85, 119),
                ));

                let ctx = egui::Context::default();
                // Uji di ukuran jendela sempit (520x480) dan lebar (1360x820)
                for size in [Vec2::new(520.0, 480.0), Vec2::new(1360.0, 820.0)] {
                    let raw = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                        ..Default::default()
                    };
                    let _ = ctx.run(raw, |ctx| {
                        crate::app::setup_rustnotes_theme(ctx, theme);
                        app.render_library_view(ctx);
                    });
                }
            }
        }
    }
}

#[test]
fn test_library_drag_move_notebooks_and_folder_cycle_guard() {
    let mut app = RustNotesApp::default();
    let mut f1 = crate::model::Folder::new("Kuliah", None);
    f1.id = "f1".to_string();
    let mut f2 = crate::model::Folder::new("Kalkulus", Some("f1".to_string()));
    f2.id = "f2".to_string();
    app.library.folders = vec![f1, f2];

    let mut nb = Notebook::new("Catatan 1", PageTemplate::Blank, Color32::WHITE);
    nb.id = "nb1".to_string();
    app.library.notebooks.push(nb);

    // Move notebook into subfolder
    assert_eq!(
        app.move_notebooks_to_folder(&["nb1".to_string()], Some("f2")),
        1
    );
    assert_eq!(app.library.notebooks[0].folder_id.as_deref(), Some("f2"));

    // Moving folder into its own descendant must be blocked
    assert!(!app.move_folder_to_parent("f1", Some("f2")));
    assert_eq!(app.library.folders[0].parent_id, None);
}

#[test]
fn test_new_notebook_modal_omits_cover_preview_and_cover_color() {
    for lang in [AppLanguage::English, AppLanguage::Indonesian] {
        let mut app = RustNotesApp::default();
        app.settings.language = lang;
        app.show_new_notebook_modal = true;

        let ctx = egui::Context::default();
        let make_input = || egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
            ..Default::default()
        };
        // Step 2 frames so auto-sized anchored egui::Window becomes visible on frame 2
        let _ = ctx.run(make_input(), |ctx| {
            crate::app::setup_rustnotes_theme(ctx, ThemeMode::Dark);
            app.render_library_view(ctx);
        });
        let out = ctx.run(make_input(), |ctx| {
            crate::app::setup_rustnotes_theme(ctx, ThemeMode::Dark);
            app.render_library_view(ctx);
        });

        let mut texts = Vec::new();
        for clipped in &out.shapes {
            if let egui::Shape::Text(t) = &clipped.shape {
                texts.push(t.galley.text().to_string());
            }
        }
        assert!(
            !texts.iter().any(|t| matches!(
                t.as_str(),
                "Cover preview" | "Pratinjau sampul" | "Cover color" | "Warna sampul"
            )),
            "New notebook modal must not render cover preview or cover color labels: {texts:?}"
        );
        assert!(
            texts
                .iter()
                .any(|t| matches!(t.as_str(), "Paper size" | "Ukuran kertas")),
            "New notebook modal must still render Paper size label"
        );
        assert!(
            texts
                .iter()
                .any(|t| matches!(t.as_str(), "Paper template" | "Template kertas")),
            "New notebook modal must still render Paper template label"
        );
    }
}
