use super::Icon;
use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Stroke, StrokeKind};

pub(super) fn paint_ui_icon(
    painter: &egui::Painter,
    center: Pos2,
    u: f32,
    sw: f32,
    st: Stroke,
    color: Color32,
    icon: Icon,
) -> bool {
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
        Icon::Folder => {
            let pts = [
                p(-6.0, -4.5),
                p(-1.5, -4.5),
                p(0.0, -2.5),
                p(6.0, -2.5),
                p(6.0, 4.8),
                p(-6.0, 4.8),
            ];
            painter.add(egui::Shape::closed_line(pts.to_vec(), st));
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
        Icon::Star => {
            let mut pts = Vec::with_capacity(10);
            for i in 0..10 {
                let ang = -std::f32::consts::FRAC_PI_2 + (i as f32) * std::f32::consts::PI / 5.0;
                let rad = if i % 2 == 0 { 6.2 * u } else { 2.7 * u };
                pts.push(Pos2::new(
                    center.x + ang.cos() * rad,
                    center.y + ang.sin() * rad,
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
        _ => return false,
    }
    true
}
