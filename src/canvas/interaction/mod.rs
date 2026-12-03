mod drag_move;
mod drag_start;
mod drag_stop;
pub mod pointer_drag;
pub mod post_render;
pub mod quick_diagram;

pub(crate) use pointer_drag::handle_pointer_drag_interaction;
pub(crate) use post_render::handle_post_render_pointer_interaction;
pub(crate) use quick_diagram::hit_test_quick_diagram_dot;

use super::gizmo::SelectionData;
use super::state::CanvasState;
use super::types::{ActiveTool, ResizeCorner};
use crate::geometry::{
    SelectionFrame, TransformHandleKind, hit_test_connector_details, hit_test_connector_midpoint,
    hit_test_transform_handles, point_in_polygon,
};
use crate::model::{Page, Point2D};
use eframe::egui::{Pos2, Vec2};

/// Memetakan varian `ResizeCorner` ke `TransformHandleKind` untuk perhitungan geometri transformasi.
pub(super) fn resize_corner_to_handle_kind(corner: ResizeCorner) -> TransformHandleKind {
    match corner {
        ResizeCorner::NorthWest => TransformHandleKind::NorthWest,
        ResizeCorner::North => TransformHandleKind::North,
        ResizeCorner::NorthEast => TransformHandleKind::NorthEast,
        ResizeCorner::East => TransformHandleKind::East,
        ResizeCorner::SouthEast => TransformHandleKind::SouthEast,
        ResizeCorner::South => TransformHandleKind::South,
        ResizeCorner::SouthWest => TransformHandleKind::SouthWest,
        ResizeCorner::West => TransformHandleKind::West,
        _ => TransformHandleKind::SouthEast,
    }
}

/// Menghitung titik jangkar berlawanan dan vektor arah handle awal dari `SelectionFrame` (mendukung rotasi).
pub(super) fn frame_resize_anchor_and_vec(
    frame: &SelectionFrame,
    corner: ResizeCorner,
) -> (Pos2, Vec2, bool, bool) {
    let corners = frame.corners; // [NW, NE, SE, SW]
    let cos_r = frame.rotation.cos();
    let sin_r = frame.rotation.sin();
    let right_dir = Vec2::new(cos_r, sin_r);
    let down_dir = Vec2::new(-sin_r, cos_r);
    let w0 = frame.local_size.x.max(1.0);
    let h0 = frame.local_size.y.max(1.0);

    match corner {
        ResizeCorner::SouthEast => (corners[0], corners[2] - corners[0], true, true),
        ResizeCorner::NorthWest => (corners[2], corners[0] - corners[2], true, true),
        ResizeCorner::NorthEast => (corners[3], corners[1] - corners[3], true, true),
        ResizeCorner::SouthWest => (corners[1], corners[3] - corners[1], true, true),
        ResizeCorner::East => (
            corners[0].lerp(corners[3], 0.5),
            right_dir * w0,
            true,
            false,
        ),
        ResizeCorner::West => (
            corners[1].lerp(corners[2], 0.5),
            -right_dir * w0,
            true,
            false,
        ),
        ResizeCorner::South => (corners[0].lerp(corners[1], 0.5), down_dir * h0, false, true),
        ResizeCorner::North => (
            corners[3].lerp(corners[2], 0.5),
            -down_dir * h0,
            false,
            true,
        ),
        _ => (frame.pivot, right_dir * w0, true, true),
    }
}

/// Memeriksa apakah titik halaman `page_p` mengenai handle transformasi, garis, konektor,
/// titik Quick Diagram, atau area seleksi aktif.
pub(super) fn hits_selection_or_diagram_handle(
    page: &Page,
    state: &CanvasState,
    sel: &SelectionData,
    page_p: Pos2,
) -> bool {
    if let Some((line_start, line_end)) = sel.single_line {
        let handle_dist = 14.0 / state.zoom;
        let dir = line_end - line_start;
        let dir_norm = if dir.length() > 1e-3 {
            dir / dir.length()
        } else {
            Vec2::new(1.0, 0.0)
        };
        let line_rot_handle = line_end + dir_norm * (22.0 / state.zoom);
        if (page_p - line_rot_handle).length() <= handle_dist
            || (page_p - line_end).length() <= handle_dist
            || (page_p - line_start).length() <= handle_dist
            || (state.current_tool == ActiveTool::Lasso
                && crate::geometry::point_to_segment_dist(page_p, line_start, line_end)
                    <= handle_dist)
        {
            return true;
        }
    } else if hit_test_quick_diagram_dot(sel, state, page_p).is_some() {
        return true;
    }

    if let Some((conn_id, Some(poly))) = &sel.single_connector {
        let is_conn_locked = page
            .objects
            .iter()
            .any(|o| o.id() == conn_id && o.is_locked());
        if !is_conn_locked {
            let handle_dist = 14.0 / state.zoom;
            let pt = Point2D::new(page_p.x, page_p.y);
            if hit_test_connector_midpoint(pt, poly, handle_dist).is_some()
                || hit_test_connector_details(pt, poly, handle_dist).is_some()
            {
                return true;
            }
        }
    } else if matches!(state.current_tool, ActiveTool::Lasso | ActiveTool::Shape(_))
        && let Some(frame) = &sel.frame
        && !sel.all_locked
    {
        let handle_dist = 14.0 / state.zoom;
        if hit_test_transform_handles(
            &frame.handles,
            Point2D::new(page_p.x, page_p.y),
            handle_dist,
        )
        .is_some()
        {
            return true;
        }
        let inside_selection = if frame.rotation.abs() < 1e-4 {
            sel.rect.map(|r| r.contains(page_p)).unwrap_or(false)
        } else {
            point_in_polygon(page_p, &frame.corners)
        };
        if inside_selection {
            return true;
        }
    }

    false
}

pub(super) fn is_gesture_owned_by_page(state: &CanvasState, page: &Page) -> bool {
    if !state.pointer_gesture_active {
        return false;
    }
    if let Some(pid) = state.active_stroke_page_id.as_deref() {
        return pid == page.id;
    }
    if let Some(pid) = state.selection_drag_page_id.as_deref() {
        return pid == page.id;
    }
    if state.is_dragging_selection || state.resize_corner.is_some() {
        return page
            .objects
            .iter()
            .any(|o| state.selected_ids.iter().any(|id| id == o.id()));
    }
    state.laser_is_drawing
}
