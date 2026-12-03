use super::color::ColorData;
use super::settings::AppLanguage;
use super::typography::{FontFamilyPreset, ShapeLabel, TextAlign};
use eframe::egui::Pos2;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum ShapeKind {
    Rectangle,
    Ellipse,
    Line,
    Triangle,
    RightTriangle,
    ScaleneTriangle {
        u0: f32,
        v0: f32,
        u1: f32,
        v1: f32,
        u2: f32,
        v2: f32,
    },
    Parallelogram,
    Diamond,
    Curve,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Point2D {
    pub x: f32,
    pub y: f32,
}

impl Point2D {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn to_pos2(self) -> Pos2 {
        Pos2::new(self.x, self.y)
    }

    pub fn dist(self, other: Self) -> f32 {
        self.dist_sq(other).sqrt()
    }

    pub fn dist_sq(self, other: Self) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx * dx + dy * dy
    }

    pub fn length(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn normalized(self) -> Option<Self> {
        let len = self.length();
        if len > 1e-6 {
            Some(Self {
                x: self.x / len,
                y: self.y / len,
            })
        } else {
            None
        }
    }

    pub fn rotate_around(self, origin: Self, angle_rad: f32) -> Self {
        let cos_a = angle_rad.cos();
        let sin_a = angle_rad.sin();
        let dx = self.x - origin.x;
        let dy = self.y - origin.y;
        Self {
            x: origin.x + dx * cos_a - dy * sin_a,
            y: origin.y + dx * sin_a + dy * cos_a,
        }
    }
}

impl std::ops::Add for Point2D {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl std::ops::Sub for Point2D {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl std::ops::Mul<f32> for Point2D {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self::Output {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl std::ops::Div<f32> for Point2D {
    type Output = Self;
    fn div(self, rhs: f32) -> Self::Output {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl From<Pos2> for Point2D {
    fn from(p: Pos2) -> Self {
        Self { x: p.x, y: p.y }
    }
}

impl From<Point2D> for Pos2 {
    fn from(p: Point2D) -> Self {
        Pos2::new(p.x, p.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ConnectionSite {
    Top,
    Right,
    Bottom,
    Left,
    #[default]
    Auto,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ConnectorEnd {
    Attached {
        shape_id: String,
        site: ConnectionSite,
    },
    Free {
        x: f32,
        y: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ConnectorRoute {
    Straight,
    #[default]
    Orthogonal,
    Curved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MarkerKind {
    #[default]
    None,
    Arrow,
}

fn default_arrow_marker() -> MarkerKind {
    MarkerKind::Arrow
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConnectorStyle {
    pub stroke_color: ColorData,
    pub stroke_width: f32,
    #[serde(default)]
    pub start_marker: MarkerKind,
    #[serde(default = "default_arrow_marker")]
    pub end_marker: MarkerKind,
}

impl Default for ConnectorStyle {
    fn default() -> Self {
        Self {
            stroke_color: ColorData {
                r: 40,
                g: 45,
                b: 55,
                a: 255,
            },
            stroke_width: 2.5,
            start_marker: MarkerKind::None,
            end_marker: MarkerKind::Arrow,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StrokePoint {
    pub x: f32,
    pub y: f32,
    pub pressure: f32,
}

impl From<Pos2> for StrokePoint {
    fn from(p: Pos2) -> Self {
        Self {
            x: p.x,
            y: p.y,
            pressure: 1.0,
        }
    }
}

impl StrokePoint {
    pub fn new(x: f32, y: f32, pressure: f32) -> Self {
        Self { x, y, pressure }
    }

    pub fn to_pos2(&self) -> Pos2 {
        Pos2::new(self.x, self.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum StrokeStyle {
    #[default]
    Solid,
    Dashed,
    DashDot,
    Dotted,
}

impl StrokeStyle {
    pub const ALL: [StrokeStyle; 4] = [
        StrokeStyle::Solid,
        StrokeStyle::Dashed,
        StrokeStyle::DashDot,
        StrokeStyle::Dotted,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            StrokeStyle::Solid => "Solid",
            StrokeStyle::Dashed => "Dashed",
            StrokeStyle::DashDot => "Dash-Dot",
            StrokeStyle::Dotted => "Dotted",
        }
    }

    pub fn name_tr(&self, lang: AppLanguage) -> &'static str {
        match (self, lang) {
            (StrokeStyle::Solid, AppLanguage::Indonesian) => "Lurus (Solid)",
            (StrokeStyle::Solid, AppLanguage::English) => "Solid",
            (StrokeStyle::Dashed, AppLanguage::Indonesian) => "Putus-Putus",
            (StrokeStyle::Dashed, AppLanguage::English) => "Dashed",
            (StrokeStyle::DashDot, _) => "Dash-Dot",
            (StrokeStyle::Dotted, AppLanguage::Indonesian) => "Titik-Titik",
            (StrokeStyle::Dotted, AppLanguage::English) => "Dotted",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum DrawObject {
    Stroke {
        id: String,
        points: Vec<StrokePoint>,
        color: ColorData,
        width: f32,
        is_highlighter: bool,
        #[serde(default)]
        style: StrokeStyle,
    },
    Shape {
        id: String,
        shape_type: ShapeKind,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: ColorData,
        stroke_width: f32,
        fill: Option<ColorData>,
        #[serde(default)]
        rotation: f32,
        #[serde(default)]
        corner_radius: f32,
        #[serde(default)]
        label: Option<Box<ShapeLabel>>,
        #[serde(default)]
        locked: bool,
        #[serde(default)]
        curve_points: Vec<Point2D>,
    },
    Text {
        id: String,
        x: f32,
        y: f32,
        text: String,
        font_size: f32,
        color: ColorData,
        #[serde(default)]
        rotation: f32,
        #[serde(default)]
        font_family: FontFamilyPreset,
        #[serde(default)]
        bold: bool,
        #[serde(default)]
        italic: bool,
        #[serde(default = "default_text_align_left")]
        alignment: TextAlign,
    },
    StickyNote {
        id: String,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        text: String,
        color: ColorData,
        #[serde(default = "default_sticky_text_color")]
        text_color: ColorData,
        #[serde(default = "default_sticky_font_size")]
        font_size: f32,
        #[serde(default)]
        font_family: FontFamilyPreset,
        #[serde(default)]
        bold: bool,
        #[serde(default)]
        italic: bool,
        #[serde(default = "default_text_align_left")]
        alignment: TextAlign,
        #[serde(default)]
        rotation: f32,
    },
    Image {
        id: String,
        asset_id: String,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        #[serde(default)]
        rotation: f32,
        #[serde(default = "default_true")]
        lock_aspect: bool,
    },
    Connector {
        id: String,
        start: ConnectorEnd,
        end: ConnectorEnd,
        #[serde(default)]
        route: ConnectorRoute,
        #[serde(default)]
        control_points: Vec<Point2D>,
        style: ConnectorStyle,
        #[serde(default)]
        locked: bool,
    },
    Equation {
        id: String,
        latex: String,
        x: f32,
        y: f32,
        font_size: f32,
        color: ColorData,
        #[serde(default)]
        rotation: f32,
        #[serde(default)]
        locked: bool,
        #[serde(default = "default_equation_scale")]
        scale: f32,
    },
}

pub(super) fn default_true() -> bool {
    true
}

fn default_equation_scale() -> f32 {
    1.0
}

fn default_text_align_left() -> TextAlign {
    TextAlign::Left
}

pub(super) fn default_sticky_text_color() -> ColorData {
    ColorData {
        r: 35,
        g: 35,
        b: 35,
        a: 255,
    }
}

fn default_sticky_font_size() -> f32 {
    14.0
}

impl DrawObject {
    pub fn id(&self) -> &str {
        match self {
            Self::Stroke { id, .. } => id,
            Self::Shape { id, .. } => id,
            Self::Text { id, .. } => id,
            Self::StickyNote { id, .. } => id,
            Self::Image { id, .. } => id,
            Self::Connector { id, .. } => id,
            Self::Equation { id, .. } => id,
        }
    }

    pub fn is_locked(&self) -> bool {
        match self {
            Self::Shape { locked, .. }
            | Self::Connector { locked, .. }
            | Self::Equation { locked, .. } => *locked,
            _ => false,
        }
    }

    pub fn set_locked(&mut self, val: bool) {
        match self {
            Self::Shape { locked, .. }
            | Self::Connector { locked, .. }
            | Self::Equation { locked, .. } => *locked = val,
            _ => {}
        }
    }
}
