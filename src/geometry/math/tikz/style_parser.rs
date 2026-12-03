use super::types::{NodeAnchor, NodeShape, PlotMark, TikzStyle, parse_colormap_name};
use crate::geometry::math::ast::MathLineDash;
use crate::geometry::math::expr::eval_const_expr;
use eframe::egui::Color32;

pub(super) fn named_tikz_color(name: &str) -> Option<Color32> {
    match name.trim().to_ascii_lowercase().as_str() {
        "black" => Some(Color32::from_rgb(25, 28, 34)),
        "white" => Some(Color32::WHITE),
        "red" => Some(Color32::from_rgb(220, 48, 56)),
        "blue" => Some(Color32::from_rgb(24, 110, 214)),
        "green" => Some(Color32::from_rgb(34, 154, 72)),
        "orange" => Some(Color32::from_rgb(235, 118, 22)),
        "purple" | "violet" => Some(Color32::from_rgb(128, 62, 200)),
        "cyan" => Some(Color32::from_rgb(0, 168, 206)),
        "magenta" => Some(Color32::from_rgb(212, 42, 134)),
        "teal" => Some(Color32::from_rgb(0, 140, 132)),
        "brown" => Some(Color32::from_rgb(138, 86, 48)),
        "yellow" | "amber" => Some(Color32::from_rgb(220, 168, 12)),
        "olive" => Some(Color32::from_rgb(112, 130, 42)),
        "pink" => Some(Color32::from_rgb(232, 108, 152)),
        "gray" | "grey" => Some(Color32::from_rgb(130, 136, 146)),
        "darkgray" | "darkgrey" => Some(Color32::from_rgb(76, 82, 92)),
        "lightgray" | "lightgrey" => Some(Color32::from_rgb(205, 210, 218)),
        _ => None,
    }
}

pub(super) fn parse_tikz_color(raw: &str) -> Option<Color32> {
    let parts: Vec<&str> = raw.split('!').collect();
    if parts.len() == 1 {
        return named_tikz_color(parts[0]);
    }
    let c1 = named_tikz_color(parts[0])?;
    let pct = parts[1].trim().parse::<f32>().ok()?.clamp(0.0, 100.0) / 100.0;
    let c2 = if parts.len() >= 3 {
        named_tikz_color(parts[2]).unwrap_or(Color32::WHITE)
    } else {
        Color32::WHITE
    };
    let lerp = |a: u8, b: u8| -> u8 { ((a as f32) * pct + (b as f32) * (1.0 - pct)).round() as u8 };
    Some(Color32::from_rgb(
        lerp(c1.r(), c2.r()),
        lerp(c1.g(), c2.g()),
        lerp(c1.b(), c2.b()),
    ))
}

pub(super) fn split_top_level_commas(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut brace = 0usize;
    let mut paren = 0usize;
    for c in s.chars() {
        match c {
            '{' => {
                brace += 1;
                cur.push(c);
            }
            '}' => {
                brace = brace.saturating_sub(1);
                cur.push(c);
            }
            '(' => {
                paren += 1;
                cur.push(c);
            }
            ')' => {
                paren = paren.saturating_sub(1);
                cur.push(c);
            }
            ',' if brace == 0 && paren == 0 => {
                let t = cur.trim().to_string();
                if !t.is_empty() {
                    out.push(t);
                }
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    let t = cur.trim().to_string();
    if !t.is_empty() {
        out.push(t);
    }
    out
}

pub(super) fn strip_outer_braces(s: &str) -> &str {
    let t = s.trim();
    if t.starts_with('{') && t.ends_with('}') && t.len() >= 2 {
        &t[1..t.len() - 1]
    } else {
        t
    }
}

pub(super) fn parse_length_num(raw: &str) -> Option<f64> {
    let s = raw.trim();
    for (suffix, scale) in [("cm", 1.0), ("mm", 0.1), ("pt", 1.0)] {
        if let Some(num) = s.strip_suffix(suffix) {
            return eval_const_expr(num.trim()).map(|v| v * scale);
        }
    }
    eval_const_expr(s)
}

pub(super) fn parse_tikz_style(
    opts_str: &str,
    default_draw: bool,
    default_fill: bool,
) -> TikzStyle {
    let mut st = TikzStyle {
        draw_disabled: !default_draw,
        ..Default::default()
    };
    let mut explicit_fill_opacity = false;
    let mut saw_bare_color = None;

    for raw_opt in split_top_level_commas(opts_str) {
        let opt = raw_opt.trim();
        if opt.is_empty() {
            continue;
        }
        if let Some((k_raw, v_raw)) = opt.split_once('=') {
            let k = k_raw.trim().to_ascii_lowercase();
            let v = strip_outer_braces(v_raw).trim();
            match k.as_str() {
                "color" => {
                    if let Some(col) = parse_tikz_color(v) {
                        st.draw_color = Some(col);
                        st.text_color = Some(col);
                    }
                }
                "draw" => {
                    if v.eq_ignore_ascii_case("none") {
                        st.draw_disabled = true;
                        st.draw_color = None;
                    } else {
                        st.draw_disabled = false;
                        if let Some(col) = parse_tikz_color(v) {
                            st.draw_color = Some(col);
                        }
                    }
                }
                "fill" => {
                    if v.eq_ignore_ascii_case("none") {
                        st.fill_color = None;
                    } else if let Some(col) = parse_tikz_color(v) {
                        st.fill_color = Some(col);
                    }
                }
                "fill opacity" => {
                    if let Ok(op) = v.parse::<f32>() {
                        st.fill_opacity = op.clamp(0.0, 1.0);
                        explicit_fill_opacity = true;
                    }
                }
                "opacity" => {
                    if let Ok(op) = v.parse::<f32>() {
                        st.fill_opacity = op.clamp(0.0, 1.0);
                        explicit_fill_opacity = true;
                    }
                }
                "text" => {
                    if let Some(col) = parse_tikz_color(v) {
                        st.text_color = Some(col);
                    }
                }
                "line width" => {
                    if let Some(w) = parse_length_num(v) {
                        st.stroke_width = (w as f32).clamp(0.5, 12.0);
                    }
                }
                "pos" => {
                    if let Ok(p) = v.parse::<f32>() {
                        st.node_pos = Some(p.clamp(0.0, 1.0));
                    }
                }
                "mark" => {
                    st.mark = match v {
                        "*" | "circle*" => PlotMark::FilledCircle,
                        "o" | "circle" => PlotMark::OpenCircle,
                        "square*" | "square" => PlotMark::Square,
                        _ => PlotMark::None,
                    };
                }
                "domain" => {
                    if let Some((a_s, b_s)) = v.split_once(':')
                        && let (Some(a), Some(b)) = (eval_const_expr(a_s), eval_const_expr(b_s))
                        && b > a
                    {
                        st.domain = Some((a, b));
                    }
                }
                "y domain" | "domain y" => {
                    if let Some((a_s, b_s)) = v.split_once(':')
                        && let (Some(a), Some(b)) = (eval_const_expr(a_s), eval_const_expr(b_s))
                        && b > a
                    {
                        st.y_domain = Some((a, b));
                    }
                }
                "samples" => {
                    if let Ok(n) = v.parse::<usize>() {
                        st.samples = Some(n.clamp(6, 400));
                    }
                }
                "samples y" => {
                    if let Ok(n) = v.parse::<usize>() {
                        st.samples_y = Some(n.clamp(6, 64));
                    }
                }
                "step" => {
                    if let Some(sv) = parse_length_num(v)
                        && sv > 0.05
                    {
                        st.step = Some(sv);
                    }
                }
                _ => {
                    if let Some(cm) = parse_colormap_name(&k) {
                        st.colormap = Some(cm);
                    }
                }
            }
        } else {
            let low = opt.to_ascii_lowercase();
            match low.as_str() {
                "surf" => st.surf = true,
                "mesh" => st.mesh = true,
                "draw" => st.draw_disabled = false,
                "fill" => {
                    if st.fill_color.is_none() {
                        st.fill_color = Some(Color32::from_rgb(24, 110, 214));
                    }
                }
                "ultra thin" => st.stroke_width = 0.7,
                "very thin" => st.stroke_width = 0.9,
                "thin" => st.stroke_width = 1.15,
                "semithick" => st.stroke_width = 1.6,
                "thick" => st.stroke_width = 2.1,
                "very thick" => st.stroke_width = 2.8,
                "ultra thick" => st.stroke_width = 3.5,
                "dashed" | "densely dashed" | "loosely dashed" => st.dash = MathLineDash::Dashed,
                "dotted" | "densely dotted" | "loosely dotted" => st.dash = MathLineDash::Dotted,
                "solid" => st.dash = MathLineDash::Solid,
                "->" | "-latex" | "-stealth" | "-to" | "->>" => st.arrow_end = true,
                "<-" | "latex-" | "stealth-" | "to-" => st.arrow_start = true,
                "<->" | "latex-latex" | "stealth-stealth" => {
                    st.arrow_start = true;
                    st.arrow_end = true;
                }
                "above" => st.node_anchor = NodeAnchor::Above,
                "below" => st.node_anchor = NodeAnchor::Below,
                "left" => st.node_anchor = NodeAnchor::Left,
                "right" => st.node_anchor = NodeAnchor::Right,
                "above left" => st.node_anchor = NodeAnchor::AboveLeft,
                "above right" => st.node_anchor = NodeAnchor::AboveRight,
                "below left" => st.node_anchor = NodeAnchor::BelowLeft,
                "below right" => st.node_anchor = NodeAnchor::BelowRight,
                "midway" => st.node_pos = Some(0.5),
                "circle" => st.node_shape = NodeShape::Circle,
                "rectangle" => st.node_shape = NodeShape::Rectangle,
                "only marks" => st.only_marks = true,
                "ybar" => st.ybar = true,
                _ => {
                    if let Some(cm) = parse_colormap_name(&low) {
                        st.colormap = Some(cm);
                    } else if let Some(col) = parse_tikz_color(opt) {
                        saw_bare_color = Some(col);
                    }
                }
            }
        }
    }

    if let Some(col) = saw_bare_color {
        if default_fill && st.fill_color.is_none() {
            st.fill_color = Some(col);
        }
        if !st.draw_disabled && st.draw_color.is_none() {
            st.draw_color = Some(col);
        }
        if st.text_color.is_none() {
            st.text_color = Some(col);
        }
    }
    if default_fill && st.fill_color.is_none() {
        st.fill_color = st.draw_color.or(Some(Color32::from_rgb(24, 110, 214)));
    }
    if !explicit_fill_opacity && st.fill_color.is_some() && !default_fill {
        st.fill_opacity = 0.28;
    } else if !explicit_fill_opacity && default_fill && default_draw {
        st.fill_opacity = 0.25;
    }
    st
}
