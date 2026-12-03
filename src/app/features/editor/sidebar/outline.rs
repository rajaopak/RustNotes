use crate::app::state::RustNotesApp;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{
    self, RADIUS_MD, ROW_COMPACT, SPACE_XS, TYPE_META, TYPE_SECONDARY, UiPalette,
};
use crate::model::AppLanguage;
use eframe::egui::{self, Align, Color32, FontId, Layout, Pos2, RichText, ScrollArea, Sense, Vec2};

impl RustNotesApp {
    pub(super) fn render_sidebar_outline_tab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        nb_idx: usize,
        notebook_id: &str,
        palette: UiPalette,
        lang: AppLanguage,
    ) {
        ui.horizontal(|ui| {
            ui.set_height(28.0);
            ui.label(
                theme::ui_medium(ctx, lang.tr("Daftar Isi", "Outline"), TYPE_SECONDARY)
                    .color(palette.text_primary),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icons::icon_text_button(
                    ui,
                    &palette,
                    Icon::Plus,
                    lang.tr("Tambah", "Add"),
                    false,
                    76.0,
                )
                .clicked()
                {
                    self.new_outline_title = format!(
                        "{} {}",
                        lang.tr("Halaman", "Page"),
                        self.current_page_index + 1
                    );
                    self.show_add_outline_modal = true;
                }
            });
        });
        ui.add_space(SPACE_XS);
        ui.separator();
        ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    let mut delete_outline_idx = None;
                                    let mut jump_page = None;
                                    let outline = &self.library.notebooks[nb_idx].outline;

                                    if outline.is_empty() {
                                        ui.add_space(20.0);
                                        ui.label(
                                            RichText::new(lang.tr(
                                                "Belum ada daftar isi.\nKlik Tambah untuk menandai topik di halaman ini.",
                                                "No outline entries yet.\nClick Add to mark a section on this page.",
                                            ))
                                            .size(TYPE_META)
                                            .color(palette.text_muted),
                                        );
                                    } else {
                                        for (idx, item) in outline.iter().enumerate() {
                                            let is_cur = item.page_index == self.current_page_index;
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = SPACE_XS;
                                                let row_w = (ui.available_width() - 30.0).max(120.0);
                                                let (row_rect, row_resp) = ui.allocate_exact_size(
                                                    Vec2::new(row_w, ROW_COMPACT),
                                                    Sense::click(),
                                                );
                                                if ui.is_rect_visible(row_rect) {
                                                    let fill = if is_cur {
                                                        palette.accent_soft_bg
                                                    } else if row_resp.hovered() {
                                                        palette.bg_card_hover
                                                    } else {
                                                        Color32::TRANSPARENT
                                                    };
                                                    ui.painter().rect_filled(
                                                        row_rect,
                                                        RADIUS_MD,
                                                        fill,
                                                    );
                                                    ui.painter().text(
                                                        Pos2::new(
                                                            row_rect.left() + 8.0,
                                                            row_rect.center().y,
                                                        ),
                                                        egui::Align2::LEFT_CENTER,
                                                        &item.title,
                                                        FontId::proportional(TYPE_SECONDARY),
                                                        if is_cur {
                                                            palette.accent_text
                                                        } else {
                                                            palette.text_primary
                                                        },
                                                    );
                                                    ui.painter().text(
                                                        Pos2::new(
                                                            row_rect.right() - 8.0,
                                                            row_rect.center().y,
                                                        ),
                                                        egui::Align2::RIGHT_CENTER,
                                                        format!(
                                                            "{} {}",
                                                            lang.tr("Hal.", "p."),
                                                            item.page_index + 1
                                                        ),
                                                        FontId::monospace(TYPE_META),
                                                        palette.text_muted,
                                                    );
                                                }
                                                if row_resp.clicked() {
                                                    jump_page = Some(item.page_index);
                                                }
                                                if icons::icon_button(
                                                    ui,
                                                    &palette,
                                                    Icon::Close,
                                                    false,
                                                    Vec2::splat(26.0),
                                                    12.0,
                                                )
                                                .on_hover_text(lang.tr(
                                                    "Hapus dari daftar isi",
                                                    "Remove from outline",
                                                ))
                                                .clicked()
                                                {
                                                    delete_outline_idx = Some(idx);
                                                }
                                            });
                                            ui.add_space(SPACE_XS);
                                        }
                                    }

                                    if let Some(p) = jump_page
                                        && p < self.library.notebooks[nb_idx].pages.len()
                                    {
                                        self.navigate_to_page(nb_idx, p);
                                    }
                                    if let Some(d) = delete_outline_idx {
                                        self.library.notebooks[nb_idx].outline.remove(d);
                                        self.mark_dirty(notebook_id);
                                    }
                                });
    }
}
