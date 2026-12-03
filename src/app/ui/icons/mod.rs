mod paint_tools;
mod paint_ui;
mod widgets;

pub use widgets::{icon_button, icon_text_button, paint_empty_state_illustration};

use eframe::egui::{self, Color32, Pos2, Stroke};

/// Ikon vektor gaya garis (1.5 px stroke) untuk seluruh chrome RustNotes, menggantikan emoji.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    BrandNotebook,
    Clock,
    Folder,
    FolderPlus,
    Star,
    BookmarkRibbon,
    BookmarkRibbonFilled,
    Trash,
    Search,
    Sliders,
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
    pub const ALL: [Icon; 103] = [
        Icon::BrandNotebook,
        Icon::Clock,
        Icon::Folder,
        Icon::FolderPlus,
        Icon::Star,
        Icon::BookmarkRibbon,
        Icon::BookmarkRibbonFilled,
        Icon::Trash,
        Icon::Search,
        Icon::Sliders,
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

/// Menggambar ikon vektor presisi berbasis egui::Painter dengan stroke seragam (default 1.5 px pada 16 px).
pub fn paint_icon(painter: &egui::Painter, center: Pos2, size: f32, color: Color32, icon: Icon) {
    let u = size / 16.0;
    let sw = (1.5_f32 * u).clamp(1.1_f32, 2.2_f32);
    let st = Stroke::new(sw, color);
    if !paint_ui::paint_ui_icon(painter, center, u, sw, st, color, icon) {
        paint_tools::paint_tool_icon(painter, center, u, sw, st, color, icon);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::ui::theme::UiPalette;
    use eframe::egui::{Rect, Vec2};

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
