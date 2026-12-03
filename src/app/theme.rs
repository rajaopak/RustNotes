use crate::model::{AppLanguage, FONT_FAMILY_UI_MEDIUM, ThemeMode};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Margin, RichText, Sense,
    Stroke, StrokeKind, TextStyle, Vec2, Visuals, epaint::Shadow,
};

// Skala spacing grid 4px (konsisten di seluruh UI RustNotes)
pub const SPACE_XS: f32 = 4.0;
pub const SPACE_SM: f32 = 8.0;
pub const SPACE_MD: f32 = 12.0;
pub const SPACE_LG: f32 = 16.0;
pub const SPACE_XL: f32 = 20.0;
pub const SPACE_2XL: f32 = 24.0;

// Tinggi baris, tombol, dan lebar panel standar
pub const ROW_COMPACT: f32 = 32.0;
pub const ROW_DEFAULT: f32 = 36.0;
pub const SIDEBAR_LIBRARY_WIDTH: f32 = 240.0;
pub const SIDEBAR_LIBRARY_COLLAPSED: f32 = 64.0;
pub const SIDEBAR_EDITOR_WIDTH: f32 = 224.0;

// Skala radius sudut & aturan nested radius (inner = outer - padding, min 4)
pub const RADIUS_SM: f32 = 4.0;
pub const RADIUS_MD: f32 = 8.0;
pub const RADIUS_LG: f32 = 12.0;
pub const RADIUS_XL: f32 = 14.0;

// Skala tipografi 5 tingkat
pub const TYPE_META: f32 = 12.0;
pub const TYPE_SECONDARY: f32 = 13.0;
pub const TYPE_BODY: f32 = 14.0;
pub const TYPE_HEADING: f32 = 18.0;
pub const TYPE_TITLE: f32 = 26.0;

pub fn resolve_theme_mode(ctx: &egui::Context, theme_mode: ThemeMode) -> ThemeMode {
    match theme_mode {
        ThemeMode::Dark => ThemeMode::Dark,
        ThemeMode::Light => ThemeMode::Light,
        ThemeMode::System => match ctx.system_theme() {
            Some(egui::Theme::Light) => ThemeMode::Light,
            _ => ThemeMode::Dark,
        },
    }
}

/// Palet warna antarmuka terpadu untuk Dark Theme (Neutral Graphite) & Light Theme (Warm Paper),
/// diturunkan dari identitas buku hardcover biru-indigo & pita pembatas ochre khas RustNotes.
#[derive(Clone, Copy, Debug)]
pub struct UiPalette {
    pub is_dark: bool,
    pub bg_panel: Color32,
    pub bg_sidebar: Color32,
    pub bg_canvas_desk: Color32,
    pub bg_card: Color32,
    pub bg_card_hover: Color32,
    pub bg_raised: Color32,
    pub bg_card_selected: Color32,
    pub bg_elevated: Color32,
    pub bg_input: Color32,
    pub border_subtle: Color32,
    pub border_strong: Color32,
    pub border_accent: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub text_on_accent: Color32,
    pub accent: Color32,
    pub accent_soft_bg: Color32,
    pub accent_text: Color32,
    pub primary_btn_bg: Color32,
    pub primary_btn_hover: Color32,
    pub text_on_primary_btn: Color32,
    pub btn_neutral_bg: Color32,
    pub btn_neutral_hover: Color32,
    pub btn_neutral_text: Color32,
    pub ribbon: Color32,
    pub ribbon_soft_bg: Color32,
    pub danger: Color32,
    pub danger_soft_bg: Color32,
    pub success: Color32,
    pub warning: Color32,
}

impl UiPalette {
    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::light(),
            ThemeMode::Dark | ThemeMode::System => Self::dark(),
        }
    }

    pub fn from_ctx(ctx: &egui::Context, theme_mode: ThemeMode) -> Self {
        Self::from_mode(resolve_theme_mode(ctx, theme_mode))
    }

    pub fn from_visuals(visuals: &Visuals) -> Self {
        if visuals.dark_mode {
            Self::dark()
        } else {
            Self::light()
        }
    }

    pub fn dark() -> Self {
        Self {
            is_dark: true,
            bg_panel: Color32::from_rgb(20, 20, 21), // #141415
            bg_sidebar: Color32::from_rgb(15, 15, 16), // #0F0F10
            bg_canvas_desk: Color32::from_rgb(16, 16, 18), // #101012
            bg_card: Color32::from_rgb(26, 26, 28),  // #1A1A1C
            bg_card_hover: Color32::from_rgb(35, 35, 38), // #232326
            bg_raised: Color32::from_rgb(35, 35, 38), // #232326
            bg_card_selected: Color32::from_rgb(29, 42, 63), // #1D2A3F
            bg_elevated: Color32::from_rgba_unmultiplied(26, 26, 29, 246),
            bg_input: Color32::from_rgb(17, 17, 19), // #111113
            border_subtle: Color32::from_rgb(36, 36, 40), // #242428 (opaque hairline, avoids gamma inflation)
            border_strong: Color32::from_rgb(54, 54, 60), // #36363C
            border_accent: Color32::from_rgb(75, 137, 220), // #4B89DC
            text_primary: Color32::from_rgb(237, 237, 237), // #EDEDED
            text_secondary: Color32::from_rgb(164, 164, 170), // #A4A4AA
            text_muted: Color32::from_rgb(133, 133, 139), // #85858B
            text_on_accent: Color32::WHITE,
            accent: Color32::from_rgb(59, 122, 209), // #3B7AD1
            accent_soft_bg: Color32::from_rgb(30, 46, 71), // #1E2E47
            accent_text: Color32::from_rgb(123, 176, 245), // #7BB0F5
            primary_btn_bg: Color32::from_rgb(237, 237, 237), // #EDEDED
            primary_btn_hover: Color32::WHITE,
            text_on_primary_btn: Color32::from_rgb(20, 20, 21), // #141415
            btn_neutral_bg: Color32::from_rgb(35, 35, 38),      // #232326
            btn_neutral_hover: Color32::from_rgb(46, 46, 51),   // #2E2E33
            btn_neutral_text: Color32::from_rgb(237, 237, 237), // #EDEDED
            ribbon: Color32::from_rgb(229, 182, 58),            // #E5B63A
            ribbon_soft_bg: Color32::from_rgba_unmultiplied(229, 182, 58, 28),
            danger: Color32::from_rgb(229, 72, 77), // #E5484D
            danger_soft_bg: Color32::from_rgb(184, 50, 55), // #B83237
            success: Color32::from_rgb(76, 195, 138), // #4CC38A
            warning: Color32::from_rgb(229, 169, 60), // #E5A93C
        }
    }

    pub fn light() -> Self {
        Self {
            is_dark: false,
            bg_panel: Color32::from_rgb(247, 245, 240), // #F7F5F0
            bg_sidebar: Color32::from_rgb(241, 239, 234), // #F1EFEA
            bg_canvas_desk: Color32::from_rgb(232, 228, 220), // #E8E4DC
            bg_card: Color32::from_rgb(253, 252, 250),  // #FDFCFA
            bg_card_hover: Color32::from_rgb(243, 240, 233), // #F3F0E9
            bg_raised: Color32::from_rgb(239, 236, 229), // #EFECE5
            bg_card_selected: Color32::from_rgb(228, 238, 249), // #E4EEF9
            bg_elevated: Color32::from_rgba_unmultiplied(253, 252, 250, 250),
            bg_input: Color32::WHITE,
            border_subtle: Color32::from_rgb(228, 224, 215), // #E4E0D7
            border_strong: Color32::from_rgb(206, 200, 190), // #CEC8BE
            border_accent: Color32::from_rgb(37, 84, 143),   // #25548F
            text_primary: Color32::from_rgb(28, 25, 23),     // #1C1917
            text_secondary: Color32::from_rgb(87, 83, 78),   // #57534E
            text_muted: Color32::from_rgb(115, 109, 102),    // #736D66
            text_on_accent: Color32::WHITE,
            accent: Color32::from_rgb(37, 84, 143), // #25548F
            accent_soft_bg: Color32::from_rgb(228, 238, 249), // #E4EEF9
            accent_text: Color32::from_rgb(29, 68, 117), // #1D4475
            primary_btn_bg: Color32::from_rgb(37, 84, 143), // #25548F
            primary_btn_hover: Color32::from_rgb(29, 68, 117), // #1D4475
            text_on_primary_btn: Color32::WHITE,
            btn_neutral_bg: Color32::from_rgb(239, 236, 229), // #EFECE5
            btn_neutral_hover: Color32::from_rgb(228, 224, 215), // #E4E0D7
            btn_neutral_text: Color32::from_rgb(28, 25, 23),  // #1C1917
            ribbon: Color32::from_rgb(154, 103, 0),           // #9A6700 (high contrast on light)
            ribbon_soft_bg: Color32::from_rgba_unmultiplied(180, 123, 9, 26),
            danger: Color32::from_rgb(220, 38, 38), // #DC2626
            danger_soft_bg: Color32::from_rgb(200, 35, 35), // #C82323
            success: Color32::from_rgb(22, 163, 74), // #16A34A
            warning: Color32::from_rgb(180, 83, 9), // #B45309
        }
    }

    pub fn theme_toggle_label(mode: ThemeMode, lang: AppLanguage) -> &'static str {
        mode.label_tr(lang)
    }

    pub fn floating_shadow(&self) -> Shadow {
        if self.is_dark {
            Shadow {
                offset: [0, 4],
                blur: 16,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(0, 0, 0, 110),
            }
        } else {
            Shadow {
                offset: [0, 4],
                blur: 14,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(28, 25, 23, 18),
            }
        }
    }

    /// Menghasilkan bayangan mengambang yang diskalakan oleh alpha permukaan.
    /// Jika `surface_color.a() == 0` (transparan/aditif), mengembalikan `Shadow::NONE`
    /// agar tidak meninggalkan bayangan kotak di balik bilah transparan.
    pub fn floating_shadow_scaled(&self, surface_color: Color32) -> Shadow {
        let a = surface_color.a();
        if a == 0 {
            return Shadow::NONE;
        }
        let mut s = self.floating_shadow();
        if a < 255 {
            let scaled_a = ((s.color.a() as f32) * (a as f32 / 255.0))
                .round()
                .clamp(0.0, 255.0) as u8;
            s.color =
                Color32::from_rgba_unmultiplied(s.color.r(), s.color.g(), s.color.b(), scaled_a);
        }
        s
    }

    pub fn card_shadow(&self) -> Shadow {
        if self.is_dark {
            Shadow {
                offset: [0, 2],
                blur: 8,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(0, 0, 0, 64),
            }
        } else {
            Shadow {
                offset: [0, 1],
                blur: 3,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(28, 25, 23, 12),
            }
        }
    }

    /// Bernilai `true` apabila permukaan bilah sangat transparan (`A < 90`, bukan aditif warna)
    /// sehingga tombol/chip memerlukan *frosted contrast backdrop* agar terbaca di atas kertas putih.
    pub fn is_low_alpha_surface(&self) -> bool {
        let is_true_additive =
            self.bg_elevated.is_additive() && self.bg_elevated != Color32::TRANSPARENT;
        !is_true_additive && self.bg_elevated.a() < 90
    }

    /// Menurunkan palet khusus bilah navbar editor (alias ke [`UiPalette::for_editor_surface`]).
    pub fn for_editor_navbar(base: &Self, accent_enabled: bool, accent_color: Color32) -> Self {
        Self::for_editor_surface(base, accent_enabled, accent_color)
    }

    /// Menurunkan palet khusus permukaan bilah/kontrol editor dengan kontras otomatis berdasarkan luminansi
    /// warna aksen, transisi alpha premultiplied kontinu (`A = 254` mulus dengan `A = 255`), serta
    /// *frosted contrast chips* ketika alpha sangat rendah (`A < 90` hingga `A = 0`).
    /// Saat `accent_enabled == false`, mengembalikan palet tema dasar (`base`).
    pub fn for_editor_surface(base: &Self, accent_enabled: bool, accent_color: Color32) -> Self {
        if !accent_enabled {
            return *base;
        }
        let effective_surface = composite_over(base.bg_canvas_desk, accent_color);
        let dark_surface = relative_luminance(effective_surface) < 0.38;
        let is_true_additive = accent_color.is_additive() && accent_color != Color32::TRANSPARENT;
        let is_translucent = !is_true_additive && accent_color.a() < 255;
        let alpha_ratio = if is_true_additive {
            1.0
        } else {
            accent_color.a() as f32 / 255.0
        };
        let frosted_t = if is_true_additive {
            0.0
        } else {
            ((0.35 - alpha_ratio) / 0.35).clamp(0.0, 1.0)
        };
        let mut p = *base;
        p.is_dark = dark_surface;
        p.bg_elevated = accent_color;
        if dark_surface {
            let base_neutral_bg = if is_translucent {
                srgb_white_tint(0.08)
            } else {
                blend_color(effective_surface, Color32::WHITE, 0.08)
            };
            let base_neutral_hover = if is_translucent {
                srgb_white_tint(0.18)
            } else {
                blend_color(effective_surface, Color32::WHITE, 0.18)
            };
            let base_accent_soft = if is_translucent {
                srgb_white_tint(0.24)
            } else {
                blend_color(effective_surface, Color32::WHITE, 0.24)
            };
            let frosted_bg = srgb_premul_rgba(18, 22, 30, 185);
            let frosted_hover = srgb_premul_rgba(32, 40, 54, 215);
            let frosted_active =
                srgb_premul_rgba(base.accent.r(), base.accent.g(), base.accent.b(), 230);

            p.text_primary = if frosted_t > 0.25 {
                Color32::WHITE
            } else {
                Color32::from_rgb(245, 247, 250)
            };
            p.text_secondary = if frosted_t > 0.25 {
                Color32::from_rgb(242, 245, 250)
            } else {
                blend_color(effective_surface, Color32::WHITE, 0.80)
            };
            p.text_muted = if frosted_t > 0.25 {
                Color32::from_rgb(176, 185, 198)
            } else {
                blend_color(effective_surface, Color32::WHITE, 0.62)
            };
            p.btn_neutral_bg = lerp_premul_color(base_neutral_bg, frosted_bg, frosted_t);
            p.btn_neutral_hover = lerp_premul_color(base_neutral_hover, frosted_hover, frosted_t);
            p.btn_neutral_text = p.text_primary;
            p.accent_soft_bg = lerp_premul_color(base_accent_soft, frosted_active, frosted_t);
            p.border_accent = blend_color(effective_surface, Color32::WHITE, 0.72);
            p.accent_text = Color32::WHITE;
            p.border_subtle = blend_color(effective_surface, Color32::WHITE, 0.12);
            p.border_strong = blend_color(effective_surface, Color32::WHITE, 0.24);
            p.ribbon = Color32::from_rgb(242, 198, 79);
            p.ribbon_soft_bg = if frosted_t > 0.25 {
                srgb_premul_rgba(32, 28, 16, 200)
            } else {
                Color32::from_rgba_unmultiplied(242, 198, 79, 44)
            };
        } else {
            let ink = Color32::from_rgb(20, 22, 27);
            let base_neutral_bg = if is_translucent {
                srgb_black_tint(0.06)
            } else {
                blend_color(effective_surface, Color32::BLACK, 0.06)
            };
            let base_neutral_hover = if is_translucent {
                srgb_black_tint(0.14)
            } else {
                blend_color(effective_surface, Color32::BLACK, 0.14)
            };
            let base_accent_soft = if is_translucent {
                srgb_black_tint(0.18)
            } else {
                blend_color(effective_surface, Color32::BLACK, 0.18)
            };
            let frosted_bg = srgb_premul_rgba(246, 248, 252, 215);
            let frosted_hover = srgb_premul_rgba(226, 232, 242, 235);
            let frosted_active =
                srgb_premul_rgba(base.accent.r(), base.accent.g(), base.accent.b(), 225);

            p.text_primary = ink;
            p.text_secondary = if frosted_t > 0.25 {
                Color32::from_rgb(32, 36, 44)
            } else {
                blend_color(effective_surface, ink, 0.76)
            };
            p.text_muted = if frosted_t > 0.25 {
                Color32::from_rgb(104, 112, 124)
            } else {
                blend_color(effective_surface, ink, 0.56)
            };
            p.btn_neutral_bg = lerp_premul_color(base_neutral_bg, frosted_bg, frosted_t);
            p.btn_neutral_hover = lerp_premul_color(base_neutral_hover, frosted_hover, frosted_t);
            p.btn_neutral_text = ink;
            p.accent_soft_bg = lerp_premul_color(base_accent_soft, frosted_active, frosted_t);
            p.border_accent = blend_color(effective_surface, Color32::BLACK, 0.58);
            p.accent_text = if frosted_t > 0.45 {
                Color32::WHITE
            } else {
                Color32::from_rgb(16, 18, 22)
            };
            p.border_subtle = blend_color(effective_surface, Color32::BLACK, 0.10);
            p.border_strong = blend_color(effective_surface, Color32::BLACK, 0.20);
            p.ribbon = Color32::from_rgb(154, 103, 0);
            p.ribbon_soft_bg = if frosted_t > 0.25 {
                srgb_premul_rgba(255, 248, 228, 225)
            } else {
                Color32::from_rgba_unmultiplied(154, 103, 0, 34)
            };
        }
        p
    }
}

fn srgb_white_tint(t: f32) -> Color32 {
    let v = (255.0 * t.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_premultiplied(v, v, v, v)
}

fn srgb_black_tint(t: f32) -> Color32 {
    let a = (255.0 * t.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_premultiplied(0, 0, 0, a)
}

fn srgb_premul_rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    let af = a as f32 / 255.0;
    Color32::from_rgba_premultiplied(
        (r as f32 * af).round().clamp(0.0, 255.0) as u8,
        (g as f32 * af).round().clamp(0.0, 255.0) as u8,
        (b as f32 * af).round().clamp(0.0, 255.0) as u8,
        a,
    )
}

fn lerp_premul_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 {
        ((1.0 - t) * x as f32 + t * y as f32)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color32::from_rgba_premultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

fn composite_over(bg: Color32, fg: Color32) -> Color32 {
    if fg.is_additive() {
        return Color32::from_rgb(
            bg.r().saturating_add(fg.r()),
            bg.g().saturating_add(fg.g()),
            bg.b().saturating_add(fg.b()),
        );
    }
    let inv_a = 1.0 - (fg.a() as f32 / 255.0);
    let mix = |fg_ch: u8, bg_ch: u8| -> u8 {
        (fg_ch as f32 + bg_ch as f32 * inv_a)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color32::from_rgb(
        mix(fg.r(), bg.r()),
        mix(fg.g(), bg.g()),
        mix(fg.b(), bg.b()),
    )
}

fn srgb_channel_to_linear(c: u8) -> f32 {
    let s = c as f32 / 255.0;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

fn relative_luminance(c: Color32) -> f32 {
    0.2126 * srgb_channel_to_linear(c.r())
        + 0.7152 * srgb_channel_to_linear(c.g())
        + 0.0722 * srgb_channel_to_linear(c.b())
}

fn blend_color(bg: Color32, fg: Color32, alpha: f32) -> Color32 {
    let t = alpha.clamp(0.0, 1.0);
    let mix = |a: u8, b: u8| -> u8 {
        ((1.0 - t) * a as f32 + t * b as f32)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color32::from_rgb(
        mix(bg.r(), fg.r()),
        mix(bg.g(), fg.g()),
        mix(bg.b(), fg.b()),
    )
}

pub fn setup_rustnotes_theme(ctx: &egui::Context, theme_mode: ThemeMode) {
    let resolved = resolve_theme_mode(ctx, theme_mode);
    let p = UiPalette::from_mode(resolved);
    let mut visuals = if p.is_dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = p.bg_panel;
    visuals.window_fill = p.bg_card;
    visuals.window_stroke = Stroke::NONE;
    visuals.window_corner_radius = CornerRadius::same(RADIUS_XL as u8);
    visuals.window_shadow = p.floating_shadow();
    visuals.menu_corner_radius = CornerRadius::same(RADIUS_LG as u8);
    visuals.popup_shadow = p.floating_shadow();
    visuals.extreme_bg_color = p.bg_input;
    visuals.faint_bg_color = p.bg_raised;

    let btn_radius = CornerRadius::same(RADIUS_MD as u8);
    visuals.widgets.noninteractive.bg_fill = p.bg_card;
    visuals.widgets.noninteractive.weak_bg_fill = p.bg_raised;
    visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.noninteractive.corner_radius = btn_radius;

    visuals.widgets.inactive.bg_fill = p.btn_neutral_bg;
    visuals.widgets.inactive.weak_bg_fill = p.btn_neutral_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.btn_neutral_text);
    visuals.widgets.inactive.corner_radius = btn_radius;

    visuals.widgets.hovered.bg_fill = p.btn_neutral_hover;
    visuals.widgets.hovered.weak_bg_fill = p.btn_neutral_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.hovered.corner_radius = btn_radius;

    visuals.widgets.active.bg_fill = p.accent_soft_bg;
    visuals.widgets.active.weak_bg_fill = p.accent_soft_bg;
    visuals.widgets.active.bg_stroke = Stroke::NONE;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.active.corner_radius = btn_radius;

    visuals.widgets.open.bg_fill = p.bg_raised;
    visuals.widgets.open.weak_bg_fill = p.bg_raised;
    visuals.widgets.open.bg_stroke = Stroke::NONE;
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.open.corner_radius = btn_radius;

    visuals.selection.bg_fill = p.accent_soft_bg;
    visuals.selection.stroke = Stroke::NONE;

    let heading_family = ui_medium_family(ctx);

    ctx.style_mut(|style| {
        style.visuals = visuals;
        style.spacing.item_spacing = Vec2::new(SPACE_SM, SPACE_SM);
        style.spacing.button_padding = Vec2::new(SPACE_MD, SPACE_XS);
        style.spacing.interact_size = Vec2::new(ROW_COMPACT, ROW_COMPACT);
        style.spacing.menu_margin = Margin::same(SPACE_SM as i8);
        style.spacing.window_margin = Margin::same(SPACE_XL as i8);
        style.text_styles.insert(
            TextStyle::Small,
            FontId::new(TYPE_META, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Body,
            FontId::new(TYPE_BODY, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Button,
            FontId::new(TYPE_SECONDARY, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Heading,
            FontId::new(TYPE_HEADING, heading_family),
        );
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(TYPE_META, FontFamily::Monospace),
        );
    });
}

/// Mengembalikan `FONT_FAMILY_UI_MEDIUM` jika sudah dimuat pada `ctx`, atau fallback aman ke `Proportional`.
pub fn ui_medium_family(ctx: &egui::Context) -> FontFamily {
    let target = FontFamily::Name(FONT_FAMILY_UI_MEDIUM.into());
    if ctx.fonts(|f| f.families().contains(&target)) {
        target
    } else {
        FontFamily::Proportional
    }
}

/// Frame terpadu untuk bilah mengambang, popover, dan kartu terangkat.
pub fn floating_card_frame(palette: &UiPalette) -> egui::Frame {
    egui::Frame::new()
        .fill(palette.bg_elevated)
        .stroke(Stroke::NONE)
        .corner_radius(RADIUS_LG)
        .shadow(palette.floating_shadow())
        .inner_margin(Margin::same(SPACE_MD as i8))
}

/// Frame terpadu untuk dialog modal di seluruh aplikasi.
pub fn modal_frame(palette: &UiPalette) -> egui::Frame {
    egui::Frame::new()
        .fill(palette.bg_card)
        .stroke(Stroke::NONE)
        .corner_radius(RADIUS_XL)
        .shadow(palette.floating_shadow())
        .inner_margin(Margin::same(SPACE_XL as i8))
}

/// Teks berbobot sedang/semibold (`FONT_FAMILY_UI_MEDIUM`) untuk judul & label penting.
pub fn ui_medium(ctx: &egui::Context, text: impl Into<String>, size: f32) -> RichText {
    let fam = ui_medium_family(ctx);
    let rt = RichText::new(text).font(FontId::new(size, fam.clone()));
    if fam == FontFamily::Proportional {
        rt.strong()
    } else {
        rt
    }
}

/// Teks monospace tabular untuk penghitung, dimensi, persentase zoom, dan keycap.
pub fn ui_mono(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(FontId::new(size, FontFamily::Monospace))
}

/// Menggambar keycap pintasan keyboard taktil tanpa outline, menggunakan kontras permukaan `bg_input`.
pub fn paint_keycap(ui: &mut egui::Ui, palette: &UiPalette, key_text: &str) -> egui::Response {
    egui::Frame::new()
        .fill(palette.bg_input)
        .stroke(Stroke::NONE)
        .corner_radius(RADIUS_SM)
        .inner_margin(Margin::symmetric(SPACE_SM as i8, 3))
        .show(ui, |ui| {
            ui.label(ui_mono(key_text, TYPE_META).color(palette.text_primary));
        })
        .response
}

/// Menggambar keycap pintasan keyboard interaktif yang dapat diklik untuk rebinding.
pub fn paint_keycap_button(
    ui: &mut egui::Ui,
    palette: &UiPalette,
    key_text: &str,
) -> egui::Response {
    let font = FontId::new(TYPE_META, FontFamily::Monospace);
    let galley =
        ui.painter()
            .layout_no_wrap(key_text.to_string(), font.clone(), palette.text_primary);
    let size = Vec2::new(
        (galley.size().x + SPACE_SM * 2.0).max(40.0),
        (galley.size().y + 8.0).max(24.0),
    );
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let fill = if resp.hovered() {
            palette.bg_card_hover
        } else {
            palette.bg_input
        };
        ui.painter()
            .rect(rect, RADIUS_SM, fill, Stroke::NONE, StrokeKind::Inside);
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            key_text,
            font,
            palette.text_primary,
        );
    }
    resp
}

/// Tombol aksi primer (tinggi 32px, radius 8px, kontras terjamin di tema terang maupun gelap).
pub fn primary_action_button(
    ui: &mut egui::Ui,
    palette: &UiPalette,
    label: impl Into<String>,
    min_width: f32,
) -> egui::Response {
    ui.add(
        egui::Button::new(
            ui_medium(ui.ctx(), label, TYPE_SECONDARY).color(palette.text_on_primary_btn),
        )
        .fill(palette.primary_btn_bg)
        .stroke(Stroke::NONE)
        .corner_radius(RADIUS_MD)
        .min_size(Vec2::new(min_width, ROW_COMPACT)),
    )
}

/// Tombol aksi sekunder netral (tinggi 32px, radius 8px, permukaan raised tanpa outline).
pub fn secondary_action_button(
    ui: &mut egui::Ui,
    palette: &UiPalette,
    label: impl Into<String>,
    min_width: f32,
) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .size(TYPE_SECONDARY)
                .color(palette.btn_neutral_text),
        )
        .fill(palette.btn_neutral_bg)
        .stroke(Stroke::NONE)
        .corner_radius(RADIUS_MD)
        .min_size(Vec2::new(min_width, ROW_COMPACT)),
    )
}

/// Tombol aksi destruktif (tinggi 32px, radius 8px).
pub fn danger_action_button(
    ui: &mut egui::Ui,
    palette: &UiPalette,
    label: impl Into<String>,
    min_width: f32,
) -> egui::Response {
    ui.add(
        egui::Button::new(ui_medium(ui.ctx(), label, TYPE_SECONDARY).color(palette.text_on_accent))
            .fill(palette.danger_soft_bg)
            .stroke(Stroke::NONE)
            .corner_radius(RADIUS_MD)
            .min_size(Vec2::new(min_width, ROW_COMPACT)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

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

        let transparent_light =
            UiPalette::for_editor_navbar(&light_base, true, Color32::TRANSPARENT);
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
        let navy_255 =
            UiPalette::for_editor_navbar(&dark_base, true, Color32::from_rgb(34, 62, 98));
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
}
