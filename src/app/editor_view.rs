use super::icons::{self, Icon};
use super::state::RustNotesApp;
use super::theme::{
    self, RADIUS_LG, RADIUS_MD, RADIUS_SM, ROW_COMPACT, SPACE_MD, SPACE_SM, SPACE_XS, TYPE_META,
    TYPE_SECONDARY, UiPalette,
};
use super::types::{ViewMode, get_windows_clipboard_sequence, is_v_key_physically_pressed};
use crate::canvas::{ActiveTool, render_page_canvas, render_zoom_window_canvas};
use crate::model::{ShapeKind, ShortcutAction};
use eframe::egui::{
    self, Align, Button, Color32, Layout, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, Vec2,
};
use std::time::Instant;

impl RustNotesApp {
    pub(crate) fn render_editor_view(&mut self, ctx: &egui::Context) {
        let lang = self.settings.language;
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        let notebook_id = match self.active_notebook_id.clone() {
            Some(id) => id,
            None => return,
        };

        if !self.ensure_notebook_loaded(&notebook_id) {
            self.active_notebook_id = None;
            return;
        }

        let nb_idx = match self
            .library
            .notebooks
            .iter()
            .position(|n| n.id == notebook_id)
        {
            Some(idx) => idx,
            None => {
                self.active_notebook_id = None;
                return;
            }
        };

        let page_count = self.library.notebooks[nb_idx].pages.len();
        if page_count > 0 && self.current_page_index >= page_count {
            self.current_page_index = page_count - 1;
        }

        if let Some((target_page_id, target_pos)) = self.canvas_state.request_paste_image.take() {
            let target_page_idx = self.library.notebooks[nb_idx]
                .pages
                .iter()
                .position(|p| p.id == target_page_id)
                .unwrap_or(self.current_page_index);
            self.current_page_index = target_page_idx;
            if self.try_paste_clipboard_image(nb_idx, target_page_idx, Some(target_pos)) {
                self.mark_dirty(&notebook_id);
            } else {
                self.set_toast_warning(
                    lang.tr("Tidak ada gambar di clipboard", "No image in clipboard"),
                );
            }
        }

        // --- Fase 4: Keyboard Shortcuts & Gestures ---
        let current_seq = get_windows_clipboard_sequence();
        if current_seq != self.win_clipboard_seq {
            self.win_clipboard_seq = current_seq;
            self.win_clipboard_timestamp = Instant::now();
        }

        // 1. Zoom gestures: Ctrl+Scroll or Touchpad Pinch (Zoom sesuai arah/posisi kursor mouse)
        let (zoom_delta, pointer_pos, raw_scroll_delta) = ctx.input(|i| {
            let zd = if i.modifiers.command && i.smooth_scroll_delta.y.abs() > 0.0 {
                // Ctrl+MouseWheel
                (i.smooth_scroll_delta.y * 0.002).clamp(-0.25, 0.25)
            } else if (i.zoom_delta() - 1.0).abs() > 0.001 {
                // Touchpad pinch
                i.zoom_delta() - 1.0
            } else {
                0.0
            };
            let ptr = i.pointer.hover_pos().or_else(|| i.pointer.latest_pos());
            let sd = if !i.modifiers.command {
                i.smooth_scroll_delta
            } else {
                Vec2::ZERO
            };
            (zd, ptr, sd)
        });
        if zoom_delta != 0.0
            && !self.has_blocking_canvas_overlay(ctx)
            && pointer_pos.is_none_or(|ptr| {
                ctx.layer_id_at(ptr)
                    .is_none_or(|layer| layer.order == egui::Order::Background)
            })
        {
            let target_zoom = (self.canvas_state.zoom + zoom_delta).clamp(
                crate::canvas::CanvasState::MIN_ZOOM,
                crate::canvas::CanvasState::MAX_ZOOM,
            );
            self.apply_zoom_anchored(nb_idx, target_zoom, pointer_pos);
        }

        // Terapkan pergeseran dari Hand tool (`✋`) jika pengguna melakukan drag dengan Hand tool
        if self.canvas_state.pan_offset != Vec2::ZERO {
            let hand_delta = self.canvas_state.pan_offset;
            self.canvas_state.pan_offset = Vec2::ZERO;
            self.canvas_pan_offset.x += hand_delta.x;
            match self.view_mode {
                ViewMode::SinglePage => {
                    self.canvas_pan_offset.y += hand_delta.y;
                }
                ViewMode::ContinuousVertical => {
                    let new_sy = (self.canvas_scroll_offset.y - hand_delta.y).max(0.0);
                    self.canvas_scroll_offset.y = new_sy;
                    self.pending_scroll_offset = Some(Vec2::new(0.0, new_sy));
                }
            }
        }

        // Pada SinglePage mode, izinkan scroll roda mouse / touchpad menggeser kertas di dalam halaman tunggal
        // (tanpa berpindah halaman), dan pada ContinuousVertical izinkan scroll horizontal touchpad.
        // Abaikan input scroll jika ada modal/popup terbuka atau pointer berada di atas layer overlay (bukan kanvas).
        if raw_scroll_delta != Vec2::ZERO && self.can_canvas_receive_scroll(ctx, pointer_pos) {
            match self.view_mode {
                ViewMode::SinglePage => {
                    self.canvas_pan_offset += raw_scroll_delta;
                }
                ViewMode::ContinuousVertical => {
                    if raw_scroll_delta.x.abs() > 0.0 {
                        self.canvas_pan_offset.x += raw_scroll_delta.x;
                    }
                }
            }
        }

        // 2. Global editor shortcuts (active when not editing text field)
        let is_text_editing = self.show_in_doc_search
            || self.show_add_page_modal
            || self.show_save_template_modal
            || self.show_page_resize_modal
            || self.show_new_folder_modal
            || self.show_add_outline_modal
            || self.show_new_notebook_modal
            || self.show_shortcut_modal
            || self.show_ocr_modal
            || self.show_about_modal
            || self.canvas_state.show_equation_dialog
            || self.canvas_state.editing_text_id.is_some()
            || ctx.wants_keyboard_input();

        if !is_text_editing {
            // Help / Shortcuts cheat sheet: F1 or Shift+Slash (?)
            if ctx.input(|i| {
                i.key_pressed(egui::Key::F1)
                    || (i.modifiers.shift && i.key_pressed(egui::Key::Slash))
            }) {
                self.show_shortcut_modal = !self.show_shortcut_modal;
            }

            // In-document search
            if ctx.input(|i| {
                crate::app::is_action_triggered(ShortcutAction::Search, &self.settings.shortcuts, i)
            }) {
                self.show_in_doc_search = !self.show_in_doc_search;
                self.doc_search_current_match = 0;
            }

            // Save notebook immediately
            if ctx.input(|i| {
                crate::app::is_action_triggered(ShortcutAction::Save, &self.settings.shortcuts, i)
            }) {
                if self.is_read_only {
                    self.set_toast_warning(lang.tr(
                        "Mode baca-saja: tidak dapat menyimpan perubahan",
                        "Read-only mode: cannot save changes",
                    ));
                } else {
                    let nb_id = notebook_id.clone();
                    if self.force_save_notebook(&nb_id) {
                        self.set_toast_success(lang.tr("Dokumen disimpan", "Document saved"));
                    } else {
                        self.set_toast_error(lang.tr(
                            "Gagal menyimpan dokumen. Periksa izin atau ruang disk",
                            "Failed to save document. Check disk space or permissions",
                        ));
                    }
                }
            }

            // Reset zoom to 100% & center pan
            if ctx.input(|i| {
                crate::app::is_action_triggered(
                    ShortcutAction::ResetZoom,
                    &self.settings.shortcuts,
                    i,
                )
            }) {
                self.apply_zoom_anchored(nb_idx, 1.0, None);
                self.canvas_pan_offset = Vec2::ZERO;
                self.set_toast_info(lang.tr("Zoom diatur ulang ke 100%", "Zoom reset to 100%"));
            }

            // Keyboard canvas zoom (Ctrl++ / Ctrl+= / Ctrl+-) terbatas pada rentang MIN_ZOOM..=MAX_ZOOM
            // tanpa mengubah skala UI/navbar.
            let (kbd_zoom_in, kbd_zoom_out) = ctx.input(|i| {
                if !i.modifiers.command || self.canvas_state.editing_text_id.is_some() {
                    return (false, false);
                }
                let zoom_in = i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals);
                let zoom_out = i.key_pressed(egui::Key::Minus);
                (zoom_in, zoom_out)
            });
            if kbd_zoom_in {
                let z = (self.canvas_state.zoom + 0.1).min(crate::canvas::CanvasState::MAX_ZOOM);
                self.apply_zoom_anchored(nb_idx, z, None);
            } else if kbd_zoom_out {
                let z = (self.canvas_state.zoom - 0.1).max(crate::canvas::CanvasState::MIN_ZOOM);
                self.apply_zoom_anchored(nb_idx, z, None);
            }

            // Select all objects on current page
            if ctx.input(|i| {
                crate::app::is_action_triggered(
                    ShortcutAction::SelectAll,
                    &self.settings.shortcuts,
                    i,
                )
            }) && let Some(p) = self.library.notebooks[nb_idx]
                .pages
                .get(self.current_page_index)
            {
                self.canvas_state.selected_ids =
                    p.objects.iter().map(|o| o.id().to_string()).collect();
                self.canvas_state.current_tool = ActiveTool::Lasso;
            }

            // Direct Windows Ctrl+V edge detection:
            // When an image is in the Windows clipboard, egui-winit's internal handler swallows
            // the V key event and Paste event because its text clipboard returns None.
            // Detecting physical V press edge when Ctrl is active ensures reliable image pasting.
            let v_physically_down = is_v_key_physically_pressed();
            let v_pressed_edge = v_physically_down && !self.last_v_key_down;
            self.last_v_key_down = v_physically_down;

            let paste_binding = self.settings.shortcuts.get(ShortcutAction::Paste);
            let is_custom_paste_ctrl_v = paste_binding.key.eq_ignore_ascii_case("V")
                && paste_binding.ctrl
                && !paste_binding.alt
                && !paste_binding.shift;

            let win_ctrl_v_triggered = is_custom_paste_ctrl_v
                && v_pressed_edge
                && ctx.input(|i| (i.modifiers.command || i.modifiers.ctrl) && i.focused);

            // Shortcuts: Copy, Cut, Duplicate, Paste
            let is_copy = ctx.input(|i| {
                crate::app::is_action_triggered(ShortcutAction::Copy, &self.settings.shortcuts, i)
            }) || ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::C)
                    || i.events.iter().any(|e| matches!(e, egui::Event::Copy))
            });

            let is_cut = ctx.input(|i| {
                crate::app::is_action_triggered(ShortcutAction::Cut, &self.settings.shortcuts, i)
            }) || ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::X)
                    || i.events.iter().any(|e| matches!(e, egui::Event::Cut))
            });

            let is_duplicate = ctx.input(|i| {
                crate::app::is_action_triggered(
                    ShortcutAction::Duplicate,
                    &self.settings.shortcuts,
                    i,
                )
            }) || ctx
                .input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::D));

            let is_paste = ctx.input(|i| {
                crate::app::is_action_triggered(ShortcutAction::Paste, &self.settings.shortcuts, i)
            }) || ctx.input_mut(|i| {
                i.consume_key(egui::Modifiers::COMMAND, egui::Key::V)
                    || i.events.iter().any(|e| matches!(e, egui::Event::Paste(_)))
            }) || win_ctrl_v_triggered;

            // Ctrl+C: Copy selected objects across any page of active notebook
            if is_copy {
                let mut copied = Vec::new();
                for page in &self.library.notebooks[nb_idx].pages {
                    for obj in &page.objects {
                        if self
                            .canvas_state
                            .selected_ids
                            .contains(&obj.id().to_string())
                        {
                            copied.push(obj.clone());
                        }
                    }
                }
                if !copied.is_empty() {
                    self.canvas_state.object_clipboard = copied;
                    self.canvas_state.app_clipboard_timestamp = Some(Instant::now());
                    self.app_clipboard_win_seq = get_windows_clipboard_sequence();
                    self.set_toast_info(format!(
                        "{} {}",
                        self.canvas_state.object_clipboard.len(),
                        lang.tr("objek disalin", "objects copied"),
                    ));
                }
            }

            // Ctrl+X: Cut selected objects
            if is_cut
                && !self.canvas_state.selected_ids.is_empty()
                && let Some(p) = self.library.notebooks[nb_idx]
                    .pages
                    .get_mut(self.current_page_index)
            {
                self.canvas_state.cut_selected(p);
                self.app_clipboard_win_seq = get_windows_clipboard_sequence();
                self.mark_dirty(&notebook_id);
                self.set_toast_info(format!(
                    "{} {}",
                    self.canvas_state.object_clipboard.len(),
                    lang.tr("objek dipotong", "objects cut"),
                ));
            }

            // Ctrl+D: Duplicate selected objects
            if is_duplicate
                && let Some(p) = self.library.notebooks[nb_idx]
                    .pages
                    .get_mut(self.current_page_index)
            {
                self.canvas_state.duplicate_selected(p);
                self.mark_dirty(&notebook_id);
                self.set_toast_info(lang.tr("Objek digandakan", "Objects duplicated"));
            }

            // Ctrl+V: Paste system clipboard image or paste object clipboard
            if is_paste {
                // Tentukan target page dan posisi kursor lokal:
                // 1. Kursor sedang berada di atas halaman tertentu
                // 2. Atau halaman terakhir yang diklik/diinteraksi
                // 3. Atau halaman aktif saat ini
                let (target_page_idx, paste_pos) = if let Some(hover_id) =
                    &self.canvas_state.hovered_page_id
                    && let Some(p_idx) = self.library.notebooks[nb_idx]
                        .pages
                        .iter()
                        .position(|p| &p.id == hover_id)
                {
                    (p_idx, self.canvas_state.hovered_page_pos)
                } else if let Some(last_id) = &self.canvas_state.last_interacted_page_id
                    && let Some(p_idx) = self.library.notebooks[nb_idx]
                        .pages
                        .iter()
                        .position(|p| &p.id == last_id)
                {
                    (p_idx, None)
                } else {
                    let idx = self
                        .current_page_index
                        .min(self.library.notebooks[nb_idx].pages.len().saturating_sub(1));
                    (idx, None)
                };

                let win_seq = get_windows_clipboard_sequence();
                // Sequence number Windows bertambah setiap kali ada data baru disalin ke clipboard Windows.
                // Jika sequence berbeda dari saat objek RustNotes terakhir disalin,
                // berarti pengguna baru saja menyalin sesuatu di luar (mis. browser / Snipping Tool).
                let win_clipboard_changed = win_seq != 0 && win_seq != self.app_clipboard_win_seq;

                let prefer_internal =
                    !self.canvas_state.object_clipboard.is_empty() && !win_clipboard_changed;

                let mut pasted = false;

                if prefer_internal {
                    let p = &mut self.library.notebooks[nb_idx].pages[target_page_idx];
                    self.canvas_state.paste_clipboard(p, paste_pos);
                    self.current_page_index = target_page_idx;
                    self.mark_dirty(&notebook_id);
                    self.set_toast_success(lang.tr("Objek ditempel", "Objects pasted"));
                    pasted = true;
                } else {
                    // Coba tempel gambar dari clipboard sistem Windows (arboard / CF_HDROP Explorer)
                    if self.try_paste_clipboard_image(nb_idx, target_page_idx, paste_pos) {
                        self.current_page_index = target_page_idx;
                        self.mark_dirty(&notebook_id);
                        pasted = true;
                    } else if !self.canvas_state.object_clipboard.is_empty() {
                        // Jika tidak ada gambar di clipboard sistem, fallback ke objek aplikasi jika tersedia
                        let p = &mut self.library.notebooks[nb_idx].pages[target_page_idx];
                        self.canvas_state.paste_clipboard(p, paste_pos);
                        self.current_page_index = target_page_idx;
                        self.mark_dirty(&notebook_id);
                        self.set_toast_success(lang.tr("Objek ditempel", "Objects pasted"));
                        pasted = true;
                    }
                }

                if !pasted {
                    self.set_toast_warning(lang.tr(
                        "Tidak ada gambar atau objek untuk ditempel",
                        "No image or object to paste",
                    ));
                }
            }

            // Delete / Backspace: Delete selected objects
            if ctx.input(|i| {
                !self.canvas_state.selected_ids.is_empty()
                    && (crate::app::is_action_triggered(
                        ShortcutAction::Delete,
                        &self.settings.shortcuts,
                        i,
                    ) || i.key_pressed(egui::Key::Delete)
                        || i.key_pressed(egui::Key::Backspace))
            }) && let Some(p) = self.library.notebooks[nb_idx]
                .pages
                .get_mut(self.current_page_index)
            {
                self.canvas_state.delete_selected(p);
                self.mark_dirty(&notebook_id);
                self.set_toast_info(lang.tr("Objek dihapus", "Objects deleted"));
            }

            // Lock / Unlock selected shape(s) & connector(s)
            if ctx.input(|i| {
                crate::app::is_action_triggered(
                    ShortcutAction::ToggleLock,
                    &self.settings.shortcuts,
                    i,
                )
            }) && let Some(p) = self.library.notebooks[nb_idx]
                .pages
                .get_mut(self.current_page_index)
            {
                let ok = self.canvas_state.toggle_lock_selected(p);
                let is_locked = self.canvas_state.is_selected_locked(p);
                if ok {
                    self.mark_dirty(&notebook_id);
                    if is_locked {
                        self.set_toast_info(lang.tr("Objek dikunci", "Object locked"));
                    } else {
                        self.set_toast_info(lang.tr("Kunci objek dibuka", "Object unlocked"));
                    }
                }
            }

            // Toggle Smart Alignment Guides
            if ctx.input(|i| {
                crate::app::is_action_triggered(
                    ShortcutAction::ToggleGrid,
                    &self.settings.shortcuts,
                    i,
                )
            }) {
                self.canvas_state.smart_guides = !self.canvas_state.smart_guides;
                let active = self.canvas_state.smart_guides;
                if !active {
                    self.canvas_state.active_alignment_guides.clear();
                }
                if active {
                    self.set_toast_info(
                        lang.tr("Pemandu magnetik aktif", "Smart alignment guides enabled"),
                    );
                } else {
                    self.set_toast_info(lang.tr(
                        "Pemandu magnetik nonaktif",
                        "Smart alignment guides disabled",
                    ));
                }
            }

            // Undo
            if ctx.input(|i| {
                crate::app::is_action_triggered(ShortcutAction::Undo, &self.settings.shortcuts, i)
            }) {
                self.perform_undo(nb_idx);
            }

            // Redo
            if ctx.input(|i| {
                crate::app::is_action_triggered(ShortcutAction::Redo, &self.settings.shortcuts, i)
                    || (i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::Z))
            }) {
                self.perform_redo(nb_idx);
            }

            // Tool shortcuts (seluruh alat terdaftar dapat disesuaikan lewat Settings)
            ctx.input(|i| {
                if crate::app::is_action_triggered(
                    ShortcutAction::ToolPen,
                    &self.settings.shortcuts,
                    i,
                ) {
                    self.canvas_state.current_tool = ActiveTool::Pen;
                } else if crate::app::is_action_triggered(
                    ShortcutAction::ToolPencil,
                    &self.settings.shortcuts,
                    i,
                ) {
                    self.canvas_state.current_tool = ActiveTool::Pencil;
                } else if crate::app::is_action_triggered(
                    ShortcutAction::ToolHighlighter,
                    &self.settings.shortcuts,
                    i,
                ) {
                    self.canvas_state.current_tool = ActiveTool::Highlighter;
                } else if crate::app::is_action_triggered(
                    ShortcutAction::ToolEraser,
                    &self.settings.shortcuts,
                    i,
                ) {
                    self.canvas_state.current_tool = ActiveTool::Eraser;
                } else if crate::app::is_action_triggered(
                    ShortcutAction::ToolLasso,
                    &self.settings.shortcuts,
                    i,
                ) {
                    self.canvas_state.current_tool = ActiveTool::Lasso;
                } else if crate::app::is_action_triggered(
                    ShortcutAction::ToolText,
                    &self.settings.shortcuts,
                    i,
                ) {
                    self.canvas_state.current_tool = ActiveTool::Text;
                } else if crate::app::is_action_triggered(
                    ShortcutAction::ToolShape,
                    &self.settings.shortcuts,
                    i,
                ) {
                    if !matches!(self.canvas_state.current_tool, ActiveTool::Shape(_)) {
                        self.canvas_state.current_tool = ActiveTool::Shape(ShapeKind::Rectangle);
                    }
                } else if crate::app::is_action_triggered(
                    ShortcutAction::ToolConnector,
                    &self.settings.shortcuts,
                    i,
                ) {
                    self.canvas_state.current_tool = ActiveTool::Connector;
                } else if crate::app::is_action_triggered(
                    ShortcutAction::ToolStickyNote,
                    &self.settings.shortcuts,
                    i,
                ) {
                    self.canvas_state.current_tool = ActiveTool::StickyNote;
                } else if crate::app::is_action_triggered(
                    ShortcutAction::ToolEquation,
                    &self.settings.shortcuts,
                    i,
                ) {
                    self.canvas_state.current_tool = ActiveTool::Equation;
                    self.canvas_state.show_equation_dialog = true;
                    self.canvas_state.editing_equation_id = None;
                    self.canvas_state.equation_latex_buffer.clear();
                    self.canvas_state.equation_target_page_id = self.library.notebooks[nb_idx]
                        .pages
                        .get(self.current_page_index)
                        .map(|p| p.id.clone());
                } else if crate::app::is_action_triggered(
                    ShortcutAction::ToolLaser,
                    &self.settings.shortcuts,
                    i,
                ) {
                    self.canvas_state.current_tool = ActiveTool::Laser;
                } else if crate::app::is_action_triggered(
                    ShortcutAction::ToolHand,
                    &self.settings.shortcuts,
                    i,
                ) {
                    self.canvas_state.current_tool = ActiveTool::Hand;
                }
            });

            // Menggeser kanvas menggunakan Arrow Keys (ArrowUp, ArrowDown, ArrowLeft, ArrowRight)
            // ketika tidak sedang menekan Alt / Ctrl / Command
            let arrow_pan = ctx.input(|i| {
                if !i.modifiers.alt && !i.modifiers.command && !i.modifiers.ctrl {
                    let step = if i.modifiers.shift { 96.0 } else { 48.0 };
                    let mut d = Vec2::ZERO;
                    if i.key_pressed(egui::Key::ArrowLeft) {
                        d.x += step;
                    }
                    if i.key_pressed(egui::Key::ArrowRight) {
                        d.x -= step;
                    }
                    if i.key_pressed(egui::Key::ArrowUp) {
                        d.y += step;
                    }
                    if i.key_pressed(egui::Key::ArrowDown) {
                        d.y -= step;
                    }
                    d
                } else {
                    Vec2::ZERO
                }
            });
            if arrow_pan != Vec2::ZERO {
                self.canvas_pan_offset.x += arrow_pan.x;
                match self.view_mode {
                    ViewMode::SinglePage => {
                        self.canvas_pan_offset.y += arrow_pan.y;
                    }
                    ViewMode::ContinuousVertical => {
                        if arrow_pan.y != 0.0 {
                            let new_sy = (self.canvas_scroll_offset.y - arrow_pan.y).max(0.0);
                            self.canvas_scroll_offset.y = new_sy;
                            self.pending_scroll_offset = Some(Vec2::new(0.0, new_sy));
                        }
                    }
                }
            }

            // Fase 8.9: Navigasi Keyboard Menyeluruh (Halaman, Panel, Zoom Window, Escape)
            let page_count = self.library.notebooks[nb_idx].pages.len();
            if ctx.input(|i| {
                i.key_pressed(egui::Key::PageDown)
                    || (i.modifiers.alt && i.key_pressed(egui::Key::ArrowRight))
            }) && self.current_page_index + 1 < page_count
            {
                let next_idx = self.current_page_index + 1;
                self.navigate_to_page(nb_idx, next_idx);
            }
            if ctx.input(|i| {
                i.key_pressed(egui::Key::PageUp)
                    || (i.modifiers.alt && i.key_pressed(egui::Key::ArrowLeft))
            }) && self.current_page_index > 0
            {
                let prev_idx = self.current_page_index - 1;
                self.navigate_to_page(nb_idx, prev_idx);
            }
            if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Home)) {
                self.navigate_to_page(nb_idx, 0);
            }
            if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::End)) && page_count > 0
            {
                self.navigate_to_page(nb_idx, page_count - 1);
            }
            if ctx.input(|i| {
                crate::app::is_action_triggered(
                    ShortcutAction::ToggleSidebar,
                    &self.settings.shortcuts,
                    i,
                ) || (self.settings.shortcuts.get(ShortcutAction::ToggleSidebar)
                    == ShortcutAction::ToggleSidebar.default_binding()
                    && i.modifiers.command
                    && i.key_pressed(egui::Key::B))
            }) {
                self.show_thumbnail_sidebar = !self.show_thumbnail_sidebar;
            }
            if ctx.input(|i| {
                crate::app::is_action_triggered(
                    ShortcutAction::ToggleZoomWindow,
                    &self.settings.shortcuts,
                    i,
                )
            }) {
                self.canvas_state.show_zoom_window = !self.canvas_state.show_zoom_window;
            }
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.show_shortcut_modal = false;
                self.show_in_doc_search = false;
                self.show_ocr_modal = false;
                self.show_more_menu_popup = false;
                self.show_tool_popup = false;
                self.show_doc_title_popup = false;
                self.canvas_state.selected_ids.clear();
            }
        }

        if self.library.notebooks[nb_idx].pages.is_empty() {
            return;
        }

        // Sidebar Panel (Pages / Bookmarks / Outline) & Zoom Window (bawah)
        self.render_editor_sidebar(ctx, nb_idx);
        // Floating / Bottom Zoom Window Panel for detailed writing with auto-advance
        if self.canvas_state.show_zoom_window {
            let scale = self.settings.zoom_window_scale.clamp(1.5, 4.0);
            let panel_height = self.canvas_state.zoom_target_rect.height() * scale + 52.0;
            egui::TopBottomPanel::bottom("zoom_window_panel")
                .exact_height(panel_height)
                .frame(
                    egui::Frame::NONE
                        .fill(palette.bg_card)
                        .stroke(Stroke::NONE)
                        .inner_margin(egui::Margin::symmetric(SPACE_MD as i8, SPACE_SM as i8)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.set_height(ROW_COMPACT);
                        ui.spacing_mut().item_spacing.x = SPACE_XS;
                        let (ic_rect, _) =
                            ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::hover());
                        icons::paint_icon(
                            ui.painter(),
                            ic_rect.center(),
                            14.0,
                            palette.accent_text,
                            Icon::ZoomIn,
                        );
                        ui.label(
                            theme::ui_medium(
                                ctx,
                                lang.tr(
                                    "Jendela Pembesar (Geser Otomatis)",
                                    "Zoom Window (Auto-Advance)",
                                ),
                                TYPE_SECONDARY,
                            )
                            .color(palette.text_primary),
                        );
                        ui.separator();
                        let cur_idx = self.current_page_index;
                        let (pw, ph) = {
                            let p = &self.library.notebooks[nb_idx].pages[cur_idx];
                            (p.width, p.height)
                        };
                        if icons::icon_button(
                            ui,
                            &palette,
                            Icon::ChevronLeft,
                            false,
                            Vec2::splat(26.0),
                            13.0,
                        )
                        .on_hover_text(lang.tr("Geser kiri", "Pan left"))
                        .clicked()
                        {
                            let w = self.canvas_state.zoom_target_rect.width();
                            let h = self.canvas_state.zoom_target_rect.height();
                            let mut min = self.canvas_state.zoom_target_rect.min;
                            min.x = (min.x - 40.0).max(0.0);
                            self.canvas_state.zoom_target_rect =
                                Rect::from_min_size(min, Vec2::new(w, h));
                        }
                        if icons::icon_button(
                            ui,
                            &palette,
                            Icon::ChevronRight,
                            false,
                            Vec2::splat(26.0),
                            13.0,
                        )
                        .on_hover_text(lang.tr("Geser kanan", "Pan right"))
                        .clicked()
                        {
                            self.canvas_state.advance_zoom_target(pw, ph);
                        }
                        if icons::icon_button(
                            ui,
                            &palette,
                            Icon::ChevronUp,
                            false,
                            Vec2::splat(26.0),
                            13.0,
                        )
                        .on_hover_text(lang.tr("Geser atas", "Pan up"))
                        .clicked()
                        {
                            let w = self.canvas_state.zoom_target_rect.width();
                            let h = self.canvas_state.zoom_target_rect.height();
                            let mut min = self.canvas_state.zoom_target_rect.min;
                            min.y = (min.y - 30.0).max(0.0);
                            self.canvas_state.zoom_target_rect =
                                Rect::from_min_size(min, Vec2::new(w, h));
                        }
                        if icons::icon_button(
                            ui,
                            &palette,
                            Icon::ChevronDown,
                            false,
                            Vec2::splat(26.0),
                            13.0,
                        )
                        .on_hover_text(lang.tr("Geser bawah", "Pan down"))
                        .clicked()
                        {
                            let w = self.canvas_state.zoom_target_rect.width();
                            let h = self.canvas_state.zoom_target_rect.height();
                            let mut min = self.canvas_state.zoom_target_rect.min;
                            min.y = (min.y + 30.0).min((ph - h).max(0.0));
                            self.canvas_state.zoom_target_rect =
                                Rect::from_min_size(min, Vec2::new(w, h));
                        }
                        if icons::icon_text_button(
                            ui,
                            &palette,
                            Icon::CornerDownLeft,
                            lang.tr("Baris Baru", "New Line"),
                            false,
                            96.0,
                        )
                        .on_hover_text(lang.tr(
                            "Pindah ke awal baris berikutnya",
                            "Move to start of next line",
                        ))
                        .clicked()
                        {
                            self.canvas_state.newline_zoom_target(pw, ph);
                        }
                        ui.separator();
                        ui.label(
                            RichText::new(lang.tr("Skala", "Scale"))
                                .size(TYPE_META)
                                .color(palette.text_muted),
                        );
                        for &s in &[2.0_f32, 2.5_f32, 3.0_f32] {
                            let is_sel = (self.settings.zoom_window_scale - s).abs() < 0.1;
                            let scale_btn = Button::new(
                                theme::ui_mono(format!("{s:.1}x"), TYPE_META).color(if is_sel {
                                    palette.accent_text
                                } else {
                                    palette.btn_neutral_text
                                }),
                            )
                            .fill(if is_sel {
                                palette.accent_soft_bg
                            } else {
                                palette.btn_neutral_bg
                            })
                            .stroke(Stroke::NONE)
                            .corner_radius(RADIUS_SM)
                            .min_size(Vec2::new(42.0, 26.0));
                            if ui.add(scale_btn).clicked() {
                                self.settings.zoom_window_scale = s;
                                self.persist_settings();
                            }
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icons::icon_button(
                                ui,
                                &palette,
                                Icon::Close,
                                false,
                                Vec2::splat(26.0),
                                13.0,
                            )
                            .on_hover_text(lang.tr("Tutup jendela pembesar", "Close zoom window"))
                            .clicked()
                            {
                                self.canvas_state.show_zoom_window = false;
                            }
                        });
                    });
                    ui.add_space(SPACE_XS);
                    ui.separator();
                    ui.vertical_centered(|ui| {
                        let cur_idx = self.current_page_index;
                        let page = &mut self.library.notebooks[nb_idx].pages[cur_idx];
                        if render_zoom_window_canvas(ui, page, &mut self.canvas_state, scale) {
                            self.mark_dirty(&notebook_id);
                        }
                    });
                });
        }

        // Drawing Canvas Central View (Desk Backdrop mengikuti tema Dark / Light)
        let mut canvas_top_rect = Rect::NOTHING;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(palette.bg_canvas_desk))
            .show(ctx, |ui| {
                canvas_top_rect = ui.max_rect();
                self.last_canvas_viewport_rect = canvas_top_rect;
                ui.painter()
                    .rect_filled(ui.max_rect(), 0.0, palette.bg_canvas_desk);

                match self.view_mode {
                    ViewMode::SinglePage => {
                        let _ = self.pending_scroll_offset.take();
                        let cur_idx = self
                            .current_page_index
                            .min(self.library.notebooks[nb_idx].pages.len().saturating_sub(1));
                        self.current_page_index = cur_idx;
                        let prev_obj_count =
                            self.library.notebooks[nb_idx].pages[cur_idx].objects.len();
                        let (pw, ph) = {
                            let p = &self.library.notebooks[nb_idx].pages[cur_idx];
                            (p.width, p.height)
                        };
                        let desired_size =
                            Vec2::new(pw * self.canvas_state.zoom, ph * self.canvas_state.zoom);
                        let top_pad = self.editor_navbar_inset() + 12.0;
                        let default_left = canvas_top_rect.center().x - desired_size.x * 0.5;
                        let default_top = canvas_top_rect.top() + top_pad;

                        let min_pan_x =
                            (canvas_top_rect.left() + 80.0 - desired_size.x) - default_left;
                        let max_pan_x = (canvas_top_rect.right() - 80.0) - default_left;
                        if min_pan_x <= max_pan_x {
                            self.canvas_pan_offset.x =
                                self.canvas_pan_offset.x.clamp(min_pan_x, max_pan_x);
                        }
                        let min_pan_y =
                            (canvas_top_rect.top() + 80.0 - desired_size.y) - default_top;
                        let max_pan_y = (canvas_top_rect.bottom() - 80.0) - default_top;
                        if min_pan_y <= max_pan_y {
                            self.canvas_pan_offset.y =
                                self.canvas_pan_offset.y.clamp(min_pan_y, max_pan_y);
                        }

                        let page_rect = Rect::from_min_size(
                            Pos2::new(
                                default_left + self.canvas_pan_offset.x,
                                default_top + self.canvas_pan_offset.y,
                            ),
                            desired_size,
                        );
                        if !palette.is_dark {
                            ui.painter().rect_filled(
                                page_rect.translate(Vec2::new(0.0, 2.0)).expand(2.0),
                                4.0,
                                Color32::from_rgba_unmultiplied(30, 32, 38, 18),
                            );
                        }
                        let page = &mut self.library.notebooks[nb_idx].pages[cur_idx];
                        let mut page_ui = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(page_rect)
                                .layout(Layout::top_down(Align::Min)),
                        );
                        page_ui.set_clip_rect(canvas_top_rect);
                        page_ui.push_id(cur_idx, |ui| {
                            render_page_canvas(ui, page, &mut self.canvas_state);
                        });
                        if self.library.notebooks[nb_idx].pages[cur_idx].objects.len()
                            != prev_obj_count
                        {
                            self.mark_dirty(&notebook_id);
                        }
                    }
                    ViewMode::ContinuousVertical => {
                        let mut scroll_area = ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .scroll_bar_visibility(
                                egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded,
                            );
                        let just_jumped = if let Some(off) = self.pending_scroll_offset.take() {
                            scroll_area = scroll_area.vertical_scroll_offset(off.y);
                            self.canvas_scroll_offset = off;
                            true
                        } else {
                            false
                        };
                        let scroll_out = scroll_area.show(ui, |ui| {
                            ui.set_min_width(canvas_top_rect.width());
                            ui.vertical_centered(|ui| {
                                ui.add_space(self.editor_navbar_inset() + 12.0);
                                let pages_count = self.library.notebooks[nb_idx].pages.len();
                                let mut clicked_page_idx: Option<usize> = None;
                                let mut most_visible_page_idx =
                                    self.current_page_index.min(pages_count.saturating_sub(1));
                                let mut max_visible_h = 0.0f32;

                                for p_i in 0..pages_count {
                                    let prev_obj_count =
                                        self.library.notebooks[nb_idx].pages[p_i].objects.len();
                                    let (pw, ph, paper_col) = {
                                        let p = &self.library.notebooks[nb_idx].pages[p_i];
                                        (p.width, p.height, p.paper_color.to_color32())
                                    };
                                    let desired_size = Vec2::new(
                                        pw * self.canvas_state.zoom,
                                        ph * self.canvas_state.zoom,
                                    );
                                    let default_left =
                                        canvas_top_rect.center().x - desired_size.x * 0.5;
                                    let min_pan_x = (canvas_top_rect.left() + 80.0
                                        - desired_size.x)
                                        - default_left;
                                    let max_pan_x = (canvas_top_rect.right() - 80.0) - default_left;
                                    if min_pan_x <= max_pan_x {
                                        self.canvas_pan_offset.x =
                                            self.canvas_pan_offset.x.clamp(min_pan_x, max_pan_x);
                                    }
                                    let row_top_y = ui.cursor().top();
                                    let next_page_rect = Rect::from_min_size(
                                        Pos2::new(
                                            default_left + self.canvas_pan_offset.x,
                                            row_top_y,
                                        ),
                                        desired_size,
                                    );

                                    let visible_rect = canvas_top_rect.intersect(next_page_rect);
                                    let visible_h = if visible_rect.is_positive() {
                                        visible_rect.height()
                                    } else {
                                        0.0
                                    };
                                    if visible_h > max_visible_h {
                                        max_visible_h = visible_h;
                                        most_visible_page_idx = p_i;
                                    }

                                    if canvas_top_rect.intersects(next_page_rect) {
                                        if !palette.is_dark {
                                            ui.painter().rect_filled(
                                                next_page_rect
                                                    .translate(Vec2::new(0.0, 2.0))
                                                    .expand(2.0),
                                                4.0,
                                                Color32::from_rgba_unmultiplied(30, 32, 38, 18),
                                            );
                                        }
                                        let page = &mut self.library.notebooks[nb_idx].pages[p_i];
                                        let mut page_ui = ui.new_child(
                                            egui::UiBuilder::new()
                                                .max_rect(next_page_rect)
                                                .layout(Layout::top_down(Align::Min)),
                                        );
                                        page_ui.set_clip_rect(canvas_top_rect);
                                        let page_resp = page_ui
                                            .push_id(p_i, |ui| {
                                                render_page_canvas(ui, page, &mut self.canvas_state)
                                            })
                                            .inner;

                                        if page_resp.clicked()
                                            || page_resp.secondary_clicked()
                                            || page_resp.drag_started()
                                        {
                                            clicked_page_idx = Some(p_i);
                                        }

                                        if self.library.notebooks[nb_idx].pages[p_i].objects.len()
                                            != prev_obj_count
                                        {
                                            self.mark_dirty(&notebook_id);
                                        }
                                    } else {
                                        ui.painter().rect_filled(next_page_rect, 4.0, paper_col);
                                    }
                                    ui.add_space(desired_size.y + 24.0 * self.canvas_state.zoom);
                                }

                                if let Some(interacted_id) =
                                    &self.canvas_state.last_interacted_page_id
                                    && let Some(idx) = self.library.notebooks[nb_idx]
                                        .pages
                                        .iter()
                                        .position(|p| &p.id == interacted_id)
                                {
                                    clicked_page_idx = Some(idx);
                                }

                                let best_idx = clicked_page_idx.unwrap_or(most_visible_page_idx);
                                if !just_jumped && best_idx < pages_count {
                                    self.current_page_index = best_idx;
                                }

                                ui.add_space((canvas_top_rect.height() * 0.65).max(160.0));
                            });
                        });
                        if !just_jumped {
                            self.canvas_scroll_offset = scroll_out.state.offset;
                        }
                    }
                }
            });

        // Floating Top-Left Undo/Page Capsules & Flexible 4-Sided Floating Quick Tool Bar
        if canvas_top_rect.is_positive() {
            let safe_overlay_rect = Rect::from_min_max(
                Pos2::new(
                    canvas_top_rect.left(),
                    (canvas_top_rect.top() + self.editor_navbar_inset())
                        .min(canvas_top_rect.bottom()),
                ),
                canvas_top_rect.max,
            );
            self.render_floating_tool_bar(ctx, nb_idx, safe_overlay_rect);

            let floating_palette = UiPalette::for_editor_surface(
                &palette,
                self.settings.editor_floating_accent_enabled,
                self.settings.editor_floating_accent_color.to_color32(),
            );
            let floating_low_alpha = floating_palette.is_low_alpha_surface();
            let pill_frame = || {
                egui::Frame::NONE
                    .fill(floating_palette.bg_elevated)
                    .stroke(Stroke::NONE)
                    .corner_radius(RADIUS_LG)
                    .shadow(palette.floating_shadow_scaled(floating_palette.bg_elevated))
                    .inner_margin(egui::Margin::symmetric(SPACE_SM as i8, SPACE_XS as i8))
            };

            let pill_pos = safe_overlay_rect.left_top() + Vec2::new(12.0, 8.0);
            egui::Area::new(egui::Id::new("goodnotes_floating_undo_pill"))
                .fixed_pos(pill_pos)
                .order(egui::Order::Middle)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = SPACE_SM;
                        // Pill 1: Undo & Redo
                        pill_frame().show(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;
                            let current_page_id = self.library.notebooks[nb_idx].pages
                                [self.current_page_index]
                                .id
                                .clone();
                            let can_undo_stroke = self.canvas_state.can_undo(&current_page_id)
                                || self.canvas_state.last_undo_page_id().is_some();
                            let can_undo_doc = self
                                .doc_undo_stacks
                                .get(&notebook_id)
                                .map(|s| !s.is_empty())
                                .unwrap_or(false);
                            let undo_enabled = can_undo_stroke || can_undo_doc;
                            let (u_rect, u_resp) = ui.allocate_exact_size(
                                Vec2::new(26.0, 26.0),
                                if undo_enabled {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                },
                            );
                            if ui.is_rect_visible(u_rect) {
                                let u_fill = if undo_enabled && u_resp.hovered() {
                                    Some(floating_palette.btn_neutral_hover)
                                } else if floating_low_alpha {
                                    Some(floating_palette.btn_neutral_bg)
                                } else {
                                    None
                                };
                                if let Some(fill) = u_fill {
                                    ui.painter().rect_filled(u_rect, RADIUS_MD, fill);
                                }
                                icons::paint_icon(
                                    ui.painter(),
                                    u_rect.center(),
                                    14.0,
                                    if undo_enabled {
                                        floating_palette.text_primary
                                    } else {
                                        floating_palette.text_muted
                                    },
                                    Icon::Undo,
                                );
                            }
                            if u_resp
                                .on_hover_text(self.action_hover_text(
                                    ShortcutAction::Undo,
                                    "Batalkan",
                                    "Undo",
                                ))
                                .clicked()
                                && undo_enabled
                            {
                                self.perform_undo(nb_idx);
                            }

                            if !floating_low_alpha {
                                ui.separator();
                            }

                            let can_redo_stroke = self.canvas_state.can_redo(&current_page_id)
                                || self.canvas_state.last_redo_page_id().is_some();
                            let can_redo_doc = self
                                .doc_redo_stacks
                                .get(&notebook_id)
                                .map(|s| !s.is_empty())
                                .unwrap_or(false);
                            let redo_enabled = can_redo_stroke || can_redo_doc;
                            let (r_rect, r_resp) = ui.allocate_exact_size(
                                Vec2::new(26.0, 26.0),
                                if redo_enabled {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                },
                            );
                            if ui.is_rect_visible(r_rect) {
                                let r_fill = if redo_enabled && r_resp.hovered() {
                                    Some(floating_palette.btn_neutral_hover)
                                } else if floating_low_alpha {
                                    Some(floating_palette.btn_neutral_bg)
                                } else {
                                    None
                                };
                                if let Some(fill) = r_fill {
                                    ui.painter().rect_filled(r_rect, RADIUS_MD, fill);
                                }
                                icons::paint_icon(
                                    ui.painter(),
                                    r_rect.center(),
                                    14.0,
                                    if redo_enabled {
                                        floating_palette.text_primary
                                    } else {
                                        floating_palette.text_muted
                                    },
                                    Icon::Redo,
                                );
                            }
                            if r_resp
                                .on_hover_text(self.action_hover_text(
                                    ShortcutAction::Redo,
                                    "Ulangi",
                                    "Redo",
                                ))
                                .clicked()
                                && redo_enabled
                            {
                                self.perform_redo(nb_idx);
                            }
                        });

                        // Pill 2: Page Navigation Stepper
                        let page_count = self.library.notebooks[nb_idx].pages.len();
                        pill_frame().show(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;
                            let has_prev = self.current_page_index > 0;
                            let (p_rect, p_resp) = ui.allocate_exact_size(
                                Vec2::new(22.0, 26.0),
                                if has_prev {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                },
                            );
                            if ui.is_rect_visible(p_rect) {
                                let p_fill = if has_prev && p_resp.hovered() {
                                    Some(floating_palette.btn_neutral_hover)
                                } else if floating_low_alpha {
                                    Some(floating_palette.btn_neutral_bg)
                                } else {
                                    None
                                };
                                if let Some(fill) = p_fill {
                                    ui.painter().rect_filled(p_rect, RADIUS_MD, fill);
                                }
                                icons::paint_icon(
                                    ui.painter(),
                                    p_rect.center(),
                                    13.0,
                                    if has_prev {
                                        floating_palette.text_primary
                                    } else {
                                        floating_palette.text_muted
                                    },
                                    Icon::ChevronLeft,
                                );
                            }
                            if p_resp
                                .on_hover_text(
                                    lang.tr(
                                        "Halaman sebelumnya (PageUp)",
                                        "Previous page (PageUp)",
                                    ),
                                )
                                .clicked()
                                && has_prev
                            {
                                let prev_idx = self.current_page_index - 1;
                                self.navigate_to_page(nb_idx, prev_idx);
                            }
                            let page_label =
                                format!("{}/{}", self.current_page_index + 1, page_count);
                            if floating_low_alpha {
                                let pg_font = egui::FontId::monospace(TYPE_META);
                                let pg_galley = ui.painter().layout_no_wrap(
                                    page_label.clone(),
                                    pg_font.clone(),
                                    floating_palette.text_primary,
                                );
                                let (pg_rect, _) = ui.allocate_exact_size(
                                    Vec2::new((pg_galley.size().x + 12.0).max(32.0), 26.0),
                                    Sense::hover(),
                                );
                                ui.painter().rect_filled(
                                    pg_rect,
                                    RADIUS_MD,
                                    floating_palette.btn_neutral_bg,
                                );
                                ui.painter().text(
                                    pg_rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    page_label,
                                    pg_font,
                                    floating_palette.text_primary,
                                );
                            } else {
                                ui.label(
                                    theme::ui_mono(page_label, TYPE_META)
                                        .color(floating_palette.text_primary),
                                );
                            }
                            let has_next = self.current_page_index + 1 < page_count;
                            let (n_rect, n_resp) = ui.allocate_exact_size(
                                Vec2::new(22.0, 26.0),
                                if has_next {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                },
                            );
                            if ui.is_rect_visible(n_rect) {
                                let n_fill = if has_next && n_resp.hovered() {
                                    Some(floating_palette.btn_neutral_hover)
                                } else if floating_low_alpha {
                                    Some(floating_palette.btn_neutral_bg)
                                } else {
                                    None
                                };
                                if let Some(fill) = n_fill {
                                    ui.painter().rect_filled(n_rect, RADIUS_MD, fill);
                                }
                                icons::paint_icon(
                                    ui.painter(),
                                    n_rect.center(),
                                    13.0,
                                    if has_next {
                                        floating_palette.text_primary
                                    } else {
                                        floating_palette.text_muted
                                    },
                                    Icon::ChevronRight,
                                );
                            }
                            if n_resp
                                .on_hover_text(
                                    lang.tr(
                                        "Halaman berikutnya (PageDown)",
                                        "Next page (PageDown)",
                                    ),
                                )
                                .clicked()
                                && has_next
                            {
                                let next_idx = self.current_page_index + 1;
                                self.navigate_to_page(nb_idx, next_idx);
                            }
                        });
                    });
                });

            // Floating Bottom-Left Collapsible Zoom Capsule
            let expand_t = ctx.animate_bool_with_time(
                egui::Id::new("zoom_pill_expand"),
                self.show_zoom_slider_expanded,
                0.15,
            );
            let zoom_pill_pos = canvas_top_rect.left_bottom() + Vec2::new(12.0, -48.0);
            egui::Area::new(egui::Id::new("goodnotes_floating_zoom_pill"))
                .fixed_pos(zoom_pill_pos)
                .order(egui::Order::Middle)
                .show(ctx, |ui| {
                    pill_frame().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;

                            let zoom_pct = (self.canvas_state.zoom * 100.0).round() as i32;
                            let (z_rect, z_resp) =
                                ui.allocate_exact_size(Vec2::new(26.0, 26.0), Sense::click());
                            if ui.is_rect_visible(z_rect) {
                                let z_fill = if self.show_zoom_slider_expanded {
                                    Some(floating_palette.accent_soft_bg)
                                } else if z_resp.hovered() {
                                    Some(floating_palette.btn_neutral_hover)
                                } else if floating_low_alpha {
                                    Some(floating_palette.btn_neutral_bg)
                                } else {
                                    None
                                };
                                if let Some(fill) = z_fill {
                                    ui.painter().rect_filled(z_rect, RADIUS_MD, fill);
                                }
                                icons::paint_icon(
                                    ui.painter(),
                                    z_rect.center(),
                                    14.0,
                                    if self.show_zoom_slider_expanded {
                                        floating_palette.accent_text
                                    } else {
                                        floating_palette.text_primary
                                    },
                                    Icon::ZoomIn,
                                );
                            }

                            if z_resp
                                .on_hover_text(if self.show_zoom_slider_expanded {
                                    format!(
                                        "Zoom: {zoom_pct}% — {}",
                                        lang.tr("Klik untuk ringkas", "Click to collapse")
                                    )
                                } else {
                                    format!(
                                        "Zoom: {zoom_pct}% — {}",
                                        lang.tr(
                                            "Klik untuk menampilkan pengatur zoom",
                                            "Click to show zoom slider"
                                        )
                                    )
                                })
                                .clicked()
                            {
                                self.show_zoom_slider_expanded = !self.show_zoom_slider_expanded;
                            }

                            if expand_t > 0.05 {
                                if !floating_low_alpha {
                                    ui.separator();
                                }

                                if icons::icon_button(
                                    ui,
                                    &floating_palette,
                                    Icon::Minus,
                                    false,
                                    Vec2::splat(24.0),
                                    12.0,
                                )
                                .on_hover_text(lang.tr("Perkecil zoom (-10%)", "Zoom out (-10%)"))
                                .clicked()
                                {
                                    let z = (self.canvas_state.zoom - 0.1)
                                        .max(crate::canvas::CanvasState::MIN_ZOOM);
                                    self.apply_zoom_anchored(nb_idx, z, None);
                                }

                                ui.spacing_mut().slider_width = (92.0 * expand_t).max(16.0);
                                let mut slider_zoom = self.canvas_state.zoom;
                                let slider_changed = ui
                                    .scope(|ui| {
                                        let v = ui.visuals_mut();
                                        v.widgets.inactive.bg_fill =
                                            floating_palette.btn_neutral_bg;
                                        v.widgets.hovered.bg_fill =
                                            floating_palette.btn_neutral_hover;
                                        v.selection.bg_fill = floating_palette.accent;
                                        ui.add(
                                            egui::Slider::new(
                                                &mut slider_zoom,
                                                crate::canvas::CanvasState::MIN_ZOOM
                                                    ..=crate::canvas::CanvasState::MAX_ZOOM,
                                            )
                                            .show_value(false),
                                        )
                                        .on_hover_text(lang.tr(
                                            "Geser untuk mengatur tingkat zoom kanvas",
                                            "Drag to adjust canvas zoom level",
                                        ))
                                        .changed()
                                    })
                                    .inner;
                                if slider_changed {
                                    self.apply_zoom_anchored(nb_idx, slider_zoom, None);
                                }

                                if icons::icon_button(
                                    ui,
                                    &floating_palette,
                                    Icon::Plus,
                                    false,
                                    Vec2::splat(24.0),
                                    12.0,
                                )
                                .on_hover_text(lang.tr("Perbesar zoom (+10%)", "Zoom in (+10%)"))
                                .clicked()
                                {
                                    let z = (self.canvas_state.zoom + 0.1)
                                        .min(crate::canvas::CanvasState::MAX_ZOOM);
                                    self.apply_zoom_anchored(nb_idx, z, None);
                                }

                                if !floating_low_alpha {
                                    ui.separator();
                                }

                                let reset_btn = Button::new(
                                    theme::ui_mono(format!("{zoom_pct}%"), TYPE_META)
                                        .color(floating_palette.text_primary),
                                )
                                .fill(if floating_low_alpha {
                                    floating_palette.btn_neutral_bg
                                } else {
                                    Color32::TRANSPARENT
                                })
                                .stroke(Stroke::NONE)
                                .corner_radius(RADIUS_MD)
                                .min_size(Vec2::new(40.0, 24.0));
                                if ui
                                    .add(reset_btn)
                                    .on_hover_text(self.action_hover_text(
                                        ShortcutAction::ResetZoom,
                                        "Klik untuk reset zoom ke 100%",
                                        "Click to reset zoom to 100%",
                                    ))
                                    .clicked()
                                {
                                    self.apply_zoom_anchored(nb_idx, 1.0, None);
                                    self.canvas_pan_offset = Vec2::ZERO;
                                }
                            }
                        });
                    });
                });
        }

        // Floating Editor Navbar Overlay (Order::Middle di atas kanvas agar kertas terlihat di balik transparansi)
        if !self.render_editor_navbar_bar(ctx, nb_idx) {
            return;
        }

        // Navbar Popups (Order::Foreground, di atas floating pills) & Editor Modal Dialogs
        self.render_navbar_popups(ctx, nb_idx);
        self.render_editor_modals(ctx, nb_idx);
    }

    /// Mengembalikan `true` jika ada modal/popup pemblokir yang sedang terbuka di atas kanvas editor.
    fn has_blocking_canvas_overlay(&self, ctx: &egui::Context) -> bool {
        self.show_more_menu_popup
            || self.show_tool_popup
            || self.show_doc_title_popup
            || self.show_page_resize_modal
            || self.show_add_page_modal
            || self.show_save_template_modal
            || self.show_new_folder_modal
            || self.show_add_outline_modal
            || self.show_new_notebook_modal
            || self.show_shortcut_modal
            || self.show_ocr_modal
            || self.show_about_modal
            || self.canvas_state.show_equation_dialog
            || ctx.memory(|m| m.any_popup_open())
    }

    /// Mengembalikan `true` jika pointer berada di dalam area kanvas dan tidak tertutup layer overlay (`Order::Middle` dst.).
    fn is_pointer_on_canvas_layer(&self, ctx: &egui::Context, ptr: Pos2) -> bool {
        self.last_canvas_viewport_rect.contains(ptr)
            && ctx
                .layer_id_at(ptr)
                .is_none_or(|layer| layer.order == egui::Order::Background)
    }

    /// Menentukan apakah event scroll roda mouse/touchpad boleh menggeser kanvas editor.
    fn can_canvas_receive_scroll(&self, ctx: &egui::Context, pointer_pos: Option<Pos2>) -> bool {
        !self.has_blocking_canvas_overlay(ctx)
            && pointer_pos.is_some_and(|ptr| self.is_pointer_on_canvas_layer(ctx, ptr))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Notebook, PageTemplate};

    fn test_app_with_single_page() -> RustNotesApp {
        let mut app = RustNotesApp::default();
        let nb = Notebook::new("Test Notebook", PageTemplate::Blank, Color32::WHITE);
        let nb_id = nb.id.clone();
        app.library.notebooks = vec![nb];
        app.active_notebook_id = Some(nb_id);
        app.view_mode = ViewMode::SinglePage;
        app.canvas_state.zoom = 1.8;
        app
    }

    fn step_editor(app: &mut RustNotesApp, ctx: &egui::Context, events: Vec<egui::Event>) {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            app.render_editor_view(ctx);
        });
    }

    #[test]
    fn test_single_page_scroll_and_zoom_blocked_when_shortcut_modal_open() {
        let ctx = egui::Context::default();
        let mut app = test_app_with_single_page();

        // 1. Render frame awal agar viewport kanvas tercatat
        step_editor(&mut app, &ctx, vec![]);
        let center = app.last_canvas_viewport_rect.center();
        assert!(app.last_canvas_viewport_rect.is_positive());

        // 2. Saat modal tertutup, scroll roda mouse di atas kanvas menggeser halaman SinglePage
        step_editor(
            &mut app,
            &ctx,
            vec![
                egui::Event::PointerMoved(center),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0.0, -80.0),
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        assert!(
            app.canvas_pan_offset.y < 0.0,
            "SinglePage scroll harus bekerja normal saat tidak ada modal"
        );

        // 3. Saat modal Keyboard Shortcuts & Settings terbuka, scroll di dalamnya TIDAK boleh menggeser halaman belakang
        app.show_shortcut_modal = true;
        let pan_before = app.canvas_pan_offset;
        let zoom_before = app.canvas_state.zoom;

        for _ in 0..2 {
            step_editor(
                &mut app,
                &ctx,
                vec![
                    egui::Event::PointerMoved(center),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(0.0, -120.0),
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
            assert_eq!(
                app.canvas_pan_offset, pan_before,
                "Halaman SinglePage di belakang modal Keybinds tidak boleh ikut tergulir"
            );
        }

        // 4. Ctrl+Scroll saat modal terbuka juga tidak boleh mengubah zoom kanvas di belakang
        step_editor(
            &mut app,
            &ctx,
            vec![
                egui::Event::PointerMoved(center),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0.0, 120.0),
                    modifiers: egui::Modifiers::COMMAND,
                },
            ],
        );
        assert_eq!(
            app.canvas_state.zoom, zoom_before,
            "Zoom kanvas tidak boleh berubah saat modal Keybinds terbuka"
        );

        // 5. Setelah modal ditutup, scroll SinglePage kembali berfungsi normal
        app.show_shortcut_modal = false;
        step_editor(&mut app, &ctx, vec![]);
        step_editor(
            &mut app,
            &ctx,
            vec![
                egui::Event::PointerMoved(center),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(0.0, -60.0),
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        assert!(
            app.canvas_pan_offset.y < pan_before.y,
            "SinglePage scroll harus aktif kembali setelah modal ditutup"
        );
    }

    #[test]
    fn test_single_page_scroll_blocked_when_pointer_over_floating_window_layer() {
        let ctx = egui::Context::default();
        let mut app = test_app_with_single_page();
        app.show_in_doc_search = true;

        // Jalankan 2 frame agar Window selesai auto-sizing & mendaftarkan rect layernya di egui::Memory
        step_editor(&mut app, &ctx, vec![]);
        step_editor(&mut app, &ctx, vec![]);

        let floating_search_pos = ctx
            .memory(|m| m.area_rect(egui::Id::new("rustnotes_in_doc_search_modal")))
            .expect("Floating search window area must be registered")
            .center();
        let uncovered_canvas_pos = Pos2::new(400.0, 400.0);

        assert!(
            !app.can_canvas_receive_scroll(&ctx, Some(floating_search_pos)),
            "Scroll di atas jendela mengambang (Order::Middle) tidak boleh diteruskan ke kanvas"
        );
        assert!(
            app.can_canvas_receive_scroll(&ctx, Some(uncovered_canvas_pos)),
            "Scroll di area kanvas yang tidak tertutup jendela mengambang tetap harus diterima"
        );
    }

    #[test]
    fn test_all_tool_shortcuts_and_custom_rebindings_switch_active_tool() {
        use crate::model::KeyBinding;

        let ctx = egui::Context::default();
        let mut app = test_app_with_single_page();
        step_editor(&mut app, &ctx, vec![]);

        let press_key = |app: &mut RustNotesApp, ctx: &egui::Context, key: egui::Key, alt: bool| {
            let modifiers = egui::Modifiers {
                alt,
                ..Default::default()
            };
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
                modifiers,
                events: vec![egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers,
                }],
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                app.render_editor_view(ctx);
            });
        };

        // Default bindings for previously missing / unwired tools
        press_key(&mut app, &ctx, egui::Key::B, false);
        assert_eq!(app.canvas_state.current_tool, ActiveTool::Pencil);

        press_key(&mut app, &ctx, egui::Key::R, false);
        assert_eq!(app.canvas_state.current_tool, ActiveTool::Laser);

        press_key(&mut app, &ctx, egui::Key::Space, false);
        assert_eq!(app.canvas_state.current_tool, ActiveTool::Hand);

        press_key(&mut app, &ctx, egui::Key::E, true);
        assert_eq!(app.canvas_state.current_tool, ActiveTool::Equation);
        assert!(app.canvas_state.show_equation_dialog);
        app.canvas_state.show_equation_dialog = false;

        // Rebind tools to custom keys and verify old defaults no longer trigger while new ones do
        app.settings
            .shortcuts
            .set(ShortcutAction::ToolPencil, KeyBinding::plain("K"));
        app.settings
            .shortcuts
            .set(ShortcutAction::ToolLaser, KeyBinding::plain("J"));
        app.settings
            .shortcuts
            .set(ShortcutAction::ToolHand, KeyBinding::plain("M"));
        app.settings
            .shortcuts
            .set(ShortcutAction::ToolEquation, KeyBinding::alt("Q"));

        app.canvas_state.current_tool = ActiveTool::Pen;
        press_key(&mut app, &ctx, egui::Key::B, false);
        assert_eq!(
            app.canvas_state.current_tool,
            ActiveTool::Pen,
            "Old default key B must not activate Pencil after rebinding"
        );
        press_key(&mut app, &ctx, egui::Key::K, false);
        assert_eq!(app.canvas_state.current_tool, ActiveTool::Pencil);

        press_key(&mut app, &ctx, egui::Key::R, false);
        assert_eq!(app.canvas_state.current_tool, ActiveTool::Pencil);
        press_key(&mut app, &ctx, egui::Key::J, false);
        assert_eq!(app.canvas_state.current_tool, ActiveTool::Laser);

        press_key(&mut app, &ctx, egui::Key::Space, false);
        assert_eq!(app.canvas_state.current_tool, ActiveTool::Laser);
        press_key(&mut app, &ctx, egui::Key::M, false);
        assert_eq!(app.canvas_state.current_tool, ActiveTool::Hand);

        press_key(&mut app, &ctx, egui::Key::E, true);
        assert_eq!(app.canvas_state.current_tool, ActiveTool::Hand);
        press_key(&mut app, &ctx, egui::Key::Q, true);
        assert_eq!(app.canvas_state.current_tool, ActiveTool::Equation);
        assert!(app.canvas_state.show_equation_dialog);
    }

    #[test]
    fn test_doc_title_popup_renders_above_floating_undo_and_page_pills() {
        let ctx = egui::Context::default();
        let mut app = test_app_with_single_page();
        app.show_doc_title_popup = true;

        step_editor(&mut app, &ctx, vec![]);
        step_editor(&mut app, &ctx, vec![]);

        let doc_popup_id = egui::Id::new("goodnotes_doc_title_popup");
        let undo_pill_id = egui::Id::new("goodnotes_floating_undo_pill");
        let doc_rect = ctx
            .memory(|m| m.area_rect(doc_popup_id))
            .expect("Document title popup area must be registered");
        let undo_rect = ctx
            .memory(|m| m.area_rect(undo_pill_id))
            .expect("Floating undo/page pill area must be registered");

        let overlap = doc_rect.intersect(undo_rect);
        assert!(
            overlap.is_positive(),
            "Expected overlap region to test z-order: doc={doc_rect:?}, undo={undo_rect:?}"
        );
        assert_eq!(
            ctx.layer_id_at(overlap.center()),
            Some(egui::LayerId::new(egui::Order::Foreground, doc_popup_id)),
            "Document title popup must stay above floating undo & page pills"
        );

        let uncovered_undo_pt = Pos2::new(undo_rect.left() + 6.0, undo_rect.center().y);
        if !doc_rect.contains(uncovered_undo_pt) {
            assert_eq!(
                ctx.layer_id_at(uncovered_undo_pt),
                Some(egui::LayerId::new(egui::Order::Middle, undo_pill_id)),
                "Floating undo pill must live on Order::Middle"
            );
        }
    }

    #[test]
    fn test_floating_editor_navbar_lets_canvas_start_at_top_and_blocks_navbar_scroll() {
        let ctx = egui::Context::default();
        let mut app = test_app_with_single_page();
        app.settings.editor_navbar_accent_enabled = true;
        app.settings.editor_navbar_accent_color =
            crate::model::ColorData::from(Color32::TRANSPARENT);

        step_editor(&mut app, &ctx, vec![]);
        step_editor(&mut app, &ctx, vec![]);

        assert_eq!(
            app.last_canvas_viewport_rect.top(),
            0.0,
            "Canvas CentralPanel must start at y = 0 behind floating navbar"
        );
        let navbar_id = egui::Id::new("editor_navbar");
        let navbar_rect = ctx
            .memory(|m| m.area_rect(navbar_id))
            .expect("Floating editor_navbar Area must be registered");
        assert!(navbar_rect.top() >= 0.0 && navbar_rect.top() <= 16.0);
        assert!(navbar_rect.height() > 28.0);
        assert!(
            !app.can_canvas_receive_scroll(&ctx, Some(navbar_rect.center())),
            "Wheel scroll over floating editor navbar must not scroll the canvas"
        );
        assert_eq!(
            ctx.layer_id_at(navbar_rect.center()),
            Some(egui::LayerId::new(egui::Order::Middle, navbar_id)),
            "Floating editor navbar must render above canvas on Order::Middle"
        );
    }

    #[test]
    fn test_floating_controls_render_with_transparent_and_custom_accent() {
        let ctx = egui::Context::default();
        let mut app = test_app_with_single_page();
        app.settings.floating_tool_bar_visible = true;
        app.show_zoom_slider_expanded = true;
        app.settings.editor_floating_accent_enabled = true;

        for color in [
            Color32::TRANSPARENT,
            Color32::from_rgba_unmultiplied(34, 62, 98, 254),
            Color32::from_rgb(31, 74, 62),
        ] {
            app.settings.editor_floating_accent_color = crate::model::ColorData::from(color);
            step_editor(&mut app, &ctx, vec![]);
            step_editor(&mut app, &ctx, vec![]);

            for id_str in [
                "rustnotes_floating_tool_bar",
                "goodnotes_floating_undo_pill",
                "goodnotes_floating_zoom_pill",
            ] {
                assert!(
                    ctx.memory(|m| m.area_rect(egui::Id::new(id_str))).is_some(),
                    "Floating control '{id_str}' must render cleanly with accent {color:?}"
                );
            }
        }
    }
}
