use super::Icon;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, StrokeKind};

pub(super) fn paint_tool_icon(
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
        _ => return false,
    }
    true
}
