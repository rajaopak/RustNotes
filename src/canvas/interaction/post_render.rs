use super::super::gizmo::SelectionData;
use super::super::sampling::{
    PointerSamplePhase, PointerSource, RawPointerSample, extract_touch_pressure,
};
use super::super::state::CanvasState;
use super::super::types::ActiveTool;
use super::quick_diagram::{
    QuickDiagramPlacement, append_quick_diagram_connected_shape,
    handle_quick_diagramming_shortcuts, hit_test_quick_diagram_dot,
};
use crate::geometry::{
    hit_test_connector_details, hit_test_object, recognize_handwriting_from_strokes,
    recognize_shape_for_hold_to_snap,
};
use crate::model::{DrawObject, Page, Point2D};
use eframe::egui::{self, Key, Pos2, Response, Ui};
use std::time::Instant;
use uuid::Uuid;

/// Menangani interaksi setelah rendering overlay: pintasan Quick Diagram, double-click, klik tunggal, dan shortcut kanvas.
pub(crate) fn handle_post_render_pointer_interaction(
    ui: &Ui,
    response: &Response,
    page: &mut Page,
    state: &mut CanvasState,
    updated_sel: &SelectionData,
    pointer_pos: Option<Pos2>,
    screen_to_page: impl Fn(Pos2) -> Pos2 + Copy,
) {
    // Task 9.6: Quick Diagramming via Keyboard (Tab: Right / Child, Enter: Bottom / Sibling)
    handle_quick_diagramming_shortcuts(ui, page, state, updated_sel);

    if response.double_clicked()
        && let Some(pos) = pointer_pos
    {
        handle_double_click(ui, page, state, updated_sel, pos, screen_to_page);
    }

    if response.clicked()
        && let Some(pos) = pointer_pos
    {
        handle_primary_click(ui, page, state, updated_sel, pos, screen_to_page);
    }

    handle_canvas_keyboard_shortcuts(ui, page, state);
}

/// Menangani klik ganda untuk menghapus control point konektor atau membuka editor teks/persamaan.
fn handle_double_click(
    ui: &Ui,
    page: &mut Page,
    state: &mut CanvasState,
    updated_sel: &SelectionData,
    pos: Pos2,
    screen_to_page: impl Fn(Pos2) -> Pos2 + Copy,
) {
    let page_p = screen_to_page(pos);

    // Double-click pada control point connector untuk menghapus titik kontrol (Task 8.3)
    if let Some((conn_id, Some(poly))) = &updated_sel.single_connector {
        let handle_dist = 14.0 / state.zoom;
        if let Some(crate::geometry::ConnectorHitTarget::ControlPoint(idx)) =
            hit_test_connector_details(Point2D::new(page_p.x, page_p.y), poly, handle_dist)
        {
            state.push_undo(&page.id, &page.objects);
            for obj in &mut page.objects {
                if obj.id() == conn_id
                    && let DrawObject::Connector { control_points, .. } = obj
                {
                    if idx > 0 && idx <= control_points.len() {
                        control_points.remove(idx - 1);
                    } else if !control_points.is_empty() {
                        control_points.pop();
                    }
                }
            }
            ui.ctx().request_repaint();
        }
    }

    // Double-click pada objek Teks, StickyNote, Shape, atau Equation untuk menyunting isinya secara langsung (Task 6.1 & 10)
    if let Some(obj) = page.objects.iter_mut().rev().find(|obj| {
        matches!(
            obj,
            DrawObject::Text { .. }
                | DrawObject::StickyNote { .. }
                | DrawObject::Shape { .. }
                | DrawObject::Equation { .. }
        ) && hit_test_object(obj, page_p, 8.0 / state.zoom)
    }) && !obj.is_locked()
    {
        let id = obj.id().to_string();
        if let DrawObject::Equation {
            latex, font_size, ..
        } = obj
        {
            state.show_equation_dialog = true;
            state.editing_equation_id = Some(id.clone());
            state.equation_target_page_id = Some(page.id.clone());
            state.equation_latex_buffer = latex.clone();
            state.equation_font_size = *font_size;
            state.selected_ids = vec![id];
        } else {
            if let DrawObject::Shape { label, color, .. } = obj
                && label.is_none()
            {
                *label = Some(Box::new(crate::model::ShapeLabel {
                    text: String::new(),
                    font_size: 16.0,
                    color: color.clone(),
                    alignment: crate::model::TextAlign::Center,
                    vertical_alignment: crate::model::VerticalAlign::Middle,
                }));
            }
            state.push_undo(&page.id, &page.objects);
            state.selected_ids = vec![id.clone()];
            state.editing_text_id = Some(id);
            state.focus_text_edit = true;
        }
    }
}

/// Menangani klik tunggal & Shift+klik sesuai alat aktif.
fn handle_primary_click(
    ui: &Ui,
    page: &mut Page,
    state: &mut CanvasState,
    updated_sel: &SelectionData,
    pos: Pos2,
    screen_to_page: impl Fn(Pos2) -> Pos2 + Copy,
) {
    if state.stroke_committed_this_frame {
        state.stroke_committed_this_frame = false;
        return;
    }
    let page_p = screen_to_page(pos);
    let shift_held = ui.input(|i| i.modifiers.shift);

    if state.current_tool == ActiveTool::Text {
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
            state.push_undo(&page.id, &page.objects);
            state.selected_ids = vec![id.clone()];
            state.editing_text_id = Some(id);
            state.focus_text_edit = true;
        } else if state.editing_text_id.is_some() {
            // Jika sedang menyunting teks dan klik di luar kotak teks, selesaikan penyuntingan
            state.editing_text_id = None;
            page.objects
                .retain(|o| !matches!(o, DrawObject::Text { text, .. } if text.trim().is_empty()));
            state.clean_redundant_top_undo(&page.id, &page.objects);
            state.rebuild_spatial_grid(&page.id, &page.objects);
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
    } else if state.current_tool == ActiveTool::StickyNote {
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
    } else if state.current_tool == ActiveTool::Equation {
        let hit_eq = page
            .objects
            .iter()
            .rev()
            .find(|obj| {
                matches!(obj, DrawObject::Equation { .. })
                    && hit_test_object(obj, page_p, 8.0 / state.zoom)
            })
            .map(|o| {
                (
                    o.id().to_string(),
                    if let DrawObject::Equation {
                        latex, font_size, ..
                    } = o
                    {
                        (latex.clone(), *font_size)
                    } else {
                        (String::new(), 22.0)
                    },
                )
            });

        if let Some((id, (latex, fsz))) = hit_eq {
            state.show_equation_dialog = true;
            state.editing_equation_id = Some(id.clone());
            state.equation_target_page_id = Some(page.id.clone());
            state.equation_latex_buffer = latex;
            state.equation_font_size = fsz;
            state.selected_ids = vec![id];
        } else {
            state.show_equation_dialog = true;
            state.editing_equation_id = None;
            state.equation_target_page_id = Some(page.id.clone());
            state.equation_insert_pos = page_p;
            state.equation_latex_buffer = String::new();
        }
        state.current_tool = ActiveTool::Lasso;
    } else if state.current_tool == ActiveTool::Eraser {
        state.eraser_undo_pushed = false;
        state.last_whole_erase_pos = None;
        let erase_radius = state.eraser_page_radius();
        if state.erase_at(page, page_p, erase_radius) {
            ui.ctx().request_repaint();
        }
        state.eraser_undo_pushed = false;
        state.last_whole_erase_pos = None;
    } else if matches!(
        state.current_tool,
        ActiveTool::Pen | ActiveTool::Pencil | ActiveTool::Highlighter
    ) {
        // Task 1: Dukung click-only / tap tunggal untuk menghasilkan titik goresan yang valid
        let (touch_id, touch_force) =
            ui.input(|i| extract_touch_pressure(&i.raw.events, state.active_touch_id, Some(pos)));
        let raw_pressure = touch_force.unwrap_or(1.0).clamp(0.0, 1.0);
        let is_highlighter = state.current_tool == ActiveTool::Highlighter;
        let pressure = if (is_highlighter && !state.highlighter_pressure_enabled)
            || !state.pressure_sensitivity_enabled
        {
            1.0
        } else {
            state.effective_pressure(raw_pressure)
        };
        let single_sample = RawPointerSample {
            screen_pos: pos,
            page_pos: page_p,
            raw_pressure: touch_force,
            effective_pressure: pressure,
            phase: PointerSamplePhase::Release,
            source: touch_id.map_or(PointerSource::Mouse, |id| PointerSource::Touch {
                device_id: egui::TouchDeviceId(0),
                id,
            }),
            sequence: 0,
            dt_secs: 0.0,
        };
        let mut pts = state
            .draft_stroke
            .take()
            .unwrap_or_else(|| vec![single_sample.to_stroke_point()]);
        pts.shrink_to_fit();
        if state.raw_stroke_samples.is_empty() {
            state.last_completed_raw_samples = vec![single_sample];
        } else {
            state.last_completed_raw_samples = std::mem::take(&mut state.raw_stroke_samples);
        }
        state.clear_active_draft_state();
        state.push_undo(&page.id, &page.objects);
        let stroke_width = if is_highlighter {
            state.stroke_width * 6.0
        } else if state.current_tool == ActiveTool::Pencil {
            (state.stroke_width - 0.5).max(1.0)
        } else {
            state.stroke_width
        };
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
        page.ocr_text = recognize_handwriting_from_strokes(&page.objects);
        ui.ctx().request_repaint();
    } else if matches!(
        state.current_tool,
        ActiveTool::Lasso | ActiveTool::Shape(_) | ActiveTool::Connector
    ) {
        if let Some((source_id, site)) = hit_test_quick_diagram_dot(updated_sel, state, page_p)
            && append_quick_diagram_connected_shape(
                page,
                state,
                &source_id,
                site,
                QuickDiagramPlacement::Directional,
            )
        {
            state.rebuild_spatial_grid(&page.id, &page.objects);
            ui.ctx().request_repaint();
            return;
        }
        let tol = 8.0 / state.zoom;
        if state.spatial_grid_page_id.as_deref() != Some(&page.id) {
            state.rebuild_spatial_grid(&page.id, &page.objects);
        }
        let hit = state
            .spatial_grid
            .hit_test_topmost(&page.objects, page_p, tol)
            .map(|(_, obj)| obj);
        if let Some(obj) = hit {
            let id = obj.id().to_string();
            if shift_held {
                if let Some(idx) = state.selected_ids.iter().position(|x| x == &id) {
                    state.selected_ids.remove(idx);
                } else {
                    state.selected_ids.push(id);
                }
            } else {
                state.selected_ids = vec![id];
            }
        } else if !shift_held {
            state.selected_ids.clear();
            state.editing_text_id = None;
        }
    }
}

/// Menangani pintasan keyboard kanvas (`Escape`, `Ctrl+L`, `Enter`/`F2` untuk sunting teks inline).
fn handle_canvas_keyboard_shortcuts(ui: &Ui, page: &mut Page, state: &mut CanvasState) {
    // Escape key: membatalkan seleksi saat tidak sedang menyunting teks (Task 5.4)
    if ui.input(|i| i.key_pressed(Key::Escape)) && state.editing_text_id.is_none() {
        state.selected_ids.clear();
        state.clear_active_draft_state();
    }

    // Shortcut Ctrl+L: Lock / Unlock selected shape(s) & connector(s) (Fase G10)
    if state.editing_text_id.is_none()
        && ui.input(|i| i.modifiers.command && i.key_pressed(Key::L))
        && state.toggle_lock_selected(page)
    {
        ui.ctx().request_repaint();
    }

    // Enter / F2 key: buka inline editor jika satu bentuk/teks/sticky terpilih dan tidak terkunci (Task 6.1)
    if state.editing_text_id.is_none()
        && state.selected_ids.len() == 1
        && ui.input(|i| i.key_pressed(Key::Enter) || i.key_pressed(Key::F2))
    {
        let sel_id = state.selected_ids[0].clone();
        let can_edit = page.objects.iter().any(|o| {
            if o.id() == sel_id {
                match o {
                    DrawObject::Shape { locked, .. } => !locked,
                    DrawObject::Text { .. } | DrawObject::StickyNote { .. } => true,
                    _ => false,
                }
            } else {
                false
            }
        });
        if can_edit {
            for obj in &mut page.objects {
                if obj.id() == sel_id {
                    if let DrawObject::Shape { label, color, .. } = obj
                        && label.is_none()
                    {
                        *label = Some(Box::new(crate::model::ShapeLabel {
                            text: String::new(),
                            font_size: 16.0,
                            color: color.clone(),
                            alignment: crate::model::TextAlign::Center,
                            vertical_alignment: crate::model::VerticalAlign::Middle,
                        }));
                    }
                    break;
                }
            }
            state.push_undo(&page.id, &page.objects);
            state.editing_text_id = Some(sel_id);
            state.focus_text_edit = true;
        }
    }
}

/// Mendeteksi jeda pena (~500 ms) di akhir goresan aktif untuk memicu pengenalan bentuk (*hold-to-snap*).
pub(super) fn update_hold_to_snap(ui: &Ui, page: &Page, state: &mut CanvasState, now: Instant) {
    if state.auto_shape_enabled
        && state.active_stroke_page_id.as_deref() == Some(&page.id)
        && matches!(
            state.current_tool,
            ActiveTool::Pen | ActiveTool::Pencil | ActiveTool::Highlighter
        )
        && state.recognized_draft_shape.is_none()
        && let Some(pts) = &state.draft_stroke
        && let Some(last_move) = state.last_stroke_move_time
    {
        let elapsed = now.saturating_duration_since(last_move);
        if elapsed >= std::time::Duration::from_millis(500) {
            if let Some(recognized) = recognize_shape_for_hold_to_snap(pts) {
                state.recognized_draft_shape = Some(recognized.clone());
                state.snap_initial_shape = Some(recognized);
                state.snap_flash_time = Some(Instant::now());
                ui.ctx().request_repaint();
            } else {
                // Jangan cek berulang kali jika goresan bukan bentuk geometri hingga bergerak lagi
                state.last_stroke_move_time = None;
            }
        } else {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(50));
        }
    }
}
