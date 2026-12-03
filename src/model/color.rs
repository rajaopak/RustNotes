use eframe::egui::Color32;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ColorData {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl From<Color32> for ColorData {
    fn from(c: Color32) -> Self {
        Self {
            r: c.r(),
            g: c.g(),
            b: c.b(),
            a: c.a(),
        }
    }
}

impl ColorData {
    pub fn to_color32(&self) -> Color32 {
        Color32::from_rgba_premultiplied(self.r, self.g, self.b, self.a)
    }
}

pub const HIGHLIGHTER_ALPHA: u8 = 95;

/// Nilai opacity desimal (0.0 - 1.0) untuk goresan alat Highlighter pada ekspor SVG
pub const HIGHLIGHTER_OPACITY_F32: f32 = HIGHLIGHTER_ALPHA as f32 / 255.0;
