mod chrome;
mod palette;
#[cfg(test)]
mod tests;

pub use chrome::*;
pub use palette::*;

use crate::model::ThemeMode;
use eframe::egui;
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
