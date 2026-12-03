mod folder_modals;
mod notebook_modals;

use crate::app::state::RustNotesApp;
use crate::app::ui::theme::{
    SPACE_LG, SPACE_SM, TYPE_SECONDARY, UiPalette, danger_action_button, modal_frame,
    secondary_action_button,
};
use crate::model::AppLanguage;
use eframe::egui::{self, Align, Layout, RichText, Vec2};

impl RustNotesApp {
    pub(crate) fn render_library_modals(&mut self, ctx: &egui::Context) {
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        self.render_delete_confirm_modals(ctx, &palette);
        self.render_new_notebook_modal(ctx, &palette);
        self.render_new_folder_modal(ctx, &palette);
        self.render_rename_notebook_modal(ctx, &palette);
        self.render_rename_folder_modal(ctx, &palette);
        self.render_move_notebooks_modal(ctx, &palette);
    }

    fn render_delete_confirm_modals(&mut self, ctx: &egui::Context, palette: &UiPalette) {
        let lang = self.settings.language;
        let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));

        if let Some((del_id, del_title)) = self.confirm_delete_notebook.clone() {
            if esc {
                self.confirm_delete_notebook = None;
                return;
            }
            egui::Window::new(lang.tr("Hapus Permanen", "Delete Permanently"))
                .frame(modal_frame(palette))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_width(360.0);
                    ui.label(
                        RichText::new(lang.tr(
                            &format!(
                                "Hapus permanen '{del_title}'? Tindakan ini tidak dapat dibatalkan."
                            ),
                            &format!(
                                "Permanently delete '{del_title}'? This action cannot be undone."
                            ),
                        ))
                        .size(TYPE_SECONDARY)
                        .color(palette.text_secondary),
                    );
                    ui.add_space(SPACE_LG);
                    ui.separator();
                    ui.add_space(SPACE_SM);
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if danger_action_button(
                                ui,
                                palette,
                                lang.tr("Hapus Permanen", "Delete Forever"),
                                128.0,
                            )
                            .clicked()
                            {
                                match self.permanently_delete_notebook(&del_id) {
                                    Ok(()) => {
                                        self.library_selected_ids.remove(&del_id);
                                        self.set_toast_success(match lang {
                                            AppLanguage::Indonesian => {
                                                format!(
                                                    "Buku catatan '{del_title}' dihapus permanen"
                                                )
                                            }
                                            AppLanguage::English => {
                                                format!(
                                                    "Notebook '{del_title}' permanently deleted"
                                                )
                                            }
                                        });
                                    }
                                    Err(e) => {
                                        self.set_toast_error(e);
                                    }
                                }
                                self.confirm_delete_notebook = None;
                            }
                            if secondary_action_button(
                                ui,
                                palette,
                                lang.tr("Batal", "Cancel"),
                                80.0,
                            )
                            .clicked()
                            {
                                self.confirm_delete_notebook = None;
                            }
                        });
                    });
                });
        } else if !self.confirm_bulk_delete_ids.is_empty() {
            if esc {
                self.confirm_bulk_delete_ids.clear();
                return;
            }
            let count = self.confirm_bulk_delete_ids.len();
            egui::Window::new(lang.tr("Hapus Permanen Terpilih", "Delete Selected Permanently"))
                .frame(modal_frame(palette))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_width(360.0);
                    ui.label(
                        RichText::new(match lang {
                            AppLanguage::Indonesian => format!(
                                "Hapus permanen {count} buku catatan terpilih? Tindakan ini tidak dapat dibatalkan."
                            ),
                            AppLanguage::English => format!(
                                "Permanently delete {count} selected notebooks? This action cannot be undone."
                            ),
                        })
                        .size(TYPE_SECONDARY)
                        .color(palette.text_secondary),
                    );
                    ui.add_space(SPACE_LG);
                    ui.separator();
                    ui.add_space(SPACE_SM);
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if danger_action_button(
                                ui,
                                palette,
                                lang.tr("Hapus Permanen", "Delete Forever"),
                                128.0,
                            )
                            .clicked()
                            {
                                let ids = std::mem::take(&mut self.confirm_bulk_delete_ids);
                                let mut deleted = 0usize;
                                for id in ids {
                                    if self.permanently_delete_notebook(&id).is_ok() {
                                        self.library_selected_ids.remove(&id);
                                        deleted += 1;
                                    }
                                }
                                if self.library_selected_ids.is_empty() {
                                    self.library_select_mode = false;
                                }
                                self.set_toast_success(match lang {
                                    AppLanguage::Indonesian => {
                                        format!("{deleted} buku catatan dihapus permanen")
                                    }
                                    AppLanguage::English => {
                                        format!("{deleted} notebooks permanently deleted")
                                    }
                                });
                            }
                            if secondary_action_button(
                                ui,
                                palette,
                                lang.tr("Batal", "Cancel"),
                                80.0,
                            )
                            .clicked()
                            {
                                self.confirm_bulk_delete_ids.clear();
                            }
                        });
                    });
                });
        } else if self.confirm_empty_trash {
            if esc {
                self.confirm_empty_trash = false;
                return;
            }
            egui::Window::new(lang.tr("Kosongkan Sampah", "Empty Trash"))
                .frame(modal_frame(palette))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.set_width(360.0);
                    ui.label(
                        RichText::new(lang.tr(
                            "Hapus permanen seluruh buku catatan di Sampah? Tindakan ini tidak dapat dibatalkan.",
                            "Permanently delete all notebooks in Trash? This action cannot be undone.",
                        ))
                        .size(TYPE_SECONDARY)
                        .color(palette.text_secondary),
                    );
                    ui.add_space(SPACE_LG);
                    ui.separator();
                    ui.add_space(SPACE_SM);
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if danger_action_button(
                                ui,
                                palette,
                                lang.tr("Kosongkan", "Empty Trash"),
                                108.0,
                            )
                            .clicked()
                            {
                                match self.empty_trash() {
                                    Ok(n) => {
                                        self.library_selected_ids.clear();
                                        self.library_select_mode = false;
                                        self.set_toast_success(match lang {
                                            AppLanguage::Indonesian => {
                                                format!("{n} buku catatan dihapus permanen")
                                            }
                                            AppLanguage::English => {
                                                format!("{n} notebooks permanently deleted")
                                            }
                                        });
                                    }
                                    Err(e) => {
                                        self.set_toast_error(e);
                                    }
                                }
                                self.confirm_empty_trash = false;
                            }
                            if secondary_action_button(
                                ui,
                                palette,
                                lang.tr("Batal", "Cancel"),
                                80.0,
                            )
                            .clicked()
                            {
                                self.confirm_empty_trash = false;
                            }
                        });
                    });
                });
        }
    }
}
