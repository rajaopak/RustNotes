use super::super::sampling::{
    FramePointerBatch, PointerSamplePhase, PointerSource, RawPointerSample, append_lasso_sample,
    append_stroke_sample,
};
use super::super::state::CanvasState;
use super::super::types::{ActiveTool, ResizeCorner};
use super::quick_diagram::complete_quick_diagram_dot_interaction;
use crate::geometry::{
    prune_all_invalid_connector_control_points, prune_collinear_control_points,
    recognize_handwriting_from_strokes, resolve_connector_endpoints, shape_connection_point,
};
use crate::model::{
    ColorData, ConnectorEnd, ConnectorRoute, ConnectorStyle, DrawObject, MarkerKind, Page, Point2D,
    ShapeKind,
};
use eframe::egui::{Color32, Pos2, Ui, Vec2};
use std::time::Instant;
use uuid::Uuid;

/// Menangani akhir gesture drag: menyelesaikan laser, seleksi/resize, Quick Diagramming, goresan, bentuk, konektor, atau lasso.
pub(super) fn handle_drag_stopped(
    _ui: &Ui,
    page: &mut Page,
    state: &mut CanvasState,
    pointer_pos: Option<Pos2>,
    batch: &FramePointerBatch,
    screen_to_page: impl Fn(Pos2) -> Pos2 + Copy,
) {
    state.pointer_gesture_active = false;
    state.active_alignment_guides.clear();
    if state.current_tool == ActiveTool::Eraser
        && state.active_stroke_page_id.as_deref() == Some(&page.id)
    {
        if let Some(pos) = pointer_pos
            && let Some(prev_p) = state.last_erase_sample_pos.take()
        {
            let page_p = screen_to_page(pos);
            if (page_p - prev_p).length_sq() > 1e-6 {
                let erase_radius = state.eraser_page_radius();
                state.erase_along_segment(page, prev_p, page_p, erase_radius);
            }
            state.stroke_committed_this_frame = true;
        }
        state.eraser_undo_pushed = false;
        state.last_whole_erase_pos = None;
        state.clear_active_draft_state();
    } else if state.active_stroke_page_id.is_none()
        || state.active_stroke_page_id.as_deref() == Some(&page.id)
    {
        state.eraser_undo_pushed = false;
        state.last_whole_erase_pos = None;
        state.last_erase_sample_pos = None;
    }
    if state.laser_is_drawing {
        state.laser_is_drawing = false;
        if state.selection_drag_page_id.as_deref() == Some(&page.id) {
            state.selection_drag_page_id = None;
        }
        if !state.current_laser_stroke.is_empty() {
            let stroke = std::mem::take(&mut state.current_laser_stroke);
            state.laser_strokes.push(stroke);
        }
        state.laser_last_active = Instant::now();
    }
    if state.is_dragging_selection {
        state.is_dragging_selection = false;
        state.drag_start_pos = None;
        state.selection_drag_page_id = None;
        // Task 8.5: Periksa bila ada shape bergerak yang menimpa control points pada connector tanpa clone objek
        prune_all_invalid_connector_control_points(&mut page.objects);
        state.clean_redundant_top_undo(&page.id, &page.objects);
        state.rebuild_spatial_grid(&page.id, &page.objects);
    } else if let Some(corner) = state.resize_corner.take() {
        let drag_start_pos = state.drag_start_pos.take();
        state.selection_drag_page_id = None;
        state.resize_initial_bounds = None;
        state.resize_initial_frame = None;
        state.resize_handle_offset = Vec2::ZERO;
        state.resize_initial_objects.clear();
        // Task 8.3: Jika selesai drag control point, bersihkan jika hampir segaris tanpa clone objek
        if matches!(corner, ResizeCorner::ConnectorControl(_)) {
            let endpoints: Vec<(usize, Point2D, Point2D)> = page
                .objects
                .iter()
                .enumerate()
                .filter_map(|(i, obj)| {
                    if state.selected_ids.iter().any(|id| id == obj.id())
                        && let DrawObject::Connector {
                            start,
                            end,
                            control_points,
                            ..
                        } = obj
                        && !control_points.is_empty()
                    {
                        let ((start_pt, _), (end_pt, _)) =
                            resolve_connector_endpoints(start, end, &page.objects);
                        Some((i, start_pt, end_pt))
                    } else {
                        None
                    }
                })
                .collect();
            for (i, start_pt, end_pt) in endpoints {
                if let DrawObject::Connector { control_points, .. } = &mut page.objects[i] {
                    prune_collinear_control_points(control_points, start_pt, end_pt, 6.0);
                }
            }
        }

        // Task 9.2 & 9.3: Quick Diagramming (Ketuk titik atau seret konektor)
        if let ResizeCorner::QuickDiagramDot(site) = corner {
            let stop_page_p = pointer_pos
                .map(screen_to_page)
                .or_else(|| state.draft_connector_current.map(|p| p.to_pos2()))
                .or(drag_start_pos)
                .unwrap_or(Pos2::ZERO);
            complete_quick_diagram_dot_interaction(page, state, site, drag_start_pos, stop_page_p);
        }
        state.clean_redundant_top_undo(&page.id, &page.objects);
        state.rebuild_spatial_grid(&page.id, &page.objects);
    } else if state.active_stroke_page_id.as_deref() == Some(&page.id) {
        state.active_stroke_page_id = None;
        state.last_stroke_move_time = None;
        let recognized_shape = state.recognized_draft_shape.take();
        if let Some(mut pts) = state.draft_stroke.take() {
            // Pastikan titik akhir pelepasan pointer tercatat secara akurat tanpa membuang gerakan kecil
            if let Some(pos) = pointer_pos {
                let p = screen_to_page(pos);
                let release_ev = batch
                    .events
                    .iter()
                    .rev()
                    .find(|e| {
                        e.phase == PointerSamplePhase::Release
                            && (e.screen_pos - pos).length_sq() <= 4.0
                    })
                    .or_else(|| {
                        batch
                            .events
                            .iter()
                            .rev()
                            .find(|e| e.phase == PointerSamplePhase::Release)
                    })
                    .or_else(|| {
                        batch.events.iter().rev().find(|e| {
                            e.phase != PointerSamplePhase::Cancel
                                && (e.screen_pos - pos).length_sq() <= 4.0
                        })
                    })
                    .or_else(|| {
                        batch
                            .events
                            .iter()
                            .rev()
                            .find(|e| e.phase != PointerSamplePhase::Cancel)
                    });
                let raw_force = release_ev.and_then(|e| e.raw_pressure);
                let release_source = release_ev
                    .map(|e| e.source)
                    .or_else(|| state.raw_stroke_samples.last().map(|s| s.source))
                    .or_else(|| {
                        state.active_touch_id.map(|id| PointerSource::Touch {
                            device_id: egui::TouchDeviceId(0),
                            id,
                        })
                    })
                    .unwrap_or(PointerSource::Mouse);
                let is_highlighter = state.current_tool == ActiveTool::Highlighter;
                let prev_pressure = pts.last().map(|pt| pt.pressure);
                let pressure =
                    state.resolve_sample_pressure(raw_force, is_highlighter, prev_pressure);
                let seq = state.pointer_sample_seq;
                let release_sample = RawPointerSample {
                    screen_pos: pos,
                    page_pos: p,
                    raw_pressure: raw_force,
                    effective_pressure: pressure,
                    phase: PointerSamplePhase::Release,
                    source: release_source,
                    sequence: seq,
                    dt_secs: 0.0,
                };
                if append_stroke_sample(
                    &mut state.raw_stroke_samples,
                    &mut pts,
                    release_sample,
                    false,
                    false,
                ) {
                    state.pointer_sample_seq = seq + 1;
                }
            }
            state.last_completed_raw_samples = std::mem::take(&mut state.raw_stroke_samples);
            state.active_touch_id = None;

            if !pts.is_empty() {
                state.stroke_committed_this_frame = true;
                state.push_undo(&page.id, &page.objects);
                let is_highlighter = state.current_tool == ActiveTool::Highlighter;
                let stroke_width = if is_highlighter {
                    state.stroke_width * 6.0
                } else if state.current_tool == ActiveTool::Pencil {
                    (state.stroke_width - 0.5).max(1.0)
                } else {
                    state.stroke_width
                };
                let stroke_color_data = if is_highlighter {
                    crate::geometry::highlighter_stroke_color_data(
                        state.stroke_color,
                        state.highlighter_opacity,
                    )
                } else {
                    state.stroke_color.into()
                };
                let mut pts = pts;
                pts.shrink_to_fit();
                // Fase 8.1 & G4: Shape Recognition & Determinisme Undo
                if let Some(recognized) = recognized_shape {
                    let new_id = Uuid::new_v4().to_string();
                    let is_line = recognized.kind == ShapeKind::Line;
                    let corner_radius = 0.0;
                    let shape_color: crate::model::ColorData = if is_highlighter {
                        let [sr, sg, sb, _] = state.stroke_color.to_srgba_unmultiplied();
                        let hl_alpha = crate::geometry::highlighter_opacity_to_alpha(
                            state.highlighter_opacity,
                        );
                        Color32::from_rgba_unmultiplied(sr, sg, sb, hl_alpha).into()
                    } else {
                        state.stroke_color.into()
                    };

                    // Fase G4.3: Simpan stroke asli ke snapshot pertama, lalu ganti dengan shape terkoreksi
                    // Undo #1 -> kembali ke goresan asli pengguna
                    // Undo #2 -> hapus goresan (kertas kosong)
                    let orig_stroke = DrawObject::Stroke {
                        id: Uuid::new_v4().to_string(),
                        points: pts.clone(),
                        color: stroke_color_data,
                        width: stroke_width,
                        is_highlighter,
                        style: state.stroke_style,
                    };
                    page.objects.push(orig_stroke);

                    state.push_undo(&page.id, &page.objects);
                    page.objects.pop();

                    page.objects.push(DrawObject::Shape {
                        id: new_id.clone(),
                        shape_type: recognized.kind,
                        x: recognized.x,
                        y: recognized.y,
                        width: recognized.width,
                        height: recognized.height,
                        color: shape_color,
                        stroke_width,
                        fill: None,
                        rotation: 0.0,
                        corner_radius,
                        label: None,
                        locked: false,
                        curve_points: Vec::new(),
                    });
                    if is_line {
                        state.selected_ids = vec![new_id];
                    }
                    state.rebuild_spatial_grid(&page.id, &page.objects);
                } else {
                    page.objects.push(DrawObject::Stroke {
                        id: Uuid::new_v4().to_string(),
                        points: pts,
                        color: stroke_color_data,
                        width: stroke_width,
                        is_highlighter,
                        style: state.stroke_style,
                    });
                    state.rebuild_spatial_grid(&page.id, &page.objects);
                    // Fase 8.6: Perbarui indeks OCR tulisan tangan otomatis
                    page.ocr_text = recognize_handwriting_from_strokes(&page.objects);
                }
            }
        } else if let (Some(start), Some(curr)) = (
            state.draft_shape_start.take(),
            state.draft_shape_current.take(),
        ) && (curr - start).length() > 4.0
        {
            state.push_undo(&page.id, &page.objects);
            if let ActiveTool::Shape(kind) = state.current_tool {
                let new_id = Uuid::new_v4().to_string();
                let w = curr.x - start.x;
                let h = curr.y - start.y;
                let corner_radius = 0.0;
                page.objects.push(DrawObject::Shape {
                    id: new_id.clone(),
                    shape_type: kind,
                    x: start.x,
                    y: start.y,
                    width: w,
                    height: h,
                    color: state.stroke_color.into(),
                    stroke_width: state.stroke_width,
                    fill: None,
                    rotation: 0.0,
                    corner_radius,
                    label: None,
                    locked: false,
                    curve_points: Vec::new(),
                });
                if kind == ShapeKind::Line {
                    state.selected_ids = vec![new_id];
                }
                state.rebuild_spatial_grid(&page.id, &page.objects);
            }
        } else if let Some(start_end) = state.draft_connector_start.take() {
            let stop_page_p = pointer_pos
                .map(screen_to_page)
                .unwrap_or(Pos2::new(0.0, 0.0));
            let curr_pt = state
                .draft_connector_current
                .take()
                .unwrap_or_else(|| Point2D::new(stop_page_p.x, stop_page_p.y));
            let end_end =
                if let Some((snap_id, snap_site, _)) = state.connector_snap_candidate.take() {
                    ConnectorEnd::Attached {
                        shape_id: snap_id,
                        site: snap_site,
                    }
                } else {
                    ConnectorEnd::Free {
                        x: curr_pt.x,
                        y: curr_pt.y,
                    }
                };

            let start_pos = match &start_end {
                ConnectorEnd::Attached { shape_id, site } => {
                    if let Some(s) = page.objects.iter().find(|o| o.id() == shape_id) {
                        shape_connection_point(s, *site, None).0
                    } else {
                        Point2D::new(stop_page_p.x, stop_page_p.y)
                    }
                }
                ConnectorEnd::Free { x, y } => Point2D::new(*x, *y),
            };

            let end_pos = match &end_end {
                ConnectorEnd::Attached { shape_id, site } => {
                    if let Some(s) = page.objects.iter().find(|o| o.id() == shape_id) {
                        shape_connection_point(s, *site, Some(start_pos)).0
                    } else {
                        curr_pt
                    }
                }
                ConnectorEnd::Free { x, y } => Point2D::new(*x, *y),
            };

            if start_pos.dist(end_pos) > 6.0 {
                state.push_undo(&page.id, &page.objects);
                let new_id = Uuid::new_v4().to_string();
                let new_conn = DrawObject::Connector {
                    id: new_id.clone(),
                    start: start_end,
                    end: end_end,
                    route: ConnectorRoute::Orthogonal,
                    control_points: Vec::new(),
                    style: ConnectorStyle {
                        stroke_color: ColorData {
                            r: 40,
                            g: 45,
                            b: 55,
                            a: 255,
                        },
                        stroke_width: state.stroke_width.clamp(1.5, 6.0),
                        start_marker: MarkerKind::None,
                        end_marker: MarkerKind::Arrow,
                    },
                    locked: false,
                };
                page.objects.push(new_conn);
                state.selected_ids = vec![new_id];
                state.rebuild_spatial_grid(&page.id, &page.objects);
            }
        } else if !state.lasso_points.is_empty() {
            if let Some(pos) = pointer_pos {
                let p = screen_to_page(pos);
                let release_ev = batch
                    .events
                    .iter()
                    .rev()
                    .find(|e| e.phase == PointerSamplePhase::Release)
                    .or_else(|| {
                        batch
                            .events
                            .iter()
                            .rev()
                            .find(|e| e.phase != PointerSamplePhase::Cancel)
                    });
                let release_source = release_ev
                    .map(|e| e.source)
                    .or_else(|| state.raw_stroke_samples.last().map(|s| s.source))
                    .or_else(|| {
                        state.active_touch_id.map(|id| PointerSource::Touch {
                            device_id: egui::TouchDeviceId(0),
                            id,
                        })
                    })
                    .unwrap_or(PointerSource::Mouse);
                let seq = state.pointer_sample_seq;
                let release_sample = RawPointerSample {
                    screen_pos: pos,
                    page_pos: p,
                    raw_pressure: release_ev.and_then(|e| e.raw_pressure),
                    effective_pressure: 1.0,
                    phase: PointerSamplePhase::Release,
                    source: release_source,
                    sequence: seq,
                    dt_secs: 0.0,
                };
                if append_lasso_sample(
                    &mut state.raw_stroke_samples,
                    &mut state.lasso_points,
                    release_sample,
                ) {
                    state.pointer_sample_seq = seq + 1;
                }
            }
            state.last_completed_raw_samples = std::mem::take(&mut state.raw_stroke_samples);
            if state.lasso_points.len() > 2 {
                state.stroke_committed_this_frame = true;
                if state.spatial_grid_page_id.as_deref() != Some(&page.id) {
                    state.rebuild_spatial_grid(&page.id, &page.objects);
                }
                let selected_indices = state.spatial_grid.select_in_lasso(
                    &page.objects,
                    &state.lasso_points,
                    state.lasso_selection_mode,
                );
                state.selected_ids = selected_indices
                    .into_iter()
                    .filter_map(|idx| page.objects.get(idx).map(|o| o.id().to_string()))
                    .collect();
            }
            state.lasso_points.clear();
        }
        state.clear_active_draft_state();
    } else if state.selection_drag_page_id.as_deref() == Some(&page.id) {
        state.selection_drag_page_id = None;
    }
}
