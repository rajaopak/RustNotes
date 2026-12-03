use super::color::ColorData;
use eframe::egui;
use serde::{Deserialize, Serialize};

pub const FONT_FAMILY_SERIF: &str = "Serif";
pub const FONT_FAMILY_SANS_BOLD: &str = "SansSerifBold";
pub const FONT_FAMILY_SERIF_BOLD: &str = "SerifBold";
pub const FONT_FAMILY_MONO_BOLD: &str = "MonospaceBold";
pub const FONT_FAMILY_UI_MEDIUM: &str = "rustnotes_ui_medium";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FontFamilyPreset {
    #[default]
    SansSerif,
    Serif,
    Monospace,
}

impl FontFamilyPreset {
    pub const ALL: [FontFamilyPreset; 3] = [
        FontFamilyPreset::SansSerif,
        FontFamilyPreset::Serif,
        FontFamilyPreset::Monospace,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            Self::SansSerif => "Sans-Serif",
            Self::Serif => "Serif",
            Self::Monospace => "Monospace",
        }
    }

    /// Mengembalikan `(FontFamily, needs_faux_bold)` dengan fallback aman apabila font kustom
    /// belum terdaftar pada konteks egui (misalnya di lingkungan pengujian headless).
    pub fn resolve_egui_font_family(
        &self,
        bold: bool,
        has_family: impl Fn(&egui::FontFamily) -> bool,
    ) -> (egui::FontFamily, bool) {
        if bold {
            let bold_fam = match self {
                Self::SansSerif => egui::FontFamily::Name(FONT_FAMILY_SANS_BOLD.into()),
                Self::Serif => egui::FontFamily::Name(FONT_FAMILY_SERIF_BOLD.into()),
                Self::Monospace => egui::FontFamily::Name(FONT_FAMILY_MONO_BOLD.into()),
            };
            if has_family(&bold_fam) {
                return (bold_fam, false);
            }
        }
        let regular_fam = match self {
            Self::SansSerif => egui::FontFamily::Proportional,
            Self::Serif => {
                let serif_fam = egui::FontFamily::Name(FONT_FAMILY_SERIF.into());
                if has_family(&serif_fam) {
                    serif_fam
                } else {
                    egui::FontFamily::Proportional
                }
            }
            Self::Monospace => egui::FontFamily::Monospace,
        };
        (regular_fam, bold)
    }

    pub fn to_svg_font_family(&self) -> &'static str {
        match self {
            Self::SansSerif => "sans-serif, Arial, Helvetica",
            Self::Serif => "serif, 'Times New Roman', Times",
            Self::Monospace => "monospace, 'Courier New', Courier",
        }
    }
}

/// Menguantisasi ukuran font hasil perkalian `font_size * zoom` ke bucket diskret dan batas atas aman
/// agar glyph atlas `epaint` tidak membengkak hingga ratusan megabyte saat pengguna melakukan zoom in ekstrem.
#[inline]
pub fn quantize_canvas_font_size(screen_px: f32) -> f32 {
    if !screen_px.is_finite() {
        return 14.0;
    }
    let clamped = screen_px.clamp(6.0, 96.0);
    if clamped <= 24.0 {
        (clamped * 2.0).round() * 0.5
    } else if clamped <= 48.0 {
        clamped.round()
    } else {
        (clamped * 0.5).round() * 2.0
    }
}

/// Membangun definisi font aplikasi (Sans-Serif, Serif, UI Medium, dan Monospace) secara lazy dan ter-cache
/// sehingga pembacaan file `.ttf` dari disk hanya terjadi sekali seumur proses.
/// Emoji tetap memakai font default ringan bawaan `epaint` tanpa memuat `seguiemj.ttf` (~12 MB).
pub fn build_app_font_definitions() -> egui::FontDefinitions {
    static CACHED_FONTS: std::sync::OnceLock<egui::FontDefinitions> = std::sync::OnceLock::new();
    CACHED_FONTS
        .get_or_init(|| {
            let mut fonts = egui::FontDefinitions::default();

            let mut prepend_family_font =
                |data_key: &str, candidates: &[&str], family: egui::FontFamily| {
                    for path_str in candidates {
                        let path = std::path::Path::new(path_str);
                        if path.exists()
                            && let Ok(bytes) = std::fs::read(path)
                        {
                            fonts.font_data.insert(
                                data_key.to_owned(),
                                std::sync::Arc::new(egui::FontData::from_owned(bytes)),
                            );
                            if let Some(list) = fonts.families.get_mut(&family) {
                                list.insert(0, data_key.to_owned());
                            }
                            return true;
                        }
                    }
                    false
                };

            prepend_family_font(
                "rustnotes_ui_sans",
                &[
                    "C:\\Windows\\Fonts\\segoeui.ttf",
                    "C:\\Windows\\Fonts\\SegUIVar.ttf",
                ],
                egui::FontFamily::Proportional,
            );
            prepend_family_font(
                "rustnotes_ui_mono",
                &[
                    "C:\\Windows\\Fonts\\CascadiaMono.ttf",
                    "C:\\Windows\\Fonts\\consola.ttf",
                ],
                egui::FontFamily::Monospace,
            );

            let base_prop = fonts
                .families
                .get(&egui::FontFamily::Proportional)
                .cloned()
                .unwrap_or_default();
            let base_mono = fonts
                .families
                .get(&egui::FontFamily::Monospace)
                .cloned()
                .unwrap_or_default();

            let mut register_font =
                |data_key: &str, candidates: &[&str], family_name: &str, fallback: &[String]| {
                    for path_str in candidates {
                        let path = std::path::Path::new(path_str);
                        if path.exists()
                            && let Ok(bytes) = std::fs::read(path)
                        {
                            fonts.font_data.insert(
                                data_key.to_owned(),
                                std::sync::Arc::new(egui::FontData::from_owned(bytes)),
                            );
                            let mut list = vec![data_key.to_owned()];
                            list.extend(fallback.iter().cloned());
                            fonts
                                .families
                                .insert(egui::FontFamily::Name(family_name.into()), list);
                            return true;
                        }
                    }
                    false
                };

            let has_serif = register_font(
                "rustnotes_serif",
                &[
                    "C:\\Windows\\Fonts\\georgia.ttf",
                    "C:\\Windows\\Fonts\\times.ttf",
                ],
                FONT_FAMILY_SERIF,
                &base_prop,
            );
            let has_ui_medium = register_font(
                "rustnotes_ui_medium_font",
                &[
                    "C:\\Windows\\Fonts\\seguisb.ttf",
                    "C:\\Windows\\Fonts\\segoeuib.ttf",
                ],
                FONT_FAMILY_UI_MEDIUM,
                &base_prop,
            );
            register_font(
                "rustnotes_sans_bold",
                &[
                    "C:\\Windows\\Fonts\\segoeuib.ttf",
                    "C:\\Windows\\Fonts\\arialbd.ttf",
                ],
                FONT_FAMILY_SANS_BOLD,
                &base_prop,
            );
            let serif_fallback = if has_serif {
                let mut f = vec!["rustnotes_serif".to_owned()];
                f.extend(base_prop.iter().cloned());
                f
            } else {
                base_prop.clone()
            };
            register_font(
                "rustnotes_serif_bold",
                &[
                    "C:\\Windows\\Fonts\\georgiab.ttf",
                    "C:\\Windows\\Fonts\\timesbd.ttf",
                ],
                FONT_FAMILY_SERIF_BOLD,
                &serif_fallback,
            );
            register_font(
                "rustnotes_mono_bold",
                &["C:\\Windows\\Fonts\\consolab.ttf"],
                FONT_FAMILY_MONO_BOLD,
                &base_mono,
            );
            if !has_ui_medium {
                fonts.families.insert(
                    egui::FontFamily::Name(FONT_FAMILY_UI_MEDIUM.into()),
                    base_prop,
                );
            }

            fonts
        })
        .clone()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum TextAlign {
    Left,
    #[default]
    Center,
    Right,
}

impl TextAlign {
    pub fn to_egui_align(&self) -> egui::Align {
        match self {
            Self::Left => egui::Align::LEFT,
            Self::Center => egui::Align::Center,
            Self::Right => egui::Align::RIGHT,
        }
    }

    pub fn to_svg_anchor(&self) -> &'static str {
        match self {
            Self::Left => "start",
            Self::Center => "middle",
            Self::Right => "end",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum VerticalAlign {
    Top,
    #[default]
    Middle,
    Bottom,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShapeLabel {
    pub text: String,
    pub font_size: f32,
    pub color: ColorData,
    #[serde(default)]
    pub alignment: TextAlign,
    #[serde(default)]
    pub vertical_alignment: VerticalAlign,
}
