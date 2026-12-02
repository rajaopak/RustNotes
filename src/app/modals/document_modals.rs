use super::super::icons::{self, Icon};
use super::super::state::RustNotesApp;
use super::super::theme::{
    self, RADIUS_MD, ROW_COMPACT, SPACE_MD, SPACE_SM, SPACE_XS, TYPE_META, TYPE_SECONDARY,
    UiPalette,
};
use crate::model::OutlineItem;
use eframe::egui::{self, Align, Layout, RichText, Vec2};

impl RustNotesApp {
    pub(super) fn render_in_doc_search_modal(&mut self, ctx: &egui::Context, nb_idx: usize) {
        // In-Document Search (Ctrl+F)
        if !self.show_in_doc_search {
            return;
        }
        if self.library.notebooks.get(nb_idx).is_none() {
            self.show_in_doc_search = false;
            return;
        }
        let lang = self.settings.language;
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        let right_x = if self.settings.floating_tool_bar_visible
            && self.settings.floating_tool_bar_dock == crate::model::FloatingToolBarDock::Right
        {
            -80.0
        } else {
            -24.0
        };
        egui::Window::new(lang.tr("Cari di Dokumen", "Search in Document"))
            .id(egui::Id::new("rustnotes_in_doc_search_modal"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::RIGHT_TOP, [right_x, 96.0])
            .frame(theme::floating_card_frame(&palette))
            .show(ctx, |ui| {
                ui.set_width(288.0);
                ui.spacing_mut().item_spacing.y = SPACE_SM;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = SPACE_XS;
                    let query_resp = ui.add(
                        egui::TextEdit::singleline(&mut self.doc_search_query)
                            .desired_width(244.0)
                            .hint_text(
                                lang.tr("Cari teks atau catatan...", "Find text or notes..."),
                            ),
                    );
                    if query_resp.lost_focus() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                        self.show_in_doc_search = false;
                    }
                    if icons::icon_button(ui, &palette, Icon::Close, false, Vec2::splat(28.0), 13.0)
                        .clicked()
                    {
                        self.show_in_doc_search = false;
                    }
                });

                let q = self.doc_search_query.trim().to_lowercase();
                if !q.is_empty() {
                    let mut matches: Vec<(usize, String)> = Vec::new();
                    if let Some(nb) = self.library.notebooks.get(nb_idx) {
                        for (p_i, page) in nb.pages.iter().enumerate() {
                            if !page.ocr_text.is_empty()
                                && page.ocr_text.to_lowercase().contains(&q)
                            {
                                matches.push((p_i, format!("OCR: {}", page.ocr_text)));
                            }
                            for obj in &page.objects {
                                match obj {
                                    crate::model::DrawObject::Text { text, .. }
                                    | crate::model::DrawObject::StickyNote { text, .. }
                                        if text.to_lowercase().contains(&q) =>
                                    {
                                        matches.push((p_i, text.clone()));
                                    }
                                    crate::model::DrawObject::Shape {
                                        label: Some(lbl), ..
                                    } if lbl.text.to_lowercase().contains(&q) => {
                                        matches.push((p_i, lbl.text.clone()));
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }

                    if matches.is_empty() {
                        ui.label(
                            RichText::new(lang.tr("Tidak ditemukan kecocokan", "No matches found"))
                                .size(TYPE_META)
                                .color(palette.text_muted),
                        );
                    } else {
                        if self.doc_search_current_match >= matches.len() {
                            self.doc_search_current_match = 0;
                        }
                        let cur_match = self.doc_search_current_match;

                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;
                            ui.label(
                                theme::ui_mono(
                                    format!("{}/{}", cur_match + 1, matches.len()),
                                    TYPE_META,
                                )
                                .color(palette.text_secondary),
                            );
                            ui.label(
                                RichText::new(lang.tr("hasil", "matches"))
                                    .size(TYPE_META)
                                    .color(palette.text_muted),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = SPACE_XS;
                                if icons::icon_button(
                                    ui,
                                    &palette,
                                    Icon::ChevronRight,
                                    false,
                                    Vec2::splat(26.0),
                                    13.0,
                                )
                                .clicked()
                                {
                                    self.doc_search_current_match = (cur_match + 1) % matches.len();
                                    if let Some((target_p, _)) =
                                        matches.get(self.doc_search_current_match)
                                    {
                                        self.navigate_to_page(nb_idx, *target_p);
                                    }
                                }
                                if icons::icon_button(
                                    ui,
                                    &palette,
                                    Icon::ChevronLeft,
                                    false,
                                    Vec2::splat(26.0),
                                    13.0,
                                )
                                .clicked()
                                {
                                    if cur_match == 0 {
                                        self.doc_search_current_match = matches.len() - 1;
                                    } else {
                                        self.doc_search_current_match -= 1;
                                    }
                                    if let Some((target_p, _)) =
                                        matches.get(self.doc_search_current_match)
                                    {
                                        self.navigate_to_page(nb_idx, *target_p);
                                    }
                                }
                            });
                        });

                        let target_page = matches[cur_match].0;
                        let snippet = &matches[cur_match].1;
                        let snippet_preview: String = snippet.chars().take(28).collect();
                        ui.label(
                            RichText::new(format!(
                                "{} {}: \"{}…\"",
                                lang.tr("Hal.", "Page"),
                                target_page + 1,
                                snippet_preview
                            ))
                            .size(TYPE_META)
                            .color(palette.accent_text),
                        );
                    }
                } else {
                    ui.label(
                        RichText::new(lang.tr(
                            "Ketik kata kunci untuk mencari di seluruh halaman",
                            "Type a keyword to search across all pages",
                        ))
                        .size(TYPE_META)
                        .color(palette.text_muted),
                    );
                }
            });
    }

    pub(super) fn render_add_outline_modal(
        &mut self,
        ctx: &egui::Context,
        nb_idx: usize,
        notebook_id: &str,
    ) {
        let lang = self.settings.language;
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        if !self.show_add_outline_modal {
            return;
        }
        let Some(page_count) = self.library.notebooks.get(nb_idx).map(|nb| nb.pages.len()) else {
            self.show_add_outline_modal = false;
            return;
        };
        if page_count == 0 {
            self.show_add_outline_modal = false;
            self.set_toast_warning(lang.tr(
                "Tidak dapat menambahkan daftar isi pada catatan kosong",
                "Cannot add outline item to an empty notebook",
            ));
            return;
        }
        let target_page_idx = self.current_page_index.min(page_count - 1);

        egui::Window::new(lang.tr("Tambah ke Daftar Isi", "Add to Outline"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .frame(theme::modal_frame(&palette))
            .show(ctx, |ui| {
                ui.set_width(340.0);
                ui.label(
                    theme::ui_medium(
                        ctx,
                        lang.tr(
                            "Tambahkan penanda bab pada halaman aktif",
                            "Add section entry on current page",
                        ),
                        TYPE_SECONDARY,
                    )
                    .color(palette.text_primary),
                );
                ui.label(
                    RichText::new(format!(
                        "{} {}",
                        lang.tr("Halaman aktif:", "Current page:"),
                        target_page_idx + 1
                    ))
                    .size(TYPE_META)
                    .color(palette.text_muted),
                );
                ui.add_space(SPACE_SM);
                ui.label(
                    theme::ui_medium(ctx, lang.tr("Judul Topik", "Section Title"), TYPE_META)
                        .color(palette.text_secondary),
                );
                ui.add_space(SPACE_XS);
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_outline_title)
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
                            lang.tr("Simpan", "Save"),
                            92.0,
                        )
                        .clicked()
                            && !self.new_outline_title.trim().is_empty()
                        {
                            let item = OutlineItem {
                                id: uuid::Uuid::new_v4().to_string(),
                                title: self.new_outline_title.trim().to_string(),
                                page_index: target_page_idx,
                            };
                            if let Some(nb) = self.library.notebooks.get_mut(nb_idx) {
                                nb.outline.push(item);
                                self.mark_dirty(notebook_id);
                            }
                            self.show_add_outline_modal = false;
                            self.new_outline_title.clear();
                        }
                        if theme::secondary_action_button(
                            ui,
                            &palette,
                            lang.tr("Batal", "Cancel"),
                            84.0,
                        )
                        .clicked()
                        {
                            self.show_add_outline_modal = false;
                        }
                    });
                });
            });
    }

    pub(super) fn render_ocr_modal(
        &mut self,
        ctx: &egui::Context,
        nb_idx: usize,
        notebook_id: &str,
    ) {
        let lang = self.settings.language;
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        if !self.show_ocr_modal {
            return;
        }
        let Some(page_count) = self.library.notebooks.get(nb_idx).map(|nb| nb.pages.len()) else {
            self.show_ocr_modal = false;
            return;
        };
        if page_count == 0 {
            self.show_ocr_modal = false;
            self.set_toast_warning(lang.tr(
                "Tidak ada halaman aktif untuk inspeksi OCR",
                "No active page available for OCR inspection",
            ));
            return;
        }
        let cur_idx = self.current_page_index.min(page_count - 1);

        egui::Window::new(lang.tr(
            "Ekstraksi OCR Tulisan Tangan",
            "Handwriting OCR Extraction",
        ))
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .frame(theme::modal_frame(&palette))
        .show(ctx, |ui| {
            ui.set_width(400.0);
            ui.label(
                theme::ui_medium(
                    ctx,
                    lang.tr(
                        "Teks tulisan tangan terindeks",
                        "Indexed handwriting text",
                    ),
                    TYPE_SECONDARY,
                )
                .color(palette.text_primary),
            );
            ui.label(
                RichText::new(lang.tr(
                    "Teks ini diekstrak dari goresan pena dan diindeks untuk pencarian. Anda dapat menyuntingnya langsung di bawah.",
                    "Extracted from pen strokes and indexed for search. You can edit the recognized text below.",
                ))
                .size(TYPE_META)
                .color(palette.text_muted),
            );
            ui.add_space(SPACE_SM);

            let mut ocr_changed = false;
            if let Some(p) = self
                .library
                .notebooks
                .get_mut(nb_idx)
                .and_then(|nb| nb.pages.get_mut(cur_idx))
            {
                let resp = ui.add(
                    egui::TextEdit::multiline(&mut p.ocr_text)
                        .desired_rows(4)
                        .desired_width(f32::INFINITY)
                        .hint_text(lang.tr(
                            "Belum ada goresan tulisan tangan yang dikenali...",
                            "No handwriting strokes recognized yet...",
                        )),
                );
                if resp.changed() {
                    ocr_changed = true;
                }
            }
            if ocr_changed {
                self.mark_dirty(notebook_id);
            }

            ui.add_space(SPACE_MD);
            ui.separator();
            ui.add_space(SPACE_SM);
            ui.horizontal(|ui| {
                if icons::icon_text_button(
                    ui,
                    &palette,
                    Icon::RefreshCw,
                    lang.tr("Pindai Ulang", "Rescan Strokes"),
                    false,
                    130.0,
                )
                .clicked()
                    && let Some(p) = self
                        .library
                        .notebooks
                        .get_mut(nb_idx)
                        .and_then(|nb| nb.pages.get_mut(cur_idx))
                {
                    p.ocr_text = crate::geometry::recognize_handwriting_from_strokes(&p.objects);
                    self.mark_dirty(notebook_id);
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::primary_action_button(
                        ui,
                        &palette,
                        lang.tr("Tutup", "Close"),
                        84.0,
                    )
                    .clicked()
                    {
                        self.show_ocr_modal = false;
                    }
                });
            });
        });
    }
}

#[allow(dead_code)]
fn _unused_document_modals_tokens() -> (f32, f32, f32) {
    (RADIUS_MD, ROW_COMPACT, SPACE_MD)
}
