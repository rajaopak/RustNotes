use super::layout_3d::layout_axis_plot_3d;
use super::layout_tikz::{
    apply_fill_opacity, clean_inline_label, compute_nice_ticks, emit_label, format_tick,
    layout_tikzpicture,
};
use super::types::{
    AddPlotSource, AddPlotSpec, AxisLinesMode, AxisPlot, DiagramSpec, PathSegment, PlotMark,
    TikzCoord, TikzStmt,
};
use crate::geometry::math::ast::MathLineDash;
use crate::geometry::math::expr::CompiledMathExpr;
use crate::geometry::math::layout::MathLayoutItem;
use crate::geometry::math::table;
use eframe::egui::{Color32, Pos2};

pub(super) fn layout_axis_plot(ax: &AxisPlot, font_size: f32) -> Vec<MathLayoutItem> {
    if ax.plots.iter().any(AddPlotSpec::is_3d) {
        return layout_axis_plot_3d(ax, font_size);
    }

    let plot_w = (font_size * 15.0).clamp(110.0, 1200.0);
    let plot_h = (font_size * 10.5).clamp(78.0, 840.0);
    let label_fs = (font_size * 0.72).clamp(6.0, 64.0);
    let tick_fs = (font_size * 0.62).clamp(5.0, 52.0);
    let margin_left = (font_size * 2.1).max(24.0);
    let margin_top = if ax.title.is_some() {
        (font_size * 1.4).max(16.0)
    } else {
        (font_size * 0.6).max(6.0)
    };
    let plot_rect_min = Pos2::new(margin_left, margin_top);
    let plot_rect_max = Pos2::new(margin_left + plot_w, margin_top + plot_h);

    // 1. Sampel seluruh plot untuk menentukan rentang X dan Y
    struct SampledSeries<'a> {
        spec: &'a AddPlotSpec,
        runs: Vec<Vec<(f64, f64)>>,
        raw_pts: Vec<(f64, f64)>,
    }

    let mut series_list = Vec::with_capacity(ax.plots.len());
    let mut data_xmin = f64::INFINITY;
    let mut data_xmax = f64::NEG_INFINITY;
    let mut data_ymin = f64::INFINITY;
    let mut data_ymax = f64::NEG_INFINITY;

    for pspec in &ax.plots {
        let mut runs: Vec<Vec<(f64, f64)>> = Vec::new();
        let mut raw_pts = Vec::new();
        match &pspec.source {
            AddPlotSource::Expression(expr) => {
                let (d0, d1) = pspec.style.domain.unwrap_or(ax.domain);
                let d0 = ax.xmin.unwrap_or(d0);
                let d1 = ax.xmax.unwrap_or(d1);
                let n = pspec.style.samples.unwrap_or(ax.samples).clamp(8, 400);
                let mut cur_run: Vec<(f64, f64)> = Vec::new();
                if let Some(compiled) = CompiledMathExpr::compile(expr) {
                    for k in 0..n {
                        let t = k as f64 / ((n - 1) as f64);
                        let xv = d0 + (d1 - d0) * t;
                        if let Some(yv) = compiled.eval_1d(xv)
                            && yv.abs() < 1e5
                        {
                            cur_run.push((xv, yv));
                            raw_pts.push((xv, yv));
                            data_xmin = data_xmin.min(xv);
                            data_xmax = data_xmax.max(xv);
                            data_ymin = data_ymin.min(yv);
                            data_ymax = data_ymax.max(yv);
                        } else if !cur_run.is_empty() {
                            runs.push(std::mem::take(&mut cur_run));
                        }
                    }
                }
                if !cur_run.is_empty() {
                    runs.push(cur_run);
                }
            }
            AddPlotSource::Coordinates(pts) => {
                let mut cur_run = Vec::new();
                for &(xv, yv) in pts {
                    if xv.is_finite() && yv.is_finite() {
                        cur_run.push((xv, yv));
                        raw_pts.push((xv, yv));
                        data_xmin = data_xmin.min(xv);
                        data_xmax = data_xmax.max(xv);
                        data_ymin = data_ymin.min(yv);
                        data_ymax = data_ymax.max(yv);
                    }
                }
                if !cur_run.is_empty() {
                    runs.push(cur_run);
                }
            }
            AddPlotSource::Surface3D(_)
            | AddPlotSource::Parametric3D(..)
            | AddPlotSource::Coordinates3D(_) => {}
        }
        series_list.push(SampledSeries {
            spec: pspec,
            runs,
            raw_pts,
        });
    }

    let xmin = ax.xmin.unwrap_or_else(|| {
        if data_xmin.is_finite() {
            data_xmin
        } else {
            ax.domain.0
        }
    });
    let xmax = ax.xmax.unwrap_or_else(|| {
        if data_xmax.is_finite() && data_xmax > xmin {
            data_xmax
        } else {
            xmin + 10.0
        }
    });

    let mut ymin = ax.ymin.unwrap_or_else(|| {
        if data_ymin.is_finite() {
            if ax.ybar || ax.plots.iter().any(|p| p.style.ybar) {
                data_ymin.min(0.0)
            } else {
                data_ymin
            }
        } else {
            -5.0
        }
    });
    let mut ymax = ax.ymax.unwrap_or_else(|| {
        if data_ymax.is_finite() {
            data_ymax
        } else {
            5.0
        }
    });
    if (ymax - ymin).abs() < 1e-6 {
        ymin -= 1.0;
        ymax += 1.0;
    } else if ax.ymin.is_none() || ax.ymax.is_none() {
        let pad = (ymax - ymin) * 0.08;
        if ax.ymin.is_none() && !(ax.ybar && (ymin - 0.0).abs() < 1e-9) {
            ymin -= pad;
        }
        if ax.ymax.is_none() {
            ymax += pad;
        }
    }

    let to_px = |xv: f64, yv: f64| -> Pos2 {
        let tx = ((xv - xmin) / (xmax - xmin).max(1e-9)) as f32;
        let ty = ((yv - ymin) / (ymax - ymin).max(1e-9)) as f32;
        Pos2::new(plot_rect_min.x + tx * plot_w, plot_rect_max.y - ty * plot_h)
    };

    let mut items = Vec::new();
    let x_ticks = compute_nice_ticks(xmin, xmax, 6);
    let y_ticks = compute_nice_ticks(ymin, ymax, 5);

    // 2. Grid lines
    if ax.grid {
        let grid_col = Some(Color32::from_rgba_unmultiplied(155, 162, 174, 130));
        for &xt in &x_ticks {
            let sx = to_px(xt, ymin).x;
            if sx >= plot_rect_min.x - 0.5 && sx <= plot_rect_max.x + 0.5 {
                items.push(MathLayoutItem::StyledLine {
                    start: Pos2::new(sx, plot_rect_min.y),
                    end: Pos2::new(sx, plot_rect_max.y),
                    stroke_width: 0.75,
                    color: grid_col,
                    dash: MathLineDash::Dotted,
                    arrow_start: false,
                    arrow_end: false,
                });
            }
        }
        for &yt in &y_ticks {
            let sy = to_px(xmin, yt).y;
            if sy >= plot_rect_min.y - 0.5 && sy <= plot_rect_max.y + 0.5 {
                items.push(MathLayoutItem::StyledLine {
                    start: Pos2::new(plot_rect_min.x, sy),
                    end: Pos2::new(plot_rect_max.x, sy),
                    stroke_width: 0.75,
                    color: grid_col,
                    dash: MathLineDash::Dotted,
                    arrow_start: false,
                    arrow_end: false,
                });
            }
        }
    }

    // 3. Sumbu X dan Y + ticks
    let axis_col = None;
    let x_axis_y = if ax.axis_lines == AxisLinesMode::Middle && ymin < 0.0 && ymax > 0.0 {
        to_px(xmin, 0.0).y
    } else {
        plot_rect_max.y
    };
    let y_axis_x = if ax.axis_lines == AxisLinesMode::Middle && xmin < 0.0 && xmax > 0.0 {
        to_px(0.0, ymin).x
    } else {
        plot_rect_min.x
    };

    match ax.axis_lines {
        AxisLinesMode::Box => {
            items.push(MathLayoutItem::Polygon {
                points: vec![
                    plot_rect_min,
                    Pos2::new(plot_rect_max.x, plot_rect_min.y),
                    plot_rect_max,
                    Pos2::new(plot_rect_min.x, plot_rect_max.y),
                ],
                fill: None,
                stroke_color: axis_col,
                stroke_width: 1.2,
            });
        }
        AxisLinesMode::Middle | AxisLinesMode::Left => {
            items.push(MathLayoutItem::StyledLine {
                start: Pos2::new(plot_rect_min.x, x_axis_y),
                end: Pos2::new(plot_rect_max.x + 8.0, x_axis_y),
                stroke_width: 1.3,
                color: axis_col,
                dash: MathLineDash::Solid,
                arrow_start: false,
                arrow_end: true,
            });
            items.push(MathLayoutItem::StyledLine {
                start: Pos2::new(y_axis_x, plot_rect_max.y),
                end: Pos2::new(y_axis_x, plot_rect_min.y - 8.0),
                stroke_width: 1.3,
                color: axis_col,
                dash: MathLineDash::Solid,
                arrow_start: false,
                arrow_end: true,
            });
        }
    }

    for &xt in &x_ticks {
        let sx = to_px(xt, ymin).x;
        if ax.axis_lines == AxisLinesMode::Middle && xt.abs() < 1e-6 && (xmin < 0.0 && xmax > 0.0) {
            continue;
        }
        items.push(MathLayoutItem::StyledLine {
            start: Pos2::new(sx, x_axis_y - 3.0),
            end: Pos2::new(sx, x_axis_y + 3.0),
            stroke_width: 1.0,
            color: axis_col,
            dash: MathLineDash::Solid,
            arrow_start: false,
            arrow_end: false,
        });
        let t_lbl = format_tick(xt);
        let tw = t_lbl.chars().count() as f32 * tick_fs * 0.52;
        items.push(MathLayoutItem::ColoredGlyph {
            text: t_lbl,
            font_size: tick_fs,
            is_italic: false,
            is_bold: false,
            pos: Pos2::new(sx - tw * 0.5, x_axis_y + 4.5),
            color: axis_col,
        });
    }
    for &yt in &y_ticks {
        let sy = to_px(xmin, yt).y;
        if ax.axis_lines == AxisLinesMode::Middle && yt.abs() < 1e-6 && (ymin < 0.0 && ymax > 0.0) {
            continue;
        }
        items.push(MathLayoutItem::StyledLine {
            start: Pos2::new(y_axis_x - 3.0, sy),
            end: Pos2::new(y_axis_x + 3.0, sy),
            stroke_width: 1.0,
            color: axis_col,
            dash: MathLineDash::Solid,
            arrow_start: false,
            arrow_end: false,
        });
        let t_lbl = format_tick(yt);
        let tw = t_lbl.chars().count() as f32 * tick_fs * 0.54;
        items.push(MathLayoutItem::ColoredGlyph {
            text: t_lbl,
            font_size: tick_fs,
            is_italic: false,
            is_bold: false,
            pos: Pos2::new(y_axis_x - tw - 6.0, sy - tick_fs * 0.55),
            color: axis_col,
        });
    }

    // 4. Kurva / Batang / Penanda
    for s in &series_list {
        let series_col = s
            .spec
            .style
            .draw_color
            .unwrap_or(Color32::from_rgb(24, 110, 214));
        if s.spec.style.ybar {
            let zero_y = to_px(xmin, 0.0).y.clamp(plot_rect_min.y, plot_rect_max.y);
            let bar_w = (plot_w / (s.raw_pts.len().max(1) as f32 * 2.0))
                .clamp(4.0, (plot_w * 0.25).max(8.0));
            let fill_c = apply_fill_opacity(Some(series_col), 0.72);
            for &(xv, yv) in &s.raw_pts {
                if xv < xmin || xv > xmax {
                    continue;
                }
                let pt = to_px(xv, yv.clamp(ymin, ymax));
                let y_top = pt.y.min(zero_y);
                let y_bot = pt.y.max(zero_y);
                items.push(MathLayoutItem::Polygon {
                    points: vec![
                        Pos2::new(pt.x - bar_w * 0.5, y_top),
                        Pos2::new(pt.x + bar_w * 0.5, y_top),
                        Pos2::new(pt.x + bar_w * 0.5, y_bot),
                        Pos2::new(pt.x - bar_w * 0.5, y_bot),
                    ],
                    fill: fill_c,
                    stroke_color: Some(series_col),
                    stroke_width: 1.2,
                });
            }
            continue;
        }

        if !s.spec.style.only_marks {
            for run in &s.runs {
                let mut clipped_seg: Vec<Pos2> = Vec::new();
                let mut prev_in: Option<(f64, f64)> = None;
                for &(xv, yv) in run {
                    let inside = yv >= ymin && yv <= ymax && xv >= xmin && xv <= xmax;
                    if let Some((pxv, pyv)) = prev_in {
                        // Deteksi lompatan asimtot curam (seperti tan(x) atau 1/x)
                        if (yv - pyv).abs() > (ymax - ymin) * 1.4
                            && (yv - ymax) * (pyv - ymin) != 0.0
                        {
                            if clipped_seg.len() >= 2 {
                                items.push(MathLayoutItem::Polyline {
                                    points: std::mem::take(&mut clipped_seg),
                                    stroke_width: s.spec.style.stroke_width,
                                    color: Some(series_col),
                                    dash: s.spec.style.dash,
                                    arrow_start: false,
                                    arrow_end: false,
                                });
                            } else {
                                clipped_seg.clear();
                            }
                        } else if !inside && clipped_seg.len() >= 2 {
                            let edge_p = to_px(xv.clamp(xmin, xmax), yv.clamp(ymin, ymax));
                            clipped_seg.push(edge_p);
                            items.push(MathLayoutItem::Polyline {
                                points: std::mem::take(&mut clipped_seg),
                                stroke_width: s.spec.style.stroke_width,
                                color: Some(series_col),
                                dash: s.spec.style.dash,
                                arrow_start: false,
                                arrow_end: false,
                            });
                        } else if inside && clipped_seg.is_empty() && (pxv >= xmin && pxv <= xmax) {
                            clipped_seg.push(to_px(pxv.clamp(xmin, xmax), pyv.clamp(ymin, ymax)));
                        }
                    }
                    if inside {
                        clipped_seg.push(to_px(xv, yv));
                    } else if clipped_seg.len() >= 2 {
                        items.push(MathLayoutItem::Polyline {
                            points: std::mem::take(&mut clipped_seg),
                            stroke_width: s.spec.style.stroke_width,
                            color: Some(series_col),
                            dash: s.spec.style.dash,
                            arrow_start: false,
                            arrow_end: false,
                        });
                    } else {
                        clipped_seg.clear();
                    }
                    prev_in = Some((xv, yv));
                }
                if clipped_seg.len() >= 2 {
                    items.push(MathLayoutItem::Polyline {
                        points: clipped_seg,
                        stroke_width: s.spec.style.stroke_width,
                        color: Some(series_col),
                        dash: s.spec.style.dash,
                        arrow_start: false,
                        arrow_end: false,
                    });
                }
            }
        }

        if s.spec.style.mark != PlotMark::None || s.spec.style.only_marks {
            let r = 3.2_f32;
            let fill = if s.spec.style.mark == PlotMark::OpenCircle {
                Some(Color32::WHITE)
            } else {
                Some(series_col)
            };
            for &(xv, yv) in &s.raw_pts {
                if xv >= xmin && xv <= xmax && yv >= ymin && yv <= ymax {
                    let pt = to_px(xv, yv);
                    items.push(MathLayoutItem::Ellipse {
                        center: pt,
                        rx: r,
                        ry: r,
                        fill,
                        stroke_color: Some(series_col),
                        stroke_width: 1.2,
                    });
                }
            }
        }
    }

    // Overlay TikZ opsional di dalam axis
    for ov in &ax.overlays {
        match ov {
            TikzStmt::Node {
                coord: TikzCoord::Point(xv, yv),
                style,
                label,
                ..
            } => {
                let pt = to_px(*xv, *yv);
                emit_label(
                    &mut items,
                    pt,
                    label,
                    label_fs,
                    style.node_anchor,
                    style.text_color,
                    4.0,
                );
            }
            TikzStmt::DrawPath { style, segments } => {
                let mut cur = Pos2::ZERO;
                for seg in segments {
                    match seg {
                        PathSegment::MoveTo(TikzCoord::Point(xv, yv)) => cur = to_px(*xv, *yv),
                        PathSegment::LineTo(TikzCoord::Point(xv, yv), _) => {
                            let next = to_px(*xv, *yv);
                            items.push(MathLayoutItem::StyledLine {
                                start: cur,
                                end: next,
                                stroke_width: style.stroke_width,
                                color: style.draw_color,
                                dash: style.dash,
                                arrow_start: style.arrow_start,
                                arrow_end: style.arrow_end,
                            });
                            cur = next;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    // 5. Title & Axis Labels
    if let Some(title) = &ax.title {
        let (clean, _) = clean_inline_label(title);
        let tw = clean.chars().count() as f32 * font_size * 0.48;
        items.push(MathLayoutItem::ColoredGlyph {
            text: clean,
            font_size: (font_size * 0.88).clamp(11.0, 26.0),
            is_italic: false,
            is_bold: true,
            pos: Pos2::new(plot_rect_min.x + (plot_w - tw) * 0.5, 4.0),
            color: axis_col,
        });
    }
    if let Some(xl) = &ax.xlabel {
        let (clean, is_math) = clean_inline_label(xl);
        let tw = clean.chars().count() as f32 * label_fs * 0.52;
        items.push(MathLayoutItem::ColoredGlyph {
            text: clean,
            font_size: label_fs,
            is_italic: is_math,
            is_bold: false,
            pos: Pos2::new(
                plot_rect_min.x + (plot_w - tw) * 0.5,
                plot_rect_max.y + tick_fs + 10.0,
            ),
            color: axis_col,
        });
    }
    if let Some(yl) = &ax.ylabel {
        let (clean, is_math) = clean_inline_label(yl);
        items.push(MathLayoutItem::ColoredGlyph {
            text: clean,
            font_size: label_fs,
            is_italic: is_math,
            is_bold: false,
            pos: Pos2::new(2.0, plot_rect_min.y + plot_h * 0.45),
            color: axis_col,
        });
    }

    // 6. Legend Box
    if !ax.legend_entries.is_empty() {
        let max_len = ax
            .legend_entries
            .iter()
            .map(|e| clean_inline_label(e).0.chars().count())
            .max()
            .unwrap_or(4);
        let max_leg_w = (plot_w * 0.6).max(24.0);
        let min_leg_w = 64.0_f32.min(max_leg_w);
        let leg_w = (max_len as f32 * tick_fs * 0.58 + 28.0).clamp(min_leg_w, max_leg_w);
        let line_h = tick_fs * 1.35;
        let leg_h = ax.legend_entries.len() as f32 * line_h + 8.0;
        let leg_x = plot_rect_max.x - leg_w - 8.0;
        let leg_y = plot_rect_min.y + 8.0;

        items.push(MathLayoutItem::Polygon {
            points: vec![
                Pos2::new(leg_x, leg_y),
                Pos2::new(leg_x + leg_w, leg_y),
                Pos2::new(leg_x + leg_w, leg_y + leg_h),
                Pos2::new(leg_x, leg_y + leg_h),
            ],
            fill: Some(Color32::from_rgba_unmultiplied(255, 255, 255, 220)),
            stroke_color: Some(Color32::from_rgb(175, 182, 194)),
            stroke_width: 0.9,
        });

        for (idx, raw_entry) in ax.legend_entries.iter().enumerate() {
            let ey = leg_y + 5.0 + idx as f32 * line_h;
            let sw_col = ax
                .plots
                .get(idx)
                .and_then(|p| p.style.draw_color)
                .unwrap_or(Color32::from_rgb(24, 110, 214));
            items.push(MathLayoutItem::StyledLine {
                start: Pos2::new(leg_x + 6.0, ey + tick_fs * 0.55),
                end: Pos2::new(leg_x + 20.0, ey + tick_fs * 0.55),
                stroke_width: 2.0,
                color: Some(sw_col),
                dash: ax
                    .plots
                    .get(idx)
                    .map(|p| p.style.dash)
                    .unwrap_or(MathLineDash::Solid),
                arrow_start: false,
                arrow_end: false,
            });
            let (clean_e, is_m) = clean_inline_label(raw_entry);
            items.push(MathLayoutItem::ColoredGlyph {
                text: clean_e,
                font_size: tick_fs,
                is_italic: is_m,
                is_bold: false,
                pos: Pos2::new(leg_x + 24.0, ey),
                color: Some(Color32::from_rgb(35, 38, 45)),
            });
        }
    }

    items
}

/// Menghitung tata letak 2D lengkap untuk diagram geometri (`tikzpicture`) atau grafik (`axis`),
/// menormalisasi bounding box sehingga semua elemen berada rapi pada `[6.0.., 6.0..]`.
pub fn layout_diagram(spec: &DiagramSpec, font_size: f32) -> (Vec<MathLayoutItem>, f32, f32) {
    let mut items = match spec {
        DiagramSpec::Tikz(pic) => layout_tikzpicture(pic, font_size),
        DiagramSpec::Axis(ax) => layout_axis_plot(ax, font_size),
    };
    if items.is_empty() {
        return (items, 40.0, 40.0);
    }

    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;

    for it in &items {
        match it {
            MathLayoutItem::Glyph {
                text,
                font_size: fs,
                pos,
                ..
            }
            | MathLayoutItem::ColoredGlyph {
                text,
                font_size: fs,
                pos,
                ..
            } => {
                let w = text.chars().count() as f32 * fs * 0.58;
                let h = fs * 1.25;
                min_x = min_x.min(pos.x);
                min_y = min_y.min(pos.y);
                max_x = max_x.max(pos.x + w);
                max_y = max_y.max(pos.y + h);
            }
            MathLayoutItem::Line { start, end, .. }
            | MathLayoutItem::StyledLine { start, end, .. } => {
                min_x = min_x.min(start.x).min(end.x);
                min_y = min_y.min(start.y).min(end.y);
                max_x = max_x.max(start.x).max(end.x);
                max_y = max_y.max(start.y).max(end.y);
            }
            MathLayoutItem::Polyline { points, .. } | MathLayoutItem::Polygon { points, .. } => {
                for p in points {
                    min_x = min_x.min(p.x);
                    min_y = min_y.min(p.y);
                    max_x = max_x.max(p.x);
                    max_y = max_y.max(p.y);
                }
            }
            MathLayoutItem::Ellipse { center, rx, ry, .. } => {
                min_x = min_x.min(center.x - rx);
                min_y = min_y.min(center.y - ry);
                max_x = max_x.max(center.x + rx);
                max_y = max_y.max(center.y + ry);
            }
        }
    }

    if !min_x.is_finite() || !min_y.is_finite() {
        return (items, 60.0, 60.0);
    }

    let pad = 10.0_f32;
    let dx = pad - min_x;
    let dy = pad - min_y;
    for it in &mut items {
        table::shift_item(it, dx, dy);
    }
    let w = (max_x - min_x + pad * 2.0).max(24.0);
    let h = (max_y - min_y + pad * 2.0).max(24.0);
    (items, w, h)
}
