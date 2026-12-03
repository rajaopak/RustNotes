use super::ast::MathLineDash;
use super::layout::{MathLayout, MathLayoutItem};
use super::utils::escape_xml;
use eframe::egui::{Color32, Pos2};

impl MathLayout {
    /// Menghasilkan markup elemen vektor SVG untuk formula matematika, tabel, grafik, dan geometri
    pub fn to_svg(&self, x: f32, y: f32, color: &crate::model::ColorData, rotation: f32) -> String {
        let mut out = String::new();
        let fmt_color = |c: Color32| -> String {
            format!(
                "rgba({},{},{},{:.3})",
                c.r(),
                c.g(),
                c.b(),
                c.a() as f32 / 255.0
            )
        };
        let default_col_c = Color32::from_rgba_unmultiplied(color.r, color.g, color.b, color.a);
        let default_col = fmt_color(default_col_c);

        let has_rot = rotation.abs() > 1e-4;
        if has_rot {
            let cx = x + self.width * 0.5;
            let cy = y + self.height * 0.5;
            out.push_str(&format!(
                "<g transform=\"rotate({:.2} {:.1} {:.1})\">\n",
                rotation.to_degrees(),
                cx,
                cy
            ));
        }

        let dash_attr = |dash: MathLineDash| -> &'static str {
            match dash {
                MathLineDash::Solid => "",
                MathLineDash::Dashed => " stroke-dasharray=\"5,4\"",
                MathLineDash::Dotted => " stroke-dasharray=\"2,3\"",
            }
        };

        let emit_svg_arrow = |out: &mut String, tip: Pos2, from: Pos2, sw: f32, col_str: &str| {
            let dir = tip - from;
            let len = dir.length();
            if len <= 1e-3 {
                return;
            }
            let u = dir / len;
            let perp = egui::Vec2::new(-u.y, u.x);
            let head_len = 7.5_f32.max(sw * 3.0).clamp(5.0, 14.0);
            let half_w = head_len * 0.42;
            let base = tip - u * head_len;
            let p_a = base + perp * half_w;
            let p_b = base - perp * half_w;
            out.push_str(&format!(
                "<polygon points=\"{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"{col_str}\"/>\n",
                x + tip.x,
                y + tip.y,
                x + p_a.x,
                y + p_a.y,
                x + p_b.x,
                y + p_b.y,
            ));
        };

        for item in &self.items {
            match item {
                MathLayoutItem::Glyph {
                    text,
                    font_size,
                    is_italic,
                    pos,
                } => {
                    let gx = x + pos.x;
                    let gy = y + pos.y + font_size * 0.8;
                    let italic_attr = if *is_italic {
                        " font-style=\"italic\""
                    } else {
                        ""
                    };
                    out.push_str(&format!(
                        "<text x=\"{gx:.1}\" y=\"{gy:.1}\" font-family=\"serif\" font-size=\"{font_size:.1}\" fill=\"{default_col}\"{italic_attr}>{}</text>\n",
                        escape_xml(text)
                    ));
                }
                MathLayoutItem::ColoredGlyph {
                    text,
                    font_size,
                    is_italic,
                    is_bold,
                    pos,
                    color: item_col,
                } => {
                    let gx = x + pos.x;
                    let gy = y + pos.y + font_size * 0.8;
                    let col_str = item_col
                        .map(fmt_color)
                        .unwrap_or_else(|| default_col.clone());
                    let italic_attr = if *is_italic {
                        " font-style=\"italic\""
                    } else {
                        ""
                    };
                    let bold_attr = if *is_bold {
                        " font-weight=\"bold\""
                    } else {
                        ""
                    };
                    let ff = if *is_italic { "serif" } else { "sans-serif" };
                    out.push_str(&format!(
                        "<text x=\"{gx:.1}\" y=\"{gy:.1}\" font-family=\"{ff}\" font-size=\"{font_size:.1}\" fill=\"{col_str}\"{italic_attr}{bold_attr}>{}</text>\n",
                        escape_xml(text)
                    ));
                }
                MathLayoutItem::Line {
                    start,
                    end,
                    stroke_width,
                } => {
                    out.push_str(&format!(
                        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{default_col}\" stroke-width=\"{stroke_width:.1}\"/>\n",
                        x + start.x,
                        y + start.y,
                        x + end.x,
                        y + end.y
                    ));
                }
                MathLayoutItem::StyledLine {
                    start,
                    end,
                    stroke_width,
                    color: item_col,
                    dash,
                    arrow_start,
                    arrow_end,
                } => {
                    let col_str = item_col
                        .map(fmt_color)
                        .unwrap_or_else(|| default_col.clone());
                    let da = dash_attr(*dash);
                    out.push_str(&format!(
                        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{col_str}\" stroke-width=\"{stroke_width:.1}\"{da}/>\n",
                        x + start.x,
                        y + start.y,
                        x + end.x,
                        y + end.y
                    ));
                    if *arrow_end {
                        emit_svg_arrow(&mut out, *end, *start, *stroke_width, &col_str);
                    }
                    if *arrow_start {
                        emit_svg_arrow(&mut out, *start, *end, *stroke_width, &col_str);
                    }
                }
                MathLayoutItem::Polyline {
                    points,
                    stroke_width,
                    color: item_col,
                    dash,
                    arrow_start,
                    arrow_end,
                } => {
                    if points.len() < 2 {
                        continue;
                    }
                    let col_str = item_col
                        .map(fmt_color)
                        .unwrap_or_else(|| default_col.clone());
                    let da = dash_attr(*dash);
                    let pts_str: String = points
                        .iter()
                        .map(|p| format!("{:.1},{:.1}", x + p.x, y + p.y))
                        .collect::<Vec<_>>()
                        .join(" ");
                    out.push_str(&format!(
                        "<polyline points=\"{pts_str}\" fill=\"none\" stroke=\"{col_str}\" stroke-width=\"{stroke_width:.1}\"{da}/>\n"
                    ));
                    if *arrow_end {
                        let n = points.len();
                        emit_svg_arrow(
                            &mut out,
                            points[n - 1],
                            points[n - 2],
                            *stroke_width,
                            &col_str,
                        );
                    }
                    if *arrow_start {
                        emit_svg_arrow(&mut out, points[0], points[1], *stroke_width, &col_str);
                    }
                }
                MathLayoutItem::Polygon {
                    points,
                    fill,
                    stroke_color,
                    stroke_width,
                } => {
                    if points.len() < 3 {
                        continue;
                    }
                    let fill_str = fill.map(fmt_color).unwrap_or_else(|| "none".into());
                    let stroke_str = stroke_color.map(fmt_color).unwrap_or_else(|| {
                        if fill.is_none() {
                            default_col.clone()
                        } else {
                            "none".into()
                        }
                    });
                    let pts_str: String = points
                        .iter()
                        .map(|p| format!("{:.1},{:.1}", x + p.x, y + p.y))
                        .collect::<Vec<_>>()
                        .join(" ");
                    out.push_str(&format!(
                        "<polygon points=\"{pts_str}\" fill=\"{fill_str}\" stroke=\"{stroke_str}\" stroke-width=\"{stroke_width:.1}\"/>\n"
                    ));
                }
                MathLayoutItem::Ellipse {
                    center,
                    rx,
                    ry,
                    fill,
                    stroke_color,
                    stroke_width,
                } => {
                    let fill_str = fill.map(fmt_color).unwrap_or_else(|| "none".into());
                    let stroke_str = stroke_color.map(fmt_color).unwrap_or_else(|| {
                        if fill.is_none() {
                            default_col.clone()
                        } else {
                            "none".into()
                        }
                    });
                    out.push_str(&format!(
                        "<ellipse cx=\"{:.1}\" cy=\"{:.1}\" rx=\"{rx:.1}\" ry=\"{ry:.1}\" fill=\"{fill_str}\" stroke=\"{stroke_str}\" stroke-width=\"{stroke_width:.1}\"/>\n",
                        x + center.x,
                        y + center.y
                    ));
                }
            }
        }

        if has_rot {
            out.push_str("</g>\n");
        }

        out
    }
}
