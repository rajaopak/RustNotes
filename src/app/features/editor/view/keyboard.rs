use crate::app::state::RustNotesApp;
use crate::app::types::{ViewMode, get_windows_clipboard_sequence, is_v_key_physically_pressed};
use crate::canvas::ActiveTool;
use crate::model::{AppLanguage, ShapeKind, ShortcutAction};
use eframe::egui::{self, Vec2};
use std::time::Instant;

impl RustNotesApp {
    pub(super) fn handle_editor_input_and_shortcuts(
        &mut self,
        ctx: &egui::Context,
        nb_idx: usize,
        notebook_id: &str,
        _page_count: usize,
        lang: AppLanguage,
    ) {
        // --- Fase 4: Keyboard Shortcuts & Gestures ---
        let current_seq = get_windows_clipboard_sequence();
        if current_seq != self.win_clipboard_seq {
            self.win_clipboard_seq = current_seq;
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
                    if self.force_save_notebook(notebook_id) {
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
                self.mark_dirty(notebook_id);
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
                self.mark_dirty(notebook_id);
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
                    self.mark_dirty(notebook_id);
                    self.set_toast_success(lang.tr("Objek ditempel", "Objects pasted"));
                    pasted = true;
                } else {
                    // Coba tempel gambar dari clipboard sistem Windows (arboard / CF_HDROP Explorer)
                    if self.try_paste_clipboard_image(nb_idx, target_page_idx, paste_pos) {
                        self.current_page_index = target_page_idx;
                        self.mark_dirty(notebook_id);
                        pasted = true;
                    } else if !self.canvas_state.object_clipboard.is_empty() {
                        // Jika tidak ada gambar di clipboard sistem, fallback ke objek aplikasi jika tersedia
                        let p = &mut self.library.notebooks[nb_idx].pages[target_page_idx];
                        self.canvas_state.paste_clipboard(p, paste_pos);
                        self.current_page_index = target_page_idx;
                        self.mark_dirty(notebook_id);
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
                self.mark_dirty(notebook_id);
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
                    self.mark_dirty(notebook_id);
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
    }
}
