use super::gizmo::{SelectionData, render_alignment_guides, render_selection_gizmo};
use super::highlighter_renderer::{
    HighlighterCacheScope, active_highlighter_draft, build_highlighter_layer_shape,
};
use super::interaction::{handle_pointer_drag_interaction, handle_post_render_pointer_interaction};
use super::laser::render_laser_trail;
use super::primitives::{
    draw_non_stroke_object, draw_paper_pattern, draw_rotated_background_image,
    draw_shape_primitive, transform_page_mesh_to_screen,
};
use super::state::CanvasState;
use super::types::{ActiveTool, ResizeCorner};
pub use super::widgets::FloatingToolbarStyle;
use super::widgets::{render_equation_modal_dialog, render_inline_text_editor};
use super::zoom_window::render_zoom_target_indicator;
use crate::geometry::{
    object_bounds, object_bounds_with_context, shape_connection_point, smooth_stroke_points,
    tessellate_stroke_styled_aa,
};
use crate::model::{ConnectionSite, ConnectorEnd, DrawObject, Page, Point2D, ShapeKind};
use eframe::egui::{self, Color32, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};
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

    // Pre-cache textures only for background and visible image objects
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
            state.get_or_load_texture(ui.ctx(), asset_id);
        }
        for obj in &page.objects {
            if let DrawObject::Image { asset_id, .. } = obj
                && object_bounds(obj).intersects(visible_page_rect_for_tex.expand(32.0))
            {
                state.get_or_load_texture(ui.ctx(), asset_id);
            }
        }
    }

    // 2 & 3. Draw Paper Background, Patterns, Reserve Highlighter Underlay Slot, and Draw Updated Content Layer
    let ppp = ui.ctx().pixels_per_point().max(1.0);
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
    let updated_sel = SelectionData::compute(page, state);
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

/// Merender latar belakang kertas/aset, mencadangkan slot underlay highlighter, dan merender objek lapisan konten.
#[allow(clippy::too_many_arguments)]
fn render_page_background_and_objects(
    painter: &egui::Painter,
    rect: Rect,
    screen_clip_rect: Rect,
    origin: Pos2,
    ppp: f32,
    page: &Page,
    state: &mut CanvasState,
    page_to_screen: impl Fn(Pos2) -> Pos2 + Copy,
) -> egui::layers::ShapeIdx {
    // 1. Draw Paper Background and Patterns
    painter.rect_filled(rect, 4.0, page.paper_color.to_color32());

    match page.effective_background().as_ref() {
        crate::model::PageBackground::Template(template) => {
            draw_paper_pattern(painter, rect, *template, state.zoom);
        }
        crate::model::PageBackground::Image { asset_id }
        | crate::model::PageBackground::Pdf { asset_id, .. } => {
            if let Some(tex) = state.get_texture(asset_id) {
                draw_rotated_background_image(painter, tex.id(), rect, page.rotation);
            }
        }
    }

    // 2. Reserve Pass 1 slot for composited highlighters (Underlay Layer), then draw Pass 2 Content Layer:
    // Pass 1 sits beneath ink handwriting, text, and diagrams so black ink is never dimmed.
    let hl_shape_idx = painter.add(egui::Shape::Noop);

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
                let obj_b = object_bounds(obj);
                let screen_b =
                    Rect::from_min_max(page_to_screen(obj_b.min), page_to_screen(obj_b.max));
                if !screen_clip_rect.intersects(screen_b) {
                    continue;
                }

                // Simpan mesh di dalam cache menggunakan koordinat lokal kertas (`|p| p`, skala 1.0)
                // beserta AA feathering per bucket zoom kasar (1/2/4/8) agar pergantian zoom halus
                // tidak menggandakan ratusan mesh duplikat di RAM.
                let eff_zoom = state.zoom * ppp;
                let aa_bucket: u32 = if eff_zoom < 0.75 {
                    1
                } else if eff_zoom < 1.5 {
                    2
                } else if eff_zoom < 3.0 {
                    4
                } else {
                    8
                };
                let style_rev: u32 = ((state.smoothing_steps as u32) << 16) | aa_bucket;
                let key = (id.clone(), style_rev);
                if !state.mesh_cache.contains_key(&key) {
                    let aa_screen_px = (1.15 / ppp).clamp(0.6, 1.25);
                    let aa_page = aa_screen_px / state.zoom.max(0.05);
                    let smoothed = smooth_stroke_points(points, state.smoothing_steps);
                    let mesh = tessellate_stroke_styled_aa(
                        &smoothed,
                        *width,
                        color.to_color32(),
                        false,
                        *style,
                        aa_page,
                        |p| p,
                    );
                    state.insert_mesh_cached(key.clone(), mesh);
                }
                if let Some(page_mesh) = state.mesh_cache.get(&key) {
                    let screen_mesh = transform_page_mesh_to_screen(page_mesh, origin, state.zoom);
                    painter.add(screen_mesh);
                }
            }
            _ => {
                let obj_b = object_bounds_with_context(obj, &page.objects);
                let screen_b =
                    Rect::from_min_max(page_to_screen(obj_b.min), page_to_screen(obj_b.max));
                if !screen_clip_rect.intersects(screen_b) {
                    continue;
                }

                // Jangan gambar teks statis jika objek sedang disunting secara inline oleh TextEdit
                if state.editing_text_id.as_deref() == Some(obj.id())
                    && matches!(obj, DrawObject::Text { .. })
                {
                    continue;
                }
                draw_non_stroke_object(
                    painter,
                    obj,
                    &page.objects,
                    page_to_screen,
                    state.zoom,
                    |id| state.get_texture(id).map(|t| t.id()),
                );
            }
        }
    }

    hl_shape_idx
}

/// Merender pratinjau goresan aktif, bentuk hasil pengenalan, draft shape, konektor, dan loop lasso.
fn render_active_draft_and_lasso(
    ui: &Ui,
    painter: &egui::Painter,
    page: &Page,
    state: &CanvasState,
    now: Instant,
    page_to_screen: impl Fn(Pos2) -> Pos2 + Copy,
) {
    // 4. Render Active Draft Stroke / Shape with live smooth tessellation
    if state.active_stroke_page_id.as_deref() == Some(&page.id) {
        if let Some(recognized) = &state.recognized_draft_shape {
            let stroke = Stroke::new(state.stroke_width * state.zoom, state.stroke_color);
            let corner_radius = 0.0;
            draw_shape_primitive(
                painter,
                recognized.kind,
                recognized.x,
                recognized.y,
                recognized.width,
                recognized.height,
                0.0,
                corner_radius,
                &[],
                Color32::TRANSPARENT,
                stroke,
                page_to_screen,
            );

            // Fase G4.1: Visual feedback snap flash halus saat baru saja snap (< 220 ms)
            if let Some(flash_t) = state.snap_flash_time {
                let flash_elapsed = now.saturating_duration_since(flash_t).as_millis();
                if flash_elapsed < 220 {
                    let flash_alpha = ((220 - flash_elapsed) as f32 / 220.0 * 180.0) as u8;
                    let flash_col = Color32::from_rgba_unmultiplied(0, 180, 255, flash_alpha);
                    let flash_stroke =
                        Stroke::new((state.stroke_width + 2.5) * state.zoom, flash_col);
                    draw_shape_primitive(
                        painter,
                        recognized.kind,
                        recognized.x,
                        recognized.y,
                        recognized.width,
                        recognized.height,
                        0.0,
                        corner_radius,
                        &[],
                        Color32::TRANSPARENT,
                        flash_stroke,
                        page_to_screen,
                    );
                    ui.ctx().request_repaint();
                }
            }
            if recognized.kind == ShapeKind::Line {
                let s_start = page_to_screen(Pos2::new(recognized.x, recognized.y));
                let s_end = page_to_screen(Pos2::new(
                    recognized.x + recognized.width,
                    recognized.y + recognized.height,
                ));
                let palette = crate::app::theme::UiPalette::from_visuals(ui.visuals());
                let handle_stroke = Stroke::new(2.0_f32, palette.accent);
                painter.circle(s_start, 6.5, Color32::WHITE, handle_stroke);
                painter.circle_filled(s_start, 3.0, palette.accent);
                painter.circle(s_end, 6.0, Color32::WHITE, handle_stroke);
            }
        } else if let Some(pts) = &state.draft_stroke
            && state.current_tool != ActiveTool::Highlighter
        {
            let page_stroke_width = if state.current_tool == ActiveTool::Pencil {
                (state.stroke_width - 0.5).max(1.0)
            } else {
                state.stroke_width
            };
            let stroke_width = page_stroke_width * state.zoom;
            let aa_px = (1.15 / ui.ctx().pixels_per_point().max(1.0)).clamp(0.6, 1.25);
            let smoothed = smooth_stroke_points(pts, state.smoothing_steps);
            let mesh = tessellate_stroke_styled_aa(
                &smoothed,
                stroke_width,
                state.stroke_color,
                false,
                state.stroke_style,
                aa_px,
                page_to_screen,
            );
            painter.add(mesh);
        }

        if let (Some(start), Some(curr)) = (state.draft_shape_start, state.draft_shape_current) {
            let stroke = Stroke::new(state.stroke_width * state.zoom, state.stroke_color);
            if let ActiveTool::Shape(kind) = state.current_tool {
                let w = curr.x - start.x;
                let h = curr.y - start.y;
                let corner_radius = 0.0;
                draw_shape_primitive(
                    painter,
                    kind,
                    start.x,
                    start.y,
                    w,
                    h,
                    0.0,
                    corner_radius,
                    &[],
                    Color32::TRANSPARENT,
                    stroke,
                    page_to_screen,
                );
                if kind == ShapeKind::Line {
                    let s_start = page_to_screen(start);
                    let s_end = page_to_screen(curr);
                    let palette = crate::app::theme::UiPalette::from_visuals(ui.visuals());
                    let handle_stroke = Stroke::new(2.0_f32, palette.accent);
                    painter.circle(s_start, 6.5, Color32::WHITE, handle_stroke);
                    painter.circle_filled(s_start, 3.0, palette.accent);
                    painter.circle(s_end, 6.0, Color32::WHITE, handle_stroke);
                }
            }
        }

        // Preview Draft Connector saat ditarik (Task 7.1)
        if let (Some(start_end), Some(curr_pt)) =
            (&state.draft_connector_start, &state.draft_connector_current)
        {
            let start_pos = match start_end {
                ConnectorEnd::Attached { shape_id, site } => {
                    if let Some(s) = page.objects.iter().find(|o| o.id() == shape_id) {
                        shape_connection_point(s, *site, None).0
                    } else {
                        *curr_pt
                    }
                }
                ConnectorEnd::Free { x, y } => Point2D::new(*x, *y),
            };
            let path = crate::geometry::route_orthogonal(
                start_pos,
                crate::geometry::Direction::Right,
                *curr_pt,
                crate::geometry::Direction::Left,
                16.0,
            );
            if path.len() >= 2 {
                let palette = crate::app::theme::UiPalette::from_visuals(ui.visuals());
                let stroke =
                    Stroke::new((state.stroke_width * state.zoom).max(1.5), palette.accent);
                for i in 0..path.len() - 1 {
                    let p1 = page_to_screen(path[i].to_pos2());
                    let p2 = page_to_screen(path[i + 1].to_pos2());
                    painter.line_segment([p1, p2], stroke);
                }
                let last = path[path.len() - 1];
                let prev = path[path.len() - 2];
                let dir = last - prev;
                let arrow = crate::geometry::arrowhead_geometry(last, dir, 12.0, 8.0);
                let p_tip = page_to_screen(arrow[0].to_pos2());
                let p_l = page_to_screen(arrow[1].to_pos2());
                let p_r = page_to_screen(arrow[2].to_pos2());
                painter.add(egui::Shape::convex_polygon(
                    vec![p_tip, p_l, p_r],
                    palette.accent,
                    Stroke::NONE,
                ));
            }
        }
    }

    // Visual feedback titik sambung pada bentuk saat alat Connector aktif atau saat re-anchor (Task 7.1, 7.3)
    if state.current_tool == ActiveTool::Connector
        || state.draft_connector_start.is_some()
        || matches!(
            state.resize_corner,
            Some(ResizeCorner::ConnectorStart | ResizeCorner::ConnectorEnd)
        )
    {
        let palette = crate::app::theme::UiPalette::from_visuals(ui.visuals());
        for obj in &page.objects {
            if let DrawObject::Shape { locked, .. } = obj
                && !*locked
            {
                for &site in &[
                    ConnectionSite::Top,
                    ConnectionSite::Right,
                    ConnectionSite::Bottom,
                    ConnectionSite::Left,
                ] {
                    let (anchor, _) = shape_connection_point(obj, site, None);
                    let s_pt = page_to_screen(anchor.to_pos2());
                    let is_candidate = state
                        .connector_snap_candidate
                        .as_ref()
                        .is_some_and(|(_, _, pt)| pt.dist_sq(anchor) < 1.0);

                    if is_candidate {
                        painter.circle_filled(s_pt, 7.0, palette.success);
                        painter.circle_stroke(s_pt, 9.0, Stroke::new(2.0_f32, Color32::WHITE));
                    } else {
                        painter.circle_filled(
                            s_pt,
                            4.5,
                            Color32::from_rgba_unmultiplied(
                                palette.accent.r(),
                                palette.accent.g(),
                                palette.accent.b(),
                                170,
                            ),
                        );
                        painter.circle_stroke(s_pt, 4.5, Stroke::new(1.2_f32, Color32::WHITE));
                    }
                }
            }
        }
    }

    // 5. Render Active Lasso Loop (hanya pada halaman tempat Lasso sedang ditarik)
    if state.active_stroke_page_id.as_deref() == Some(&page.id) && state.lasso_points.len() > 1 {
        let palette = crate::app::theme::UiPalette::from_visuals(ui.visuals());
        let stroke = Stroke::new(1.5_f32, palette.accent);
        for i in 1..state.lasso_points.len() {
            let p1 = page_to_screen(state.lasso_points[i - 1]);
            let p2 = page_to_screen(state.lasso_points[i]);
            painter.line_segment([p1, p2], stroke);
        }
        if state.lasso_points.len() > 2 {
            let p_last = page_to_screen(*state.lasso_points.last().unwrap());
            let p_first = page_to_screen(state.lasso_points[0]);
            let close_stroke = Stroke::new(
                1.0_f32,
                Color32::from_rgba_unmultiplied(
                    palette.accent.r(),
                    palette.accent.g(),
                    palette.accent.b(),
                    95,
                ),
            );
            painter.line_segment([p_last, p_first], close_stroke);
        }
    }
}

/// Merender menu konteks klik-kanan pada kanvas halaman (aksi seleksi atau tempel kanvas kosong).
fn render_canvas_context_menu(
    response: &Response,
    page: &mut Page,
    state: &mut CanvasState,
    click_page_p: Pos2,
    has_selection_on_this_page: bool,
) {
    use crate::app::icons::{self, Icon};
    use crate::app::theme::{SPACE_XS, TYPE_META, UiPalette};
    use crate::model::ShortcutAction;

    response.context_menu(|ui| {
        let lang = state.language;
        let palette = UiPalette::from_visuals(ui.visuals());
        ui.set_min_width(216.0);
        ui.spacing_mut().item_spacing.y = SPACE_XS;

        if has_selection_on_this_page {
            let count = page
                .objects
                .iter()
                .filter(|o| state.selected_ids.contains(&o.id().to_string()))
                .count();
            ui.label(
                egui::RichText::new(format!(
                    "{count} {}",
                    lang.tr("objek dipilih", "objects selected")
                ))
                .size(TYPE_META)
                .color(palette.text_muted),
            );
            ui.separator();
            let copy_key = state.shortcuts.get(ShortcutAction::Copy).display_string();
            if icons::icon_text_button(
                ui,
                &palette,
                Icon::Copy,
                &format!("{} ({copy_key})", lang.tr("Salin", "Copy")),
                false,
                208.0,
            )
            .clicked()
            {
                state.copy_selected(&page.objects);
                ui.close_menu();
            }
            let cut_key = state.shortcuts.get(ShortcutAction::Cut).display_string();
            if icons::icon_text_button(
                ui,
                &palette,
                Icon::Scissors,
                &format!("{} ({cut_key})", lang.tr("Potong", "Cut")),
                false,
                208.0,
            )
            .clicked()
            {
                state.cut_selected(page);
                ui.close_menu();
            }
            let dup_key = state
                .shortcuts
                .get(ShortcutAction::Duplicate)
                .display_string();
            if icons::icon_text_button(
                ui,
                &palette,
                Icon::FilePlus,
                &format!("{} ({dup_key})", lang.tr("Gandakan", "Duplicate")),
                false,
                208.0,
            )
            .clicked()
            {
                state.duplicate_selected(page);
                ui.close_menu();
            }
            let del_key = state.shortcuts.get(ShortcutAction::Delete).display_string();
            if icons::icon_text_button(
                ui,
                &palette,
                Icon::Trash,
                &format!("{} ({del_key})", lang.tr("Hapus", "Delete")),
                false,
                208.0,
            )
            .clicked()
            {
                state.delete_selected(page);
                ui.close_menu();
            }
            ui.separator();
            let is_locked = state.is_selected_locked(page);
            let lock_key = state
                .shortcuts
                .get(ShortcutAction::ToggleLock)
                .display_string();
            let (lock_icon, lock_label) = if is_locked {
                (
                    Icon::Unlock,
                    format!("{} ({lock_key})", lang.tr("Buka Kunci", "Unlock")),
                )
            } else {
                (
                    Icon::Lock,
                    format!("{} ({lock_key})", lang.tr("Kunci Objek", "Lock")),
                )
            };
            if icons::icon_text_button(ui, &palette, lock_icon, &lock_label, false, 208.0).clicked()
            {
                state.toggle_lock_selected(page);
                ui.close_menu();
            }
            ui.separator();
            if icons::icon_text_button(
                ui,
                &palette,
                Icon::FlipH,
                lang.tr("Balik Horizontal", "Flip Horizontal"),
                false,
                208.0,
            )
            .clicked()
            {
                state.flip_selected_horizontal(page);
                ui.close_menu();
            }
            if icons::icon_text_button(
                ui,
                &palette,
                Icon::FlipV,
                lang.tr("Balik Vertikal", "Flip Vertical"),
                false,
                208.0,
            )
            .clicked()
            {
                state.flip_selected_vertical(page);
                ui.close_menu();
            }
            ui.separator();
            if icons::icon_text_button(
                ui,
                &palette,
                Icon::LayersFront,
                lang.tr("Pindah ke Depan", "Bring to Front"),
                false,
                208.0,
            )
            .clicked()
            {
                state.bring_selected_to_front(page);
                ui.close_menu();
            }
            if icons::icon_text_button(
                ui,
                &palette,
                Icon::LayersBack,
                lang.tr("Pindah ke Belakang", "Send to Back"),
                false,
                208.0,
            )
            .clicked()
            {
                state.send_selected_to_back(page);
                ui.close_menu();
            }
        } else {
            if !state.object_clipboard.is_empty() {
                let paste_key = state.shortcuts.get(ShortcutAction::Paste).display_string();
                if icons::icon_text_button(
                    ui,
                    &palette,
                    Icon::Clipboard,
                    &format!("{} ({paste_key})", lang.tr("Tempel Objek", "Paste Objects")),
                    false,
                    208.0,
                )
                .clicked()
                {
                    state.paste_clipboard(page, Some(click_page_p));
                    state.last_interacted_page_id = Some(page.id.clone());
                    ui.close_menu();
                }
                ui.separator();
            }
            if icons::icon_text_button(
                ui,
                &palette,
                Icon::Image,
                lang.tr("Tempel Gambar dari Clipboard", "Paste Image from Clipboard"),
                false,
                208.0,
            )
            .clicked()
            {
                state.request_paste_image = Some((page.id.clone(), click_page_p));
                state.last_interacted_page_id = Some(page.id.clone());
                ui.close_menu();
            }
            ui.separator();
            let select_all_key = state
                .shortcuts
                .get(ShortcutAction::SelectAll)
                .display_string();
            if icons::icon_text_button(
                ui,
                &palette,
                Icon::CheckSquare,
                &format!(
                    "{} ({select_all_key})",
                    lang.tr("Pilih Semua", "Select All")
                ),
                false,
                208.0,
            )
            .clicked()
            {
                state.selected_ids = page.objects.iter().map(|o| o.id().to_string()).collect();
                ui.close_menu();
            }
        }
    });
}

/// Merender indikator kursor penghapus berbentuk lingkaran berpusat di `center` dengan radius piksel
/// layar yang cocok 1:1 terhadap area hit-test penghapus (`eraser_screen_radius`).
pub(super) fn draw_eraser_cursor_indicator(
    painter: &egui::Painter,
    center: Pos2,
    screen_radius: f32,
    is_erasing: bool,
) {
    let r = screen_radius.max(1.5);
    let fill = if is_erasing {
        Color32::from_rgba_unmultiplied(220, 60, 60, 40)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 42)
    };
    let ring_color = if is_erasing {
        Color32::from_rgba_unmultiplied(210, 45, 45, 235)
    } else {
        Color32::from_rgba_unmultiplied(35, 38, 45, 220)
    };
    let halo_color = Color32::from_rgba_unmultiplied(255, 255, 255, 210);

    painter.circle_filled(center, r, fill);
    painter.circle_stroke(center, r + 1.0, Stroke::new(1.0_f32, halo_color));
    painter.circle_stroke(center, r, Stroke::new(1.25_f32, ring_color));
    if r >= 6.0 {
        painter.circle_filled(center, 1.1, ring_color);
    }
}

/// Menampilkan kursor lingkaran penghapus di kanvas halaman saat alat `ActiveTool::Eraser` aktif.
fn render_eraser_cursor(
    ui: &Ui,
    response: &Response,
    page: &Page,
    state: &CanvasState,
    rect: Rect,
    screen_clip_rect: Rect,
) {
    if state.current_tool != ActiveTool::Eraser
        || state.is_dragging_selection
        || state.resize_corner.is_some()
    {
        return;
    }

    if state.pointer_gesture_active && state.active_stroke_page_id.as_deref() != Some(&page.id) {
        return;
    }

    let is_active_erase_page =
        state.pointer_gesture_active && state.active_stroke_page_id.as_deref() == Some(&page.id);
    if !response.hovered() && !is_active_erase_page {
        return;
    }

    let Some(cursor_pos) = response.hover_pos().or_else(|| {
        is_active_erase_page
            .then(|| response.interact_pointer_pos())
            .flatten()
    }) else {
        return;
    };

    if !is_active_erase_page && !rect.contains(cursor_pos) {
        return;
    }

    let screen_radius = state.eraser_screen_radius();
    let cursor_painter = ui.painter().with_clip_rect(screen_clip_rect);
    draw_eraser_cursor_indicator(
        &cursor_painter,
        cursor_pos,
        screen_radius,
        is_active_erase_page,
    );
    ui.ctx().set_cursor_icon(egui::CursorIcon::None);
}
