use super::layout_axis::layout_axis_plot;
use super::types::{
    InlinePathNode, NodeAnchor, NodeShape, PathSegment, TikzCoord, TikzPicture, TikzStmt,
};
use crate::geometry::math::ast::{MathLineDash, MathNode};
use crate::geometry::math::expr::CompiledMathExpr;
use crate::geometry::math::layout::MathLayoutItem;
use crate::geometry::math::parser::parse_latex_math;
use eframe::egui::{Color32, Pos2};
use std::collections::HashMap;

pub(super) fn clean_inline_label(raw: &str) -> (String, bool) {
    let trimmed = raw.trim();
    if let Some(inner) = trimmed.strip_prefix('$').and_then(|s| s.strip_suffix('$')) {
        let nice = parse_latex_math(inner)
            .ok()
            .map(|nodes| flatten_math_text(&nodes))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| inner.to_string());
        (nice, true)
    } else {
        (trimmed.replace('$', ""), false)
    }
}

pub(super) fn flatten_math_text(nodes: &[MathNode]) -> String {
    let mut s = String::new();
    for n in nodes {
        match n {
            MathNode::Text(t) => s.push_str(t.strip_prefix("__raw_text:").unwrap_or(t)),
            MathNode::Symbol(c) => s.push(*c),
            MathNode::Delimited {
                open,
                close,
                content,
            } => {
                if *open != '\0' {
                    s.push(*open);
                }
                s.push_str(&flatten_math_text(content));
                if *close != '\0' {
                    s.push(*close);
                }
            }
            MathNode::Frac { num, den } => {
                s.push_str(&flatten_math_text(num));
                s.push('/');
                s.push_str(&flatten_math_text(den));
            }
            MathNode::SubSup { base, sub, sup } => {
                if let Some(b) = base {
                    s.push_str(&flatten_math_text(std::slice::from_ref(b.as_ref())));
                }
                if let Some(sb) = sub {
                    s.push('_');
                    s.push_str(&flatten_math_text(sb));
                }
                if let Some(sp) = sup {
                    s.push('^');
                    s.push_str(&flatten_math_text(sp));
                }
            }
            _ => {}
        }
    }
    s
}

pub(super) fn anchor_offset(anchor: NodeAnchor, text_w: f32, text_h: f32, pad: f32) -> (f32, f32) {
    match anchor {
        NodeAnchor::Center => (-text_w * 0.5, -text_h * 0.5),
        NodeAnchor::Above => (-text_w * 0.5, -text_h - pad),
        NodeAnchor::Below => (-text_w * 0.5, pad),
        NodeAnchor::Left => (-text_w - pad, -text_h * 0.5),
        NodeAnchor::Right => (pad, -text_h * 0.5),
        NodeAnchor::AboveLeft => (-text_w - pad, -text_h - pad),
        NodeAnchor::AboveRight => (pad, -text_h - pad),
        NodeAnchor::BelowLeft => (-text_w - pad, pad),
        NodeAnchor::BelowRight => (pad, pad),
    }
}

pub(super) fn emit_label(
    items: &mut Vec<MathLayoutItem>,
    center: Pos2,
    raw_label: &str,
    font_size: f32,
    anchor: NodeAnchor,
    color: Option<Color32>,
    pad: f32,
) {
    let (clean, is_math) = clean_inline_label(raw_label);
    if clean.is_empty() {
        return;
    }
    let w = clean.chars().count() as f32 * font_size * 0.55;
    let h = font_size * 1.15;
    let (dx, dy) = anchor_offset(anchor, w, h, pad);
    items.push(MathLayoutItem::ColoredGlyph {
        text: clean,
        font_size,
        is_italic: is_math && anchor != NodeAnchor::Center,
        is_bold: false,
        pos: Pos2::new(center.x + dx, center.y + dy),
        color,
    });
}

pub(super) fn apply_fill_opacity(col: Option<Color32>, opacity: f32) -> Option<Color32> {
    col.map(|c| {
        let a = (opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
    })
}

pub(super) fn compute_nice_ticks(min_v: f64, max_v: f64, target_count: usize) -> Vec<f64> {
    let span = (max_v - min_v).abs();
    if span <= 1e-12 || !span.is_finite() {
        return vec![min_v];
    }
    let raw_step = span / (target_count.max(2) as f64);
    let mag = 10_f64.powf(raw_step.log10().floor());
    let norm = raw_step / mag;
    let nice_mult = if norm <= 1.2 {
        1.0
    } else if norm <= 2.5 {
        2.0
    } else if norm <= 5.5 {
        5.0
    } else {
        10.0
    };
    let step = nice_mult * mag;
    let start = (min_v / step).ceil() * step;
    let mut ticks = Vec::new();
    let mut v = start;
    let mut guard = 0;
    while v <= max_v + step * 1e-6 && guard < 24 {
        let snapped = if v.abs() < step * 1e-6 { 0.0 } else { v };
        ticks.push(snapped);
        v += step;
        guard += 1;
    }
    ticks
}

pub(super) fn format_tick(v: f64) -> String {
    if v.abs() < 1e-9 {
        "0".into()
    } else if (v - v.round()).abs() < 1e-6 {
        format!("{:.0}", v.round())
    } else if (v * 10.0 - (v * 10.0).round()).abs() < 1e-5 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    }
}

pub(super) fn layout_tikzpicture(pic: &TikzPicture, font_size: f32) -> Vec<MathLayoutItem> {
    let unit_px = 42.0 * pic.scale * (font_size / 20.0).clamp(0.2, 6.0);
    let label_fs = (font_size * 0.78).clamp(6.0, 72.0);
    let mut named_pts: HashMap<String, Pos2> = HashMap::new();
    let mut node_radii: HashMap<String, f32> = HashMap::new();

    let resolve_raw_pt = |c: &TikzCoord, map: &HashMap<String, Pos2>| -> Pos2 {
        match c {
            TikzCoord::Point(x, y) => Pos2::new((*x as f32) * unit_px, -(*y as f32) * unit_px),
            TikzCoord::Polar(deg, r) => {
                let rad = deg.to_radians();
                let x = r * rad.cos();
                let y = r * rad.sin();
                Pos2::new((x as f32) * unit_px, -(y as f32) * unit_px)
            }
            TikzCoord::Named(n) => map.get(n).copied().unwrap_or(Pos2::ZERO),
        }
    };

    // Pass 1: Daftarkan seluruh named coordinates & nodes
    for st in &pic.stmts {
        match st {
            TikzStmt::Coordinate { name, coord } => {
                let pt = resolve_raw_pt(coord, &named_pts);
                named_pts.insert(name.clone(), pt);
            }
            TikzStmt::Node {
                name: Some(name),
                coord,
                style,
                label,
            } => {
                let pt = resolve_raw_pt(coord, &named_pts);
                named_pts.insert(name.clone(), pt);
                if style.node_shape != NodeShape::None {
                    let r = (label.chars().count().max(1) as f32 * label_fs * 0.35
                        + label_fs * 0.65)
                        .clamp(12.0, 40.0);
                    node_radii.insert(name.clone(), r);
                }
            }
            _ => {}
        }
    }

    let mut items = Vec::new();
    for st in &pic.stmts {
        match st {
            TikzStmt::Coordinate { .. } => {}
            TikzStmt::Node {
                name,
                coord,
                style,
                label,
            } => {
                let pt = resolve_raw_pt(coord, &named_pts);
                match style.node_shape {
                    NodeShape::Circle => {
                        let r = name
                            .as_ref()
                            .and_then(|n| node_radii.get(n).copied())
                            .unwrap_or(14.0);
                        items.push(MathLayoutItem::Ellipse {
                            center: pt,
                            rx: r,
                            ry: r,
                            fill: apply_fill_opacity(
                                style.fill_color,
                                style.fill_opacity.max(0.15),
                            ),
                            stroke_color: if style.draw_disabled {
                                None
                            } else {
                                Some(style.draw_color.unwrap_or(Color32::from_rgb(35, 38, 46)))
                            },
                            stroke_width: style.stroke_width,
                        });
                    }
                    NodeShape::Rectangle => {
                        let hw = (label.chars().count().max(1) as f32 * label_fs * 0.34 + 10.0)
                            .max(18.0);
                        let hh = (label_fs * 0.85).max(13.0);
                        items.push(MathLayoutItem::Polygon {
                            points: vec![
                                Pos2::new(pt.x - hw, pt.y - hh),
                                Pos2::new(pt.x + hw, pt.y - hh),
                                Pos2::new(pt.x + hw, pt.y + hh),
                                Pos2::new(pt.x - hw, pt.y + hh),
                            ],
                            fill: apply_fill_opacity(
                                style.fill_color,
                                style.fill_opacity.max(0.15),
                            ),
                            stroke_color: if style.draw_disabled {
                                None
                            } else {
                                Some(style.draw_color.unwrap_or(Color32::from_rgb(35, 38, 46)))
                            },
                            stroke_width: style.stroke_width,
                        });
                    }
                    NodeShape::None => {}
                }
                emit_label(
                    &mut items,
                    pt,
                    label,
                    label_fs,
                    style.node_anchor,
                    style.text_color,
                    6.0,
                );
            }
            TikzStmt::DrawPath { style, segments } => {
                let mut cur_pt = Pos2::ZERO;
                let mut cur_name: Option<String> = None;
                let mut poly_pts: Vec<Pos2> = Vec::new();
                let mut poly_closed = false;
                let mut explicit_segments: Vec<(Pos2, Pos2, Option<String>, Option<String>)> =
                    Vec::new();
                let mut inline_nodes: Vec<(Pos2, Pos2, InlinePathNode)> = Vec::new();

                for seg in segments {
                    match seg {
                        PathSegment::MoveTo(c) => {
                            if poly_pts.len() >= 2 && (style.fill_color.is_some() || poly_closed) {
                                items.push(MathLayoutItem::Polygon {
                                    points: std::mem::take(&mut poly_pts),
                                    fill: apply_fill_opacity(style.fill_color, style.fill_opacity),
                                    stroke_color: if style.draw_disabled {
                                        None
                                    } else {
                                        style.draw_color
                                    },
                                    stroke_width: style.stroke_width,
                                });
                            }
                            poly_pts.clear();
                            poly_closed = false;
                            cur_pt = resolve_raw_pt(c, &named_pts);
                            cur_name = match c {
                                TikzCoord::Named(n) => Some(n.clone()),
                                _ => None,
                            };
                            poly_pts.push(cur_pt);
                        }
                        PathSegment::LineTo(c, opt_node) => {
                            let next_pt = resolve_raw_pt(c, &named_pts);
                            let next_name = match c {
                                TikzCoord::Named(n) => Some(n.clone()),
                                _ => None,
                            };
                            if let Some(inode) = opt_node {
                                inline_nodes.push((cur_pt, next_pt, inode.clone()));
                            }
                            explicit_segments.push((
                                cur_pt,
                                next_pt,
                                cur_name.clone(),
                                next_name.clone(),
                            ));
                            poly_pts.push(next_pt);
                            cur_pt = next_pt;
                            cur_name = next_name;
                        }
                        PathSegment::Cycle => {
                            if poly_pts.len() >= 2 {
                                let first = poly_pts[0];
                                explicit_segments.push((cur_pt, first, cur_name.clone(), None));
                                poly_closed = true;
                            }
                        }
                        PathSegment::Circle(r) => {
                            let r_px = (*r as f32) * unit_px;
                            items.push(MathLayoutItem::Ellipse {
                                center: cur_pt,
                                rx: r_px,
                                ry: r_px,
                                fill: apply_fill_opacity(style.fill_color, style.fill_opacity),
                                stroke_color: if style.draw_disabled {
                                    None
                                } else {
                                    Some(style.draw_color.unwrap_or(Color32::from_rgb(30, 34, 42)))
                                },
                                stroke_width: style.stroke_width,
                            });
                        }
                        PathSegment::Ellipse(rx, ry) => {
                            items.push(MathLayoutItem::Ellipse {
                                center: cur_pt,
                                rx: (*rx as f32) * unit_px,
                                ry: (*ry as f32) * unit_px,
                                fill: apply_fill_opacity(style.fill_color, style.fill_opacity),
                                stroke_color: if style.draw_disabled {
                                    None
                                } else {
                                    Some(style.draw_color.unwrap_or(Color32::from_rgb(30, 34, 42)))
                                },
                                stroke_width: style.stroke_width,
                            });
                        }
                        PathSegment::Rectangle(c2) => {
                            let p2 = resolve_raw_pt(c2, &named_pts);
                            items.push(MathLayoutItem::Polygon {
                                points: vec![
                                    Pos2::new(cur_pt.x, cur_pt.y),
                                    Pos2::new(p2.x, cur_pt.y),
                                    Pos2::new(p2.x, p2.y),
                                    Pos2::new(cur_pt.x, p2.y),
                                ],
                                fill: apply_fill_opacity(style.fill_color, style.fill_opacity),
                                stroke_color: if style.draw_disabled {
                                    None
                                } else {
                                    Some(style.draw_color.unwrap_or(Color32::from_rgb(30, 34, 42)))
                                },
                                stroke_width: style.stroke_width,
                            });
                        }
                        PathSegment::Arc {
                            start_deg,
                            end_deg,
                            rx,
                            ry,
                        } => {
                            let rx_px = (*rx as f32) * unit_px;
                            let ry_px = (*ry as f32) * unit_px;
                            let a0 = start_deg.to_radians() as f32;
                            let a1 = end_deg.to_radians() as f32;
                            let cx = cur_pt.x - rx_px * a0.cos();
                            let cy = cur_pt.y + ry_px * a0.sin();
                            let steps = 28;
                            let mut arc_pts = Vec::with_capacity(steps + 1);
                            for k in 0..=steps {
                                let t = k as f32 / (steps as f32);
                                let a = a0 + (a1 - a0) * t;
                                arc_pts.push(Pos2::new(cx + rx_px * a.cos(), cy - ry_px * a.sin()));
                            }
                            if let Some(last) = arc_pts.last().copied() {
                                cur_pt = last;
                            }
                            items.push(MathLayoutItem::Polyline {
                                points: arc_pts,
                                stroke_width: style.stroke_width,
                                color: style.draw_color,
                                dash: style.dash,
                                arrow_start: style.arrow_start,
                                arrow_end: style.arrow_end,
                            });
                        }
                        PathSegment::Grid(c2) => {
                            let p2 = resolve_raw_pt(c2, &named_pts);
                            let step_px = (style.step.unwrap_or(1.0) as f32) * unit_px;
                            let min_x = cur_pt.x.min(p2.x);
                            let max_x = cur_pt.x.max(p2.x);
                            let min_y = cur_pt.y.min(p2.y);
                            let max_y = cur_pt.y.max(p2.y);
                            let grid_col = style
                                .draw_color
                                .unwrap_or(Color32::from_rgba_unmultiplied(160, 168, 180, 160));
                            let mut gx = min_x;
                            let mut g_cnt = 0;
                            while gx <= max_x + 0.5 && g_cnt < 100 {
                                items.push(MathLayoutItem::StyledLine {
                                    start: Pos2::new(gx, min_y),
                                    end: Pos2::new(gx, max_y),
                                    stroke_width: 0.7,
                                    color: Some(grid_col),
                                    dash: MathLineDash::Solid,
                                    arrow_start: false,
                                    arrow_end: false,
                                });
                                gx += step_px.max(6.0);
                                g_cnt += 1;
                            }
                            let mut gy = min_y;
                            g_cnt = 0;
                            while gy <= max_y + 0.5 && g_cnt < 100 {
                                items.push(MathLayoutItem::StyledLine {
                                    start: Pos2::new(min_x, gy),
                                    end: Pos2::new(max_x, gy),
                                    stroke_width: 0.7,
                                    color: Some(grid_col),
                                    dash: MathLineDash::Solid,
                                    arrow_start: false,
                                    arrow_end: false,
                                });
                                gy += step_px.max(6.0);
                                g_cnt += 1;
                            }
                        }
                        PathSegment::PlotExpr {
                            expr,
                            domain,
                            samples,
                        } => {
                            let n = (*samples).clamp(8, 300);
                            let (a, b) = *domain;
                            let mut run = Vec::new();
                            if let Some(compiled) = CompiledMathExpr::compile(expr) {
                                for k in 0..n {
                                    let t = k as f64 / ((n - 1) as f64);
                                    let xv = a + (b - a) * t;
                                    if let Some(yv) = compiled.eval_1d(xv) {
                                        run.push(Pos2::new(
                                            (xv as f32) * unit_px,
                                            -(yv as f32) * unit_px,
                                        ));
                                    } else if run.len() >= 2 {
                                        items.push(MathLayoutItem::Polyline {
                                            points: std::mem::take(&mut run),
                                            stroke_width: style.stroke_width,
                                            color: style.draw_color,
                                            dash: style.dash,
                                            arrow_start: false,
                                            arrow_end: false,
                                        });
                                    } else {
                                        run.clear();
                                    }
                                }
                            }
                            if run.len() >= 2 {
                                items.push(MathLayoutItem::Polyline {
                                    points: run,
                                    stroke_width: style.stroke_width,
                                    color: style.draw_color,
                                    dash: style.dash,
                                    arrow_start: style.arrow_start,
                                    arrow_end: style.arrow_end,
                                });
                            }
                        }
                        PathSegment::PlotCoords(pts) => {
                            let mapped: Vec<Pos2> = pts
                                .iter()
                                .map(|&(x, y)| {
                                    Pos2::new((x as f32) * unit_px, -(y as f32) * unit_px)
                                })
                                .collect();
                            if mapped.len() >= 2 {
                                items.push(MathLayoutItem::Polyline {
                                    points: mapped,
                                    stroke_width: style.stroke_width,
                                    color: style.draw_color,
                                    dash: style.dash,
                                    arrow_start: style.arrow_start,
                                    arrow_end: style.arrow_end,
                                });
                            }
                        }
                    }
                }

                if style.fill_color.is_some() && poly_pts.len() >= 3 {
                    items.push(MathLayoutItem::Polygon {
                        points: poly_pts,
                        fill: apply_fill_opacity(style.fill_color, style.fill_opacity),
                        stroke_color: None,
                        stroke_width: style.stroke_width,
                    });
                }

                if !style.draw_disabled {
                    for (idx, (mut p1, mut p2, n1, n2)) in
                        explicit_segments.iter().cloned().enumerate()
                    {
                        // Potong ujung garis jika menghubungkan node berbentuk lingkaran agar panah menyentuh tepi
                        let dir = p2 - p1;
                        let len = dir.length();
                        if len > 1e-3 {
                            let u = dir / len;
                            if let Some(ref name1) = n1
                                && let Some(&r1) = node_radii.get(name1)
                                && len > r1 * 1.4
                            {
                                p1 += u * r1;
                            }
                            if let Some(ref name2) = n2
                                && let Some(&r2) = node_radii.get(name2)
                                && len > r2 * 1.4
                            {
                                p2 -= u * r2;
                            }
                        }
                        let is_first = idx == 0;
                        let is_last = idx + 1 == explicit_segments.len();
                        items.push(MathLayoutItem::StyledLine {
                            start: p1,
                            end: p2,
                            stroke_width: style.stroke_width,
                            color: style.draw_color,
                            dash: style.dash,
                            arrow_start: style.arrow_start && is_first,
                            arrow_end: style.arrow_end && is_last,
                        });
                    }
                }

                for (p1, p2, inode) in inline_nodes {
                    let t = inode.style.node_pos.unwrap_or(0.5);
                    let pos = p1.lerp(p2, t);
                    let mut anchor = inode.style.node_anchor;
                    if anchor == NodeAnchor::Center {
                        anchor = NodeAnchor::Above;
                    }
                    emit_label(
                        &mut items,
                        pos,
                        &inode.label,
                        label_fs,
                        anchor,
                        inode.style.text_color,
                        5.0,
                    );
                }
            }
            TikzStmt::EmbeddedAxis(ax) => {
                items.extend(layout_axis_plot(ax, font_size));
            }
        }
    }
    items
}
