use super::super::primitives::shape_vertices;
use crate::model::{DrawObject, Page, ShapeKind};
use eframe::egui::Pos2;

/// Rotasi penuh isi halaman dan ukurannya (90° CW, 90° CCW / 270°, atau 180°).
pub fn rotate_page_content(page: &mut Page, degrees: i32) {
    let normalized = degrees.rem_euclid(360);
    let turn = match normalized {
        90 => QuarterTurn::Cw90,
        180 => QuarterTurn::Turn180,
        270 => QuarterTurn::Ccw90,
        _ => return,
    };
    let old_w = page.width;
    let old_h = page.height;

    for obj in &mut page.objects {
        rotate_object_quarter_turn(obj, old_w, old_h, turn);
    }

    if matches!(turn, QuarterTurn::Cw90 | QuarterTurn::Ccw90) {
        page.width = old_h;
        page.height = old_w;
    }

    page.rotation = (page.rotation + normalized).rem_euclid(360);
}

#[derive(Clone, Copy)]
enum QuarterTurn {
    Cw90,
    Turn180,
    Ccw90,
}

impl QuarterTurn {
    #[inline]
    fn map_point(self, px: f32, py: f32, old_w: f32, old_h: f32) -> (f32, f32) {
        match self {
            Self::Cw90 => (old_h - py, px),
            Self::Turn180 => (old_w - px, old_h - py),
            Self::Ccw90 => (py, old_w - px),
        }
    }

    #[inline]
    fn angle_rad(self) -> f32 {
        match self {
            Self::Cw90 => std::f32::consts::FRAC_PI_2,
            Self::Turn180 => std::f32::consts::PI,
            Self::Ccw90 => -std::f32::consts::FRAC_PI_2,
        }
    }
}

fn rotate_box_centered(
    x: &mut f32,
    y: &mut f32,
    size: (f32, f32),
    rotation: &mut f32,
    page_size: (f32, f32),
    turn: QuarterTurn,
) {
    let (width, height) = size;
    let (old_w, old_h) = page_size;
    let cx = *x + width * 0.5;
    let cy = *y + height * 0.5;
    let (ncx, ncy) = turn.map_point(cx, cy, old_w, old_h);
    *x = ncx - width * 0.5;
    *y = ncy - height * 0.5;
    *rotation = (*rotation + turn.angle_rad()).rem_euclid(std::f32::consts::TAU);
}

fn rotate_object_quarter_turn(obj: &mut DrawObject, old_w: f32, old_h: f32, turn: QuarterTurn) {
    match obj {
        DrawObject::Stroke { points, .. } => {
            for p in points {
                let (nx, ny) = turn.map_point(p.x, p.y, old_w, old_h);
                p.x = nx;
                p.y = ny;
            }
        }
        DrawObject::Shape {
            x,
            y,
            width,
            height,
            rotation,
            shape_type,
            ..
        } => {
            *rotation = (*rotation + turn.angle_rad()).rem_euclid(std::f32::consts::TAU);
            match shape_type {
                ShapeKind::Line => {
                    let (nx1, ny1) = turn.map_point(*x, *y, old_w, old_h);
                    let (nx2, ny2) = turn.map_point(*x + *width, *y + *height, old_w, old_h);
                    *x = nx1;
                    *y = ny1;
                    *width = nx2 - nx1;
                    *height = ny2 - ny1;
                }
                ShapeKind::Rectangle | ShapeKind::Ellipse => {
                    let (p1x, p1y) = turn.map_point(*x, *y, old_w, old_h);
                    let (p2x, p2y) = turn.map_point(*x + *width, *y + *height, old_w, old_h);
                    *x = p1x.min(p2x);
                    *y = p1y.min(p2y);
                    *width = (p2x - p1x).abs();
                    *height = (p2y - p1y).abs();
                }
                _ => {
                    let verts = shape_vertices(*shape_type, *x, *y, *width, *height);
                    if !verts.is_empty() {
                        let r_verts: Vec<Pos2> = verts
                            .iter()
                            .map(|v| {
                                let (nx, ny) = turn.map_point(v.x, v.y, old_w, old_h);
                                Pos2::new(nx, ny)
                            })
                            .collect();
                        let min_x = r_verts.iter().map(|v| v.x).fold(f32::INFINITY, f32::min);
                        let min_y = r_verts.iter().map(|v| v.y).fold(f32::INFINITY, f32::min);
                        let max_x = r_verts
                            .iter()
                            .map(|v| v.x)
                            .fold(f32::NEG_INFINITY, f32::max);
                        let max_y = r_verts
                            .iter()
                            .map(|v| v.y)
                            .fold(f32::NEG_INFINITY, f32::max);
                        let nw = (max_x - min_x).max(1.0);
                        let nh = (max_y - min_y).max(1.0);
                        *x = min_x;
                        *y = min_y;
                        *width = nw;
                        *height = nh;
                        if r_verts.len() == 3 {
                            *shape_type = ShapeKind::ScaleneTriangle {
                                u0: ((r_verts[0].x - min_x) / nw).clamp(0.0, 1.0),
                                v0: ((r_verts[0].y - min_y) / nh).clamp(0.0, 1.0),
                                u1: ((r_verts[1].x - min_x) / nw).clamp(0.0, 1.0),
                                v1: ((r_verts[1].y - min_y) / nh).clamp(0.0, 1.0),
                                u2: ((r_verts[2].x - min_x) / nw).clamp(0.0, 1.0),
                                v2: ((r_verts[2].y - min_y) / nh).clamp(0.0, 1.0),
                            };
                        }
                    }
                }
            }
        }
        DrawObject::Text { x, y, rotation, .. } => {
            let (nx, ny) = turn.map_point(*x, *y, old_w, old_h);
            *x = nx;
            *y = ny;
            *rotation = (*rotation + turn.angle_rad()).rem_euclid(std::f32::consts::TAU);
        }
        DrawObject::StickyNote {
            x,
            y,
            width,
            height,
            rotation,
            ..
        }
        | DrawObject::Image {
            x,
            y,
            width,
            height,
            rotation,
            ..
        } => rotate_box_centered(x, y, (*width, *height), rotation, (old_w, old_h), turn),
        DrawObject::Equation {
            x,
            y,
            rotation,
            latex,
            font_size,
            scale,
            ..
        } => {
            let layout =
                crate::geometry::math::MathLayout::compute_scaled(latex, *font_size, *scale);
            rotate_box_centered(
                x,
                y,
                (layout.width, layout.height),
                rotation,
                (old_w, old_h),
                turn,
            );
        }
        DrawObject::Connector {
            start,
            end,
            control_points,
            locked,
            ..
        } => {
            if *locked {
                return;
            }
            if let crate::model::ConnectorEnd::Free { x, y } = start {
                let (nx, ny) = turn.map_point(*x, *y, old_w, old_h);
                *x = nx;
                *y = ny;
            }
            for cp in control_points {
                let (nx, ny) = turn.map_point(cp.x, cp.y, old_w, old_h);
                cp.x = nx;
                cp.y = ny;
            }
            if let crate::model::ConnectorEnd::Free { x, y } = end {
                let (nx, ny) = turn.map_point(*x, *y, old_w, old_h);
                *x = nx;
                *y = ny;
            }
        }
    }
}
