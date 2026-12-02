use super::highlighter_renderer::{
    HighlighterCacheScope, active_highlighter_draft, build_highlighter_layer_shape,
};
use super::primitives::{
    draw_non_stroke_object, draw_paper_pattern, transform_page_mesh_to_screen,
};
use super::sampling::{
    PointerSamplePhase, PointerSource, RawPointerSample, RawScreenEvent, append_stroke_sample,
    collect_frame_pointer_batch,
};
use super::state::CanvasState;
use super::types::ActiveTool;
use crate::geometry::{
    object_bounds, recognize_handwriting_from_strokes, smooth_stroke_points,
    tessellate_stroke_styled_aa,
};
use crate::model::{DrawObject, Page};
use eframe::egui::{self, Color32, PointerButton, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use uuid::Uuid;

pub(super) fn zoom_stroke_width(state: &CanvasState) -> f32 {
    if state.current_tool == ActiveTool::Highlighter {
        state.stroke_width * 6.0
    } else if state.current_tool == ActiveTool::Pencil {
        (state.stroke_width - 0.5).max(1.0)
    } else {
        state.stroke_width
    }
}

/// Fase 8.3: Render kanvas Zoom Window (panel menulis detail halus dengan auto-scroll ke kanan).
/// Mengembalikan `true` jika ada perubahan objek pada halaman.
pub fn render_zoom_window_canvas(
    ui: &mut Ui,
    page: &mut Page,
    state: &mut CanvasState,
    scale: f32,
) -> bool {
    let target = state.zoom_target_rect;
    let desired_size = Vec2::new(target.width() * scale, target.height() * scale);
    let (zw_rect, response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());
    let painter = ui.painter_at(zw_rect);

    let zw_origin = zw_rect.min;
    let target_min = target.min;

    let zw_to_page = move |screen_pos: Pos2| -> Pos2 {
        let rel = screen_pos - zw_origin;
        Pos2::new(target_min.x + rel.x / scale, target_min.y + rel.y / scale)
    };
    let page_to_zw = move |page_pos: Pos2| -> Pos2 {
        let rel = page_pos - target_min;
        zw_origin + Vec2::new(rel.x * scale, rel.y * scale)
    };

    // 1. Latar kertas & pola halaman ter-skala
    painter.rect_filled(zw_rect, 4.0, page.paper_color.to_color32());
    let full_page_zw_rect = Rect::from_min_size(
        page_to_zw(Pos2::ZERO),
        Vec2::new(page.width * scale, page.height * scale),
    );
    if let crate::model::PageBackground::Template(tmpl) = page.effective_background().as_ref() {
        draw_paper_pattern(&painter, full_page_zw_rect, *tmpl, scale);
    }

    // 2. Zona Auto-Advance di 25% sisi kanan Zoom Window
    let adv_screen_left = zw_rect.right() - zw_rect.width() * 0.25;
    let adv_rect = Rect::from_min_max(
        Pos2::new(adv_screen_left, zw_rect.top()),
        zw_rect.right_bottom(),
    );
    painter.rect_filled(
        adv_rect,
        0.0,
        Color32::from_rgba_unmultiplied(0, 114, 206, 22),
    );
    painter.line_segment(
        [
            Pos2::new(adv_screen_left, zw_rect.top()),
            Pos2::new(adv_screen_left, zw_rect.bottom()),
        ],
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 114, 206, 90)),
    );

    // 3. Reserve Pass 1 slot for composited highlighters (underlay layer), then render Pass 2 Content Layer
    let hl_shape_idx = painter.add(egui::Shape::Noop);

    let zw_origin_page = page_to_zw(Pos2::ZERO);
    let ppp = ui.ctx().pixels_per_point().max(1.0);
    let zw_aa_bucket = (scale * ppp * 4.0).round().clamp(1.0, 65535.0) as u32;
    let zw_style_rev: u32 = ((state.smoothing_steps as u32) << 16) | zw_aa_bucket;

    for obj in &page.objects {
        match obj {
            DrawObject::Stroke {
                is_highlighter: true,
                ..
            } => continue,
            DrawObject::Stroke {
                id,
                points,
                color,
                width,
                is_highlighter: false,
                style,
            } => {
                let b = object_bounds(obj);
                if !b.intersects(target.expand(20.0)) {
                    continue;
                }
                let key = (id.clone(), zw_style_rev);
                if !state.mesh_cache.contains_key(&key) {
                    let smoothed = smooth_stroke_points(points, state.smoothing_steps);
                    let aa_px = (1.15 / ppp).clamp(0.6, 1.25);
                    let aa_page = aa_px / scale.max(0.05);
                    let mesh = tessellate_stroke_styled_aa(
                        &smoothed,
                        *width,
                        color.to_color32(),
                        false,
                        *style,
                        aa_page,
                        |p| p,
                    );
                    if state.mesh_cache.len() > 400 {
                        let to_remove: Vec<_> =
                            state.mesh_cache.keys().take(100).cloned().collect();
                        for k in to_remove {
                            state.mesh_cache.remove(&k);
                        }
                    }
                    state.mesh_cache.insert(key.clone(), mesh);
                }
                if let Some(page_mesh) = state.mesh_cache.get(&key) {
                    painter.add(transform_page_mesh_to_screen(
                        page_mesh,
                        zw_origin_page,
                        scale,
                    ));
                }
            }
            other => {
                let b = object_bounds(obj);
                if !b.intersects(target.expand(20.0)) {
                    continue;
                }
                draw_non_stroke_object(&painter, other, &page.objects, page_to_zw, scale, |id| {
                    state.get_texture(id).map(|t| t.id())
                });
            }
        }
    }

    // 4. Tangani input menulis / menghapus di dalam Zoom Window dengan high-precision sampling
    let mut modified = false;
    let pointer_pos = response.interact_pointer_pos();
    let adv_page_x = target.right() - target.width() * 0.25;
    let (press_origin, multi_touch, frame_dt, batch) = ui.input(|i| {
        let press_orig = i.pointer.press_origin();
        let mt = i.multi_touch().is_some();
        let dt = i.stable_dt.clamp(0.001, 0.1);
        let b = collect_frame_pointer_batch(
            &i.raw.events,
            state.active_touch_id,
            press_orig,
            pointer_pos,
        );
        (press_orig, mt, dt, b)
    });

    if batch.should_cancel()
        && (state.zoom_draft_stroke.is_some() || response.is_pointer_button_down_on())
    {
        state.eraser_undo_pushed = false;
        state.last_whole_erase_pos = None;
        state.last_erase_sample_pos = None;
        state.active_touch_id = None;
        state.last_stroke_move_time = None;
        state.zoom_draft_stroke = None;
        state.zoom_raw_stroke_samples.clear();
        state.zoom_wrote_in_advance_zone = false;
    } else {
        let mut started_this_frame = false;
        if response.drag_started_by(PointerButton::Primary)
            && let Some(pos) = pointer_pos
        {
            let start_pos = press_origin.unwrap_or(pos);
            let page_p = zw_to_page(start_pos);
            match state.current_tool {
                ActiveTool::Eraser => {
                    state.eraser_undo_pushed = false;
                    state.last_whole_erase_pos = None;
                    state.last_erase_sample_pos = Some(page_p);
                    let erase_radius = state.eraser_page_radius_for_scale(scale);
                    if state.erase_at(page, page_p, erase_radius) {
                        modified = true;
                    }
                }
                _ => {
                    state.active_touch_id = batch.active_touch_id;
                    let init_ev = batch
                        .events
                        .iter()
                        .find(|e| (e.screen_pos - start_pos).length_sq() <= 4.0)
                        .or_else(|| batch.events.first())
                        .copied()
                        .unwrap_or(RawScreenEvent {
                            screen_pos: start_pos,
                            raw_pressure: None,
                            phase: PointerSamplePhase::Press,
                            source: PointerSource::Mouse,
                        });
                    let is_highlighter = state.current_tool == ActiveTool::Highlighter;
                    let pressure =
                        state.resolve_sample_pressure(init_ev.raw_pressure, is_highlighter, None);
                    let first_sample = RawPointerSample {
                        screen_pos: start_pos,
                        page_pos: page_p,
                        raw_pressure: init_ev.raw_pressure,
                        effective_pressure: pressure,
                        phase: PointerSamplePhase::Press,
                        source: init_ev.source,
                        sequence: 0,
                        dt_secs: 0.0,
                    };
                    state.zoom_raw_stroke_samples = vec![first_sample];
                    state.zoom_draft_stroke = Some(vec![first_sample.to_stroke_point()]);
                    state.last_stroke_move_time = Some(std::time::Instant::now());
                    state.zoom_wrote_in_advance_zone = page_p.x >= adv_page_x;
                }
            }
            started_this_frame = true;
        }

        if response.dragged_by(PointerButton::Primary) {
            let start_ref = press_origin.or(pointer_pos);
            let sample_count = batch.events.len().max(1);
            let dt_per_sample = frame_dt / (sample_count as f32);
            let erase_r = state.eraser_page_radius_for_scale(scale);

            for (idx, ev) in batch.events.iter().enumerate() {
                if ev.phase == PointerSamplePhase::Cancel {
                    continue;
                }
                if started_this_frame
                    && idx == 0
                    && start_ref.is_some_and(|s| (ev.screen_pos - s).length_sq() <= 1e-6)
                {
                    continue;
                }
                let page_p = zw_to_page(ev.screen_pos);
                match state.current_tool {
                    ActiveTool::Eraser => {
                        let erased = if let Some(prev_p) = state.last_erase_sample_pos {
                            state.erase_along_segment(page, prev_p, page_p, erase_r)
                        } else {
                            state.erase_at(page, page_p, erase_r)
                        };
                        state.last_erase_sample_pos = Some(page_p);
                        if erased {
                            modified = true;
                        }
                    }
                    _ => {
                        if state.zoom_draft_stroke.is_some() {
                            if let PointerSource::Touch { id, .. } = ev.source
                                && state.active_touch_id.is_none()
                            {
                                state.active_touch_id = Some(id);
                            }
                            let now = std::time::Instant::now();
                            let dt_secs = state
                                .last_stroke_move_time
                                .map(|t| {
                                    now.saturating_duration_since(t)
                                        .as_secs_f32()
                                        .max(dt_per_sample)
                                })
                                .unwrap_or(dt_per_sample);
                            let is_highlighter = state.current_tool == ActiveTool::Highlighter;
                            let prev_pressure = state
                                .zoom_draft_stroke
                                .as_ref()
                                .and_then(|pts| pts.last().map(|p| p.pressure));
                            let pressure = state.resolve_sample_pressure(
                                ev.raw_pressure,
                                is_highlighter,
                                prev_pressure,
                            );
                            let seq = state.zoom_raw_stroke_samples.len() as u64;
                            let sample = RawPointerSample {
                                screen_pos: ev.screen_pos,
                                page_pos: page_p,
                                raw_pressure: ev.raw_pressure,
                                effective_pressure: pressure,
                                phase: ev.phase,
                                source: ev.source,
                                sequence: seq,
                                dt_secs,
                            };
                            let mut draft_pts = state.zoom_draft_stroke.take().unwrap_or_default();
                            let added = append_stroke_sample(
                                &mut state.zoom_raw_stroke_samples,
                                &mut draft_pts,
                                sample,
                                state.palm_rejection_enabled,
                                multi_touch,
                            );
                            state.zoom_draft_stroke = Some(draft_pts);
                            if added {
                                state.last_stroke_move_time = Some(now);
                                if page_p.x >= adv_page_x {
                                    state.zoom_wrote_in_advance_zone = true;
                                }
                            }
                        }
                    }
                }
            }
        }

        if response.drag_stopped() || (state.zoom_draft_stroke.is_some() && batch.released) {
            state.eraser_undo_pushed = false;
            state.last_whole_erase_pos = None;
            state.last_erase_sample_pos = None;
            state.active_touch_id = None;
            state.last_stroke_move_time = None;
            if let Some(mut pts) = state.zoom_draft_stroke.take() {
                if let Some(pos) = pointer_pos {
                    let page_p = zw_to_page(pos);
                    if page_p.x >= adv_page_x {
                        state.zoom_wrote_in_advance_zone = true;
                    }
                    let pressure = pts.last().map(|pt| pt.pressure).unwrap_or(1.0);
                    let seq = state.zoom_raw_stroke_samples.len() as u64;
                    let release_sample = RawPointerSample {
                        screen_pos: pos,
                        page_pos: page_p,
                        raw_pressure: None,
                        effective_pressure: pressure,
                        phase: PointerSamplePhase::Release,
                        source: PointerSource::Mouse,
                        sequence: seq,
                        dt_secs: 0.0,
                    };
                    append_stroke_sample(
                        &mut state.zoom_raw_stroke_samples,
                        &mut pts,
                        release_sample,
                        false,
                        false,
                    );
                }
                state.zoom_raw_stroke_samples.clear();
                if !pts.is_empty() {
                    state.push_undo(&page.id, &page.objects);
                    let is_highlighter = state.current_tool == ActiveTool::Highlighter;
                    let stroke_width = zoom_stroke_width(state);
                    let color = if is_highlighter {
                        crate::geometry::highlighter_stroke_color_data(
                            state.stroke_color,
                            state.highlighter_opacity,
                        )
                    } else {
                        state.stroke_color.into()
                    };
                    page.objects.push(DrawObject::Stroke {
                        id: Uuid::new_v4().to_string(),
                        points: pts,
                        color,
                        width: stroke_width,
                        is_highlighter,
                        style: state.stroke_style,
                    });
                    state.rebuild_spatial_grid(&page.id, &page.objects);
                    // Fase 8.6: Perbarui indeks OCR tulisan tangan otomatis saat menulis di Zoom Window
                    page.ocr_text = recognize_handwriting_from_strokes(&page.objects);
                    modified = true;

                    // Auto-advance ke kanan jika pengguna menulis di zona kanan
                    if state.zoom_wrote_in_advance_zone {
                        state.advance_zoom_target(page.width, page.height);
                        state.zoom_wrote_in_advance_zone = false;
                    }
                }
            }
        }
    }

    // Populate Pass 1 (Highlighter Underlay Layer) for Zoom Window including active highlighter draft
    let zoom_draft_pts = state.zoom_draft_stroke.as_deref().or_else(|| {
        if state.active_stroke_page_id.as_deref() == Some(&page.id)
            && state.recognized_draft_shape.is_none()
        {
            state.draft_stroke.as_deref()
        } else {
            None
        }
    });
    let active_hl_draft = active_highlighter_draft(
        state.current_tool,
        zoom_draft_pts,
        state.stroke_color,
        state.stroke_width,
        state.stroke_style,
    );
    if let Some(hl_shape) = build_highlighter_layer_shape(
        ui.ctx(),
        HighlighterCacheScope::ZoomWindow,
        page,
        active_hl_draft,
        &mut state.highlighter_cache,
        state.highlighter_opacity,
        state.smoothing_steps,
        scale,
        zw_rect,
        zw_rect,
        target,
        page_to_zw,
    ) {
        painter.set(hl_shape_idx, hl_shape);
    }

    // 5. Render draft stroke yang sedang ditulis di Zoom Window (Pen/Pencil; Highlighter sudah terkomposit di Pass 1)
    if state.current_tool != ActiveTool::Highlighter
        && let Some(pts) = &state.zoom_draft_stroke
    {
        let stroke_w = zoom_stroke_width(state) * scale;
        let aa_px = (1.15 / ui.ctx().pixels_per_point().max(1.0)).clamp(0.6, 1.25);
        let smoothed = smooth_stroke_points(pts, state.smoothing_steps);
        let mesh = tessellate_stroke_styled_aa(
            &smoothed,
            stroke_w,
            state.stroke_color,
            false,
            state.stroke_style,
            aa_px,
            page_to_zw,
        );
        painter.add(mesh);
    }

    if state.current_tool == ActiveTool::Eraser {
        let is_erasing = response.dragged_by(PointerButton::Primary)
            || response.drag_started_by(PointerButton::Primary);
        if (response.hovered() || is_erasing)
            && let Some(cursor_pos) = response.hover_pos().or(pointer_pos)
            && (is_erasing || zw_rect.contains(cursor_pos))
        {
            let screen_radius = state.eraser_screen_radius_for_scale(scale);
            super::render::draw_eraser_cursor_indicator(
                &painter,
                cursor_pos,
                screen_radius,
                is_erasing,
            );
            ui.ctx().set_cursor_icon(egui::CursorIcon::None);
        }
    }

    let palette = crate::app::theme::UiPalette::from_visuals(ui.visuals());
    painter.rect_stroke(
        zw_rect,
        4.0,
        Stroke::new(2.0_f32, palette.accent),
        egui::StrokeKind::Outside,
    );

    modified
}

/// Render Indikator Kotak Target Zoom Window pada Kanvas Utama
pub fn render_zoom_target_indicator(
    painter: &egui::Painter,
    state: &CanvasState,
    page_to_screen: impl Fn(Pos2) -> Pos2,
) {
    if !state.show_zoom_window {
        return;
    }
    let palette = crate::app::theme::UiPalette::from_visuals(&painter.ctx().style().visuals);
    let accent = palette.accent;
    let z_min = page_to_screen(state.zoom_target_rect.min);
    let z_max = page_to_screen(state.zoom_target_rect.max);
    let z_screen_rect = Rect::from_min_max(z_min, z_max);
    painter.rect_filled(
        z_screen_rect,
        2.0,
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 18),
    );
    painter.rect_stroke(
        z_screen_rect,
        2.0,
        Stroke::new(2.0_f32, accent),
        egui::StrokeKind::Outside,
    );
    // Indikator zona auto-advance (25% sisi kanan)
    let adv_left = z_screen_rect.right() - z_screen_rect.width() * 0.25;
    let adv_rect = Rect::from_min_max(
        Pos2::new(adv_left, z_screen_rect.top()),
        z_screen_rect.right_bottom(),
    );
    painter.rect_filled(
        adv_rect,
        0.0,
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 35),
    );
}
