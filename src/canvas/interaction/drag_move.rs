use super::super::gizmo::SelectionData;
use super::super::sampling::{
    PointerSource, RawPointerSample, RawScreenEvent, append_lasso_sample, append_stroke_sample,
};
use super::super::state::CanvasState;
use super::super::types::{ActiveTool, ResizeCorner};
use super::{frame_resize_anchor_and_vec, resize_corner_to_handle_kind};
use crate::geometry::{
    MAX_EQUATION_SCALE, MAX_STICKY_FONT_SIZE, MAX_TEXT_FONT_SIZE, MIN_EQUATION_SCALE,
    MIN_STICKY_FONT_SIZE, MIN_TEXT_FONT_SIZE, SelectionFrame, ShapeTransformBox,
    TransformHandleKind, calculate_proportional_scale, calculate_single_axis_resize,
    combined_bounds_with_context, find_alignment_guides, find_connector_snap_site,
    object_bounds_with_context, remap_curve_points_for_resize, resolve_connector_endpoints,
    scale_object, snap_point_to_grid, snap_value_to_grid, translate_object,
};
use crate::model::{ConnectorEnd, ConnectorRoute, DrawObject, Page, Point2D, ShapeKind};
use eframe::egui::{Pos2, Rect, Response, Ui, Vec2};
use std::time::Instant;

/// Menangani pergerakan drag primer per sampel event: memindahkan seleksi, mengubah ukuran/rotasi handle, atau memperbarui draft alat.
#[allow(clippy::too_many_arguments)]
pub(super) fn handle_drag_moved(
    ui: &Ui,
    response: &Response,
    page: &mut Page,
    state: &mut CanvasState,
    sel: &SelectionData,
    ev: RawScreenEvent,
    sample_dt_secs: f32,
    multi_touch: bool,
    now: Instant,
    screen_to_page: impl Fn(Pos2) -> Pos2 + Copy,
) {
    let pos = ev.screen_pos;
    let page_p = screen_to_page(pos);

    // Handle moving selection
    if state.is_dragging_selection {
        if let Some(start) = state.drag_start_pos {
            let mut dx = page_p.x - start.x;
            let mut dy = page_p.y - start.y;

            // Shift-drag: Constrain ke gerakan ortogonal murni (Horizontal atau Vertikal)
            let shift_held = ui.input(|i| i.modifiers.shift);
            if shift_held {
                if dx.abs() > dy.abs() {
                    dy = 0.0;
                } else {
                    dx = 0.0;
                }
            }

            state.active_alignment_guides.clear();

            // Evaluasi Smart Alignment Guides & Grid Snapping
            let selected_objects: Vec<&DrawObject> = page
                .objects
                .iter()
                .filter(|o| state.selected_ids.contains(&o.id().to_string()) && !o.is_locked())
                .collect();
            if selected_objects.is_empty() {
                return;
            }

            if let Some(moving_bounds) =
                combined_bounds_with_context(&selected_objects, &page.objects)
            {
                let tentative_rect = moving_bounds.translate(Vec2::new(dx, dy));

                if state.smart_guides {
                    let target_rects: Vec<Rect> = page
                        .objects
                        .iter()
                        .filter(|o| !state.selected_ids.contains(&o.id().to_string()))
                        .map(|o| object_bounds_with_context(o, &page.objects))
                        .collect();

                    let (snap_adjust, guides) =
                        find_alignment_guides(tentative_rect, &target_rects, 8.0 / state.zoom);
                    dx += snap_adjust.x;
                    dy += snap_adjust.y;
                    state.active_alignment_guides = guides;
                } else if state.snap_to_grid {
                    let (snap_x, snapped_x) = snap_value_to_grid(
                        tentative_rect.left(),
                        state.grid_spacing,
                        8.0 / state.zoom,
                    );
                    if snapped_x {
                        dx += snap_x - tentative_rect.left();
                    }
                    let (snap_y, snapped_y) = snap_value_to_grid(
                        tentative_rect.top(),
                        state.grid_spacing,
                        8.0 / state.zoom,
                    );
                    if snapped_y {
                        dy += snap_y - tentative_rect.top();
                    }
                }
            }

            for obj in &mut page.objects {
                if state.selected_ids.contains(&obj.id().to_string()) && !obj.is_locked() {
                    translate_object(obj, dx, dy);
                    let id = obj.id().to_string();
                    state.invalidate_mesh_for_id(&id);
                }
            }
            state.drag_start_pos = Some(page_p);
            ui.ctx().request_repaint();
        }
    } else if let Some(corner) = state.resize_corner {
        if let Some(start) = state.drag_start_pos
            && let Some(b) = sel.rect
        {
            if corner == ResizeCorner::LineEnd {
                for obj in &mut page.objects {
                    if state.selected_ids.contains(&obj.id().to_string())
                        && let DrawObject::Shape {
                            shape_type: ShapeKind::Line,
                            x,
                            y,
                            width,
                            height,
                            ..
                        } = obj
                    {
                        // Titik awal (x, y) tetap sebagai pusat, titik akhir berotasi mengikuti kursor
                        *width = page_p.x - *x;
                        *height = page_p.y - *y;
                    }
                }
                state.drag_start_pos = Some(page_p);
            } else if corner == ResizeCorner::LineStart {
                for obj in &mut page.objects {
                    if state.selected_ids.contains(&obj.id().to_string())
                        && let DrawObject::Shape {
                            shape_type: ShapeKind::Line,
                            x,
                            y,
                            width,
                            height,
                            ..
                        } = obj
                    {
                        let end_x = *x + *width;
                        let end_y = *y + *height;
                        *x = page_p.x;
                        *y = page_p.y;
                        *width = end_x - *x;
                        *height = end_y - *y;
                    }
                }
                state.drag_start_pos = Some(page_p);
            } else if corner == ResizeCorner::Rotation {
                let pivot = if let Some((line_start, _)) = sel.single_line {
                    line_start
                } else if let Some(frame) = &sel.frame {
                    frame.pivot
                } else if let Some(b) = sel.rect {
                    b.center()
                } else {
                    page_p
                };
                let v_start = start - pivot;
                let v_curr = page_p - pivot;
                let mut angle = v_curr.y.atan2(v_curr.x) - v_start.y.atan2(v_start.x);
                if ui.input(|i| i.modifiers.shift) {
                    let step = std::f32::consts::TAU / 24.0;
                    angle = (angle / step).round() * step;
                }
                if angle.abs() > 0.001 {
                    for obj in &mut page.objects {
                        if state.selected_ids.contains(&obj.id().to_string()) {
                            crate::geometry::rotate_object(obj, pivot, angle);
                            let id = obj.id().to_string();
                            state.invalidate_mesh_for_id(&id);
                        }
                    }
                    state.drag_start_pos = Some(page_p);
                }
            } else if matches!(
                corner,
                ResizeCorner::ConnectorStart
                    | ResizeCorner::ConnectorEnd
                    | ResizeCorner::ConnectorControl(_)
            ) {
                let snap = find_connector_snap_site(
                    &page.objects,
                    Point2D::new(page_p.x, page_p.y),
                    24.0 / state.zoom,
                    None,
                );
                state.connector_snap_candidate = snap.clone();
                if let ResizeCorner::ConnectorControl(idx) = corner {
                    let endpoints: Vec<(usize, Point2D, Point2D)> = page
                        .objects
                        .iter()
                        .enumerate()
                        .filter_map(|(obj_idx, obj)| {
                            if state.selected_ids.iter().any(|id| id == obj.id())
                                && let DrawObject::Connector {
                                    start,
                                    end,
                                    route: ConnectorRoute::Orthogonal,
                                    ..
                                } = obj
                            {
                                let ((start_pt, _), (end_pt, _)) =
                                    resolve_connector_endpoints(start, end, &page.objects);
                                Some((obj_idx, start_pt, end_pt))
                            } else {
                                None
                            }
                        })
                        .collect();
                    for (obj_idx, obj) in page.objects.iter_mut().enumerate() {
                        if state.selected_ids.iter().any(|id| id == obj.id())
                            && let DrawObject::Connector {
                                route,
                                control_points,
                                ..
                            } = obj
                        {
                            let mut target_pt = Point2D::new(page_p.x, page_p.y);
                            if *route == ConnectorRoute::Orthogonal
                                && let Some(&(_, start_pt, end_pt)) =
                                    endpoints.iter().find(|&&(i, _, _)| i == obj_idx)
                            {
                                let prev = if idx == 0 {
                                    start_pt
                                } else if idx - 1 < control_points.len() {
                                    control_points[idx - 1]
                                } else {
                                    target_pt
                                };
                                let next = if idx + 1 < control_points.len() {
                                    control_points[idx + 1]
                                } else {
                                    end_pt
                                };
                                if (target_pt.x - prev.x).abs() < 8.0 {
                                    target_pt.x = prev.x;
                                } else if (target_pt.x - next.x).abs() < 8.0 {
                                    target_pt.x = next.x;
                                }
                                if (target_pt.y - prev.y).abs() < 8.0 {
                                    target_pt.y = prev.y;
                                } else if (target_pt.y - next.y).abs() < 8.0 {
                                    target_pt.y = next.y;
                                }
                            }
                            if idx < control_points.len() {
                                control_points[idx] = target_pt;
                            } else {
                                control_points.push(target_pt);
                            }
                        }
                    }
                } else {
                    for obj in &mut page.objects {
                        if state.selected_ids.iter().any(|id| id == obj.id())
                            && let DrawObject::Connector { start, end, .. } = obj
                        {
                            match corner {
                                ResizeCorner::ConnectorStart => {
                                    if let Some((shape_id, site, _)) = &snap {
                                        *start = ConnectorEnd::Attached {
                                            shape_id: shape_id.clone(),
                                            site: *site,
                                        };
                                    } else {
                                        *start = ConnectorEnd::Free {
                                            x: page_p.x,
                                            y: page_p.y,
                                        };
                                    }
                                }
                                ResizeCorner::ConnectorEnd => {
                                    if let Some((shape_id, site, _)) = &snap {
                                        *end = ConnectorEnd::Attached {
                                            shape_id: shape_id.clone(),
                                            site: *site,
                                        };
                                    } else {
                                        *end = ConnectorEnd::Free {
                                            x: page_p.x,
                                            y: page_p.y,
                                        };
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
                state.drag_start_pos = Some(page_p);
                ui.ctx().request_repaint();
            } else if matches!(corner, ResizeCorner::QuickDiagramDot(_)) {
                state.draft_connector_current = Some(Point2D::new(page_p.x, page_p.y));
                let snap = find_connector_snap_site(
                    &page.objects,
                    Point2D::new(page_p.x, page_p.y),
                    24.0 / state.zoom,
                    state.draft_connector_start.as_ref().and_then(|s| match s {
                        ConnectorEnd::Attached { shape_id, .. } => Some(shape_id.as_str()),
                        _ => None,
                    }),
                );
                state.connector_snap_candidate = snap;
                ui.ctx().request_repaint();
            } else if sel.is_single_selected
                && let Some(obj) = page
                    .objects
                    .iter_mut()
                    .find(|o| state.selected_ids.contains(&o.id().to_string()))
                && matches!(
                    obj,
                    DrawObject::Shape { .. }
                        | DrawObject::Image { .. }
                        | DrawObject::StickyNote { .. }
                        | DrawObject::Text { .. }
                        | DrawObject::Equation { .. }
                )
            {
                let effective_p = page_p + state.resize_handle_offset;
                if let Some((_, initial_obj)) = state
                    .resize_initial_objects
                    .iter()
                    .find(|(id, _)| id == obj.id())
                {
                    *obj = initial_obj.clone();
                }

                let init_frame = state
                    .resize_initial_frame
                    .clone()
                    .or_else(|| sel.frame.clone())
                    .unwrap_or_else(|| {
                        let init_b = state.resize_initial_bounds.unwrap_or(b);
                        SelectionFrame::new(init_b.center(), init_b.size(), 0.0, 20.0 / state.zoom)
                    });
                let (anchor, init_vec, sx, sy) = frame_resize_anchor_and_vec(&init_frame, corner);

                match obj {
                    DrawObject::Shape {
                        x,
                        y,
                        width,
                        height,
                        rotation,
                        locked,
                        shape_type,
                        curve_points,
                        ..
                    } if !*locked => {
                        let init_x = *x;
                        let init_y = *y;
                        let init_w = *width;
                        let init_h = *height;
                        let init_rot = *rotation;
                        let sign_x = if init_w < 0.0 { -1.0 } else { 1.0 };
                        let sign_y = if init_h < 0.0 { -1.0 } else { 1.0 };
                        let orig_box = ShapeTransformBox::new(
                            init_x.min(init_x + init_w),
                            init_y.min(init_y + init_h),
                            init_w.abs(),
                            init_h.abs(),
                            init_rot,
                        );
                        let (nx, ny, nw, nh) = match corner {
                            ResizeCorner::NorthWest
                            | ResizeCorner::NorthEast
                            | ResizeCorner::SouthEast
                            | ResizeCorner::SouthWest => calculate_proportional_scale(
                                resize_corner_to_handle_kind(corner),
                                Point2D::new(effective_p.x, effective_p.y),
                                orig_box,
                                4.0,
                            ),
                            ResizeCorner::North
                            | ResizeCorner::South
                            | ResizeCorner::East
                            | ResizeCorner::West => calculate_single_axis_resize(
                                resize_corner_to_handle_kind(corner),
                                Point2D::new(effective_p.x, effective_p.y),
                                orig_box,
                                4.0,
                            ),
                            _ => (orig_box.x, orig_box.y, orig_box.width, orig_box.height),
                        };
                        let signed_w = nw * sign_x;
                        let signed_h = nh * sign_y;
                        let final_x = if sign_x < 0.0 { nx + nw } else { nx };
                        let final_y = if sign_y < 0.0 { ny + nh } else { ny };
                        *x = final_x;
                        *y = final_y;
                        *width = signed_w;
                        *height = signed_h;
                        if *shape_type == ShapeKind::Curve && !curve_points.is_empty() {
                            *curve_points = remap_curve_points_for_resize(
                                curve_points,
                                ShapeTransformBox::new(init_x, init_y, init_w, init_h, init_rot),
                                final_x,
                                final_y,
                                signed_w,
                                signed_h,
                            );
                        }
                    }
                    DrawObject::Image {
                        x,
                        y,
                        width,
                        height,
                        rotation,
                        ..
                    } => {
                        let sign_x = if *width < 0.0 { -1.0 } else { 1.0 };
                        let sign_y = if *height < 0.0 { -1.0 } else { 1.0 };
                        let orig_box = ShapeTransformBox::new(
                            x.min(*x + *width),
                            y.min(*y + *height),
                            width.abs(),
                            height.abs(),
                            *rotation,
                        );
                        let (nx, ny, nw, nh) = if sx && sy || ui.input(|i| i.modifiers.shift) {
                            let h_kind = if sx && sy {
                                resize_corner_to_handle_kind(corner)
                            } else {
                                TransformHandleKind::SouthEast
                            };
                            if sx && sy {
                                calculate_proportional_scale(
                                    h_kind,
                                    Point2D::new(effective_p.x, effective_p.y),
                                    orig_box,
                                    8.0,
                                )
                            } else {
                                calculate_single_axis_resize(
                                    resize_corner_to_handle_kind(corner),
                                    Point2D::new(effective_p.x, effective_p.y),
                                    orig_box,
                                    8.0,
                                )
                            }
                        } else {
                            calculate_single_axis_resize(
                                resize_corner_to_handle_kind(corner),
                                Point2D::new(effective_p.x, effective_p.y),
                                orig_box,
                                8.0,
                            )
                        };
                        *x = if sign_x < 0.0 { nx + nw } else { nx };
                        *y = if sign_y < 0.0 { ny + nh } else { ny };
                        *width = nw * sign_x;
                        *height = nh * sign_y;
                    }
                    DrawObject::StickyNote {
                        x,
                        y,
                        width,
                        height,
                        rotation,
                        font_size,
                        ..
                    } => {
                        let init_w = width.abs().max(1.0);
                        let orig_box = ShapeTransformBox::new(
                            x.min(*x + *width),
                            y.min(*y + *height),
                            width.abs(),
                            height.abs(),
                            *rotation,
                        );
                        let is_corner_or_shift = (sx && sy) || ui.input(|i| i.modifiers.shift);
                        let (nx, ny, nw, nh) = if sx && sy {
                            calculate_proportional_scale(
                                resize_corner_to_handle_kind(corner),
                                Point2D::new(effective_p.x, effective_p.y),
                                orig_box,
                                40.0,
                            )
                        } else {
                            calculate_single_axis_resize(
                                resize_corner_to_handle_kind(corner),
                                Point2D::new(effective_p.x, effective_p.y),
                                orig_box,
                                40.0,
                            )
                        };
                        *x = nx;
                        *y = ny;
                        *width = nw;
                        *height = nh;
                        if is_corner_or_shift && font_size.is_finite() {
                            let s = (nw / init_w).clamp(0.1, 10.0);
                            *font_size =
                                (*font_size * s).clamp(MIN_STICKY_FONT_SIZE, MAX_STICKY_FONT_SIZE);
                        }
                    }
                    DrawObject::Text {
                        x, y, font_size, ..
                    } => {
                        let cur_vec = effective_p - anchor;
                        let denom = init_vec.length_sq().max(1.0);
                        let s = (cur_vec.dot(init_vec) / denom).clamp(0.05, 15.0);
                        let init_fs = if font_size.is_finite() && *font_size > 1e-4 {
                            *font_size
                        } else {
                            16.0
                        };
                        let new_fs = (init_fs * s).clamp(MIN_TEXT_FONT_SIZE, MAX_TEXT_FONT_SIZE);
                        let eff_s = new_fs / init_fs;
                        *x = anchor.x + (*x - anchor.x) * eff_s;
                        *y = anchor.y + (*y - anchor.y) * eff_s;
                        *font_size = new_fs;
                    }
                    DrawObject::Equation {
                        x,
                        y,
                        scale,
                        locked,
                        ..
                    } if !*locked => {
                        let cur_vec = effective_p - anchor;
                        let denom = init_vec.length_sq().max(1.0);
                        let s = (cur_vec.dot(init_vec) / denom).clamp(0.05, 15.0);
                        let init_sc = if scale.is_finite() && *scale > 1e-4 {
                            *scale
                        } else {
                            1.0
                        };
                        let new_sc = (init_sc * s).clamp(MIN_EQUATION_SCALE, MAX_EQUATION_SCALE);
                        let eff_s = new_sc / init_sc;
                        let new_center = anchor + (init_frame.pivot - anchor) * eff_s;
                        let new_w = init_frame.local_size.x * eff_s;
                        let new_h = init_frame.local_size.y * eff_s;
                        *x = new_center.x - new_w * 0.5;
                        *y = new_center.y - new_h * 0.5;
                        *scale = new_sc;
                    }
                    _ => {}
                }
                let id = obj.id().to_string();
                state.invalidate_mesh_for_id(&id);
                state.drag_start_pos = Some(page_p);
                ui.ctx().request_repaint();
            } else {
                let effective_p = page_p + state.resize_handle_offset;
                let init_b = state.resize_initial_bounds.unwrap_or(b);
                let is_corner_handle = matches!(
                    corner,
                    ResizeCorner::NorthWest
                        | ResizeCorner::NorthEast
                        | ResizeCorner::SouthEast
                        | ResizeCorner::SouthWest
                );

                let (origin, sx, sy) = match corner {
                    ResizeCorner::SouthEast => (init_b.left_top(), true, true),
                    ResizeCorner::NorthWest => (init_b.right_bottom(), true, true),
                    ResizeCorner::NorthEast => (init_b.left_bottom(), true, true),
                    ResizeCorner::SouthWest => (init_b.right_top(), true, true),
                    ResizeCorner::East => {
                        (Pos2::new(init_b.left(), init_b.center().y), true, false)
                    }
                    ResizeCorner::West => {
                        (Pos2::new(init_b.right(), init_b.center().y), true, false)
                    }
                    ResizeCorner::South => {
                        (Pos2::new(init_b.center().x, init_b.top()), false, true)
                    }
                    ResizeCorner::North => {
                        (Pos2::new(init_b.center().x, init_b.bottom()), false, true)
                    }
                    _ => (init_b.center(), true, true),
                };

                let orig_w = init_b.width().max(1.0);
                let orig_h = init_b.height().max(1.0);
                let min_extent = 4.0_f32;
                let raw_dx = match corner {
                    ResizeCorner::SouthEast | ResizeCorner::NorthEast | ResizeCorner::East => {
                        (effective_p.x - origin.x).max(min_extent)
                    }
                    ResizeCorner::NorthWest | ResizeCorner::SouthWest | ResizeCorner::West => {
                        (origin.x - effective_p.x).max(min_extent)
                    }
                    _ => (effective_p.x - origin.x).abs().max(min_extent),
                };
                let raw_dy = match corner {
                    ResizeCorner::SouthEast | ResizeCorner::SouthWest | ResizeCorner::South => {
                        (effective_p.y - origin.y).max(min_extent)
                    }
                    ResizeCorner::NorthWest | ResizeCorner::NorthEast | ResizeCorner::North => {
                        (origin.y - effective_p.y).max(min_extent)
                    }
                    _ => (effective_p.y - origin.y).abs().max(min_extent),
                };

                let mut scale_x = if sx {
                    (raw_dx / orig_w).clamp(0.05, 15.0)
                } else {
                    1.0
                };
                let mut scale_y = if sy {
                    (raw_dy / orig_h).clamp(0.05, 15.0)
                } else {
                    1.0
                };

                if is_corner_handle || ui.input(|i| i.modifiers.shift) {
                    let s = if sx && sy {
                        let init_handle = match corner {
                            ResizeCorner::SouthEast => init_b.right_bottom(),
                            ResizeCorner::NorthWest => init_b.left_top(),
                            ResizeCorner::NorthEast => init_b.right_top(),
                            ResizeCorner::SouthWest => init_b.left_bottom(),
                            _ => init_b.right_bottom(),
                        };
                        let init_diag = init_handle - origin;
                        let cur_vec = effective_p - origin;
                        (cur_vec.dot(init_diag) / init_diag.length_sq().max(1.0)).clamp(0.05, 15.0)
                    } else if sx {
                        scale_x
                    } else {
                        scale_y
                    };
                    scale_x = s;
                    scale_y = s;
                }

                for obj in &mut page.objects {
                    if state.selected_ids.iter().any(|id| id == obj.id()) {
                        if obj.is_locked() {
                            continue;
                        }
                        if let Some((_, initial_obj)) = state
                            .resize_initial_objects
                            .iter()
                            .find(|(id, _)| id == obj.id())
                        {
                            *obj = initial_obj.clone();
                        }
                        scale_object(obj, origin, scale_x, scale_y);
                        let id = obj.id().to_string();
                        state.invalidate_mesh_for_id(&id);
                    }
                }
                state.drag_start_pos = Some(page_p);
                ui.ctx().request_repaint();
            }
        }
    } else {
        match state.current_tool {
            ActiveTool::Pen | ActiveTool::Pencil | ActiveTool::Highlighter => {
                if state.active_stroke_page_id.as_deref() == Some(&page.id) {
                    if let Some(recognized) = &mut state.recognized_draft_shape {
                        let shift_held = ui.input(|i| i.modifiers.shift);
                        match recognized.kind {
                            ShapeKind::Line => {
                                // Ujung bebas mengikuti kursor; angle snapping 15° otomatis hanya aktif
                                // saat Smart Alignment Guides menyala (atau saat pengguna menahan Shift).
                                let mut dx = page_p.x - recognized.x;
                                let mut dy = page_p.y - recognized.y;
                                let angle = dy.atan2(dx);
                                let snap_interval = 15.0_f32.to_radians();
                                let snapped_angle = (angle / snap_interval).round() * snap_interval;
                                let angle_diff = (angle - snapped_angle).abs();
                                if shift_held
                                    || (state.smart_guides && angle_diff < 5.0_f32.to_radians())
                                {
                                    let len = (dx * dx + dy * dy).sqrt();
                                    dx = len * snapped_angle.cos();
                                    dy = len * snapped_angle.sin();
                                }
                                recognized.width = dx;
                                recognized.height = dy;
                                ui.ctx().request_repaint();
                            }
                            _ => {
                                // Bentuk 2D (Ellipse, Rectangle, Parallelogram, Triangle, ScaleneTriangle):
                                // Pertahankan posisi dan dimensi hasil pengenalan geometri asli yang presisi.
                                // Jangan menimpa dimensi dengan selisih kursor (page_p - min_x) yang menyebabkan
                                // lingkaran atau bentuk besar menciut menjadi sangat kecil.
                            }
                        }
                    } else if state.draft_stroke.is_some() {
                        if let PointerSource::Touch { id, .. } = ev.source
                            && state.active_touch_id.is_none()
                        {
                            state.active_touch_id = Some(id);
                        }
                        let dt_secs = state
                            .last_stroke_move_time
                            .map(|t| {
                                now.saturating_duration_since(t)
                                    .as_secs_f32()
                                    .max(sample_dt_secs)
                            })
                            .unwrap_or(sample_dt_secs);
                        let is_highlighter = state.current_tool == ActiveTool::Highlighter;
                        let prev_pressure = state
                            .draft_stroke
                            .as_ref()
                            .and_then(|pts| pts.last().map(|p| p.pressure));
                        let pressure = state.resolve_sample_pressure(
                            ev.raw_pressure,
                            is_highlighter,
                            prev_pressure,
                        );
                        let seq = state.pointer_sample_seq;
                        let sample = RawPointerSample {
                            screen_pos: pos,
                            page_pos: page_p,
                            raw_pressure: ev.raw_pressure,
                            effective_pressure: pressure,
                            phase: ev.phase,
                            source: ev.source,
                            sequence: seq,
                            dt_secs,
                        };
                        let prev_screen_pos = state.raw_stroke_samples.last().map(|s| s.screen_pos);
                        let mut draft_pts = state.draft_stroke.take().unwrap_or_default();
                        let added = append_stroke_sample(
                            &mut state.raw_stroke_samples,
                            &mut draft_pts,
                            sample,
                            state.palm_rejection_enabled,
                            multi_touch,
                        );
                        state.draft_stroke = Some(draft_pts);
                        if added {
                            state.pointer_sample_seq = seq + 1;
                            if prev_screen_pos.is_none_or(|p| (pos - p).length_sq() >= 0.04) {
                                state.last_stroke_move_time = Some(now);
                            }
                        }
                    }
                }
            }
            ActiveTool::Shape(_) => {
                if state.active_stroke_page_id.as_deref() == Some(&page.id) {
                    let mut final_p = page_p;
                    if state.snap_to_grid {
                        let (snapped, _) = snap_point_to_grid(
                            Point2D::new(page_p.x, page_p.y),
                            state.grid_spacing,
                            8.0 / state.zoom,
                        );
                        final_p = snapped.to_pos2();
                    }
                    state.draft_shape_current = Some(final_p);
                }
            }
            ActiveTool::Connector => {
                if state.active_stroke_page_id.as_deref() == Some(&page.id) {
                    let exclude = match &state.draft_connector_start {
                        Some(ConnectorEnd::Attached { shape_id, .. }) => Some(shape_id.as_str()),
                        _ => None,
                    };
                    state.connector_snap_candidate = find_connector_snap_site(
                        &page.objects,
                        Point2D::new(page_p.x, page_p.y),
                        24.0 / state.zoom,
                        exclude,
                    );
                    let cur_pt = state
                        .connector_snap_candidate
                        .as_ref()
                        .map(|(_, _, p)| *p)
                        .unwrap_or(Point2D::new(page_p.x, page_p.y));
                    state.draft_connector_current = Some(cur_pt);
                    ui.ctx().request_repaint();
                }
            }
            ActiveTool::Eraser => {
                if state.active_stroke_page_id.as_deref() == Some(&page.id) {
                    let erase_radius = state.eraser_page_radius();
                    let seq = state.pointer_sample_seq;
                    state.pointer_sample_seq = seq + 1;
                    state.raw_stroke_samples.push(RawPointerSample {
                        screen_pos: pos,
                        page_pos: page_p,
                        raw_pressure: ev.raw_pressure,
                        effective_pressure: 1.0,
                        phase: ev.phase,
                        source: ev.source,
                        sequence: seq,
                        dt_secs: sample_dt_secs,
                    });
                    let erased = if let Some(prev_p) = state.last_erase_sample_pos {
                        state.erase_along_segment(page, prev_p, page_p, erase_radius)
                    } else {
                        state.erase_at(page, page_p, erase_radius)
                    };
                    state.last_erase_sample_pos = Some(page_p);
                    if erased {
                        ui.ctx().request_repaint();
                    }
                }
            }
            ActiveTool::Lasso => {
                if state.active_stroke_page_id.as_deref() == Some(&page.id) {
                    let seq = state.pointer_sample_seq;
                    let sample = RawPointerSample {
                        screen_pos: pos,
                        page_pos: page_p,
                        raw_pressure: ev.raw_pressure,
                        effective_pressure: 1.0,
                        phase: ev.phase,
                        source: ev.source,
                        sequence: seq,
                        dt_secs: sample_dt_secs,
                    };
                    if append_lasso_sample(
                        &mut state.raw_stroke_samples,
                        &mut state.lasso_points,
                        sample,
                    ) {
                        state.pointer_sample_seq = seq + 1;
                    }
                }
            }
            ActiveTool::Laser => {
                state.laser_is_drawing = true;
                state.laser_last_active = Instant::now();
                let should_add = state
                    .current_laser_stroke
                    .last()
                    .is_none_or(|last_p| last_p.distance(pos) > 0.5);
                if should_add {
                    state.current_laser_stroke.push(pos);
                }
                ui.ctx().request_repaint();
            }
            ActiveTool::Hand => {
                state.pan_offset += response.drag_delta();
            }
            _ => {}
        }
    }
}
