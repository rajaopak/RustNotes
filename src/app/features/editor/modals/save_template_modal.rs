use crate::app::state::RustNotesApp;
use crate::app::ui::theme::{
    self, SPACE_MD, SPACE_SM, SPACE_XS, TYPE_META, TYPE_SECONDARY, UiPalette,
};
use crate::model::CustomTemplate;
use crate::storage::{app_storage_dir, save_custom_template};
use eframe::egui::{self, Align, Layout, RichText};

impl RustNotesApp {
    pub(super) fn render_save_template_modal(&mut self, ctx: &egui::Context, nb_idx: usize) {
        if !self.show_save_template_modal {
            return;
        }
        let lang = self.settings.language;
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        let Some(nb) = self.library.notebooks.get(nb_idx) else {
            self.show_save_template_modal = false;
            return;
        };
        if nb.pages.is_empty() {
            self.show_save_template_modal = false;
            self.set_toast_warning(lang.tr(
                "Tidak ada halaman aktif untuk disimpan sebagai templat",
                "No active page to save as template",
            ));
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_save_template_modal = false;
        }
        egui::Window::new(lang.tr(
            "Simpan Halaman sebagai Templat",
            "Save Page as Custom Template",
        ))
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .frame(theme::modal_frame(&palette))
        .show(ctx, |ui| {
            ui.set_width(356.0);
            ui.label(
                theme::ui_medium(
                    ctx,
                    lang.tr(
                        "Simpan format dan latar halaman aktif",
                        "Save current page format and background",
                    ),
                    TYPE_SECONDARY,
                )
                .color(palette.text_primary),
            );
            ui.label(
                RichText::new(lang.tr(
                    "Templat tersimpan dapat digunakan kembali saat membuat catatan baru",
                    "Saved templates can be reused when creating new notebooks",
                ))
                .size(TYPE_META)
                .color(palette.text_muted),
            );
            ui.add_space(SPACE_SM);
            ui.label(
                theme::ui_medium(ctx, lang.tr("Nama Templat", "Template Name"), TYPE_META)
                    .color(palette.text_secondary),
            );
            ui.add_space(SPACE_XS);
            ui.add(
                egui::TextEdit::singleline(&mut self.new_template_name)
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(SPACE_MD);
            ui.separator();
            ui.add_space(SPACE_SM);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = SPACE_SM;
                    if theme::primary_action_button(
                        ui,
                        &palette,
                        lang.tr("Simpan Templat", "Save Template"),
                        126.0,
                    )
                    .clicked()
                        && !self.new_template_name.trim().is_empty()
                    {
                        self.save_custom_template_from_page_to_dir(nb_idx, &app_storage_dir());
                    }
                    if theme::secondary_action_button(
                        ui,
                        &palette,
                        lang.tr("Batal", "Cancel"),
                        84.0,
                    )
                    .clicked()
                    {
                        self.show_save_template_modal = false;
                    }
                });
            });
        });
    }

    pub(crate) fn save_custom_template_from_page_to_dir(
        &mut self,
        nb_idx: usize,
        base_dir: &std::path::Path,
    ) -> bool {
        let lang = self.settings.language;
        let trimmed_name = self.new_template_name.trim().to_string();
        if trimmed_name.is_empty() {
            return false;
        }
        let Some(cur_p) = self.library.notebooks.get(nb_idx).and_then(|nb| {
            nb.pages
                .get(self.current_page_index)
                .or_else(|| nb.pages.last())
        }) else {
            self.show_save_template_modal = false;
            self.set_toast_warning(
                lang.tr("Halaman aktif tidak ditemukan", "Active page not found"),
            );
            return false;
        };

        let tmpl = CustomTemplate {
            id: uuid::Uuid::new_v4().to_string(),
            name: trimmed_name,
            template: cur_p.template,
            background: cur_p.background.clone(),
            paper_color: cur_p.paper_color.clone(),
            width: cur_p.width,
            height: cur_p.height,
        };
        match save_custom_template(base_dir, &tmpl) {
            Ok(()) => {
                self.custom_templates.push(tmpl);
                self.set_toast_success(lang.tr("Templat kustom disimpan", "Custom template saved"));
                self.show_save_template_modal = false;
                self.new_template_name.clear();
                true
            }
            Err(err) => {
                self.set_toast_error(format!(
                    "{}: {err}",
                    lang.tr(
                        "Gagal menyimpan templat kustom",
                        "Failed to save custom template",
                    )
                ));
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::types::ToastKind;
    use crate::model::{Notebook, PageTemplate};
    use crate::storage::load_custom_templates;
    use eframe::egui::Color32;
    #[test]
    fn test_save_custom_template_success_and_no_duplication() {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut app = RustNotesApp {
            show_save_template_modal: true,
            new_template_name: "  My Grid  ".to_string(),
            ..Default::default()
        };
        app.library
            .notebooks
            .push(Notebook::new("NB", PageTemplate::Grid, Color32::WHITE));
        assert!(app.save_custom_template_from_page_to_dir(0, dir.path()));
        assert!(!app.show_save_template_modal);
        assert!(app.new_template_name.is_empty());
        assert_eq!(app.custom_templates.len(), 1);
        assert_eq!(app.custom_templates[0].name, "My Grid");
        assert_eq!(app.toast_kind, ToastKind::Success);
        assert!(app.toast_message.is_some());
        assert_eq!(load_custom_templates(dir.path()).len(), 1);
    }
    #[test]
    fn test_save_custom_template_failure_reports_error_and_preserves_modal_state() {
        let dir = tempfile::tempdir().expect("temp dir");
        let blocker_file = dir.path().join("not_a_directory");
        std::fs::write(&blocker_file, b"occupied").expect("create regular file blocker");
        let mut app = RustNotesApp {
            show_save_template_modal: true,
            new_template_name: "Custom Note".to_string(),
            ..Default::default()
        };
        app.library
            .notebooks
            .push(Notebook::new("NB", PageTemplate::Ruled, Color32::WHITE));
        let saved = app.save_custom_template_from_page_to_dir(0, &blocker_file);
        assert!(!saved);
        assert!(app.show_save_template_modal);
        assert_eq!(app.new_template_name, "Custom Note");
        assert!(app.custom_templates.is_empty());
        assert_eq!(app.toast_kind, ToastKind::Error);
        assert!(app.toast_message.is_some());
    }
}
