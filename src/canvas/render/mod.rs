mod objects;
mod overlays;

use super::gizmo::{SelectionData, render_alignment_guides, render_selection_gizmo};
use super::highlighter_renderer::{
    HighlighterCacheScope, active_highlighter_draft, build_highlighter_layer_shape,
};
use super::interaction::{handle_pointer_drag_interaction, handle_post_render_pointer_interaction};
use super::laser::render_laser_trail;
use super::state::CanvasState;
pub use super::widgets::FloatingToolbarStyle;
use super::widgets::{render_equation_modal_dialog, render_inline_text_editor};
use super::zoom_window::render_zoom_target_indicator;
use crate::geometry::object_bounds;
use crate::model::{DrawObject, Page};
use eframe::egui::{self, Pos2, Rect, Response, Sense, Ui, Vec2};
use objects::render_page_background_and_objects;
pub(crate) use overlays::draw_eraser_cursor_indicator;
use overlays::{render_active_draft_and_lasso, render_canvas_context_menu, render_eraser_cursor};
use std::time::Instant;

pub fn render_page_canvas(ui: &mut Ui, page: &mut Page, state: &mut CanvasState) -> Response {
    let desired_size = Vec2::new(page.width * state.zoom, page.height * state.zoom);
    let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());
    // Fase 8.9: Metadata Aksesibilitas (AccessKit) untuk kanvas halaman
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Other, true, "Kanvas Catatan RustNotes")
    });
    let painter = ui.painter_at(rect);

    let zoom = state.zoom;
    let origin = rect.min;
    let screen_clip_rect = ui.clip_rect();

    // Transform from screen coordinates to page coordinates
    let screen_to_page = move |screen_pos: Pos2| -> Pos2 {
        let rel = screen_pos - origin;
        Pos2::new(rel.x / zoom, rel.y / zoom)
    };

    let page_to_screen =
        move |page_pos: Pos2| -> Pos2 { origin + Vec2::new(page_pos.x * zoom, page_pos.y * zoom) };

    // 1. User interaction logic runs BEFORE rendering page objects so drag/resize mutations reflect in the SAME frame (zero 1-frame lag).
    let pointer_pos = response.interact_pointer_pos();
    let now = Instant::now();
    let idle_threshold = 1.0_f32; // tahan 1.0 detik setelah berhenti menggambar
    let fade_duration = 0.7_f32; // fade out halus selama 0.7 detik

    let elapsed = now.duration_since(state.laser_last_active).as_secs_f32();
    let laser_alpha = if state.laser_is_drawing || elapsed < idle_threshold {
        1.0_f32 // jika sedang menggambar atau jeda waktu singkat: TETAP 100% PERSISTEN
    } else {
        let fade_progress = (elapsed - idle_threshold) / fade_duration;
        (1.0 - fade_progress).clamp(0.0, 1.0)
    };

    if laser_alpha <= 0.0 && !state.laser_is_drawing {
        state.laser_strokes.clear();
        state.current_laser_stroke.clear();
    } else if !state.laser_strokes.is_empty() || !state.current_laser_stroke.is_empty() {
        if state.laser_is_drawing
            || elapsed >= idle_threshold
            || state.laser_color_mode == crate::model::LaserColorMode::Rainbow
        {
            ui.ctx().request_repaint();
        } else {
            let remaining_hold = (idle_threshold - elapsed).max(0.016);
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f32(remaining_hold));
        }
    }

    let sel = SelectionData::compute(page, state);
    handle_pointer_drag_interaction(
        ui,
        &response,
        page,
        state,
        &sel,
        pointer_pos,
        now,
        screen_to_page,
    );

    // Pre-cache textures asynchronously with zoom-aware LOD for visible page background and images
    let ppp = ui.ctx().pixels_per_point().max(1.0);
    let visible_screen_rect_for_tex = rect.intersect(screen_clip_rect);
    if visible_screen_rect_for_tex.is_positive() {
        let visible_page_rect_for_tex = Rect::from_min_max(
            screen_to_page(visible_screen_rect_for_tex.min),
            screen_to_page(visible_screen_rect_for_tex.max),
        );
        if let crate::model::PageBackground::Image { asset_id }
        | crate::model::PageBackground::Pdf { asset_id, .. } =
            page.effective_background().as_ref()
        {
            let bg_target_side = crate::canvas::state::target_canvas_texture_side(
                page.width.max(page.height),
                zoom,
                ppp,
            );
            state.request_canvas_texture_async(ui.ctx(), asset_id, bg_target_side);
        }
        for obj in &page.objects {
            if let DrawObject::Image {
                asset_id,
                width,
                height,
                ..
            } = obj
                && object_bounds(obj).intersects(visible_page_rect_for_tex.expand(32.0))
            {
                let img_target_side =
                    crate::canvas::state::target_canvas_texture_side(width.max(*height), zoom, ppp);
                state.request_canvas_texture_async(ui.ctx(), asset_id, img_target_side);
            }
        }
    }

    // 2 & 3. Draw Paper Background, Patterns, Reserve Highlighter Underlay Slot, and Draw Updated Content Layer
    let hl_shape_idx = render_page_background_and_objects(
        &painter,
        rect,
        screen_clip_rect,
        origin,
        ppp,
        page,
        state,
        page_to_screen,
    );

    // Populate Pass 1 (Highlighter Underlay Layer) after pointer interaction so committed
    // highlighters and any active highlighter draft share one non-stacking coverage composite.
    let active_hl_draft = if state.active_stroke_page_id.as_deref() == Some(&page.id)
        && state.recognized_draft_shape.is_none()
    {
        active_highlighter_draft(
            state.current_tool,
            state.draft_stroke.as_deref(),
            state.stroke_color,
            state.stroke_width,
            state.stroke_style,
        )
    } else {
        None
    };
    let visible_screen_rect = rect.intersect(screen_clip_rect);
    if visible_screen_rect.is_positive() {
        let visible_page_rect = Rect::from_min_max(
            screen_to_page(visible_screen_rect.min),
            screen_to_page(visible_screen_rect.max),
        );
        if let Some(hl_shape) = build_highlighter_layer_shape(
            ui.ctx(),
            HighlighterCacheScope::MainCanvas,
            page,
            active_hl_draft,
            &mut state.highlighter_cache,
            state.highlighter_opacity,
            state.smoothing_steps,
            zoom,
            rect,
            screen_clip_rect,
            visible_page_rect,
            page_to_screen,
        ) {
            painter.set(hl_shape_idx, hl_shape);
        }
    }

    // 4 & 5. Render Active Draft Stroke/Shape, Connector Snap Sites, and Active Lasso Loop
    render_active_draft_and_lasso(ui, &painter, page, state, now, page_to_screen);

    // 6. Render Selection Bounding Box, Handles & Floating Toolbars (recomputed after drag mutations)
    let updated_sel = if state.selected_ids.is_empty() {
        SelectionData::empty()
    } else {
        SelectionData::compute(page, state)
    };
    render_selection_gizmo(
        &painter,
        ui,
        page,
        state,
        &updated_sel,
        rect,
        pointer_pos,
        page_to_screen,
        screen_to_page,
    );

    // Fase G11: Render Smart Alignment Guides (Garis Panduan Magnetik Berwarna Magenta)
    render_alignment_guides(&painter, &state.active_alignment_guides, page_to_screen);

    // 7. Render Glowing Laser Trail (Multi-stroke Neon Laser)
    let laser_time_secs = ui.input(|i| i.time) as f32;
    render_laser_trail(&painter, state, laser_alpha, laser_time_secs);

    // 8. Fase 8.3: Render Indikator Kotak Target Zoom Window pada Kanvas Utama
    render_zoom_target_indicator(&painter, state, page_to_screen);

    // 8b. Render Pointer Lingkaran Penghapus Akurat Piksel saat Alat Eraser Aktif
    render_eraser_cursor(ui, &response, page, state, rect, screen_clip_rect);

    handle_post_render_pointer_interaction(
        ui,
        &response,
        page,
        state,
        &updated_sel,
        pointer_pos,
        screen_to_page,
    );

    // 9. Inline Text / StickyNote / Shape Text Editor langsung di atas kanvas halaman
    render_inline_text_editor(ui, &painter, page, state, page_to_screen);

    // 10. Dialog Modal LaTeX Equation Tool (Task 10)
    if state
        .equation_target_page_id
        .as_deref()
        .is_none_or(|pid| pid == page.id)
    {
        render_equation_modal_dialog(ui.ctx(), state, page);
    }

    // Context menu on selection or blank canvas
    let has_selection_on_this_page = !state.selected_ids.is_empty()
        && page
            .objects
            .iter()
            .any(|o| state.selected_ids.contains(&o.id().to_string()));

    let click_page_p = screen_to_page(
        response
            .interact_pointer_pos()
            .or_else(|| ui.input(|i| i.pointer.hover_pos()))
            .unwrap_or(rect.center()),
    );

    if response.hovered() {
        state.hovered_page_id = Some(page.id.clone());
        state.hovered_page_pos = Some(click_page_p);
    }
    if response.clicked() || response.secondary_clicked() || response.drag_started() {
        state.last_interacted_page_id = Some(page.id.clone());
    }

    render_canvas_context_menu(
        &response,
        page,
        state,
        click_page_p,
        has_selection_on_this_page,
    );

    response
}
