use crate::geometry::math::ast::MathLineDash;
use eframe::egui::Color32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ColormapKind {
    #[default]
    PgfpStandard,
    Viridis,
    Hot,
    Cool,
    Bluered,
}

pub(super) fn parse_colormap_name(s: &str) -> Option<ColormapKind> {
    let low = s.trim().to_ascii_lowercase();
    let name = low.strip_prefix("colormap/").unwrap_or(&low).trim();
    match name {
        "viridis" => Some(ColormapKind::Viridis),
        "hot" => Some(ColormapKind::Hot),
        "cool" => Some(ColormapKind::Cool),
        "bluered" => Some(ColormapKind::Bluered),
        "jet" | "pgfpstandard" | "standard" => Some(ColormapKind::PgfpStandard),
        _ => None,
    }
}

pub(super) fn sample_colormap(kind: ColormapKind, t_raw: f32) -> Color32 {
    let t = t_raw.clamp(0.0, 1.0);
    let stops: &[(f32, [u8; 3])] = match kind {
        ColormapKind::PgfpStandard => &[
            (0.00, [42, 72, 184]),
            (0.28, [32, 168, 208]),
            (0.54, [78, 194, 108]),
            (0.78, [242, 202, 52]),
            (1.00, [222, 54, 42]),
        ],
        ColormapKind::Viridis => &[
            (0.00, [68, 1, 84]),
            (0.25, [59, 82, 139]),
            (0.50, [33, 145, 140]),
            (0.75, [94, 201, 98]),
            (1.00, [253, 231, 37]),
        ],
        ColormapKind::Hot => &[
            (0.00, [35, 15, 25]),
            (0.35, [190, 35, 30]),
            (0.70, [242, 145, 28]),
            (1.00, [252, 240, 120]),
        ],
        ColormapKind::Cool => &[
            (0.00, [40, 210, 235]),
            (0.50, [135, 120, 235]),
            (1.00, [235, 55, 210]),
        ],
        ColormapKind::Bluered => &[
            (0.00, [36, 92, 214]),
            (0.50, [225, 228, 238]),
            (1.00, [218, 48, 56]),
        ],
    };
    for w in stops.windows(2) {
        let (t0, c0) = w[0];
        let (t1, c1) = w[1];
        if t <= t1 {
            let u = ((t - t0) / (t1 - t0).max(1e-6)).clamp(0.0, 1.0);
            let lerp =
                |a: u8, b: u8| -> u8 { ((a as f32) + ((b as f32) - (a as f32)) * u).round() as u8 };
            return Color32::from_rgb(lerp(c0[0], c1[0]), lerp(c0[1], c1[1]), lerp(c0[2], c1[2]));
        }
    }
    let last = stops.last().unwrap().1;
    Color32::from_rgb(last[0], last[1], last[2])
}

#[derive(Clone, Debug, PartialEq)]
pub enum DiagramSpec {
    Tikz(TikzPicture),
    Axis(Box<AxisPlot>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum NodeAnchor {
    #[default]
    Center,
    Above,
    Below,
    Left,
    Right,
    AboveLeft,
    AboveRight,
    BelowLeft,
    BelowRight,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeShape {
    None,
    Circle,
    Rectangle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AxisLinesMode {
    #[default]
    Box,
    Middle,
    Left,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PlotMark {
    #[default]
    None,
    FilledCircle,
    OpenCircle,
    Square,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TikzStyle {
    pub draw_color: Option<Color32>,
    pub draw_disabled: bool,
    pub fill_color: Option<Color32>,
    pub fill_opacity: f32,
    pub stroke_width: f32,
    pub dash: MathLineDash,
    pub arrow_start: bool,
    pub arrow_end: bool,
    pub node_anchor: NodeAnchor,
    pub node_shape: NodeShape,
    pub node_pos: Option<f32>,
    pub text_color: Option<Color32>,
    pub mark: PlotMark,
    pub only_marks: bool,
    pub ybar: bool,
    pub domain: Option<(f64, f64)>,
    pub y_domain: Option<(f64, f64)>,
    pub samples: Option<usize>,
    pub samples_y: Option<usize>,
    pub step: Option<f64>,
    pub surf: bool,
    pub mesh: bool,
    pub colormap: Option<ColormapKind>,
}

impl Default for TikzStyle {
    fn default() -> Self {
        Self {
            draw_color: None,
            draw_disabled: false,
            fill_color: None,
            fill_opacity: 0.28,
            stroke_width: 1.4,
            dash: MathLineDash::Solid,
            arrow_start: false,
            arrow_end: false,
            node_anchor: NodeAnchor::Center,
            node_shape: NodeShape::None,
            node_pos: None,
            text_color: None,
            mark: PlotMark::None,
            only_marks: false,
            ybar: false,
            domain: None,
            y_domain: None,
            samples: None,
            samples_y: None,
            step: None,
            surf: false,
            mesh: false,
            colormap: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TikzCoord {
    Point(f64, f64),
    Polar(f64, f64),
    Named(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct InlinePathNode {
    pub style: TikzStyle,
    pub label: String,
    pub name: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PathSegment {
    MoveTo(TikzCoord),
    LineTo(TikzCoord, Option<InlinePathNode>),
    Cycle,
    Circle(f64),
    Ellipse(f64, f64),
    Rectangle(TikzCoord),
    Arc {
        start_deg: f64,
        end_deg: f64,
        rx: f64,
        ry: f64,
    },
    Grid(TikzCoord),
    PlotExpr {
        expr: String,
        domain: (f64, f64),
        samples: usize,
    },
    PlotCoords(Vec<(f64, f64)>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum TikzStmt {
    Coordinate {
        name: String,
        coord: TikzCoord,
    },
    Node {
        name: Option<String>,
        coord: TikzCoord,
        style: TikzStyle,
        label: String,
    },
    DrawPath {
        style: TikzStyle,
        segments: Vec<PathSegment>,
    },
    EmbeddedAxis(AxisPlot),
}

#[derive(Clone, Debug, PartialEq)]
pub struct TikzPicture {
    pub scale: f32,
    pub stmts: Vec<TikzStmt>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AddPlotSource {
    Expression(String),
    Coordinates(Vec<(f64, f64)>),
    Surface3D(String),
    Parametric3D(String, String, String),
    Coordinates3D(Vec<(f64, f64, f64)>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct AddPlotSpec {
    pub style: TikzStyle,
    pub source: AddPlotSource,
}

impl AddPlotSpec {
    pub fn is_3d(&self) -> bool {
        matches!(
            self.source,
            AddPlotSource::Surface3D(_)
                | AddPlotSource::Parametric3D(..)
                | AddPlotSource::Coordinates3D(_)
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct AxisPlot {
    pub title: Option<String>,
    pub xlabel: Option<String>,
    pub ylabel: Option<String>,
    pub zlabel: Option<String>,
    pub xmin: Option<f64>,
    pub xmax: Option<f64>,
    pub ymin: Option<f64>,
    pub ymax: Option<f64>,
    pub zmin: Option<f64>,
    pub zmax: Option<f64>,
    pub grid: bool,
    pub axis_lines: AxisLinesMode,
    pub domain: (f64, f64),
    pub y_domain: Option<(f64, f64)>,
    pub samples: usize,
    pub samples_y: Option<usize>,
    pub view: Option<(f64, f64)>,
    pub colormap: ColormapKind,
    pub ybar: bool,
    pub plots: Vec<AddPlotSpec>,
    pub legend_entries: Vec<String>,
    pub overlays: Vec<TikzStmt>,
}
