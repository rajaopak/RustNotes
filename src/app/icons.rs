use crate::app::theme::{RADIUS_MD, ROW_COMPACT, SPACE_SM, TYPE_SECONDARY, UiPalette};
use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, RichText, Stroke, StrokeKind, Vec2};

/// Ikon vektor gaya garis (1.5 px stroke) untuk seluruh chrome RustNotes, menggantikan emoji.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    BrandNotebook,
    Clock,
    Folder,
    FolderPlus,
    FolderOpen,
    Star,
    StarFilled,
    BookmarkRibbon,
    BookmarkRibbonFilled,
    Trash,
    Search,
    Sliders,
    SortArrows,
    Grid,
    List,
    CheckSquare,
    Check,
    Plus,
    Minus,
    Close,
    ChevronLeft,
    ChevronRight,
    ChevronUp,
    ChevronDown,
    ArrowUp,
    ArrowLeft,
    ArrowRight,
    Download,
    Upload,
    Package,
    FileText,
    FilePlus,
    Copy,
    Scissors,
    Clipboard,
    Edit,
    Info,
    Keyboard,
    Sun,
    Moon,
    Monitor,
    Globe,
    Zap,
    Sidebar,
    PanelDock,
    Settings,
    MoreHorizontal,
    Lock,
    Unlock,
    RotateCw,
    RotateCcw,
    Rotate180,
    FlipH,
    FlipV,
    LayersFront,
    LayersBack,
    ZoomIn,
    Undo,
    Redo,
    CornerDownLeft,
    Warning,
    CheckCircle,
    XCircle,
    Pen,
    Pencil,
    Highlighter,
    Eraser,
    Shapes,
    Connector,
    Lasso,
    TypeText,
    StickyNote,
    Sigma,
    Laser,
    Hand,
    Image,
    Magnet,
    GridSnap,
    ScrollVertical,
    SinglePage,
    AlignLeft,
    AlignCenter,
    AlignRight,
    Outline,
    ScanText,
    RefreshCw,
    Swap,
    Palette,
    ShapeRect,
    ShapeRoundedRect,
    ShapeEllipse,
    ShapeDiamond,
    ShapeTriangle,
    ShapeRightTriangle,
    ShapeParallelogram,
    ShapeLine,
    RouteStraight,
    RouteOrthogonal,
    RouteCurved,
    ArrowEnd,
    ArrowBoth,
    FillSlash,
    LassoContain,
    LassoIntersect,
    EraserPartial,
    EraserWhole,
    ClearPage,
}

impl Icon {
    pub const ALL: [Icon; 107] = [
        Icon::BrandNotebook,
        Icon::Clock,
        Icon::Folder,
        Icon::FolderPlus,
        Icon::FolderOpen,
        Icon::Star,
        Icon::StarFilled,
        Icon::BookmarkRibbon,
        Icon::BookmarkRibbonFilled,
        Icon::Trash,
        Icon::Search,
        Icon::Sliders,
        Icon::SortArrows,
        Icon::Grid,
        Icon::List,
        Icon::CheckSquare,
        Icon::Check,
        Icon::Plus,
        Icon::Minus,
        Icon::Close,
        Icon::ChevronLeft,
        Icon::ChevronRight,
        Icon::ChevronUp,
        Icon::ChevronDown,
        Icon::ArrowUp,
        Icon::ArrowLeft,
        Icon::ArrowRight,
        Icon::Download,
        Icon::Upload,
        Icon::Package,
        Icon::FileText,
        Icon::FilePlus,
        Icon::Copy,
        Icon::Scissors,
        Icon::Clipboard,
        Icon::Edit,
        Icon::Info,
        Icon::Keyboard,
        Icon::Sun,
        Icon::Moon,
        Icon::Monitor,
        Icon::Globe,
        Icon::Zap,
        Icon::Sidebar,
        Icon::PanelDock,
        Icon::Settings,
        Icon::MoreHorizontal,
        Icon::Lock,
        Icon::Unlock,
        Icon::RotateCw,
        Icon::RotateCcw,
        Icon::Rotate180,
        Icon::FlipH,
        Icon::FlipV,
        Icon::LayersFront,
        Icon::LayersBack,
        Icon::ZoomIn,
        Icon::Undo,
        Icon::Redo,
        Icon::CornerDownLeft,
        Icon::Warning,
        Icon::CheckCircle,
        Icon::XCircle,
        Icon::Pen,
        Icon::Pencil,
        Icon::Highlighter,
        Icon::Eraser,
        Icon::Shapes,
        Icon::Connector,
        Icon::Lasso,
        Icon::TypeText,
        Icon::StickyNote,
        Icon::Sigma,
        Icon::Laser,
        Icon::Hand,
        Icon::Image,
        Icon::Magnet,
        Icon::GridSnap,
        Icon::ScrollVertical,
        Icon::SinglePage,
        Icon::AlignLeft,
        Icon::AlignCenter,
        Icon::AlignRight,
        Icon::Outline,
        Icon::ScanText,
        Icon::RefreshCw,
        Icon::Swap,
        Icon::Palette,
        Icon::ShapeRect,
        Icon::ShapeRoundedRect,
        Icon::ShapeEllipse,
        Icon::ShapeDiamond,
        Icon::ShapeTriangle,
        Icon::ShapeRightTriangle,
        Icon::ShapeParallelogram,
        Icon::ShapeLine,
        Icon::RouteStraight,
        Icon::RouteOrthogonal,
        Icon::RouteCurved,
        Icon::ArrowEnd,
        Icon::ArrowBoth,
        Icon::FillSlash,
        Icon::LassoContain,
        Icon::LassoIntersect,
        Icon::EraserPartial,
        Icon::EraserWhole,
        Icon::ClearPage,
    ];
}

/// Menggambar ikon vektor presisi berbasis `egui::Painter` dengan stroke seragam (default 1.5 px pada 16 px).
pub fn paint_icon(painter: &egui::Painter, center: Pos2, size: f32, color: Color32, icon: Icon) {
    let u = size / 16.0;
    let sw = (1.5_f32 * u).clamp(1.1_f32, 2.2_f32);
    let st = Stroke::new(sw, color);
    let p = |dx: f32, dy: f32| Pos2::new(center.x + dx * u, center.y + dy * u);
    let r_box = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(p(x0, y0), p(x1, y1));

    match icon {
        Icon::BrandNotebook => {
            // Flat hardcover book + spine + small ochre/accent bookmark notch echoing assets/icon.png
            let book = r_box(-5.5, -6.5, 5.5, 6.5);
            painter.rect_filled(
                book,
                CornerRadius {
                    nw: 1,
                    ne: 3,
                    se: 3,
                    sw: 1,
                },
                Color32::from_rgb(37, 84, 143),
            );
            painter.rect_filled(
                r_box(-5.5, -6.5, -3.2, 6.5),
                CornerRadius::ZERO,
                Color32::from_rgb(24, 52, 92),
            );
            // Cream label block
            painter.rect_filled(
                r_box(-1.5, -2.0, 3.8, 1.8),
                1.0,
                Color32::from_rgb(245, 243, 238),
            );
            // Bookmark ribbon notch top right
            painter.rect_filled(
                r_box(2.0, -6.5, 4.0, -3.0),
                0.5,
                Color32::from_rgb(229, 182, 58),
            );
        }
        Icon::Clock => {
            painter.circle_stroke(center, 6.0 * u, st);
            painter.line_segment([center, p(0.0, -3.2)], st);
            painter.line_segment([center, p(2.4, 1.4)], st);
        }
        Icon::Folder | Icon::FolderOpen => {
            let pts = [
                p(-6.0, -4.5),
                p(-1.5, -4.5),
                p(0.0, -2.5),
                p(6.0, -2.5),
                p(6.0, 4.8),
                p(-6.0, 4.8),
            ];
            painter.add(egui::Shape::closed_line(pts.to_vec(), st));
            if icon == Icon::FolderOpen {
                painter.line_segment([p(-5.0, 0.2), p(5.0, 0.2)], st);
            }
        }
        Icon::FolderPlus => {
            let pts = [
                p(-6.0, -4.5),
                p(-1.5, -4.5),
                p(0.0, -2.5),
                p(6.0, -2.5),
                p(6.0, 4.8),
                p(-6.0, 4.8),
            ];
            painter.add(egui::Shape::closed_line(pts.to_vec(), st));
            painter.line_segment([p(-2.0, 1.2), p(2.0, 1.2)], st);
            painter.line_segment([p(0.0, -0.8), p(0.0, 3.2)], st);
        }
        Icon::Star | Icon::StarFilled => {
            let mut pts = Vec::with_capacity(10);
            for i in 0..10 {
                let ang = -std::f32::consts::FRAC_PI_2 + (i as f32) * std::f32::consts::PI / 5.0;
                let rad = if i % 2 == 0 { 6.2 * u } else { 2.7 * u };
                pts.push(Pos2::new(
                    center.x + ang.cos() * rad,
                    center.y + ang.sin() * rad,
                ));
            }
            if icon == Icon::StarFilled {
                painter.add(egui::Shape::convex_polygon(
                    pts.clone(),
                    color,
                    Stroke::NONE,
                ));
            }
            painter.add(egui::Shape::closed_line(pts, st));
        }
        Icon::BookmarkRibbon | Icon::BookmarkRibbonFilled => {
            let pts = vec![
                p(-4.0, -6.0),
                p(4.0, -6.0),
                p(4.0, 6.0),
                p(0.0, 3.2),
                p(-4.0, 6.0),
            ];
            if icon == Icon::BookmarkRibbonFilled {
                painter.rect_filled(r_box(-4.0, -6.0, 4.0, 3.2), 0.0, color);
                painter.add(egui::Shape::convex_polygon(
                    vec![p(-4.0, 3.2), p(0.0, 3.2), p(-4.0, 6.0)],
                    color,
                    Stroke::NONE,
                ));
                painter.add(egui::Shape::convex_polygon(
                    vec![p(0.0, 3.2), p(4.0, 3.2), p(4.0, 6.0)],
                    color,
                    Stroke::NONE,
                ));
            } else {
                painter.add(egui::Shape::closed_line(pts, st));
            }
        }
        Icon::Trash => {
            painter.line_segment([p(-5.5, -3.5), p(5.5, -3.5)], st);
            painter.rect_stroke(r_box(-2.2, -5.8, 2.2, -3.5), 1.0, st, StrokeKind::Middle);
            painter.rect_stroke(r_box(-4.2, -3.5, 4.2, 5.8), 1.5, st, StrokeKind::Middle);
            painter.line_segment([p(-1.5, -1.0), p(-1.5, 3.4)], st);
            painter.line_segment([p(1.5, -1.0), p(1.5, 3.4)], st);
        }
        Icon::Search | Icon::ZoomIn => {
            let lens_c = p(-1.2, -1.2);
            painter.circle_stroke(lens_c, 4.3 * u, st);
            painter.line_segment([p(2.0, 2.0), p(5.8, 5.8)], st);
            if icon == Icon::ZoomIn {
                painter.line_segment([p(-3.0, -1.2), p(0.6, -1.2)], st);
                painter.line_segment([p(-1.2, -3.0), p(-1.2, 0.6)], st);
            }
        }
        Icon::Sliders => {
            for (y, x) in [(-4.0, -2.0), (0.0, 2.2), (4.0, -1.0)] {
                painter.line_segment([p(-5.8, y), p(5.8, y)], st);
                painter.circle_filled(p(x, y), 1.8 * u, color);
            }
        }
        Icon::SortArrows => {
            painter.line_segment([p(-2.5, -5.2), p(-2.5, 4.8)], st);
            painter.line_segment([p(-4.8, -2.8), p(-2.5, -5.2)], st);
            painter.line_segment([p(-0.2, -2.8), p(-2.5, -5.2)], st);
            painter.line_segment([p(2.5, -4.8), p(2.5, 5.2)], st);
            painter.line_segment([p(0.2, 2.8), p(2.5, 5.2)], st);
            painter.line_segment([p(4.8, 2.8), p(2.5, 5.2)], st);
        }
        Icon::Grid => {
            for (x0, y0) in [(-5.5, -5.5), (1.0, -5.5), (-5.5, 1.0), (1.0, 1.0)] {
                painter.rect_stroke(
                    r_box(x0, y0, x0 + 4.5, y0 + 4.5),
                    1.0,
                    st,
                    StrokeKind::Middle,
                );
            }
        }
        Icon::List => {
            for y in [-4.0, 0.0, 4.0] {
                painter.circle_filled(p(-4.8, y), 1.0 * u, color);
                painter.line_segment([p(-1.8, y), p(5.8, y)], st);
            }
        }
        Icon::CheckSquare => {
            painter.rect_stroke(r_box(-5.5, -5.5, 5.5, 5.5), 2.0, st, StrokeKind::Middle);
            painter.line_segment([p(-2.8, 0.2), p(-0.6, 2.6)], st);
            painter.line_segment([p(-0.6, 2.6), p(3.2, -2.2)], st);
        }
        Icon::Check => {
            painter.line_segment([p(-4.5, 0.4), p(-1.2, 3.8)], st);
            painter.line_segment([p(-1.2, 3.8), p(4.8, -3.4)], st);
        }
        Icon::Plus => {
            painter.line_segment([p(-5.0, 0.0), p(5.0, 0.0)], st);
            painter.line_segment([p(0.0, -5.0), p(0.0, 5.0)], st);
        }
        Icon::Minus => {
            painter.line_segment([p(-5.0, 0.0), p(5.0, 0.0)], st);
        }
        Icon::Close => {
            painter.line_segment([p(-4.2, -4.2), p(4.2, 4.2)], st);
            painter.line_segment([p(4.2, -4.2), p(-4.2, 4.2)], st);
        }
        Icon::ChevronLeft => {
            painter.line_segment([p(2.2, -4.5), p(-2.4, 0.0)], st);
            painter.line_segment([p(-2.4, 0.0), p(2.2, 4.5)], st);
        }
        Icon::ChevronRight => {
            painter.line_segment([p(-2.2, -4.5), p(2.4, 0.0)], st);
            painter.line_segment([p(2.4, 0.0), p(-2.2, 4.5)], st);
        }
        Icon::ChevronUp => {
            painter.line_segment([p(-4.5, 2.2), p(0.0, -2.4)], st);
            painter.line_segment([p(0.0, -2.4), p(4.5, 2.2)], st);
        }
        Icon::ChevronDown => {
            painter.line_segment([p(-4.5, -2.2), p(0.0, 2.4)], st);
            painter.line_segment([p(0.0, 2.4), p(4.5, -2.2)], st);
        }
        Icon::ArrowUp => {
            painter.line_segment([p(0.0, 5.2), p(0.0, -5.2)], st);
            painter.line_segment([p(-3.5, -1.6), p(0.0, -5.2)], st);
            painter.line_segment([p(3.5, -1.6), p(0.0, -5.2)], st);
        }
        Icon::ArrowLeft | Icon::ArrowEnd => {
            let dir = if icon == Icon::ArrowLeft { -1.0 } else { 1.0 };
            painter.line_segment([p(-5.2, 0.0), p(5.2, 0.0)], st);
            painter.line_segment([p(dir * 1.6, -3.5), p(dir * 5.2, 0.0)], st);
            painter.line_segment([p(dir * 1.6, 3.5), p(dir * 5.2, 0.0)], st);
        }
        Icon::ArrowRight => {
            painter.line_segment([p(-5.2, 0.0), p(5.2, 0.0)], st);
            painter.line_segment([p(1.6, -3.5), p(5.2, 0.0)], st);
            painter.line_segment([p(1.6, 3.5), p(5.2, 0.0)], st);
        }
        Icon::ArrowBoth => {
            painter.line_segment([p(-5.2, 0.0), p(5.2, 0.0)], st);
            painter.line_segment([p(-2.2, -3.0), p(-5.2, 0.0)], st);
            painter.line_segment([p(-2.2, 3.0), p(-5.2, 0.0)], st);
            painter.line_segment([p(2.2, -3.0), p(5.2, 0.0)], st);
            painter.line_segment([p(2.2, 3.0), p(5.2, 0.0)], st);
        }
        Icon::Download => {
            painter.line_segment([p(0.0, -5.5), p(0.0, 2.2)], st);
            painter.line_segment([p(-2.8, -0.6), p(0.0, 2.2)], st);
            painter.line_segment([p(2.8, -0.6), p(0.0, 2.2)], st);
            painter.line_segment([p(-5.5, 2.6), p(-5.5, 5.5)], st);
            painter.line_segment([p(-5.5, 5.5), p(5.5, 5.5)], st);
            painter.line_segment([p(5.5, 5.5), p(5.5, 2.6)], st);
        }
        Icon::Upload => {
            painter.line_segment([p(0.0, 2.2), p(0.0, -5.5)], st);
            painter.line_segment([p(-2.8, -2.7), p(0.0, -5.5)], st);
            painter.line_segment([p(2.8, -2.7), p(0.0, -5.5)], st);
            painter.line_segment([p(-5.5, 2.6), p(-5.5, 5.5)], st);
            painter.line_segment([p(-5.5, 5.5), p(5.5, 5.5)], st);
            painter.line_segment([p(5.5, 5.5), p(5.5, 2.6)], st);
        }
        Icon::Package => {
            let hex = vec![
                p(0.0, -6.0),
                p(5.2, -3.0),
                p(5.2, 3.0),
                p(0.0, 6.0),
                p(-5.2, 3.0),
                p(-5.2, -3.0),
            ];
            painter.add(egui::Shape::closed_line(hex, st));
            painter.line_segment([p(-5.2, -3.0), p(0.0, 0.0)], st);
            painter.line_segment([p(5.2, -3.0), p(0.0, 0.0)], st);
            painter.line_segment([p(0.0, 0.0), p(0.0, 6.0)], st);
        }
        Icon::FileText | Icon::FilePlus | Icon::Copy => {
            if icon == Icon::Copy {
                painter.rect_stroke(r_box(-5.2, -2.2, 2.4, 5.8), 1.5, st, StrokeKind::Middle);
                painter.line_segment([p(-2.2, -5.8), p(5.2, -5.8)], st);
                painter.line_segment([p(5.2, -5.8), p(5.2, 2.4)], st);
                painter.line_segment([p(5.2, 2.4), p(2.4, 2.4)], st);
                painter.line_segment([p(-2.2, -5.8), p(-2.2, -2.2)], st);
            } else {
                let page = vec![
                    p(-4.5, -6.0),
                    p(1.5, -6.0),
                    p(4.5, -3.0),
                    p(4.5, 6.0),
                    p(-4.5, 6.0),
                ];
                painter.add(egui::Shape::closed_line(page, st));
                painter.line_segment([p(1.5, -6.0), p(1.5, -3.0)], st);
                painter.line_segment([p(1.5, -3.0), p(4.5, -3.0)], st);
                if icon == Icon::FilePlus {
                    painter.line_segment([p(-2.0, 1.5), p(2.0, 1.5)], st);
                    painter.line_segment([p(0.0, -0.5), p(0.0, 3.5)], st);
                } else {
                    painter.line_segment([p(-2.2, 0.2), p(2.2, 0.2)], st);
                    painter.line_segment([p(-2.2, 3.0), p(2.2, 3.0)], st);
                }
            }
        }
        Icon::Scissors => {
            painter.circle_stroke(p(-3.5, -3.2), 1.8 * u, st);
            painter.circle_stroke(p(-3.5, 3.2), 1.8 * u, st);
            painter.line_segment([p(-2.0, -2.0), p(5.0, 3.5)], st);
            painter.line_segment([p(-2.0, 2.0), p(5.0, -3.5)], st);
        }
        Icon::Clipboard => {
            painter.rect_stroke(r_box(-4.6, -4.5, 4.6, 6.0), 1.5, st, StrokeKind::Middle);
            painter.rect_stroke(r_box(-2.0, -6.0, 2.0, -3.6), 1.0, st, StrokeKind::Middle);
        }
        Icon::Edit => {
            painter.line_segment([p(-4.8, 4.8), p(-4.2, 1.4)], st);
            painter.line_segment([p(-4.2, 1.4), p(2.6, -5.4)], st);
            painter.line_segment([p(2.6, -5.4), p(5.4, -2.6)], st);
            painter.line_segment([p(5.4, -2.6), p(-1.4, 4.2)], st);
            painter.line_segment([p(-1.4, 4.2), p(-4.8, 4.8)], st);
        }
        Icon::Info => {
            painter.circle_stroke(center, 6.0 * u, st);
            painter.circle_filled(p(0.0, -2.8), 0.9 * u, color);
            painter.line_segment([p(0.0, -0.4), p(0.0, 3.5)], st);
        }
        Icon::Keyboard => {
            painter.rect_stroke(r_box(-6.0, -4.0, 6.0, 4.0), 1.5, st, StrokeKind::Middle);
            for x in [-3.5, -1.2, 1.2, 3.5] {
                painter.circle_filled(p(x, -1.4), 0.7 * u, color);
            }
            painter.line_segment([p(-2.8, 1.6), p(2.8, 1.6)], st);
        }
        Icon::Sun => {
            painter.circle_stroke(center, 2.8 * u, st);
            for i in 0..8 {
                let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
                let a = Pos2::new(
                    center.x + ang.cos() * 4.5 * u,
                    center.y + ang.sin() * 4.5 * u,
                );
                let b = Pos2::new(
                    center.x + ang.cos() * 6.0 * u,
                    center.y + ang.sin() * 6.0 * u,
                );
                painter.line_segment([a, b], st);
            }
        }
        Icon::Moon => {
            let pts = [
                p(1.5, -5.5),
                p(-1.5, -5.0),
                p(-4.2, -2.5),
                p(-4.8, 1.2),
                p(-2.5, 4.5),
                p(1.2, 5.5),
                p(4.8, 3.8),
                p(1.8, 3.0),
                p(-0.5, 0.5),
                p(-0.2, -2.8),
            ];
            painter.add(egui::Shape::closed_line(pts.to_vec(), st));
        }
        Icon::Monitor => {
            painter.rect_stroke(r_box(-6.0, -5.0, 6.0, 2.8), 1.5, st, StrokeKind::Middle);
            painter.line_segment([p(0.0, 2.8), p(0.0, 5.2)], st);
            painter.line_segment([p(-3.0, 5.2), p(3.0, 5.2)], st);
        }
        Icon::Globe => {
            painter.circle_stroke(center, 5.8 * u, st);
            painter.line_segment([p(-5.8, 0.0), p(5.8, 0.0)], st);
            painter.line_segment([p(0.0, -5.8), p(0.0, 5.8)], st);
            painter.line_segment([p(-2.6, -5.2), p(-2.6, 5.2)], st);
            painter.line_segment([p(2.6, -5.2), p(2.6, 5.2)], st);
        }
        Icon::Zap => {
            let pts = [
                p(1.0, -6.0),
                p(-4.2, 0.8),
                p(0.2, 0.8),
                p(-1.0, 6.0),
                p(4.2, -0.8),
                p(-0.2, -0.8),
            ];
            painter.add(egui::Shape::closed_line(pts.to_vec(), st));
        }
        Icon::Sidebar => {
            painter.rect_stroke(r_box(-6.0, -5.0, 6.0, 5.0), 1.5, st, StrokeKind::Middle);
            painter.line_segment([p(-1.8, -5.0), p(-1.8, 5.0)], st);
        }
        Icon::PanelDock => {
            painter.rect_stroke(r_box(-6.0, -5.0, 6.0, 5.0), 1.5, st, StrokeKind::Middle);
            painter.line_segment([p(-6.0, -1.6), p(6.0, -1.6)], st);
        }
        Icon::Settings => {
            painter.circle_stroke(center, 2.5 * u, st);
            painter.circle_stroke(center, 5.2 * u, Stroke::new(sw * 0.85, color));
            for i in 0..4 {
                let ang = (i as f32) * std::f32::consts::FRAC_PI_2;
                painter.line_segment(
                    [
                        Pos2::new(
                            center.x + ang.cos() * 4.5 * u,
                            center.y + ang.sin() * 4.5 * u,
                        ),
                        Pos2::new(
                            center.x + ang.cos() * 6.4 * u,
                            center.y + ang.sin() * 6.4 * u,
                        ),
                    ],
                    st,
                );
            }
        }
        Icon::MoreHorizontal => {
            for x in [-4.0, 0.0, 4.0] {
                painter.circle_filled(p(x, 0.0), 1.1 * u, color);
            }
        }
        Icon::Lock | Icon::Unlock => {
            painter.rect_stroke(r_box(-4.2, -1.0, 4.2, 5.2), 1.5, st, StrokeKind::Middle);
            if icon == Icon::Lock {
                painter.line_segment([p(-2.5, -1.0), p(-2.5, -4.0)], st);
                painter.line_segment([p(-2.5, -4.0), p(2.5, -4.0)], st);
                painter.line_segment([p(2.5, -4.0), p(2.5, -1.0)], st);
            } else {
                painter.line_segment([p(-2.5, -1.0), p(-2.5, -4.5)], st);
                painter.line_segment([p(-2.5, -4.5), p(2.5, -4.5)], st);
            }
        }
        Icon::RotateCw | Icon::RefreshCw => {
            let pts = [
                p(3.8, -3.5),
                p(0.5, -5.2),
                p(-3.5, -3.8),
                p(-5.0, 0.0),
                p(-3.5, 3.8),
                p(0.5, 5.2),
                p(4.2, 3.2),
            ];
            painter.add(egui::Shape::line(pts.to_vec(), st));
            painter.line_segment([p(1.5, -3.2), p(4.5, -3.2)], st);
            painter.line_segment([p(4.5, -3.2), p(4.2, -5.8)], st);
        }
        Icon::RotateCcw | Icon::Undo => {
            let pts = [
                p(-3.8, -3.5),
                p(-0.5, -5.2),
                p(3.5, -3.8),
                p(5.0, 0.0),
                p(3.5, 3.8),
                p(-0.5, 5.2),
                p(-4.0, 3.2),
            ];
            painter.add(egui::Shape::line(pts.to_vec(), st));
            painter.line_segment([p(-1.5, -3.2), p(-4.5, -3.2)], st);
            painter.line_segment([p(-4.5, -3.2), p(-4.2, -5.8)], st);
        }
        Icon::Redo => {
            let pts = [
                p(3.8, -3.5),
                p(0.5, -5.2),
                p(-3.5, -3.8),
                p(-5.0, 0.0),
                p(-3.5, 3.8),
                p(0.5, 5.2),
                p(4.0, 3.2),
            ];
            painter.add(egui::Shape::line(pts.to_vec(), st));
            painter.line_segment([p(1.5, -3.2), p(4.5, -3.2)], st);
            painter.line_segment([p(4.5, -3.2), p(4.2, -5.8)], st);
        }
        Icon::Rotate180 => {
            painter.circle_stroke(center, 4.8 * u, st);
            painter.line_segment([p(3.2, -3.8), p(5.2, -1.6)], st);
            painter.line_segment([p(-3.2, 3.8), p(-5.2, 1.6)], st);
        }
        Icon::FlipH => {
            painter.line_segment([p(0.0, -5.5), p(0.0, 5.5)], st);
            painter.add(egui::Shape::closed_line(
                vec![p(-5.5, 3.5), p(-2.0, -3.5), p(-2.0, 3.5)],
                st,
            ));
            painter.add(egui::Shape::closed_line(
                vec![p(5.5, 3.5), p(2.0, -3.5), p(2.0, 3.5)],
                st,
            ));
        }
        Icon::FlipV => {
            painter.line_segment([p(-5.5, 0.0), p(5.5, 0.0)], st);
            painter.add(egui::Shape::closed_line(
                vec![p(3.5, -5.5), p(-3.5, -2.0), p(3.5, -2.0)],
                st,
            ));
            painter.add(egui::Shape::closed_line(
                vec![p(3.5, 5.5), p(-3.5, 2.0), p(3.5, 2.0)],
                st,
            ));
        }
        Icon::LayersFront => {
            painter.rect_filled(r_box(-5.2, -5.2, 1.8, 1.8), 1.0, color);
            painter.rect_stroke(r_box(-1.8, -1.8, 5.2, 5.2), 1.0, st, StrokeKind::Middle);
        }
        Icon::LayersBack => {
            painter.rect_stroke(r_box(-5.2, -5.2, 1.8, 1.8), 1.0, st, StrokeKind::Middle);
            painter.rect_filled(r_box(-1.8, -1.8, 5.2, 5.2), 1.0, color);
        }
        Icon::CornerDownLeft => {
            painter.line_segment([p(4.8, -4.5), p(4.8, 1.5)], st);
            painter.line_segment([p(4.8, 1.5), p(-4.8, 1.5)], st);
            painter.line_segment([p(-2.0, -1.2), p(-4.8, 1.5)], st);
            painter.line_segment([p(-2.0, 4.2), p(-4.8, 1.5)], st);
        }
        Icon::Warning => {
            let tri = vec![p(0.0, -5.8), p(5.8, 4.8), p(-5.8, 4.8)];
            painter.add(egui::Shape::closed_line(tri, st));
            painter.line_segment([p(0.0, -1.8), p(0.0, 1.4)], st);
            painter.circle_filled(p(0.0, 3.2), 0.8 * u, color);
        }
        Icon::CheckCircle => {
            painter.circle_stroke(center, 5.8 * u, st);
            painter.line_segment([p(-2.5, 0.2), p(-0.5, 2.4)], st);
            painter.line_segment([p(-0.5, 2.4), p(3.0, -2.0)], st);
        }
        Icon::XCircle => {
            painter.circle_stroke(center, 5.8 * u, st);
            painter.line_segment([p(-2.5, -2.5), p(2.5, 2.5)], st);
            painter.line_segment([p(2.5, -2.5), p(-2.5, 2.5)], st);
        }
        Icon::Pen => {
            // Fountain-pen nib
            let nib = vec![
                p(0.0, -6.0),
                p(4.0, 0.5),
                p(2.4, 5.5),
                p(-2.4, 5.5),
                p(-4.0, 0.5),
            ];
            painter.add(egui::Shape::closed_line(nib, st));
            painter.line_segment([p(0.0, -6.0), p(0.0, 0.2)], st);
            painter.circle_filled(p(0.0, 0.8), 0.9 * u, color);
        }
        Icon::Pencil => {
            let body = vec![
                p(-5.0, 5.0),
                p(-4.5, 1.8),
                p(2.8, -5.5),
                p(5.5, -2.8),
                p(-1.8, 4.5),
            ];
            painter.add(egui::Shape::closed_line(body, st));
            painter.line_segment([p(1.0, -3.7), p(3.7, -1.0)], st);
        }
        Icon::Highlighter => {
            let tip = vec![
                p(-5.2, 4.8),
                p(-2.5, 4.8),
                p(4.8, -2.5),
                p(2.2, -5.2),
                p(-5.0, 2.0),
            ];
            painter.add(egui::Shape::closed_line(tip, st));
            painter.line_segment([p(-5.2, 5.6), p(2.0, 5.6)], st);
        }
        Icon::Eraser | Icon::EraserWhole => {
            let body = vec![
                p(-5.5, 2.2),
                p(0.5, -4.5),
                p(5.5, 0.5),
                p(-0.5, 5.5),
                p(-4.2, 5.5),
            ];
            painter.add(egui::Shape::closed_line(body, st));
            painter.line_segment([p(-2.5, -1.1), p(2.5, 3.2)], st);
        }
        Icon::EraserPartial => {
            painter.circle_stroke(center, 4.5 * u, st);
            painter.line_segment([p(-2.8, 2.8), p(2.8, -2.8)], st);
        }
        Icon::Shapes => {
            painter.rect_stroke(r_box(-5.5, -5.5, 0.5, 0.5), 1.0, st, StrokeKind::Middle);
            painter.circle_stroke(p(2.4, 2.4), 3.2 * u, st);
        }
        Icon::Connector | Icon::RouteOrthogonal => {
            painter.circle_stroke(p(-4.2, -4.2), 1.6 * u, st);
            painter.circle_stroke(p(4.2, 4.2), 1.6 * u, st);
            painter.line_segment([p(-2.6, -4.2), p(0.0, -4.2)], st);
            painter.line_segment([p(0.0, -4.2), p(0.0, 4.2)], st);
            painter.line_segment([p(0.0, 4.2), p(2.6, 4.2)], st);
        }
        Icon::RouteStraight => {
            painter.circle_filled(p(-4.5, 3.5), 1.3 * u, color);
            painter.circle_filled(p(4.5, -3.5), 1.3 * u, color);
            painter.line_segment([p(-4.5, 3.5), p(4.5, -3.5)], st);
        }
        Icon::RouteCurved => {
            let pts = [
                p(-5.0, 4.0),
                p(-2.5, -3.5),
                p(0.0, 0.0),
                p(2.5, 3.5),
                p(5.0, -4.0),
            ];
            painter.add(egui::Shape::line(pts.to_vec(), st));
        }
        Icon::Lasso | Icon::LassoContain | Icon::LassoIntersect => {
            // Dashed selection loop (never scissors)
            let segments = 8;
            for i in 0..segments {
                let a0 = (i as f32) * std::f32::consts::TAU / (segments as f32);
                let a1 = a0 + 0.42;
                let p0 = Pos2::new(center.x + a0.cos() * 5.0 * u, center.y + a0.sin() * 4.2 * u);
                let p1 = Pos2::new(center.x + a1.cos() * 5.0 * u, center.y + a1.sin() * 4.2 * u);
                painter.line_segment([p0, p1], st);
            }
            if icon == Icon::LassoContain {
                painter.circle_filled(center, 1.6 * u, color);
            } else if icon == Icon::LassoIntersect {
                painter.line_segment([p(-2.5, 0.0), p(2.5, 0.0)], st);
            }
        }
        Icon::TypeText => {
            painter.line_segment([p(-4.8, -5.0), p(4.8, -5.0)], st);
            painter.line_segment([p(0.0, -5.0), p(0.0, 5.2)], st);
            painter.line_segment([p(-2.0, 5.2), p(2.0, 5.2)], st);
        }
        Icon::StickyNote => {
            let note = vec![
                p(-5.2, -5.2),
                p(5.2, -5.2),
                p(5.2, 2.0),
                p(2.0, 5.2),
                p(-5.2, 5.2),
            ];
            painter.add(egui::Shape::closed_line(note, st));
            painter.line_segment([p(2.0, 5.2), p(2.0, 2.0)], st);
            painter.line_segment([p(2.0, 2.0), p(5.2, 2.0)], st);
        }
        Icon::Sigma => {
            let sig = vec![
                p(4.2, -5.0),
                p(-4.2, -5.0),
                p(0.8, 0.0),
                p(-4.2, 5.0),
                p(4.2, 5.0),
            ];
            painter.add(egui::Shape::line(sig, st));
        }
        Icon::Laser => {
            // Precision optical reticle + pointer beam (zero sparkle!)
            painter.circle_filled(p(-1.5, 1.5), 2.0 * u, color);
            painter.circle_stroke(p(-1.5, 1.5), 4.2 * u, Stroke::new(sw * 0.85, color));
            painter.line_segment([p(2.2, -2.2), p(5.5, -5.5)], st);
        }
        Icon::Hand => {
            painter.rect_stroke(r_box(-3.6, -1.0, 3.6, 5.2), 2.0, st, StrokeKind::Middle);
            for x in [-2.6, -0.8, 1.0, 2.8] {
                painter.line_segment([p(x, -1.0), p(x, -5.0)], st);
            }
        }
        Icon::Image => {
            painter.rect_stroke(r_box(-5.8, -4.8, 5.8, 4.8), 1.5, st, StrokeKind::Middle);
            painter.circle_filled(p(-2.5, -2.0), 1.1 * u, color);
            painter.add(egui::Shape::line(
                vec![
                    p(-4.8, 4.0),
                    p(-0.8, 0.2),
                    p(1.6, 2.2),
                    p(3.4, 0.6),
                    p(5.2, 4.0),
                ],
                st,
            ));
        }
        Icon::Magnet => {
            let u_shape = vec![
                p(-4.0, -5.0),
                p(-4.0, 1.2),
                p(-2.5, 4.2),
                p(0.0, 5.2),
                p(2.5, 4.2),
                p(4.0, 1.2),
                p(4.0, -5.0),
            ];
            painter.add(egui::Shape::line(u_shape, st));
            painter.line_segment([p(-4.0, -2.5), p(-2.2, -2.5)], st);
            painter.line_segment([p(2.2, -2.5), p(4.0, -2.5)], st);
        }
        Icon::GridSnap => {
            for x in [-4.0, 0.0, 4.0] {
                painter.line_segment([p(x, -5.5), p(x, 5.5)], st);
            }
            for y in [-4.0, 0.0, 4.0] {
                painter.line_segment([p(-5.5, y), p(5.5, y)], st);
            }
        }
        Icon::ScrollVertical => {
            painter.rect_stroke(r_box(-4.2, -5.8, 4.2, -0.8), 1.0, st, StrokeKind::Middle);
            painter.rect_stroke(r_box(-4.2, 0.8, 4.2, 5.8), 1.0, st, StrokeKind::Middle);
        }
        Icon::SinglePage => {
            painter.rect_stroke(r_box(-4.2, -5.5, 4.2, 5.5), 1.0, st, StrokeKind::Middle);
        }
        Icon::AlignLeft => {
            painter.line_segment([p(-5.5, -4.0), p(5.5, -4.0)], st);
            painter.line_segment([p(-5.5, 0.0), p(1.5, 0.0)], st);
            painter.line_segment([p(-5.5, 4.0), p(4.0, 4.0)], st);
        }
        Icon::AlignCenter => {
            painter.line_segment([p(-5.5, -4.0), p(5.5, -4.0)], st);
            painter.line_segment([p(-3.2, 0.0), p(3.2, 0.0)], st);
            painter.line_segment([p(-4.5, 4.0), p(4.5, 4.0)], st);
        }
        Icon::AlignRight => {
            painter.line_segment([p(-5.5, -4.0), p(5.5, -4.0)], st);
            painter.line_segment([p(-1.5, 0.0), p(5.5, 0.0)], st);
            painter.line_segment([p(-4.0, 4.0), p(5.5, 4.0)], st);
        }
        Icon::Outline => {
            for y in [-4.0, 0.0, 4.0] {
                painter.line_segment([p(-2.5, y), p(5.5, y)], st);
                painter.circle_filled(p(-4.8, y), 0.9 * u, color);
            }
            painter.line_segment([p(0.0, 0.0), p(5.5, 0.0)], st);
        }
        Icon::ScanText => {
            painter.line_segment([p(-5.5, -2.8), p(-5.5, -5.5)], st);
            painter.line_segment([p(-5.5, -5.5), p(-2.8, -5.5)], st);
            painter.line_segment([p(5.5, -2.8), p(5.5, -5.5)], st);
            painter.line_segment([p(5.5, -5.5), p(2.8, -5.5)], st);
            painter.line_segment([p(-5.5, 2.8), p(-5.5, 5.5)], st);
            painter.line_segment([p(-5.5, 5.5), p(-2.8, 5.5)], st);
            painter.line_segment([p(5.5, 2.8), p(5.5, 5.5)], st);
            painter.line_segment([p(5.5, 5.5), p(2.8, 5.5)], st);
            painter.line_segment([p(-3.2, 0.0), p(3.2, 0.0)], st);
        }
        Icon::Swap => {
            painter.line_segment([p(-5.0, -2.5), p(5.0, -2.5)], st);
            painter.line_segment([p(2.4, -4.8), p(5.0, -2.5)], st);
            painter.line_segment([p(-5.0, 2.5), p(5.0, 2.5)], st);
            painter.line_segment([p(-2.4, 4.8), p(-5.0, 2.5)], st);
        }
        Icon::Palette => {
            painter.circle_stroke(center, 5.8 * u, st);
            for (dx, dy) in [(-2.2, -1.8), (1.8, -2.2), (2.2, 1.4)] {
                painter.circle_filled(p(dx, dy), 1.0 * u, color);
            }
        }
        Icon::ShapeRect => {
            painter.rect_stroke(r_box(-5.5, -4.0, 5.5, 4.0), 0.0, st, StrokeKind::Middle);
        }
        Icon::ShapeRoundedRect => {
            painter.rect_stroke(r_box(-5.5, -4.0, 5.5, 4.0), 2.5 * u, st, StrokeKind::Middle);
        }
        Icon::ShapeEllipse => {
            painter.circle_stroke(center, 5.0 * u, st);
        }
        Icon::ShapeDiamond => {
            painter.add(egui::Shape::closed_line(
                vec![p(0.0, -5.5), p(5.5, 0.0), p(0.0, 5.5), p(-5.5, 0.0)],
                st,
            ));
        }
        Icon::ShapeTriangle => {
            painter.add(egui::Shape::closed_line(
                vec![p(0.0, -5.2), p(5.5, 4.5), p(-5.5, 4.5)],
                st,
            ));
        }
        Icon::ShapeRightTriangle => {
            painter.add(egui::Shape::closed_line(
                vec![p(-4.8, -5.0), p(5.2, 4.8), p(-4.8, 4.8)],
                st,
            ));
        }
        Icon::ShapeParallelogram => {
            painter.add(egui::Shape::closed_line(
                vec![p(-3.0, -4.0), p(5.5, -4.0), p(3.0, 4.0), p(-5.5, 4.0)],
                st,
            ));
        }
        Icon::ShapeLine => {
            painter.line_segment([p(-5.0, 5.0), p(5.0, -5.0)], st);
        }
        Icon::FillSlash => {
            painter.circle_stroke(center, 5.2 * u, st);
            painter.line_segment([p(-3.6, 3.6), p(3.6, -3.6)], st);
        }
        Icon::ClearPage => {
            painter.rect_stroke(r_box(-4.5, -5.5, 4.5, 5.5), 1.0, st, StrokeKind::Middle);
            painter.line_segment([p(-2.2, -2.0), p(2.2, 2.4)], st);
            painter.line_segment([p(2.2, -2.0), p(-2.2, 2.4)], st);
        }
    }
}

/// Tombol ikon persegi ringkas (32×32 default atau ukuran khusus).
pub fn icon_button(
    ui: &mut egui::Ui,
    palette: &UiPalette,
    icon: Icon,
    active: bool,
    size: Vec2,
    icon_px: f32,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let fill = if active {
            palette.accent_soft_bg
        } else if hovered {
            palette.btn_neutral_hover
        } else {
            palette.btn_neutral_bg
        };
        let stroke = if active {
            Stroke::new(1.0_f32, palette.border_accent)
        } else if hovered {
            Stroke::new(1.0_f32, palette.border_strong)
        } else {
            Stroke::new(1.0_f32, palette.border_subtle)
        };
        let fg = if active {
            palette.accent_text
        } else if hovered {
            palette.text_primary
        } else {
            palette.text_secondary
        };
        ui.painter()
            .rect(rect, RADIUS_MD, fill, stroke, StrokeKind::Inside);
        paint_icon(ui.painter(), rect.center(), icon_px, fg, icon);
    }
    resp
}

/// Tombol kompak dengan ikon vektor sejajar kiri dan teks rata tengah vertikal.
pub fn icon_text_button(
    ui: &mut egui::Ui,
    palette: &UiPalette,
    icon: Icon,
    label: &str,
    active: bool,
    min_width: f32,
) -> egui::Response {
    let font_id = egui::FontId::proportional(TYPE_SECONDARY);
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_string(), font_id.clone(), palette.text_primary);
    let pad_x = 12.0_f32;
    let icon_sz = 15.0_f32;
    let gap = SPACE_SM;
    let content_w = icon_sz + gap + galley.size().x + pad_x * 2.0;
    let w = content_w.max(min_width);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, ROW_COMPACT), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let hovered = resp.hovered();
        let fill = if active {
            palette.accent_soft_bg
        } else if hovered {
            palette.btn_neutral_hover
        } else {
            palette.btn_neutral_bg
        };
        let stroke = if active {
            Stroke::new(1.0_f32, palette.border_accent)
        } else if hovered {
            Stroke::new(1.0_f32, palette.border_strong)
        } else {
            Stroke::new(1.0_f32, palette.border_subtle)
        };
        let fg = if active {
            palette.accent_text
        } else {
            palette.text_primary
        };
        let ic_col = if active {
            palette.accent_text
        } else if hovered {
            palette.text_primary
        } else {
            palette.text_secondary
        };
        ui.painter()
            .rect(rect, RADIUS_MD, fill, stroke, StrokeKind::Inside);
        let total_inner_w = icon_sz + gap + galley.size().x;
        let start_x = rect.center().x - total_inner_w * 0.5;
        let ic_center = Pos2::new(start_x + icon_sz * 0.5, rect.center().y);
        paint_icon(ui.painter(), ic_center, icon_sz, ic_col, icon);
        let text_pos = Pos2::new(start_x + icon_sz + gap, rect.center().y);
        ui.painter().text(
            text_pos,
            egui::Align2::LEFT_CENTER,
            RichText::new(label).text(),
            font_id,
            fg,
        );
    }
    resp
}

/// Ilustrasi garis vektor tenang untuk kondisi kosong di Library (pengganti emoji raksasa).
pub fn paint_empty_state_illustration(
    painter: &egui::Painter,
    center: Pos2,
    palette: &UiPalette,
    icon: Icon,
) {
    let r = 32.0_f32;
    painter.circle_filled(center, r, palette.bg_raised);
    painter.circle_stroke(center, r, Stroke::new(1.0_f32, palette.border_subtle));
    let accent_color = match icon {
        Icon::BookmarkRibbon | Icon::Star => palette.ribbon,
        Icon::Trash => palette.text_muted,
        _ => palette.accent_text,
    };
    paint_icon(painter, center, 28.0_f32, accent_color, icon);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_vector_icons_paint_cleanly() {
        let ctx = egui::Context::default();
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 400.0))),
            ..Default::default()
        };
        let palette = UiPalette::dark();
        let out = ctx.run(raw, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let painter = ui.painter();
                for (i, icon) in Icon::ALL.iter().enumerate() {
                    let x = 20.0 + ((i % 10) as f32) * 32.0;
                    let y = 20.0 + ((i / 10) as f32) * 32.0;
                    paint_icon(painter, Pos2::new(x, y), 16.0, palette.text_primary, *icon);
                }
                paint_empty_state_illustration(
                    painter,
                    Pos2::new(200.0, 340.0),
                    &palette,
                    Icon::BrandNotebook,
                );
            });
        });
        assert!(!out.shapes.is_empty());
    }
}
