use super::resolve_theme_mode;
use crate::model::ThemeMode;
use eframe::egui::{self, Color32, Visuals, epaint::Shadow};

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

pub(super) fn composite_over(bg: Color32, fg: Color32) -> Color32 {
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
