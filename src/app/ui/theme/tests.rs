use super::palette::composite_over;
use super::*;
use crate::model::ThemeMode;
use eframe::egui::{Color32, Stroke};

fn rgb_contrast_distance(a: Color32, b: Color32) -> i32 {
    (a.r() as i32 - b.r() as i32).abs()
        + (a.g() as i32 - b.g() as i32).abs()
        + (a.b() as i32 - b.b() as i32).abs()
}

#[test]
fn test_ui_palette_dark_and_light_contrast_polarity() {
    let dark = UiPalette::dark();
    let light = UiPalette::light();

    assert!(dark.is_dark);
    assert!(!light.is_dark);
    // Dark theme has light primary text over dark panel; Light theme has dark primary text over light panel
    assert!(dark.text_primary.r() > dark.bg_panel.r() + 150);
    assert!(light.bg_panel.r() > light.text_primary.r() + 150);
    assert!(light.bg_card.r() > light.text_secondary.r() + 120);
    assert!(light.btn_neutral_bg.r() > light.btn_neutral_text.r() + 140);
    // Bookmark ribbon maintains clear chromatic/luminance separation on cards and elevated panels
    assert!(rgb_contrast_distance(dark.ribbon, dark.bg_card) > 150);
    assert!(rgb_contrast_distance(dark.ribbon, dark.bg_elevated) > 150);
    assert!(rgb_contrast_distance(light.ribbon, light.bg_card) > 150);
    assert!(rgb_contrast_distance(light.ribbon, light.bg_elevated) > 150);
}

#[test]
fn test_editor_navbar_palette_adapts_contrast_and_respects_toggle() {
    let dark_base = UiPalette::dark();
    let light_base = UiPalette::light();
    let classic_navy = Color32::from_rgb(34, 62, 98);

    // Saat aksen dimatikan, palet navbar harus mengikuti tema dasar (Dark / Light)
    let dark_off = UiPalette::for_editor_navbar(&dark_base, false, classic_navy);
    assert_eq!(dark_off.bg_elevated, dark_base.bg_elevated);
    assert_eq!(dark_off.text_primary, dark_base.text_primary);

    let light_off = UiPalette::for_editor_navbar(&light_base, false, classic_navy);
    assert_eq!(light_off.bg_elevated, light_base.bg_elevated);
    assert_eq!(light_off.text_primary, light_base.text_primary);

    // Saat aksen Navy aktif pada tema Dark maupun Light, permukaan Navy memakai teks terang berkontras tinggi
    for base in [&dark_base, &light_base] {
        let navy_nav = UiPalette::for_editor_navbar(base, true, classic_navy);
        assert_eq!(navy_nav.bg_elevated, classic_navy);
        assert!(navy_nav.is_dark);
        assert!(rgb_contrast_distance(navy_nav.text_primary, navy_nav.bg_elevated) > 400);
        assert!(rgb_contrast_distance(navy_nav.ribbon, navy_nav.bg_elevated) > 200);
    }

    // Saat warna aksen kustom terang dipilih, teks otomatis menjadi gelap berkontras tinggi
    let warm_sand = Color32::from_rgb(244, 237, 225);
    let light_accent = UiPalette::for_editor_navbar(&dark_base, true, warm_sand);
    assert_eq!(light_accent.bg_elevated, warm_sand);
    assert!(!light_accent.is_dark);
    assert!(rgb_contrast_distance(light_accent.text_primary, light_accent.bg_elevated) > 450);

    // Alpha & mode Additive dipertahankan utuh sambil menjaga kontras teks terhadap warna efektif
    let translucent = Color32::from_rgba_unmultiplied(34, 62, 98, 128);
    let translucent_nav = UiPalette::for_editor_navbar(&dark_base, true, translucent);
    assert_eq!(translucent_nav.bg_elevated, translucent);
    assert!(translucent_nav.is_dark);

    let transparent_light = UiPalette::for_editor_navbar(&light_base, true, Color32::TRANSPARENT);
    assert_eq!(transparent_light.bg_elevated, Color32::TRANSPARENT);
    assert!(!transparent_light.is_dark);
    assert!(transparent_light.text_primary.r() < 40);

    let transparent_dark = UiPalette::for_editor_navbar(&dark_base, true, Color32::TRANSPARENT);
    assert_eq!(transparent_dark.bg_elevated, Color32::TRANSPARENT);
    assert!(transparent_dark.is_dark);
    assert!(transparent_dark.text_primary.r() > 220);
    assert!(transparent_dark.is_low_alpha_surface());
    assert!(transparent_light.is_low_alpha_surface());
    // Pada A = 0 (invisible), tombol memperoleh frosted contrast chip agar tetap jelas di atas kertas putih maupun meja gelap
    assert!(transparent_dark.btn_neutral_bg.a() >= 150);
    assert!(transparent_light.btn_neutral_bg.a() >= 150);
    let dark_chip_on_paper = composite_over(Color32::WHITE, transparent_dark.btn_neutral_bg);
    let dark_chip_on_desk =
        composite_over(dark_base.bg_canvas_desk, transparent_dark.btn_neutral_bg);
    assert!(rgb_contrast_distance(transparent_dark.text_secondary, dark_chip_on_paper) > 350);
    assert!(rgb_contrast_distance(transparent_dark.text_secondary, dark_chip_on_desk) > 350);
    assert_eq!(
        dark_base.floating_shadow_scaled(Color32::from_rgba_unmultiplied(0, 0, 0, 0)),
        egui::Shadow::NONE
    );

    // Kontinuitas A = 255 vs A = 254 (mencegah tombol menjadi pucat terang akibat gamma unmultiplied)
    let navy_255 = UiPalette::for_editor_navbar(&dark_base, true, Color32::from_rgb(34, 62, 98));
    let navy_254 = UiPalette::for_editor_navbar(
        &dark_base,
        true,
        Color32::from_rgba_unmultiplied(34, 62, 98, 254),
    );
    let eff_254 = composite_over(dark_base.bg_canvas_desk, navy_254.bg_elevated);
    let btn_254 = composite_over(eff_254, navy_254.btn_neutral_bg);
    let act_254 = composite_over(eff_254, navy_254.accent_soft_bg);
    assert!(rgb_contrast_distance(navy_255.btn_neutral_bg, btn_254) <= 6);
    assert!(rgb_contrast_distance(navy_255.accent_soft_bg, act_254) <= 6);

    let additive = Color32::from_rgba_premultiplied(40, 80, 140, 0);
    let additive_nav = UiPalette::for_editor_navbar(&dark_base, true, additive);
    assert_eq!(additive_nav.bg_elevated, additive);
    assert!(additive_nav.bg_elevated.is_additive());
    assert!(!additive_nav.is_low_alpha_surface());
}

#[test]
fn test_borderless_chrome_visuals_and_opaque_divider_tokens() {
    let dark = UiPalette::dark();
    let light = UiPalette::light();
    let navy_nav = UiPalette::for_editor_navbar(&dark, true, Color32::from_rgb(34, 62, 98));
    for pal in [&dark, &light, &navy_nav] {
        assert_eq!(pal.border_subtle.a(), 255);
        assert_eq!(pal.border_strong.a(), 255);
    }

    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            setup_rustnotes_theme(ctx, mode);
        });
        let s = ctx.style();
        assert_eq!(s.visuals.window_stroke, Stroke::NONE);
        assert_eq!(s.visuals.widgets.inactive.bg_stroke, Stroke::NONE);
        assert_eq!(s.visuals.widgets.hovered.bg_stroke, Stroke::NONE);
        assert_eq!(s.visuals.widgets.active.bg_stroke, Stroke::NONE);
    }
}
