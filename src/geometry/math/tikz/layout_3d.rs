use super::layout_tikz::{clean_inline_label, compute_nice_ticks, format_tick};
use super::types::{AddPlotSource, AddPlotSpec, AxisPlot, PlotMark, sample_colormap};
use crate::geometry::math::ast::MathLineDash;
use crate::geometry::math::expr::CompiledMathExpr;
use crate::geometry::math::layout::MathLayoutItem;
use eframe::egui::{Color32, Pos2};

pub(super) fn layout_axis_plot_3d(ax: &AxisPlot, font_size: f32) -> Vec<MathLayoutItem> {
    let box_scale = (font_size * 11.2).clamp(90.0, 900.0);
    let label_fs = (font_size * 0.72).clamp(6.0, 64.0);
    let tick_fs = (font_size * 0.56).clamp(5.0, 48.0);

    let (az_deg, el_deg) = ax.view.unwrap_or((-37.5, 30.0));
    let az = (az_deg as f32).to_radians();
    let el = (el_deg as f32).to_radians();

    // Basis ortonormal kamera 3D tangan-kanan (vektor Z mengarah ke atas)
    let eye = (az.sin() * el.cos(), -az.cos() * el.cos(), el.sin());
    let right = (az.cos(), az.sin(), 0.0_f32);
    let up = (-az.sin() * el.sin(), az.cos() * el.sin(), el.cos());

    struct SurfaceGrid<'a> {
        spec: &'a AddPlotSpec,
        nx: usize,
        ny: usize,
        pts: Vec<Option<(f64, f64, f64)>>,
    }

    type Series3D<'a> = (&'a AddPlotSpec, Vec<(f64, f64, f64)>);
    let mut grids: Vec<SurfaceGrid<'_>> = Vec::new();
    let mut param_curves: Vec<Series3D<'_>> = Vec::new();
    let mut scatter_pts: Vec<Series3D<'_>> = Vec::new();

    let mut data_xmin = f64::INFINITY;
    let mut data_xmax = f64::NEG_INFINITY;
    let mut data_ymin = f64::INFINITY;
    let mut data_ymax = f64::NEG_INFINITY;
    let mut data_zmin = f64::INFINITY;
    let mut data_zmax = f64::NEG_INFINITY;

    let mut include_pt = |x: f64, y: f64, z: f64| {
        data_xmin = data_xmin.min(x);
        data_xmax = data_xmax.max(x);
        data_ymin = data_ymin.min(y);
        data_ymax = data_ymax.max(y);
        data_zmin = data_zmin.min(z);
        data_zmax = data_zmax.max(z);
    };

    for pspec in &ax.plots {
        match &pspec.source {
            AddPlotSource::Surface3D(expr) => {
                let (dx0, dx1) = pspec.style.domain.unwrap_or(ax.domain);
                let dx0 = ax.xmin.unwrap_or(dx0);
                let dx1 = ax.xmax.unwrap_or(dx1);
                let (dy0, dy1) = pspec.style.y_domain.or(ax.y_domain).unwrap_or((dx0, dx1));
                let dy0 = ax.ymin.unwrap_or(dy0);
                let dy1 = ax.ymax.unwrap_or(dy1);

                let default_samples = if ax.samples == 80 && pspec.style.samples.is_none() {
                    24
                } else {
                    pspec.style.samples.unwrap_or(ax.samples)
                };
                let nx = default_samples.clamp(6, 32);
                let ny = pspec
                    .style
                    .samples_y
                    .or(ax.samples_y)
                    .unwrap_or(nx)
                    .clamp(6, 32);

                let compiled = CompiledMathExpr::compile(expr);
                let mut pts = Vec::with_capacity(nx * ny);
                for iy in 0..ny {
                    let ty = iy as f64 / ((ny - 1) as f64);
                    let yv = dy0 + (dy1 - dy0) * ty;
                    for ix in 0..nx {
                        let tx = ix as f64 / ((nx - 1) as f64);
                        let xv = dx0 + (dx1 - dx0) * tx;
                        if let Some(zv) = compiled.as_ref().and_then(|c| c.eval_2d(xv, yv))
                            && zv.abs() < 1e6
                        {
                            include_pt(xv, yv, zv);
                            pts.push(Some((xv, yv, zv)));
                        } else {
                            pts.push(None);
                        }
                    }
                }
                grids.push(SurfaceGrid {
                    spec: pspec,
                    nx,
                    ny,
                    pts,
                });
            }
            AddPlotSource::Parametric3D(fx, fy, fz) => {
                let (d0, d1) = pspec.style.domain.unwrap_or(ax.domain);
                let n = pspec.style.samples.unwrap_or(80).clamp(12, 240);
                let mut pts = Vec::with_capacity(n);
                if let (Some(cx), Some(cy), Some(cz)) = (
                    CompiledMathExpr::compile(fx),
                    CompiledMathExpr::compile(fy),
                    CompiledMathExpr::compile(fz),
                ) {
                    for k in 0..n {
                        let tv = d0 + (d1 - d0) * (k as f64 / ((n - 1) as f64));
                        if let (Some(xv), Some(yv), Some(zv)) =
                            (cx.eval_1d(tv), cy.eval_1d(tv), cz.eval_1d(tv))
                        {
                            include_pt(xv, yv, zv);
                            pts.push((xv, yv, zv));
                        }
                    }
                }
                param_curves.push((pspec, pts));
            }
            AddPlotSource::Coordinates3D(pts) => {
                let mut valid = Vec::with_capacity(pts.len());
                for &(xv, yv, zv) in pts {
                    if xv.is_finite() && yv.is_finite() && zv.is_finite() {
                        include_pt(xv, yv, zv);
                        valid.push((xv, yv, zv));
                    }
                }
                scatter_pts.push((pspec, valid));
            }
            _ => {}
        }
    }

    let mut xmin = ax.xmin.unwrap_or_else(|| {
        if data_xmin.is_finite() {
            data_xmin
        } else {
            ax.domain.0
        }
    });
    let mut xmax = ax.xmax.unwrap_or_else(|| {
        if data_xmax.is_finite() {
            data_xmax
        } else {
            ax.domain.1
        }
    });
    if (xmax - xmin).abs() < 1e-6 {
        xmin -= 1.0;
        xmax += 1.0;
    }

    let (yd0, yd1) = ax.y_domain.unwrap_or(ax.domain);
    let mut ymin = ax.ymin.unwrap_or_else(|| {
        if data_ymin.is_finite() {
            data_ymin
        } else {
            yd0
        }
    });
    let mut ymax = ax.ymax.unwrap_or_else(|| {
        if data_ymax.is_finite() {
            data_ymax
        } else {
            yd1
        }
    });
    if (ymax - ymin).abs() < 1e-6 {
        ymin -= 1.0;
        ymax += 1.0;
    }

    let mut zmin = ax.zmin.unwrap_or_else(|| {
        if data_zmin.is_finite() {
            data_zmin
        } else {
            -1.0
        }
    });
    let mut zmax = ax.zmax.unwrap_or_else(|| {
        if data_zmax.is_finite() {
            data_zmax
        } else {
            1.0
        }
    });
    if (zmax - zmin).abs() < 1e-9 {
        zmin -= 0.5;
        zmax += 0.5;
    } else if ax.zmin.is_none() || ax.zmax.is_none() {
        let zpad = (zmax - zmin) * 0.06;
        if ax.zmin.is_none() {
            zmin -= zpad;
        }
        if ax.zmax.is_none() {
            zmax += zpad;
        }
    }

    let to_norm = |x: f64, y: f64, z: f64| -> (f32, f32, f32) {
        let nx = (((x - xmin) / (xmax - xmin).max(1e-9)) - 0.5) as f32;
        let ny = (((y - ymin) / (ymax - ymin).max(1e-9)) - 0.5) as f32;
        let nz = (((z - zmin) / (zmax - zmin).max(1e-9)) - 0.5) as f32;
        (nx, ny, nz)
    };
    let proj_norm = |nx: f32, ny: f32, nz: f32| -> (Pos2, f32) {
        let sx = (nx * right.0 + ny * right.1) * box_scale;
        let sy = -(nx * up.0 + ny * up.1 + nz * up.2) * box_scale;
        let depth = nx * eye.0 + ny * eye.1 + nz * eye.2;
        (Pos2::new(sx, sy), depth)
    };
    let proj_data = |x: f64, y: f64, z: f64| -> (Pos2, f32, (f32, f32, f32)) {
        let n = to_norm(x, y, z);
        let (p, d) = proj_norm(n.0, n.1, n.2);
        (p, d, n)
    };

    let mut items = Vec::new();

    // Tentukan sudut terjauh dari kamera sebagai pertemuan 3 bidang belakang kotak 3D
    let bx = if eye.0 >= 0.0 { -0.5_f32 } else { 0.5_f32 };
    let by = if eye.1 >= 0.0 { -0.5_f32 } else { 0.5_f32 };
    let bz = if eye.2 >= 0.0 { -0.5_f32 } else { 0.5_f32 };
    let fx = -bx;
    let fy = -by;
    let fz = -bz;

    let wall_fill = Some(Color32::from_rgba_unmultiplied(244, 247, 252, 170));
    let wall_stroke = Some(Color32::from_rgb(175, 182, 194));
    let wall_faces = [
        [(bx, by, bz), (fx, by, bz), (fx, fy, bz), (bx, fy, bz)],
        [(bx, by, bz), (fx, by, bz), (fx, by, fz), (bx, by, fz)],
        [(bx, by, bz), (bx, fy, bz), (bx, fy, fz), (bx, by, fz)],
    ];
    for face in wall_faces {
        items.push(MathLayoutItem::Polygon {
            points: face
                .into_iter()
                .map(|(x, y, z)| proj_norm(x, y, z).0)
                .collect(),
            fill: wall_fill,
            stroke_color: wall_stroke,
            stroke_width: 0.9,
        });
    }

    // Garis kisi tipis pada lantai & dinding belakang kotak 3D
    let x_ticks = compute_nice_ticks(xmin, xmax, 4);
    let y_ticks = compute_nice_ticks(ymin, ymax, 4);
    let z_ticks = compute_nice_ticks(zmin, zmax, 4);
    let grid_col = Some(Color32::from_rgba_unmultiplied(150, 158, 172, 130));
    let emit_grid_seg =
        |items: &mut Vec<MathLayoutItem>, p0: (f32, f32, f32), p1: (f32, f32, f32)| {
            items.push(MathLayoutItem::StyledLine {
                start: proj_norm(p0.0, p0.1, p0.2).0,
                end: proj_norm(p1.0, p1.1, p1.2).0,
                stroke_width: 0.65,
                color: grid_col,
                dash: MathLineDash::Dotted,
                arrow_start: false,
                arrow_end: false,
            });
        };
    for &xt in &x_ticks {
        let nx = (((xt - xmin) / (xmax - xmin).max(1e-9)) - 0.5) as f32;
        if (-0.501..=0.501).contains(&nx) {
            emit_grid_seg(&mut items, (nx, by, bz), (nx, fy, bz));
            emit_grid_seg(&mut items, (nx, by, bz), (nx, by, fz));
        }
    }
    for &yt in &y_ticks {
        let ny = (((yt - ymin) / (ymax - ymin).max(1e-9)) - 0.5) as f32;
        if (-0.501..=0.501).contains(&ny) {
            emit_grid_seg(&mut items, (bx, ny, bz), (fx, ny, bz));
            emit_grid_seg(&mut items, (bx, ny, bz), (bx, ny, fz));
        }
    }
    for &zt in &z_ticks {
        let nz = (((zt - zmin) / (zmax - zmin).max(1e-9)) - 0.5) as f32;
        if (-0.501..=0.501).contains(&nz) {
            emit_grid_seg(&mut items, (bx, by, nz), (fx, by, nz));
            emit_grid_seg(&mut items, (bx, by, nz), (bx, fy, nz));
        }
    }

    // Render permukaan 3D memakai Painter's Algorithm (urut belakang -> depan) + pencahayaan lembut
    struct Quad3D {
        depth: f32,
        poly: [Pos2; 4],
        fill: Option<Color32>,
        stroke_color: Option<Color32>,
        stroke_width: f32,
    }
    let mut quads: Vec<Quad3D> = Vec::new();
    let light_dir = (0.35_f32, -0.55_f32, 0.76_f32);

    for g in &grids {
        let cm = g.spec.style.colormap.unwrap_or(ax.colormap);
        let z_span = (zmax - zmin).max(1e-9);
        let wireframe_only = g.spec.style.mesh && !g.spec.style.surf;
        let edge_sw = (font_size * 0.032).clamp(0.4, 1.4);

        for iy in 0..g.ny.saturating_sub(1) {
            for ix in 0..g.nx.saturating_sub(1) {
                let Some(p00) = g.pts[iy * g.nx + ix] else {
                    continue;
                };
                let Some(p10) = g.pts[iy * g.nx + ix + 1] else {
                    continue;
                };
                let Some(p11) = g.pts[(iy + 1) * g.nx + ix + 1] else {
                    continue;
                };
                let Some(p01) = g.pts[(iy + 1) * g.nx + ix] else {
                    continue;
                };

                let (s00, d00, n00) = proj_data(p00.0, p00.1, p00.2);
                let (s10, d10, n10) = proj_data(p10.0, p10.1, p10.2);
                let (s11, d11, _n11) = proj_data(p11.0, p11.1, p11.2);
                let (s01, d01, n01) = proj_data(p01.0, p01.1, p01.2);

                let avg_depth = (d00 + d10 + d11 + d01) * 0.25;
                let avg_z = (p00.2 + p10.2 + p11.2 + p01.2) * 0.25;
                let t_z = ((avg_z - zmin) / z_span) as f32;
                let base_col = sample_colormap(cm, t_z);

                if wireframe_only {
                    quads.push(Quad3D {
                        depth: avg_depth,
                        poly: [s00, s10, s11, s01],
                        fill: Some(Color32::from_rgba_unmultiplied(255, 255, 255, 215)),
                        stroke_color: Some(base_col),
                        stroke_width: (edge_sw * 1.35).max(0.6),
                    });
                } else {
                    let e1 = (n10.0 - n00.0, n10.1 - n00.1, n10.2 - n00.2);
                    let e2 = (n01.0 - n00.0, n01.1 - n00.1, n01.2 - n00.2);
                    let cx = e1.1 * e2.2 - e1.2 * e2.1;
                    let cy = e1.2 * e2.0 - e1.0 * e2.2;
                    let cz = e1.0 * e2.1 - e1.1 * e2.0;
                    let clen = (cx * cx + cy * cy + cz * cz).sqrt().max(1e-5);
                    let mut nrm = (cx / clen, cy / clen, cz / clen);
                    if nrm.0 * eye.0 + nrm.1 * eye.1 + nrm.2 * eye.2 < 0.0 {
                        nrm = (-nrm.0, -nrm.1, -nrm.2);
                    }
                    let shade = (0.82
                        + 0.24
                            * (nrm.0 * light_dir.0 + nrm.1 * light_dir.1 + nrm.2 * light_dir.2)
                                .max(0.0))
                    .clamp(0.75, 1.06);
                    let fill_col = Color32::from_rgb(
                        ((base_col.r() as f32) * shade).clamp(0.0, 255.0) as u8,
                        ((base_col.g() as f32) * shade).clamp(0.0, 255.0) as u8,
                        ((base_col.b() as f32) * shade).clamp(0.0, 255.0) as u8,
                    );
                    let border_col = Color32::from_rgb(
                        ((fill_col.r() as f32) * 0.72) as u8,
                        ((fill_col.g() as f32) * 0.72) as u8,
                        ((fill_col.b() as f32) * 0.72) as u8,
                    );
                    quads.push(Quad3D {
                        depth: avg_depth,
                        poly: [s00, s10, s11, s01],
                        fill: Some(fill_col),
                        stroke_color: Some(border_col),
                        stroke_width: edge_sw,
                    });
                }
            }
        }
    }

    quads.sort_by(|a, b| a.depth.total_cmp(&b.depth));
    for q in quads {
        items.push(MathLayoutItem::Polygon {
            points: q.poly.to_vec(),
            fill: q.fill,
            stroke_color: q.stroke_color,
            stroke_width: q.stroke_width,
        });
    }

    for (pspec, pts) in param_curves {
        if pts.len() >= 2 {
            let col = pspec
                .style
                .draw_color
                .unwrap_or(Color32::from_rgb(24, 110, 214));
            items.push(MathLayoutItem::Polyline {
                points: pts
                    .into_iter()
                    .map(|(x, y, z)| proj_data(x, y, z).0)
                    .collect(),
                stroke_width: pspec.style.stroke_width,
                color: Some(col),
                dash: pspec.style.dash,
                arrow_start: false,
                arrow_end: false,
            });
        }
    }

    for (pspec, pts) in scatter_pts {
        if pts.is_empty() {
            continue;
        }
        let col = pspec
            .style
            .draw_color
            .unwrap_or(Color32::from_rgb(24, 110, 214));
        let projected: Vec<Pos2> = pts.iter().map(|&(x, y, z)| proj_data(x, y, z).0).collect();
        if !pspec.style.only_marks && projected.len() >= 2 {
            items.push(MathLayoutItem::Polyline {
                points: projected.clone(),
                stroke_width: pspec.style.stroke_width,
                color: Some(col),
                dash: pspec.style.dash,
                arrow_start: false,
                arrow_end: false,
            });
        }
        if pspec.style.mark != PlotMark::None || pspec.style.only_marks {
            let r = (font_size * 0.16).clamp(2.2, 7.0);
            for pt in projected {
                items.push(MathLayoutItem::Ellipse {
                    center: pt,
                    rx: r,
                    ry: r,
                    fill: Some(col),
                    stroke_color: Some(Color32::WHITE),
                    stroke_width: 0.9,
                });
            }
        }
    }

    // Garis tepi depan sumbu X, Y, Z + tanda tick & label numerik
    let axis_col = Some(Color32::from_rgb(40, 44, 52));
    let axis_sw = (font_size * 0.065).clamp(0.9, 2.2);
    let draw_axis_line =
        |items: &mut Vec<MathLayoutItem>, a: (f32, f32, f32), b: (f32, f32, f32)| {
            items.push(MathLayoutItem::StyledLine {
                start: proj_norm(a.0, a.1, a.2).0,
                end: proj_norm(b.0, b.1, b.2).0,
                stroke_width: axis_sw,
                color: axis_col,
                dash: MathLineDash::Solid,
                arrow_start: false,
                arrow_end: false,
            });
        };

    // Tentukan tepi sumbu Z paling kiri di layar agar label Z tidak menutupi grafik
    let z_left_candidates = [(bx, fy), (fx, by)];
    let (zx_edge, zy_edge) = if proj_norm(z_left_candidates[0].0, z_left_candidates[0].1, 0.0)
        .0
        .x
        <= proj_norm(z_left_candidates[1].0, z_left_candidates[1].1, 0.0)
            .0
            .x
    {
        z_left_candidates[0]
    } else {
        z_left_candidates[1]
    };

    // Tepi depan bawah untuk sumbu X dan Y
    draw_axis_line(&mut items, (-0.5, fy, bz), (0.5, fy, bz));
    draw_axis_line(&mut items, (fx, -0.5, bz), (fx, 0.5, bz));
    draw_axis_line(
        &mut items,
        (zx_edge, zy_edge, -0.5),
        (zx_edge, zy_edge, 0.5),
    );

    let emit_3d_tick_label =
        |items: &mut Vec<MathLayoutItem>, pos: Pos2, text: String, dx: f32, dy: f32| {
            items.push(MathLayoutItem::ColoredGlyph {
                text,
                font_size: tick_fs,
                is_italic: false,
                is_bold: false,
                pos: Pos2::new(pos.x + dx, pos.y + dy),
                color: axis_col,
            });
        };

    for &xt in &x_ticks {
        let nx = (((xt - xmin) / (xmax - xmin).max(1e-9)) - 0.5) as f32;
        if (-0.501..=0.501).contains(&nx) {
            let p = proj_norm(nx, fy, bz).0;
            let lbl = format_tick(xt);
            let tw = lbl.chars().count() as f32 * tick_fs * 0.52;
            emit_3d_tick_label(&mut items, p, lbl, -tw * 0.5, 4.0);
        }
    }
    for &yt in &y_ticks {
        let ny = (((yt - ymin) / (ymax - ymin).max(1e-9)) - 0.5) as f32;
        if (-0.501..=0.501).contains(&ny) {
            let p = proj_norm(fx, ny, bz).0;
            emit_3d_tick_label(&mut items, p, format_tick(yt), 5.0, -tick_fs * 0.35);
        }
    }
    for &zt in &z_ticks {
        let nz = (((zt - zmin) / (zmax - zmin).max(1e-9)) - 0.5) as f32;
        if (-0.501..=0.501).contains(&nz) {
            let p = proj_norm(zx_edge, zy_edge, nz).0;
            let lbl = format_tick(zt);
            let tw = lbl.chars().count() as f32 * tick_fs * 0.54;
            emit_3d_tick_label(&mut items, p, lbl, -tw - 6.0, -tick_fs * 0.5);
        }
    }

    // Label sumbu X, Y, Z & Judul
    let xl_text = ax
        .xlabel
        .as_deref()
        .map(|s| clean_inline_label(s).0)
        .unwrap_or_else(|| "x".into());
    let x_mid = proj_norm(0.0, fy, bz).0;
    items.push(MathLayoutItem::ColoredGlyph {
        text: xl_text,
        font_size: label_fs,
        is_italic: true,
        is_bold: false,
        pos: Pos2::new(x_mid.x, x_mid.y + tick_fs + 8.0),
        color: axis_col,
    });

    let yl_text = ax
        .ylabel
        .as_deref()
        .map(|s| clean_inline_label(s).0)
        .unwrap_or_else(|| "y".into());
    let y_mid = proj_norm(fx, 0.0, bz).0;
    items.push(MathLayoutItem::ColoredGlyph {
        text: yl_text,
        font_size: label_fs,
        is_italic: true,
        is_bold: false,
        pos: Pos2::new(y_mid.x + tick_fs * 2.2, y_mid.y + tick_fs * 0.4),
        color: axis_col,
    });

    let zl_text = ax
        .zlabel
        .as_deref()
        .map(|s| clean_inline_label(s).0)
        .unwrap_or_else(|| "z".into());
    let z_mid = proj_norm(zx_edge, zy_edge, 0.0).0;
    items.push(MathLayoutItem::ColoredGlyph {
        text: zl_text,
        font_size: label_fs,
        is_italic: true,
        is_bold: false,
        pos: Pos2::new(z_mid.x - label_fs * 3.0, z_mid.y - label_fs * 0.5),
        color: axis_col,
    });

    if let Some(title) = &ax.title {
        let (clean_t, _) = clean_inline_label(title);
        let top_p = proj_norm(0.0, 0.0, 0.5).0;
        let tw = clean_t.chars().count() as f32 * font_size * 0.48;
        items.push(MathLayoutItem::ColoredGlyph {
            text: clean_t,
            font_size: (font_size * 0.88).clamp(8.0, 48.0),
            is_italic: false,
            is_bold: true,
            pos: Pos2::new(top_p.x - tw * 0.5, top_p.y - label_fs * 2.1),
            color: axis_col,
        });
    }

    items
}
