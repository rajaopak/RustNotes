use super::path_parser::{
    extract_paren_group, parse_coordinate_pairs, parse_coordinate_triplets, parse_tikz_statements,
    parse_view_angles, skip_ws, split_semicolon_stmts,
};
use super::style_parser::{parse_tikz_style, split_top_level_commas, strip_outer_braces};
use super::types::{
    AddPlotSource, AddPlotSpec, AxisLinesMode, AxisPlot, ColormapKind, TikzStyle,
    parse_colormap_name,
};
use crate::geometry::math::ast::MathParseError;
use crate::geometry::math::expr::eval_const_expr;
use crate::geometry::math::utils::{
    extract_braced_group, extract_bracket_group, strip_latex_comments,
};
use eframe::egui::Color32;

/// Mem-parse lingkungan grafik PGFPlots `\begin{axis}[opts] ... \end{axis}`.
pub fn parse_axis_env(opts: Option<&str>, body: &str) -> Result<AxisPlot, MathParseError> {
    let clean = strip_latex_comments(body);
    let mut plot = AxisPlot {
        title: None,
        xlabel: None,
        ylabel: None,
        zlabel: None,
        xmin: None,
        xmax: None,
        ymin: None,
        ymax: None,
        zmin: None,
        zmax: None,
        grid: false,
        axis_lines: AxisLinesMode::Box,
        domain: (-5.0, 5.0),
        y_domain: None,
        samples: 80,
        samples_y: None,
        view: None,
        colormap: ColormapKind::default(),
        ybar: false,
        plots: Vec::new(),
        legend_entries: Vec::new(),
        overlays: Vec::new(),
    };

    if let Some(o_str) = opts {
        for kv in split_top_level_commas(o_str) {
            let trimmed = kv.trim();
            if let Some((k_raw, v_raw)) = trimmed.split_once('=') {
                let k = k_raw.trim().to_ascii_lowercase();
                let v = strip_outer_braces(v_raw).trim();
                match k.as_str() {
                    "title" => plot.title = Some(v.to_string()),
                    "xlabel" => plot.xlabel = Some(v.to_string()),
                    "ylabel" => plot.ylabel = Some(v.to_string()),
                    "zlabel" => plot.zlabel = Some(v.to_string()),
                    "xmin" => plot.xmin = eval_const_expr(v),
                    "xmax" => plot.xmax = eval_const_expr(v),
                    "ymin" => plot.ymin = eval_const_expr(v),
                    "ymax" => plot.ymax = eval_const_expr(v),
                    "zmin" => plot.zmin = eval_const_expr(v),
                    "zmax" => plot.zmax = eval_const_expr(v),
                    "grid" => plot.grid = !v.eq_ignore_ascii_case("none"),
                    "axis lines" => {
                        plot.axis_lines = match v.to_ascii_lowercase().as_str() {
                            "middle" | "center" => AxisLinesMode::Middle,
                            "left" => AxisLinesMode::Left,
                            _ => AxisLinesMode::Box,
                        };
                    }
                    "domain" => {
                        if let Some((a_s, b_s)) = v.split_once(':')
                            && let (Some(a), Some(b)) = (eval_const_expr(a_s), eval_const_expr(b_s))
                            && b > a
                        {
                            plot.domain = (a, b);
                        }
                    }
                    "y domain" | "domain y" => {
                        if let Some((a_s, b_s)) = v.split_once(':')
                            && let (Some(a), Some(b)) = (eval_const_expr(a_s), eval_const_expr(b_s))
                            && b > a
                        {
                            plot.y_domain = Some((a, b));
                        }
                    }
                    "samples" => {
                        if let Ok(n) = v.parse::<usize>() {
                            plot.samples = n.clamp(6, 400);
                        }
                    }
                    "samples y" => {
                        if let Ok(n) = v.parse::<usize>() {
                            plot.samples_y = Some(n.clamp(6, 64));
                        }
                    }
                    "view" => {
                        if let Some(angles) = parse_view_angles(v_raw) {
                            plot.view = Some(angles);
                        }
                    }
                    "colormap" | "colormap name" => {
                        if let Some(cm) = parse_colormap_name(v) {
                            plot.colormap = cm;
                        }
                    }
                    _ => {
                        if let Some(cm) = parse_colormap_name(&k) {
                            plot.colormap = cm;
                        }
                    }
                }
            } else if trimmed.eq_ignore_ascii_case("ybar") {
                plot.ybar = true;
            } else if let Some(cm) = parse_colormap_name(trimmed) {
                plot.colormap = cm;
            }
        }
    }

    let palette = [
        Color32::from_rgb(24, 110, 214),
        Color32::from_rgb(220, 48, 56),
        Color32::from_rgb(34, 154, 72),
        Color32::from_rgb(235, 118, 22),
        Color32::from_rgb(128, 62, 200),
    ];

    for raw_stmt in split_semicolon_stmts(&clean) {
        let s = raw_stmt.trim();
        let is_addplot3 = s.starts_with(r"\addplot3");
        if is_addplot3 || s.starts_with(r"\addplot") {
            let mut i = if is_addplot3 {
                r"\addplot3".len()
            } else {
                r"\addplot".len()
            };
            if s[i..].starts_with('+') {
                i += 1;
            }
            i = skip_ws(s, i);
            let default_col = palette[plot.plots.len() % palette.len()];
            let mut style = TikzStyle {
                draw_color: Some(default_col),
                stroke_width: 2.0,
                ..Default::default()
            };
            if i < s.len()
                && s[i..].starts_with('[')
                && let Some((opts_s, adv)) = extract_bracket_group(s, i)
            {
                style = parse_tikz_style(&opts_s, true, false);
                if style.draw_color.is_none() && !style.draw_disabled {
                    style.draw_color = Some(default_col);
                }
                if opts_s.trim().is_empty()
                    || !opts_s.contains("thick")
                        && !opts_s.contains("thin")
                        && !opts_s.contains("line width")
                {
                    style.stroke_width = 2.0;
                }
                i = skip_ws(s, i + adv);
            }
            if plot.ybar {
                style.ybar = true;
            }
            if style.ybar && style.fill_color.is_none() {
                style.fill_color = style.draw_color.or(Some(default_col));
            }
            if let Some(after_kw) = s[i..].strip_prefix("expression") {
                let offset = s.len() - after_kw.len();
                i = skip_ws(s, offset);
            }

            if is_addplot3 {
                if i < s.len() && s[i..].starts_with("coordinates") {
                    i = skip_ws(s, i + "coordinates".len());
                    if let Some((coords_str, _)) = extract_braced_group(s, i) {
                        let pts = parse_coordinate_triplets(&coords_str)?;
                        plot.plots.push(AddPlotSpec {
                            style,
                            source: AddPlotSource::Coordinates3D(pts),
                        });
                    }
                } else if i < s.len() && s[i..].starts_with('(') {
                    if let Some((tuple_str, _)) = extract_paren_group(s, i) {
                        let parts = split_top_level_commas(&tuple_str);
                        if parts.len() >= 3 {
                            plot.plots.push(AddPlotSpec {
                                style,
                                source: AddPlotSource::Parametric3D(
                                    strip_outer_braces(parts[0].trim()).to_string(),
                                    strip_outer_braces(parts[1].trim()).to_string(),
                                    strip_outer_braces(parts[2].trim()).to_string(),
                                ),
                            });
                        }
                    }
                } else {
                    if !style.surf && !style.mesh && !style.only_marks {
                        style.surf = true;
                    }
                    if i < s.len() && s[i..].starts_with('{') {
                        if let Some((expr_str, _)) = extract_braced_group(s, i) {
                            plot.plots.push(AddPlotSpec {
                                style,
                                source: AddPlotSource::Surface3D(expr_str),
                            });
                        }
                    } else {
                        let expr_str = s[i..].trim().to_string();
                        if !expr_str.is_empty() {
                            plot.plots.push(AddPlotSpec {
                                style,
                                source: AddPlotSource::Surface3D(expr_str),
                            });
                        }
                    }
                }
            } else if i < s.len() && s[i..].starts_with("coordinates") {
                i = skip_ws(s, i + "coordinates".len());
                if let Some((coords_str, _)) = extract_braced_group(s, i) {
                    let pts = parse_coordinate_pairs(&coords_str)?;
                    plot.plots.push(AddPlotSpec {
                        style,
                        source: AddPlotSource::Coordinates(pts),
                    });
                }
            } else if i < s.len() && s[i..].starts_with('{') {
                if let Some((expr_str, _)) = extract_braced_group(s, i) {
                    plot.plots.push(AddPlotSpec {
                        style,
                        source: AddPlotSource::Expression(expr_str),
                    });
                }
            } else {
                let expr_str = s[i..].trim().to_string();
                if !expr_str.is_empty() {
                    plot.plots.push(AddPlotSpec {
                        style,
                        source: AddPlotSource::Expression(expr_str),
                    });
                }
            }
        } else if let Some(after_leg) = s.strip_prefix(r"\legend") {
            let trimmed_after = after_leg.trim_start();
            if let Some((inner, _)) = extract_braced_group(trimmed_after, 0) {
                for entry in split_top_level_commas(&inner) {
                    plot.legend_entries.push(entry);
                }
            }
        } else if let Some(after_le) = s.strip_prefix(r"\addlegendentry") {
            let trimmed_after = after_le.trim_start();
            if let Some((inner, _)) = extract_braced_group(trimmed_after, 0) {
                plot.legend_entries.push(inner.trim().to_string());
            }
        } else if (s.starts_with(r"\draw")
            || s.starts_with(r"\fill")
            || s.starts_with(r"\node")
            || s.starts_with(r"\coordinate"))
            && let Ok(mut parsed) = parse_tikz_statements(vec![s.to_string()])
        {
            plot.overlays.append(&mut parsed);
        }
    }

    if plot.plots.is_empty() && plot.overlays.is_empty() {
        return Err(MathParseError {
            message: "Blok \\begin{axis} tidak memiliki \\addplot".into(),
            position: 0,
        });
    }

    Ok(plot)
}
