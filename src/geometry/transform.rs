use super::primitives::shape_vertices;
use crate::model::{DrawObject, Page, ShapeKind};
use eframe::egui::Pos2;

pub const MIN_TEXT_FONT_SIZE: f32 = 6.0;
pub const MAX_TEXT_FONT_SIZE: f32 = 200.0;
pub const MIN_STICKY_FONT_SIZE: f32 = 6.0;
pub const MAX_STICKY_FONT_SIZE: f32 = 100.0;
pub const MIN_EQUATION_SCALE: f32 = 0.2;
pub const MAX_EQUATION_SCALE: f32 = 10.0;
pub const MIN_STROKE_WIDTH: f32 = 0.5;
pub const MAX_STROKE_WIDTH: f32 = 64.0;
pub const MIN_IMAGE_DIM: f32 = 8.0;
pub const MAX_OBJECT_DIM: f32 = 10_000.0;

pub fn translate_object(obj: &mut DrawObject, dx: f32, dy: f32) {
    if !dx.is_finite() || !dy.is_finite() {
        return;
    }
    match obj {
        DrawObject::Stroke { points, .. } => {
            for p in points {
                p.x += dx;
                p.y += dy;
            }
        }
        DrawObject::Shape {
            x,
            y,
            curve_points,
            locked,
            ..
        } => {
            if *locked {
                return;
            }
            *x += dx;
            *y += dy;
            for cp in curve_points {
                cp.x += dx;
                cp.y += dy;
            }
        }
        DrawObject::Text { x, y, .. } => {
            *x += dx;
            *y += dy;
        }
        DrawObject::StickyNote { x, y, .. } => {
            *x += dx;
            *y += dy;
        }
        DrawObject::Image { x, y, .. } => {
            *x += dx;
            *y += dy;
        }
        DrawObject::Equation { x, y, .. } => {
            *x += dx;
            *y += dy;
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
                *x += dx;
                *y += dy;
            }
            for cp in control_points {
                cp.x += dx;
                cp.y += dy;
            }
            if let crate::model::ConnectorEnd::Free { x, y } = end {
                *x += dx;
                *y += dy;
            }
        }
    }
}

pub fn scale_object(obj: &mut DrawObject, origin: Pos2, sx: f32, sy: f32) {
    if !origin.x.is_finite() || !origin.y.is_finite() || !sx.is_finite() || !sy.is_finite() {
        return;
    }
    let clamp_scale = |s: f32| -> f32 {
        let mag = s.abs().clamp(0.02, 50.0);
        if s < 0.0 { -mag } else { mag }
    };
    let sx = clamp_scale(sx);
    let sy = clamp_scale(sy);

    match obj {
        DrawObject::Stroke { points, width, .. } => {
            for p in points {
                p.x = origin.x + (p.x - origin.x) * sx;
                p.y = origin.y + (p.y - origin.y) * sy;
            }
            *width =
                (*width * ((sx.abs() + sy.abs()) / 2.0)).clamp(MIN_STROKE_WIDTH, MAX_STROKE_WIDTH);
        }
        DrawObject::Shape {
            x,
            y,
            width,
            height,
            stroke_width,
            corner_radius,
            curve_points,
            locked,
            label,
            ..
        } => {
            if *locked {
                return;
            }
            *x = origin.x + (*x - origin.x) * sx;
            *y = origin.y + (*y - origin.y) * sy;
            *width = (*width * sx).clamp(-MAX_OBJECT_DIM, MAX_OBJECT_DIM);
            *height = (*height * sy).clamp(-MAX_OBJECT_DIM, MAX_OBJECT_DIM);
            for cp in curve_points {
                cp.x = origin.x + (cp.x - origin.x) * sx;
                cp.y = origin.y + (cp.y - origin.y) * sy;
            }
            let avg_s = (sx.abs() + sy.abs()) / 2.0;
            *stroke_width = (*stroke_width * avg_s).clamp(MIN_STROKE_WIDTH, MAX_STROKE_WIDTH);
            *corner_radius = (*corner_radius * avg_s).clamp(0.0, 500.0);
            if let Some(lbl) = label {
                let prev_fs = if lbl.font_size.is_finite() && lbl.font_size > 1e-4 {
                    lbl.font_size
                } else {
                    16.0
                };
                lbl.font_size = (prev_fs * avg_s).clamp(MIN_TEXT_FONT_SIZE, MAX_TEXT_FONT_SIZE);
            }
        }
        DrawObject::Text {
            x, y, font_size, ..
        } => {
            let prev_fs = if font_size.is_finite() && *font_size > 1e-4 {
                *font_size
            } else {
                16.0
            };
            let avg_s = (sx.abs() + sy.abs()) * 0.5;
            let new_fs = (prev_fs * avg_s).clamp(MIN_TEXT_FONT_SIZE, MAX_TEXT_FONT_SIZE);
            // Skala posisi mengikuti rasio efektif font agar titik jangkar tidak bergeser saat font menyentuh batas clamp.
            let eff_s = new_fs / prev_fs;
            *x = origin.x + (*x - origin.x) * eff_s;
            *y = origin.y + (*y - origin.y) * eff_s;
            *font_size = new_fs;
        }
        DrawObject::StickyNote {
            x,
            y,
            width,
            height,
            font_size,
            ..
        } => {
            *x = origin.x + (*x - origin.x) * sx;
            *y = origin.y + (*y - origin.y) * sy;
            let nw = *width * sx;
            let nh = *height * sy;
            *width = if nw < 0.0 {
                nw.clamp(-MAX_OBJECT_DIM, -20.0)
            } else {
                nw.clamp(20.0, MAX_OBJECT_DIM)
            };
            *height = if nh < 0.0 {
                nh.clamp(-MAX_OBJECT_DIM, -20.0)
            } else {
                nh.clamp(20.0, MAX_OBJECT_DIM)
            };
            let prev_fs = if font_size.is_finite() && *font_size > 1e-4 {
                *font_size
            } else {
                14.0
            };
            *font_size = (prev_fs * ((sx.abs() + sy.abs()) / 2.0))
                .clamp(MIN_STICKY_FONT_SIZE, MAX_STICKY_FONT_SIZE);
        }
        DrawObject::Image {
            x,
            y,
            width,
            height,
            ..
        } => {
            *x = origin.x + (*x - origin.x) * sx;
            *y = origin.y + (*y - origin.y) * sy;
            let nw = *width * sx;
            let nh = *height * sy;
            *width = if nw < 0.0 {
                nw.clamp(-MAX_OBJECT_DIM, -MIN_IMAGE_DIM)
            } else {
                nw.clamp(MIN_IMAGE_DIM, MAX_OBJECT_DIM)
            };
            *height = if nh < 0.0 {
                nh.clamp(-MAX_OBJECT_DIM, -MIN_IMAGE_DIM)
            } else {
                nh.clamp(MIN_IMAGE_DIM, MAX_OBJECT_DIM)
            };
        }
        DrawObject::Equation {
            x,
            y,
            scale,
            locked,
            ..
        } => {
            if *locked {
                return;
            }
            let prev_scale = if scale.is_finite() && *scale > 1e-4 {
                *scale
            } else {
                1.0
            };
            let avg_s = (sx.abs() + sy.abs()) * 0.5;
            let new_scale = (prev_scale * avg_s).clamp(MIN_EQUATION_SCALE, MAX_EQUATION_SCALE);
            let eff_s = new_scale / prev_scale;
            *x = origin.x + (*x - origin.x) * eff_s;
            *y = origin.y + (*y - origin.y) * eff_s;
            *scale = new_scale;
        }
        DrawObject::Connector {
            start,
            end,
            control_points,
            style,
            locked,
            ..
        } => {
            if *locked {
                return;
            }
            if let crate::model::ConnectorEnd::Free { x, y } = start {
                *x = origin.x + (*x - origin.x) * sx;
                *y = origin.y + (*y - origin.y) * sy;
            }
            for cp in control_points {
                cp.x = origin.x + (cp.x - origin.x) * sx;
                cp.y = origin.y + (cp.y - origin.y) * sy;
            }
            if let crate::model::ConnectorEnd::Free { x, y } = end {
                *x = origin.x + (*x - origin.x) * sx;
                *y = origin.y + (*y - origin.y) * sy;
            }
            style.stroke_width = (style.stroke_width * ((sx.abs() + sy.abs()) / 2.0))
                .clamp(MIN_STROKE_WIDTH, MAX_STROKE_WIDTH);
        }
    }
}

pub fn flip_object_horizontal(obj: &mut DrawObject, center_x: f32) {
    match obj {
        DrawObject::Stroke { points, .. } => {
            for p in points {
                p.x = 2.0 * center_x - p.x;
            }
        }
        DrawObject::Shape {
            x,
            width,
            shape_type,
            curve_points,
            locked,
            ..
        } => {
            if *locked {
                return;
            }
            for cp in curve_points.iter_mut() {
                cp.x = 2.0 * center_x - cp.x;
            }
            match shape_type {
                ShapeKind::ScaleneTriangle { u0, u1, u2, .. } => {
                    *x = 2.0 * center_x - (*x + *width);
                    *u0 = 1.0 - *u0;
                    *u1 = 1.0 - *u1;
                    *u2 = 1.0 - *u2;
                }
                ShapeKind::RightTriangle | ShapeKind::Parallelogram | ShapeKind::Line => {
                    *x = 2.0 * center_x - *x;
                    *width = -*width;
                }
                _ => {
                    *x = 2.0 * center_x - (*x + *width);
                }
            }
        }
        DrawObject::Text {
            x, text, font_size, ..
        } => {
            let (width, _) = super::primitives::text_approx_size(text, *font_size);
            *x = 2.0 * center_x - (*x + width);
        }
        DrawObject::StickyNote {
            x, width, rotation, ..
        } => {
            *x = 2.0 * center_x - (*x + *width);
            *rotation = (-*rotation).rem_euclid(std::f32::consts::TAU);
        }
        DrawObject::Image { x, width, .. } => {
            *x = 2.0 * center_x - (*x + *width);
        }
        DrawObject::Equation {
            x,
            latex,
            font_size,
            scale,
            locked,
            ..
        } => {
            if *locked {
                return;
            }
            let eff_scale = if scale.is_finite() && *scale > 1e-4 {
                *scale
            } else {
                1.0
            };
            let layout =
                crate::geometry::math::MathLayout::compute_scaled(latex, *font_size, eff_scale);
            let width = layout.width.max(20.0 * eff_scale);
            *x = 2.0 * center_x - (*x + width);
        }
        DrawObject::Connector {
            start,
            end,
            control_points,
            ..
        } => {
            if let crate::model::ConnectorEnd::Free { x, .. } = start {
                *x = 2.0 * center_x - *x;
            }
            for cp in control_points {
                cp.x = 2.0 * center_x - cp.x;
            }
            if let crate::model::ConnectorEnd::Free { x, .. } = end {
                *x = 2.0 * center_x - *x;
            }
        }
    }
}

pub fn flip_object_vertical(obj: &mut DrawObject, center_y: f32) {
    match obj {
        DrawObject::Stroke { points, .. } => {
            for p in points {
                p.y = 2.0 * center_y - p.y;
            }
        }
        DrawObject::Shape {
            y,
            height,
            shape_type,
            curve_points,
            locked,
            ..
        } => {
            if *locked {
                return;
            }
            for cp in curve_points.iter_mut() {
                cp.y = 2.0 * center_y - cp.y;
            }
            match shape_type {
                ShapeKind::ScaleneTriangle { v0, v1, v2, .. } => {
                    *y = 2.0 * center_y - (*y + *height);
                    *v0 = 1.0 - *v0;
                    *v1 = 1.0 - *v1;
                    *v2 = 1.0 - *v2;
                }
                ShapeKind::RightTriangle | ShapeKind::Line => {
                    *y = 2.0 * center_y - *y;
                    *height = -*height;
                }
                _ => {
                    *y = 2.0 * center_y - (*y + *height);
                }
            }
        }
        DrawObject::Text {
            y, text, font_size, ..
        } => {
            let (_, height) = super::primitives::text_approx_size(text, *font_size);
            *y = 2.0 * center_y - (*y + height);
        }
        DrawObject::StickyNote {
            y,
            height,
            rotation,
            ..
        } => {
            *y = 2.0 * center_y - (*y + *height);
            *rotation = (-*rotation).rem_euclid(std::f32::consts::TAU);
        }
        DrawObject::Image { y, height, .. } => {
            *y = 2.0 * center_y - (*y + *height);
        }
        DrawObject::Equation {
            y,
            latex,
            font_size,
            scale,
            locked,
            ..
        } => {
            if *locked {
                return;
            }
            let eff_scale = if scale.is_finite() && *scale > 1e-4 {
                *scale
            } else {
                1.0
            };
            let eff_font = *font_size * eff_scale;
            let layout =
                crate::geometry::math::MathLayout::compute_scaled(latex, *font_size, eff_scale);
            let height = layout.height.max(eff_font);
            *y = 2.0 * center_y - (*y + height);
        }
        DrawObject::Connector {
            start,
            end,
            control_points,
            ..
        } => {
            if let crate::model::ConnectorEnd::Free { y, .. } = start {
                *y = 2.0 * center_y - *y;
            }
            for cp in control_points {
                cp.y = 2.0 * center_y - cp.y;
            }
            if let crate::model::ConnectorEnd::Free { y, .. } = end {
                *y = 2.0 * center_y - *y;
            }
        }
    }
}

pub fn rotate_object(obj: &mut DrawObject, origin: Pos2, angle_rad: f32) {
    let cos_a = angle_rad.cos();
    let sin_a = angle_rad.sin();
    let rotate_pt = |x: f32, y: f32| -> (f32, f32) {
        let dx = x - origin.x;
        let dy = y - origin.y;
        (
            origin.x + dx * cos_a - dy * sin_a,
            origin.y + dx * sin_a + dy * cos_a,
        )
    };

    match obj {
        DrawObject::Stroke { points, .. } => {
            for p in points {
                let (nx, ny) = rotate_pt(p.x, p.y);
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
            curve_points,
            locked,
            ..
        } => {
            if *locked {
                return;
            }
            match shape_type {
                crate::model::ShapeKind::Line => {
                    let dx = *width;
                    let dy = *height;
                    *width = dx * cos_a - dy * sin_a;
                    *height = dx * sin_a + dy * cos_a;
                }
                crate::model::ShapeKind::Triangle
                | crate::model::ShapeKind::RightTriangle
                | crate::model::ShapeKind::ScaleneTriangle { .. } => {
                    let verts = shape_vertices(*shape_type, *x, *y, *width, *height);
                    if verts.len() == 3 {
                        let r0 = rotate_pt(verts[0].x, verts[0].y);
                        let r1 = rotate_pt(verts[1].x, verts[1].y);
                        let r2 = rotate_pt(verts[2].x, verts[2].y);
                        let min_x = r0.0.min(r1.0).min(r2.0);
                        let min_y = r0.1.min(r1.1).min(r2.1);
                        let max_x = r0.0.max(r1.0).max(r2.0);
                        let max_y = r0.1.max(r1.1).max(r2.1);
                        let nw = (max_x - min_x).max(1.0);
                        let nh = (max_y - min_y).max(1.0);
                        *x = min_x;
                        *y = min_y;
                        *width = nw;
                        *height = nh;
                        *shape_type = crate::model::ShapeKind::ScaleneTriangle {
                            u0: ((r0.0 - min_x) / nw).clamp(0.0, 1.0),
                            v0: ((r0.1 - min_y) / nh).clamp(0.0, 1.0),
                            u1: ((r1.0 - min_x) / nw).clamp(0.0, 1.0),
                            v1: ((r1.1 - min_y) / nh).clamp(0.0, 1.0),
                            u2: ((r2.0 - min_x) / nw).clamp(0.0, 1.0),
                            v2: ((r2.1 - min_y) / nh).clamp(0.0, 1.0),
                        };
                    }
                }
                _ => {
                    let old_cx = *x + *width / 2.0;
                    let old_cy = *y + *height / 2.0;
                    let (nx, ny) = rotate_pt(old_cx, old_cy);
                    let dx = nx - old_cx;
                    let dy = ny - old_cy;
                    *x = nx - *width / 2.0;
                    *y = ny - *height / 2.0;
                    for cp in curve_points.iter_mut() {
                        cp.x += dx;
                        cp.y += dy;
                    }
                    *rotation = (*rotation + angle_rad).rem_euclid(std::f32::consts::TAU);
                }
            }
        }
        DrawObject::Text { x, y, rotation, .. } => {
            let (nx, ny) = rotate_pt(*x, *y);
            *x = nx;
            *y = ny;
            *rotation = (*rotation + angle_rad).rem_euclid(std::f32::consts::TAU);
        }
        DrawObject::StickyNote {
            x,
            y,
            width,
            height,
            rotation,
            ..
        } => {
            let (nx, ny) = rotate_pt(*x + *width / 2.0, *y + *height / 2.0);
            *x = nx - *width / 2.0;
            *y = ny - *height / 2.0;
            *rotation = (*rotation + angle_rad).rem_euclid(std::f32::consts::TAU);
        }
        DrawObject::Image {
            x,
            y,
            width,
            height,
            rotation,
            ..
        } => {
            let (nx, ny) = rotate_pt(*x + *width / 2.0, *y + *height / 2.0);
            *x = nx - *width / 2.0;
            *y = ny - *height / 2.0;
            *rotation += angle_rad;
        }
        DrawObject::Equation {
            x,
            y,
            rotation,
            latex,
            font_size,
            scale,
            locked,
            ..
        } => {
            if *locked {
                return;
            }
            let layout =
                crate::geometry::math::MathLayout::compute_scaled(latex, *font_size, *scale);
            let cx = *x + layout.width * 0.5;
            let cy = *y + layout.height * 0.5;
            let (ncx, ncy) = rotate_pt(cx, cy);
            *x = ncx - layout.width * 0.5;
            *y = ncy - layout.height * 0.5;
            *rotation = (*rotation + angle_rad).rem_euclid(std::f32::consts::TAU);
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
                let (nx, ny) = rotate_pt(*x, *y);
                *x = nx;
                *y = ny;
            }
            for cp in control_points {
                let (nx, ny) = rotate_pt(cp.x, cp.y);
                cp.x = nx;
                cp.y = ny;
            }
            if let crate::model::ConnectorEnd::Free { x, y } = end {
                let (nx, ny) = rotate_pt(*x, *y);
                *x = nx;
                *y = ny;
            }
        }
    }
}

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
