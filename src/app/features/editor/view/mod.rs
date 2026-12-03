mod canvas_host;
mod floating_controls;
mod keyboard;
#[cfg(test)]
mod tests;

use crate::app::state::RustNotesApp;
use crate::app::ui::theme::UiPalette;
#[cfg(test)]
pub(crate) use canvas_host::compute_continuous_page_layout;
pub(crate) use canvas_host::visible_page_range;
use eframe::egui::{self, Pos2};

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

        self.handle_editor_input_and_shortcuts(ctx, nb_idx, &notebook_id, page_count, lang);

        if self.library.notebooks[nb_idx].pages.is_empty() {
            return;
        }

        self.render_editor_sidebar(ctx, nb_idx);
        self.render_zoom_window_panel(ctx, nb_idx, &notebook_id, palette, lang);
        let canvas_top_rect = self.render_editor_canvas_panel(ctx, nb_idx, &notebook_id, palette);
        self.render_editor_floating_controls(
            ctx,
            nb_idx,
            &notebook_id,
            palette,
            lang,
            canvas_top_rect,
        );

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
