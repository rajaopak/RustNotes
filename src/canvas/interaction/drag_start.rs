use super::super::gizmo::SelectionData;
use super::super::sampling::{
    FramePointerBatch, PointerSamplePhase, PointerSource, RawPointerSample, RawScreenEvent,
};
use super::super::state::CanvasState;
use super::super::types::{ActiveTool, ResizeCorner};
use super::quick_diagram::hit_test_quick_diagram_dot;
use crate::geometry::{
    TransformHandleKind, find_connector_snap_site, hit_test_connector_details,
    hit_test_connector_midpoint, hit_test_object, hit_test_transform_handles,
    insert_control_point_at, point_in_polygon, snap_point_to_grid,
};
use crate::model::{ConnectorEnd, DrawObject, Page, Point2D};
use eframe::egui::{Pos2, Ui, Vec2};
use std::time::Instant;
use uuid::Uuid;

/// Menangani awal gesture drag primer: seleksi handle/garis/titik Quick Diagram atau mulai alat aktif.
pub(super) fn handle_drag_started(
    ui: &Ui,
    page: &mut Page,
    state: &mut CanvasState,
    sel: &SelectionData,
    pos: Pos2,
    batch: &FramePointerBatch,
    screen_to_page: impl Fn(Pos2) -> Pos2 + Copy,
) {
    // Gunakan titik tekan awal (press_origin) untuk hit-test handle agar seretan cepat tidak meleset
    let press_pos = ui.input(|i| i.pointer.press_origin()).unwrap_or(pos);
    let page_p = screen_to_page(press_pos);

    // Check if clicking resize/rotation handles on selection
    if let Some((line_start, line_end)) = sel.single_line {
        let handle_dist = 14.0 / state.zoom;
        let dir = line_end - line_start;
        let dir_norm = if dir.length() > 1e-3 {
            dir / dir.length()
        } else {
            Vec2::new(1.0, 0.0)
        };
        let line_rot_handle = line_end + dir_norm * (22.0 / state.zoom);

        // Handle rotasi (⟳) di ujung titik akhir garis (berputar terhadap titik awal)
        if (page_p - line_rot_handle).length() <= handle_dist {
            state.selection_drag_page_id = Some(page.id.clone());
            state.resize_corner = Some(ResizeCorner::Rotation);
            state.drag_start_pos = Some(page_p);
            state.push_undo(&page.id, &page.objects);
            return;
        }
        // Handle titik akhir garis (dapat berotasi & diatur terhadap titik awal sebagai pusat)
        if (page_p - line_end).length() <= handle_dist {
            state.selection_drag_page_id = Some(page.id.clone());
            state.resize_corner = Some(ResizeCorner::LineEnd);
            state.drag_start_pos = Some(page_p);
            state.push_undo(&page.id, &page.objects);
            return;
        }
        // Handle titik awal garis (pusat rotasi)
        if (page_p - line_start).length() <= handle_dist {
            state.selection_drag_page_id = Some(page.id.clone());
            state.resize_corner = Some(ResizeCorner::LineStart);
            state.drag_start_pos = Some(page_p);
            state.push_undo(&page.id, &page.objects);
            return;
        }
        // Klik pada badan garis untuk menggeser garis (hanya saat menggunakan alat Lasso)
        if state.current_tool == ActiveTool::Lasso
            && crate::geometry::point_to_segment_dist(page_p, line_start, line_end) <= handle_dist
        {
            state.selection_drag_page_id = Some(page.id.clone());
            state.is_dragging_selection = true;
            state.drag_start_pos = Some(page_p);
            state.push_undo(&page.id, &page.objects);
            return;
        }
    } else if let Some((source_id, site)) = hit_test_quick_diagram_dot(sel, state, page_p) {
        state.clear_active_draft_state();
        state.active_stroke_page_id = Some(page.id.clone());
        state.resize_corner = Some(ResizeCorner::QuickDiagramDot(site));
        state.drag_start_pos = Some(page_p);
        state.draft_connector_start = Some(ConnectorEnd::Attached {
            shape_id: source_id,
            site,
        });
        state.draft_connector_current = Some(Point2D::new(page_p.x, page_p.y));
        return;
    }

    if let Some((conn_id, Some(poly))) = &sel.single_connector {
        let is_conn_locked = page
            .objects
            .iter()
            .any(|o| o.id() == conn_id && o.is_locked());
        if !is_conn_locked {
            let handle_dist = 14.0 / state.zoom;
            // 1. Cek midpoint handles untuk menambah tikungan baru (Task 8.2)
            let start_pt = poly[0];
            let end_pt = poly[poly.len() - 1];
            if let Some((_seg_idx, mid_pt)) =
                hit_test_connector_midpoint(Point2D::new(page_p.x, page_p.y), poly, handle_dist)
            {
                state.push_undo(&page.id, &page.objects);
                let mut new_idx = 0;
                for obj in &mut page.objects {
                    if obj.id() == conn_id
                        && let DrawObject::Connector { control_points, .. } = obj
                    {
                        new_idx = insert_control_point_at(control_points, start_pt, end_pt, mid_pt);
                    }
                }
                state.selection_drag_page_id = Some(page.id.clone());
                state.resize_corner = Some(ResizeCorner::ConnectorControl(new_idx));
                state.drag_start_pos = Some(page_p);
                return;
            } else if let Some(target) =
                hit_test_connector_details(Point2D::new(page_p.x, page_p.y), poly, handle_dist)
            {
                state.push_undo(&page.id, &page.objects);
                let corner = match target {
                    crate::geometry::ConnectorHitTarget::StartHandle => {
                        ResizeCorner::ConnectorStart
                    }
                    crate::geometry::ConnectorHitTarget::EndHandle => ResizeCorner::ConnectorEnd,
                    crate::geometry::ConnectorHitTarget::ControlPoint(idx) => {
                        let cp_idx = if idx > 0 { idx - 1 } else { 0 };
                        ResizeCorner::ConnectorControl(cp_idx)
                    }
                    crate::geometry::ConnectorHitTarget::LineSegment(_seg_idx) => {
                        let mut new_idx = 0;
                        for obj in &mut page.objects {
                            if obj.id() == conn_id
                                && let DrawObject::Connector { control_points, .. } = obj
                            {
                                new_idx = insert_control_point_at(
                                    control_points,
                                    start_pt,
                                    end_pt,
                                    Point2D::new(page_p.x, page_p.y),
                                );
                            }
                        }
                        ResizeCorner::ConnectorControl(new_idx)
                    }
                };
                state.selection_drag_page_id = Some(page.id.clone());
                state.resize_corner = Some(corner);
                state.drag_start_pos = Some(page_p);
                return;
            }
        }
    } else if matches!(state.current_tool, ActiveTool::Lasso | ActiveTool::Shape(_))
        && let Some(frame) = &sel.frame
        && !sel.all_locked
    {
        let handle_dist = 14.0 / state.zoom;
        if let Some(h_kind) = hit_test_transform_handles(
            &frame.handles,
            Point2D::new(page_p.x, page_p.y),
            handle_dist,
        ) {
            let corner = match h_kind {
                TransformHandleKind::NorthWest => ResizeCorner::NorthWest,
                TransformHandleKind::North => ResizeCorner::North,
                TransformHandleKind::NorthEast => ResizeCorner::NorthEast,
                TransformHandleKind::East => ResizeCorner::East,
                TransformHandleKind::SouthEast => ResizeCorner::SouthEast,
                TransformHandleKind::South => ResizeCorner::South,
                TransformHandleKind::SouthWest => ResizeCorner::SouthWest,
                TransformHandleKind::West => ResizeCorner::West,
                TransformHandleKind::Rotation => ResizeCorner::Rotation,
            };
            let init_handle_pos = frame
                .handles
                .iter()
                .find(|h| h.kind == h_kind)
                .map(|h| h.pos.to_pos2())
                .unwrap_or(page_p);
            state.selection_drag_page_id = Some(page.id.clone());
            state.resize_corner = Some(corner);
            state.drag_start_pos = Some(page_p);
            state.resize_initial_bounds = sel.rect;
            state.resize_initial_frame = Some(frame.clone());
            state.resize_handle_offset = init_handle_pos - page_p;
            state.resize_initial_objects = page
                .objects
                .iter()
                .filter(|o| state.selected_ids.iter().any(|id| id == o.id()))
                .map(|o| (o.id().to_string(), o.clone()))
                .collect();
            state.push_undo(&page.id, &page.objects);
            return;
        }

        // Check if clicking inside selection to move
        let inside_selection = if frame.rotation.abs() < 1e-4 {
            sel.rect.map(|r| r.contains(page_p)).unwrap_or(false)
        } else {
            point_in_polygon(page_p, &frame.corners)
        };
        if inside_selection {
            state.selection_drag_page_id = Some(page.id.clone());
            state.is_dragging_selection = true;
            state.drag_start_pos = Some(page_p);
            state.push_undo(&page.id, &page.objects);
            return;
        }
    }

    match state.current_tool {
        ActiveTool::Pen | ActiveTool::Pencil | ActiveTool::Highlighter => {
            // Fase 8.5: Palm Rejection — tolak awal goresan jika multi-touch terdeteksi
            let multi_touch = ui.input(|i| i.multi_touch().is_some());
            if !(state.palm_rejection_enabled && multi_touch) {
                let saved_press = state
                    .pending_press_event
                    .take()
                    .filter(|e| (e.screen_pos - press_pos).length_sq() <= 4.0);
                let saved_touch_id = state.active_touch_id;
                state.clear_active_draft_state();
                state.active_touch_id = batch.active_touch_id.or(saved_touch_id);
                let init_event = saved_press
                    .or_else(|| {
                        batch
                            .events
                            .iter()
                            .find(|e| (e.screen_pos - press_pos).length_sq() <= 4.0)
                            .copied()
                    })
                    .or_else(|| batch.events.first().copied())
                    .unwrap_or(RawScreenEvent {
                        screen_pos: press_pos,
                        raw_pressure: None,
                        phase: PointerSamplePhase::Press,
                        source: PointerSource::Mouse,
                    });
                let is_highlighter = state.current_tool == ActiveTool::Highlighter;
                let pressure =
                    state.resolve_sample_pressure(init_event.raw_pressure, is_highlighter, None);
                let first_sample = RawPointerSample {
                    screen_pos: press_pos,
                    page_pos: page_p,
                    raw_pressure: init_event.raw_pressure,
                    effective_pressure: pressure,
                    phase: PointerSamplePhase::Press,
                    source: init_event.source,
                    sequence: 0,
                    dt_secs: 0.0,
                };
                state.pointer_sample_seq = 1;
                state.active_stroke_page_id = Some(page.id.clone());
                state.raw_stroke_samples = vec![first_sample];
                state.draft_stroke = Some(vec![first_sample.to_stroke_point()]);
                state.last_stroke_move_time = Some(Instant::now());
                state.selected_ids.clear();
            }
        }
        ActiveTool::Shape(_) => {
            state.clear_active_draft_state();
            state.active_stroke_page_id = Some(page.id.clone());
            let mut start_p = page_p;
            if state.snap_to_grid {
                let (snapped, _) = snap_point_to_grid(
                    Point2D::new(page_p.x, page_p.y),
                    state.grid_spacing,
                    8.0 / state.zoom,
                );
                start_p = snapped.to_pos2();
            }
            state.draft_shape_start = Some(start_p);
            state.draft_shape_current = Some(start_p);
            state.selected_ids.clear();
        }
        ActiveTool::Connector => {
            state.clear_active_draft_state();
            state.active_stroke_page_id = Some(page.id.clone());
            let snap = find_connector_snap_site(
                &page.objects,
                Point2D::new(page_p.x, page_p.y),
                24.0 / state.zoom,
                None,
            );
            let start_end = if let Some((shape_id, site, _pt)) = snap {
                ConnectorEnd::Attached { shape_id, site }
            } else {
                ConnectorEnd::Free {
                    x: page_p.x,
                    y: page_p.y,
                }
            };
            state.draft_connector_start = Some(start_end);
            state.draft_connector_current = Some(Point2D::new(page_p.x, page_p.y));
            state.selected_ids.clear();
        }
        ActiveTool::Eraser => {
            state.clear_active_draft_state();
            state.active_stroke_page_id = Some(page.id.clone());
            state.eraser_undo_pushed = false;
            state.last_whole_erase_pos = None;
            state.last_erase_sample_pos = Some(page_p);
            state.raw_stroke_samples = vec![RawPointerSample {
                screen_pos: press_pos,
                page_pos: page_p,
                raw_pressure: None,
                effective_pressure: 1.0,
                phase: PointerSamplePhase::Press,
                source: PointerSource::Mouse,
                sequence: 0,
                dt_secs: 0.0,
            }];
            state.pointer_sample_seq = 1;
            let erase_radius = state.eraser_page_radius();
            state.erase_at(page, page_p, erase_radius);
        }
        ActiveTool::Lasso => {
            state.clear_active_draft_state();
            state.active_stroke_page_id = Some(page.id.clone());
            state.selected_ids.clear();
            let first_sample = RawPointerSample {
                screen_pos: press_pos,
                page_pos: page_p,
                raw_pressure: None,
                effective_pressure: 1.0,
                phase: PointerSamplePhase::Press,
                source: PointerSource::Mouse,
                sequence: 0,
                dt_secs: 0.0,
            };
            state.pointer_sample_seq = 1;
            state.raw_stroke_samples = vec![first_sample];
            state.lasso_points = vec![page_p];
        }
        ActiveTool::Laser => {
            state.selection_drag_page_id = Some(page.id.clone());
            state.laser_is_drawing = true;
            state.laser_last_active = Instant::now();
            state.current_laser_stroke = vec![press_pos];
            ui.ctx().request_repaint();
        }
        ActiveTool::Text => {
            // Jika klik/drag pada objek Teks atau StickyNote yang sudah ada, sunting objek tersebut
            let hit_id = page
                .objects
                .iter()
                .rev()
                .find(|obj| {
                    matches!(obj, DrawObject::Text { .. } | DrawObject::StickyNote { .. })
                        && hit_test_object(obj, page_p, 8.0 / state.zoom)
                })
                .map(|o| o.id().to_string());
            if let Some(id) = hit_id {
                state.selected_ids = vec![id.clone()];
                state.editing_text_id = Some(id);
                state.focus_text_edit = true;
            } else {
                state.push_undo(&page.id, &page.objects);
                let id = Uuid::new_v4().to_string();
                let new_text = DrawObject::Text {
                    id: id.clone(),
                    x: page_p.x,
                    y: page_p.y,
                    text: String::new(),
                    font_size: state.text_font_size,
                    color: state.text_color.into(),
                    rotation: 0.0,
                    font_family: state.text_font_family,
                    bold: state.text_bold,
                    italic: state.text_italic,
                    alignment: state.text_alignment,
                };
                page.objects.push(new_text);
                state.rebuild_spatial_grid(&page.id, &page.objects);
                state.selected_ids = vec![id.clone()];
                state.editing_text_id = Some(id);
                state.focus_text_edit = true;
            }
        }
        ActiveTool::StickyNote => {
            state.push_undo(&page.id, &page.objects);
            let id = Uuid::new_v4().to_string();
            let new_note = DrawObject::StickyNote {
                id: id.clone(),
                x: page_p.x,
                y: page_p.y,
                width: 180.0,
                height: 140.0,
                text: String::new(),
                color: state.sticky_bg_color.into(),
                text_color: state.text_color.into(),
                font_size: state.text_font_size.clamp(10.0, 36.0),
                font_family: state.text_font_family,
                bold: state.text_bold,
                italic: state.text_italic,
                alignment: state.text_alignment,
                rotation: 0.0,
            };
            page.objects.push(new_note);
            state.rebuild_spatial_grid(&page.id, &page.objects);
            state.selected_ids = vec![id.clone()];
            state.editing_text_id = Some(id);
            state.focus_text_edit = true;
            state.current_tool = ActiveTool::Lasso;
        }
        ActiveTool::Hand => {
            state.selection_drag_page_id = Some(page.id.clone());
        }
        ActiveTool::Equation => {}
    }
}
