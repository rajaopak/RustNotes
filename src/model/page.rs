use super::color::ColorData;
use super::objects::{ConnectorEnd, DrawObject};
use super::settings::AppLanguage;
use eframe::egui::Color32;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PageTemplate {
    Blank,
    Ruled,
    RuledNarrow,
    RuledWide,
    Grid,
    GridFine,
    Dotted,
    DottedFine,
    Cornell,
    Isometric,
}

impl PageTemplate {
    pub const ALL: [PageTemplate; 10] = [
        PageTemplate::Blank,
        PageTemplate::Ruled,
        PageTemplate::RuledNarrow,
        PageTemplate::RuledWide,
        PageTemplate::Grid,
        PageTemplate::GridFine,
        PageTemplate::Dotted,
        PageTemplate::DottedFine,
        PageTemplate::Cornell,
        PageTemplate::Isometric,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            Self::Blank => "Blank (Polos)",
            Self::Ruled => "Ruled Standard",
            Self::RuledNarrow => "Ruled Narrow",
            Self::RuledWide => "Ruled Wide",
            Self::Grid => "Grid Standard",
            Self::GridFine => "Grid Fine (5mm)",
            Self::Dotted => "Dotted Standard",
            Self::DottedFine => "Dotted Fine",
            Self::Cornell => "Cornell Notes",
            Self::Isometric => "Isometric 3D",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Self::Blank => "Kertas polos bersih serbaguna",
            Self::Ruled => "Garis horizontal standar (30 pt)",
            Self::RuledNarrow => "Garis rapat untuk tulisan padat (20 pt)",
            Self::RuledWide => "Garis lebar untuk tulisan besar (40 pt)",
            Self::Grid => "Kotak-kotak simetris standar (30 pt)",
            Self::GridFine => "Kotak mikro presisi (15 pt / ~5 mm)",
            Self::Dotted => "Titik-titik simetris (30 pt)",
            Self::DottedFine => "Titik-titik halus (15 pt)",
            Self::Cornell => "Metode Cornell dengan kolom petunjuk & ringkasan",
            Self::Isometric => "Grid titik isometrik 60° untuk gambar teknik & 3D",
        }
    }

    pub fn name_tr(&self, lang: AppLanguage) -> &'static str {
        match (self, lang) {
            (Self::Blank, AppLanguage::Indonesian) => "Blank (Polos)",
            (Self::Blank, AppLanguage::English) => "Blank",
            (Self::Ruled, _) => "Ruled Standard",
            (Self::RuledNarrow, _) => "Ruled Narrow",
            (Self::RuledWide, _) => "Ruled Wide",
            (Self::Grid, _) => "Grid Standard",
            (Self::GridFine, _) => "Grid Fine (5mm)",
            (Self::Dotted, _) => "Dotted Standard",
            (Self::DottedFine, _) => "Dotted Fine",
            (Self::Cornell, _) => "Cornell Notes",
            (Self::Isometric, _) => "Isometric 3D",
        }
    }

    pub fn description_tr(&self, lang: AppLanguage) -> &'static str {
        match lang {
            AppLanguage::Indonesian => self.description(),
            AppLanguage::English => match self {
                Self::Blank => "Clean plain paper for versatile notes",
                Self::Ruled => "Standard horizontal ruled lines (30 pt)",
                Self::RuledNarrow => "Tight horizontal ruling for dense writing (20 pt)",
                Self::RuledWide => "Wide horizontal ruling for larger handwriting (40 pt)",
                Self::Grid => "Standard symmetric square grid (30 pt)",
                Self::GridFine => "Fine precision square grid (15 pt / ~5 mm)",
                Self::Dotted => "Standard symmetric dot grid (30 pt)",
                Self::DottedFine => "Fine dot grid (15 pt)",
                Self::Cornell => "Cornell layout with cue column & summary section",
                Self::Isometric => "60° isometric dot grid for 3D & technical sketches",
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PageOrientation {
    Portrait,
    Landscape,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaperSizePreset {
    A4,
    Letter,
    A5,
    Legacy,
    Slide16x9,
    Standard4x3,
    Square,
}

impl PaperSizePreset {
    pub const ALL: [PaperSizePreset; 7] = [
        PaperSizePreset::A4,
        PaperSizePreset::Letter,
        PaperSizePreset::A5,
        PaperSizePreset::Slide16x9,
        PaperSizePreset::Standard4x3,
        PaperSizePreset::Square,
        PaperSizePreset::Legacy,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            Self::A4 => "A4 (595 × 842)",
            Self::Letter => "US Letter (612 × 792)",
            Self::A5 => "A5 (420 × 595)",
            Self::Legacy => "Legacy (800 × 1100)",
            Self::Slide16x9 => "16:9 Slide (1280 × 720)",
            Self::Standard4x3 => "4:3 Standard (1024 × 768)",
            Self::Square => "Square (800 × 800)",
        }
    }

    pub fn short_name(&self) -> &'static str {
        match self {
            Self::A4 => "A4",
            Self::Letter => "Letter",
            Self::A5 => "A5",
            Self::Legacy => "Legacy",
            Self::Slide16x9 => "16:9 Slide",
            Self::Standard4x3 => "4:3 Standard",
            Self::Square => "Square",
        }
    }

    pub fn dimensions(&self, orientation: PageOrientation) -> (f32, f32) {
        let (w, h) = match self {
            Self::A4 => (595.0, 842.0),
            Self::Letter => (612.0, 792.0),
            Self::A5 => (420.0, 595.0),
            Self::Legacy => (800.0, 1100.0),
            Self::Slide16x9 => (720.0, 1280.0),
            Self::Standard4x3 => (768.0, 1024.0),
            Self::Square => (800.0, 800.0),
        };
        match orientation {
            PageOrientation::Portrait => (w, h),
            PageOrientation::Landscape => (h, w),
        }
    }

    pub fn match_dimensions(w: f32, h: f32) -> Option<(Self, PageOrientation)> {
        for preset in Self::ALL {
            for orient in [PageOrientation::Portrait, PageOrientation::Landscape] {
                let (pw, ph) = preset.dimensions(orient);
                if (w - pw).abs() < 1.0 && (h - ph).abs() < 1.0 {
                    return Some((preset, orient));
                }
            }
        }
        None
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum PageBackground {
    Template(PageTemplate),
    Pdf { asset_id: String, page_index: usize },
    Image { asset_id: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub id: String,
    pub width: f32,
    pub height: f32,
    pub template: PageTemplate,
    #[serde(default)]
    pub background: Option<PageBackground>,
    pub paper_color: ColorData,
    pub objects: Vec<DrawObject>,
    pub bookmarked: bool,
    /// Fase 8.6: Teks hasil ekstraksi OCR tulisan tangan untuk pengindeksan pencarian.
    #[serde(default)]
    pub ocr_text: String,
    /// Orientasi rotasi halaman dalam derajat (0, 90, 180, 270).
    #[serde(default)]
    pub rotation: i32,
}

impl Page {
    pub fn new(template: PageTemplate) -> Self {
        Self::with_size(template, 800.0, 1100.0)
    }

    pub fn with_size(template: PageTemplate, width: f32, height: f32) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            width,
            height,
            template,
            background: None,
            paper_color: Color32::from_rgb(255, 254, 250).into(),
            objects: Vec::new(),
            bookmarked: false,
            ocr_text: String::new(),
            rotation: 0,
        }
    }

    pub fn effective_background(&self) -> std::borrow::Cow<'_, PageBackground> {
        match &self.background {
            Some(bg) => std::borrow::Cow::Borrowed(bg),
            None => std::borrow::Cow::Owned(PageBackground::Template(self.template)),
        }
    }

    pub fn new_preset(
        template: PageTemplate,
        preset: PaperSizePreset,
        orientation: PageOrientation,
    ) -> Self {
        let (w, h) = preset.dimensions(orientation);
        Self::with_size(template, w, h)
    }

    /// Aturan integritas FASE G1.6:
    /// Memvalidasi seluruh `Connector.Attached` di halaman ini.
    /// Jika `shape_id` yang direferensikan tidak ditemukan di antara objek halaman ini,
    /// ubah ujung tersebut menjadi `ConnectorEnd::Free { x, y }`
    /// agar dokumen tidak crash dan hubungan orphan tertangani dengan aman.
    pub fn sanitize_connector_references(&mut self) -> usize {
        let mut fixed = 0;
        let valid_shape_ids: std::collections::HashSet<String> = self
            .objects
            .iter()
            .filter_map(|obj| {
                if let DrawObject::Shape { id, .. } = obj {
                    Some(id.clone())
                } else {
                    None
                }
            })
            .collect();

        for obj in &mut self.objects {
            if let DrawObject::Connector {
                start,
                end,
                control_points,
                ..
            } = obj
            {
                let start_orphan = match start {
                    ConnectorEnd::Attached { shape_id, .. } => !valid_shape_ids.contains(shape_id),
                    _ => false,
                };
                let end_orphan = match end {
                    ConnectorEnd::Attached { shape_id, .. } => !valid_shape_ids.contains(shape_id),
                    _ => false,
                };

                if start_orphan || end_orphan {
                    let fallback_start = if let Some(first_cp) = control_points.first() {
                        (first_cp.x, first_cp.y)
                    } else if let ConnectorEnd::Free { x, y } = end {
                        (*x - 80.0, *y)
                    } else {
                        (100.0, 100.0)
                    };

                    let fallback_end = if let Some(last_cp) = control_points.last() {
                        (last_cp.x, last_cp.y)
                    } else if let ConnectorEnd::Free { x, y } = start {
                        (*x + 80.0, *y)
                    } else {
                        (fallback_start.0 + 80.0, fallback_start.1)
                    };

                    if start_orphan {
                        *start = ConnectorEnd::Free {
                            x: fallback_start.0,
                            y: fallback_start.1,
                        };
                        fixed += 1;
                    }
                    if end_orphan {
                        *end = ConnectorEnd::Free {
                            x: fallback_end.0,
                            y: fallback_end.1,
                        };
                        fixed += 1;
                    }
                }
            }
        }
        fixed
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CustomTemplate {
    pub id: String,
    pub name: String,
    pub template: PageTemplate,
    pub background: Option<PageBackground>,
    pub paper_color: ColorData,
    pub width: f32,
    pub height: f32,
}
