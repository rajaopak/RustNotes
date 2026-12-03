mod about;
mod add_page_modal;
mod document_modals;
mod page_resize_modal;
mod save_template_modal;
#[cfg(test)]
mod tests;

use crate::app::state::RustNotesApp;
use eframe::egui;

impl RustNotesApp {
    pub fn render_editor_modals(&mut self, ctx: &egui::Context, nb_idx: usize) {
        let notebook_id = self.library.notebooks.get(nb_idx).map(|nb| nb.id.clone());

        if let Some(ref notebook_id) = notebook_id {
            self.render_page_resize_modal(ctx, nb_idx, notebook_id);
            self.render_add_page_modal(ctx, nb_idx);
            self.render_in_doc_search_modal(ctx, nb_idx);
            self.render_add_outline_modal(ctx, nb_idx, notebook_id);
            self.render_save_template_modal(ctx, nb_idx);
        }

        // Pengaturan & About bersifat global sehingga tetap tersedia walau nb_idx tidak valid.
        self.render_shortcut_modal(ctx);

        if let Some(ref notebook_id) = notebook_id {
            self.render_ocr_modal(ctx, nb_idx, notebook_id);
        } else {
            self.close_invalid_notebook_modals();
        }

        self.render_about_modal(ctx);
    }

    fn close_invalid_notebook_modals(&mut self) {
        self.show_page_resize_modal = false;
        self.show_add_page_modal = false;
        self.show_in_doc_search = false;
        self.show_add_outline_modal = false;
        self.show_save_template_modal = false;
        self.show_ocr_modal = false;
    }
}
