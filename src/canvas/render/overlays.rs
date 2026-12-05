use super::super::primitives::draw_shape_primitive;
use super::super::state::CanvasState;
use super::super::types::{ActiveTool, ResizeCorner};
use crate::geometry::{shape_connection_point, smooth_stroke_points, tessellate_stroke_styled_aa};
use crate::model::{ConnectionSite, ConnectorEnd, DrawObject, Page, Point2D, ShapeKind};
use eframe::egui::{self, Color32, Pos2, Rect, Response, Stroke, Ui};
use std::time::Instant;

/// Merender pratinjau goresan aktif, bentuk hasil pengenalan, draft shape, konektor, dan loop lasso.
pub(super) fn render_active_draft_and_lasso(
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
                let (arrow_len, arrow_w) =
                    crate::geometry::connector_arrowhead_dimensions(state.stroke_width);
                let arrow = crate::geometry::arrowhead_geometry(last, dir, arrow_len, arrow_w);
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
pub(super) fn render_canvas_context_menu(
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
pub(crate) fn draw_eraser_cursor_indicator(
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
pub(super) fn render_eraser_cursor(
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
