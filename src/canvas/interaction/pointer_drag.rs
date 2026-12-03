use super::super::gizmo::SelectionData;
use super::super::sampling::{
    PointerSamplePhase, PointerSource, RawScreenEvent, collect_frame_pointer_batch,
};
use super::super::state::CanvasState;
use super::super::types::ActiveTool;
use super::drag_move::handle_drag_moved;
use super::drag_start::handle_drag_started;
use super::drag_stop::handle_drag_stopped;
use super::post_render::update_hold_to_snap;
use super::{hits_selection_or_diagram_handle, is_gesture_owned_by_page};
use crate::model::Page;
use eframe::egui::{PointerButton, Pos2, Response, Ui};
use std::time::Instant;

/// Menangani seluruh interaksi drag primer, sampling pointer berpresisi tinggi, dan hold-to-snap pada kanvas halaman.
#[allow(clippy::too_many_arguments)]
pub(crate) fn handle_pointer_drag_interaction(
    ui: &Ui,
    response: &Response,
    page: &mut Page,
    state: &mut CanvasState,
    sel: &SelectionData,
    pointer_pos: Option<Pos2>,
    now: Instant,
    screen_to_page: impl Fn(Pos2) -> Pos2 + Copy,
) {
    state.stroke_committed_this_frame = false;

    let (press_origin, primary_down, multi_touch, frame_dt, batch) = ui.input(|i| {
        let press_orig = i.pointer.press_origin();
        let prim_down = i.pointer.primary_down();
        let mt = i.multi_touch().is_some();
        let dt = i.stable_dt.clamp(0.001, 0.1);
        let b = collect_frame_pointer_batch(
            &i.raw.events,
            state.active_touch_id,
            press_orig,
            pointer_pos,
        );
        (press_orig, prim_down, mt, dt, b)
    });

    let owns_active_gesture = is_gesture_owned_by_page(state, page);

    // Tangani pembatalan pointer eksplisit (`TouchPhase::Cancel` pada sentuhan aktif,
    // atau `PointerGone` tanpa pelepasan normal) secara aman.
    if batch.should_cancel()
        && (owns_active_gesture
            || (!state.pointer_gesture_active && response.is_pointer_button_down_on()))
    {
        state.active_alignment_guides.clear();
        state.eraser_undo_pushed = false;
        state.last_whole_erase_pos = None;
        state.last_erase_sample_pos = None;
        state.is_dragging_selection = false;
        state.drag_start_pos = None;
        state.resize_corner = None;
        state.laser_is_drawing = false;
        state.current_laser_stroke.clear();
        state.clear_active_draft_state();
        return;
    }

    // Catat event tekan awal (Press) pada kanvas ini agar tekanan/sumber awal tidak hilang bila drag baru dimulai di frame berikutnya
    if let Some(press_ev) = batch
        .events
        .iter()
        .find(|e| e.phase == PointerSamplePhase::Press && response.rect.contains(e.screen_pos))
    {
        state.pending_press_event = Some(*press_ev);
        if batch.active_touch_id.is_some() {
            state.active_touch_id = batch.active_touch_id;
        }
    }

    let mut started_this_frame = false;
    if response.drag_started_by(PointerButton::Primary)
        && let Some(pos) = pointer_pos
    {
        if !state.pointer_gesture_active {
            handle_drag_started(ui, page, state, sel, pos, &batch, screen_to_page);
            state.pointer_gesture_active = true;
            started_this_frame = true;
        }
    } else if !state.pointer_gesture_active
        && matches!(
            state.current_tool,
            ActiveTool::Pen
                | ActiveTool::Pencil
                | ActiveTool::Highlighter
                | ActiveTool::Eraser
                | ActiveTool::Lasso
                | ActiveTool::Laser
        )
    {
        // Tangkap goresan/gerakan sangat pendek (< threshold drag 6px egui) sejak pointer ditekan dan bergerak
        let press_in_this_canvas = response.is_pointer_button_down_on()
            || ((response.hovered() || response.clicked() || response.drag_stopped())
                && batch.events.iter().any(|e| {
                    e.phase == PointerSamplePhase::Press && response.rect.contains(e.screen_pos)
                }));
        let start_candidate = press_origin
            .or_else(|| {
                batch
                    .events
                    .iter()
                    .find(|e| e.phase == PointerSamplePhase::Press)
                    .map(|e| e.screen_pos)
            })
            .or(pointer_pos);

        if press_in_this_canvas
            && let Some(start_pos) = start_candidate
            && response.rect.contains(start_pos)
        {
            let has_movement = batch
                .events
                .iter()
                .any(|e| (e.screen_pos - start_pos).length_sq() > 1e-6)
                || pointer_pos.is_some_and(|p| (p - start_pos).length_sq() > 1e-6);
            let has_pressure_change = batch.events.len() >= 2
                && batch
                    .events
                    .windows(2)
                    .any(|w| match (w[0].raw_pressure, w[1].raw_pressure) {
                        (Some(a), Some(b)) => (a - b).abs() > 1e-4,
                        _ => false,
                    });

            let start_page_p = screen_to_page(start_pos);
            if (has_movement || has_pressure_change)
                && !hits_selection_or_diagram_handle(page, state, sel, start_page_p)
            {
                handle_drag_started(ui, page, state, sel, start_pos, &batch, screen_to_page);
                state.pointer_gesture_active = true;
                started_this_frame = true;
            }
        }
    }

    let is_active_on_this_page = is_gesture_owned_by_page(state, page);

    if is_active_on_this_page
        || (!state.pointer_gesture_active && response.dragged_by(PointerButton::Primary))
    {
        let start_ref = press_origin.or(pointer_pos);
        let sample_count = batch.events.len().max(1);
        let dt_per_sample = frame_dt / (sample_count as f32);
        let mut last_processed_screen_pos: Option<Pos2> = None;

        for (idx, ev) in batch.events.iter().enumerate() {
            if ev.phase == PointerSamplePhase::Cancel {
                continue;
            }
            // Jika baru saja memulai gesture di frame ini pada titik awal yang sama dan tekanan yang sama, lewati sampel awal yang sudah dicatat
            if started_this_frame
                && idx == 0
                && let Some(s_ref) = start_ref
                && (ev.screen_pos - s_ref).length_sq() <= 1e-6
                && state.raw_stroke_samples.first().is_some_and(|first| {
                    ev.raw_pressure
                        .is_none_or(|rp| first.raw_pressure == Some(rp))
                })
            {
                last_processed_screen_pos = Some(ev.screen_pos);
                continue;
            }

            handle_drag_moved(
                ui,
                response,
                page,
                state,
                sel,
                *ev,
                dt_per_sample,
                multi_touch,
                now,
                screen_to_page,
            );
            last_processed_screen_pos = Some(ev.screen_pos);
        }

        if let Some(pos) = pointer_pos
            && last_processed_screen_pos.is_none_or(|last_p| (last_p - pos).length_sq() > 1e-6)
            && !(started_this_frame
                && start_ref.is_some_and(|s_ref| (s_ref - pos).length_sq() <= 1e-6))
        {
            let fallback_ev = RawScreenEvent {
                screen_pos: pos,
                raw_pressure: batch.events.last().and_then(|e| e.raw_pressure),
                phase: PointerSamplePhase::Move,
                source: batch
                    .events
                    .last()
                    .map(|e| e.source)
                    .unwrap_or(PointerSource::Mouse),
            };
            handle_drag_moved(
                ui,
                response,
                page,
                state,
                sel,
                fallback_ev,
                dt_per_sample,
                multi_touch,
                now,
                screen_to_page,
            );
        }
    }

    // Fase 8.1 & G4: Deteksi tahan pena (~500 ms) di akhir goresan untuk Shape Recognition
    update_hold_to_snap(ui, page, state, now);

    let released_in_batch = batch.released
        || batch
            .events
            .iter()
            .any(|e| e.phase == PointerSamplePhase::Release);
    if (is_active_on_this_page && (response.drag_stopped() || !primary_down || released_in_batch))
        || (state.pointer_gesture_active
            && state.active_stroke_page_id.is_none()
            && state.selection_drag_page_id.is_none()
            && response.drag_stopped())
    {
        let stop_pos = batch
            .events
            .iter()
            .rev()
            .find(|e| e.phase == PointerSamplePhase::Release)
            .map(|e| e.screen_pos)
            .or(pointer_pos)
            .or_else(|| batch.events.last().map(|e| e.screen_pos));
        handle_drag_stopped(ui, page, state, stop_pos, &batch, screen_to_page);
    }
}
