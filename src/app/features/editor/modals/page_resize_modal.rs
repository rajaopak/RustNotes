use crate::app::state::RustNotesApp;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{self, SPACE_SM, SPACE_XS, TYPE_META, TYPE_SECONDARY, UiPalette};
use crate::model::{PageOrientation, PageTemplate, PaperSizePreset};
use eframe::egui::{self, Align, Layout, RichText, Vec2};

impl RustNotesApp {
    pub(super) fn render_page_resize_modal(
        &mut self,
        ctx: &egui::Context,
        nb_idx: usize,
        notebook_id: &str,
    ) {
        if !self.show_page_resize_modal {
            return;
        }

        let lang = self.settings.language;
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);

        let Some(page_count) = self.library.notebooks.get(nb_idx).map(|nb| nb.pages.len()) else {
            self.show_page_resize_modal = false;
            return;
        };
        if page_count == 0 {
            self.show_page_resize_modal = false;
            self.set_toast_warning(lang.tr(
                "Tidak ada halaman untuk diubah ukurannya",
                "No pages available to resize",
            ));
            return;
        }
        let last_page_idx = page_count.saturating_sub(1);
        if self.resize_target_page_index >= page_count {
            self.resize_target_page_index = self.current_page_index.min(last_page_idx);
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_page_resize_modal = false;
        }
        egui::Window::new(lang.tr(
            "Ukuran Kertas & Templat Halaman",
            "Paper Size & Page Template",
        ))
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .frame(theme::modal_frame(&palette))
        .show(ctx, |ui| {
            ui.set_width(440.0);
            ui.spacing_mut().item_spacing.y = SPACE_SM;
            ui.label(
                RichText::new(lang.tr(
                    "Atur ukuran kertas dan templat untuk halaman aktif atau seluruh dokumen",
                    "Configure paper size and pattern template per page or for the full document",
                ))
                .size(TYPE_META)
                .color(palette.text_muted),
            );

            // 1. Scope: Per-Page vs All Pages
            ui.label(
                theme::ui_medium(
                    ctx,
                    lang.tr("Cakupan Penerapan", "Apply Scope"),
                    TYPE_SECONDARY,
                )
                .color(palette.text_primary),
            );
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(
                        !self.resize_apply_all_pages,
                        format!(
                            "{} ({}/{})",
                            lang.tr("Halaman Spesifik", "Specific Page"),
                            self.resize_target_page_index + 1,
                            page_count
                        ),
                    )
                    .clicked()
                {
                    self.resize_apply_all_pages = false;
                }
                if ui
                    .selectable_label(
                        self.resize_apply_all_pages,
                        format!(
                            "{} ({page_count} {})",
                            lang.tr("Semua Halaman", "All Pages"),
                            lang.tr("hal", "pages")
                        ),
                    )
                    .clicked()
                {
                    self.resize_apply_all_pages = true;
                }
            });

            if !self.resize_apply_all_pages && page_count > 1 {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = SPACE_XS;
                    ui.label(
                        RichText::new(lang.tr("Halaman Target:", "Target Page:"))
                            .size(TYPE_META)
                            .color(palette.text_secondary),
                    );
                    if self.resize_target_page_index > 0
                        && icons::icon_button(
                            ui,
                            &palette,
                            Icon::ChevronLeft,
                            false,
                            Vec2::splat(26.0),
                            13.0,
                        )
                        .clicked()
                    {
                        let next_idx = self.resize_target_page_index - 1;
                        self.open_page_resize_modal(nb_idx, next_idx);
                    }
                    ui.label(
                        theme::ui_mono(
                            format!(
                                "{} {}",
                                lang.tr("Hal.", "Page"),
                                self.resize_target_page_index + 1
                            ),
                            TYPE_SECONDARY,
                        )
                        .color(palette.text_primary),
                    );
                    if self.resize_target_page_index + 1 < page_count
                        && icons::icon_button(
                            ui,
                            &palette,
                            Icon::ChevronRight,
                            false,
                            Vec2::splat(26.0),
                            13.0,
                        )
                        .clicked()
                    {
                        let next_idx = self.resize_target_page_index + 1;
                        self.open_page_resize_modal(nb_idx, next_idx);
                    }
                });
            }

            ui.separator();

            // 2. Preset & Custom Paper Size
            ui.label(
                theme::ui_medium(
                    ctx,
                    lang.tr("Preset atau Ukuran Kustom", "Preset or Custom Size"),
                    TYPE_SECONDARY,
                )
                .color(palette.text_primary),
            );
            ui.horizontal_wrapped(|ui| {
                for preset in PaperSizePreset::ALL {
                    let is_sel =
                        !self.resize_use_custom_size && self.resize_target_preset == preset;
                    if ui
                        .selectable_label(is_sel, preset.short_name())
                        .on_hover_text(preset.name())
                        .clicked()
                    {
                        self.resize_use_custom_size = false;
                        self.resize_target_preset = preset;
                        let (pw, ph) = preset.dimensions(self.resize_target_orientation);
                        self.resize_custom_width = pw;
                        self.resize_custom_height = ph;
                    }
                }
                if ui
                    .selectable_label(self.resize_use_custom_size, lang.tr("Kustom", "Custom"))
                    .on_hover_text(lang.tr(
                        "Atur lebar dan tinggi secara bebas",
                        "Set custom width and height freely",
                    ))
                    .clicked()
                {
                    self.resize_use_custom_size = true;
                }
            });

            ui.horizontal(|ui| {
                ui.label(lang.tr("Orientasi:", "Orientation:"));
                if ui
                    .selectable_label(
                        !self.resize_use_custom_size
                            && self.resize_target_orientation == PageOrientation::Portrait,
                        lang.tr("Potret", "Portrait"),
                    )
                    .clicked()
                {
                    self.resize_use_custom_size = false;
                    self.resize_target_orientation = PageOrientation::Portrait;
                    let (pw, ph) = self
                        .resize_target_preset
                        .dimensions(self.resize_target_orientation);
                    self.resize_custom_width = pw;
                    self.resize_custom_height = ph;
                }
                if ui
                    .selectable_label(
                        !self.resize_use_custom_size
                            && self.resize_target_orientation == PageOrientation::Landscape,
                        lang.tr("Lanskap", "Landscape"),
                    )
                    .clicked()
                {
                    self.resize_use_custom_size = false;
                    self.resize_target_orientation = PageOrientation::Landscape;
                    let (pw, ph) = self
                        .resize_target_preset
                        .dimensions(self.resize_target_orientation);
                    self.resize_custom_width = pw;
                    self.resize_custom_height = ph;
                }
                if icons::icon_text_button(
                    ui,
                    &palette,
                    Icon::Swap,
                    lang.tr("Tukar W×H", "Swap W×H"),
                    false,
                    102.0,
                )
                .clicked()
                {
                    self.resize_use_custom_size = true;
                    std::mem::swap(
                        &mut self.resize_custom_width,
                        &mut self.resize_custom_height,
                    );
                }
            });

            ui.label(
                theme::ui_medium(
                    ctx,
                    lang.tr(
                        "Dimensi Kertas (Lebar × Tinggi)",
                        "Dimensions (Width × Height)",
                    ),
                    TYPE_META,
                )
                .color(palette.text_secondary),
            );
            ui.horizontal(|ui| {
                ui.label(lang.tr("Lebar:", "Width:"));
                if ui
                    .add(
                        egui::DragValue::new(&mut self.resize_custom_width)
                            .range(200.0..=4000.0)
                            .speed(2.0)
                            .suffix(" pt"),
                    )
                    .changed()
                {
                    self.resize_use_custom_size = true;
                }
                ui.add_space(SPACE_SM);
                ui.label(lang.tr("Tinggi:", "Height:"));
                if ui
                    .add(
                        egui::DragValue::new(&mut self.resize_custom_height)
                            .range(200.0..=4000.0)
                            .speed(2.0)
                            .suffix(" pt"),
                    )
                    .changed()
                {
                    self.resize_use_custom_size = true;
                }
            });

            ui.separator();

            // 3. Page Template Selector
            ui.label(
                theme::ui_medium(
                    ctx,
                    lang.tr("Templat Pola Kertas", "Paper Pattern Template"),
                    TYPE_SECONDARY,
                )
                .color(palette.text_primary),
            );
            ui.horizontal_wrapped(|ui| {
                for tmpl in PageTemplate::ALL {
                    if ui
                        .selectable_label(self.resize_target_template == tmpl, tmpl.name_tr(lang))
                        .on_hover_text(tmpl.description_tr(lang))
                        .clicked()
                    {
                        self.resize_target_template = tmpl;
                    }
                }
            });

            let (w, h) = if self.resize_use_custom_size {
                (
                    self.resize_custom_width.clamp(200.0, 4000.0),
                    self.resize_custom_height.clamp(200.0, 4000.0),
                )
            } else {
                self.resize_target_preset
                    .dimensions(self.resize_target_orientation)
            };
            ui.label(
                RichText::new(format!(
                    "{}: {:.0} × {:.0} pt ({})",
                    lang.tr("Hasil Akhir", "Final Size"),
                    w,
                    h,
                    self.resize_target_template.name_tr(lang)
                ))
                .size(TYPE_META)
                .color(palette.accent_text),
            );

            ui.add_space(SPACE_XS);
            ui.separator();
            ui.add_space(SPACE_XS);

            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = SPACE_SM;
                    if theme::primary_action_button(
                        ui,
                        &palette,
                        lang.tr("Terapkan Perubahan", "Apply Changes"),
                        152.0,
                    )
                    .clicked()
                    {
                        if nb_idx < self.library.notebooks.len() {
                            self.push_doc_undo(nb_idx);
                            if let Some(nb) = self.library.notebooks.get_mut(nb_idx) {
                                if self.resize_apply_all_pages {
                                    for idx in 0..nb.pages.len() {
                                        apply_page_resize_and_template(
                                            nb,
                                            idx,
                                            w,
                                            h,
                                            self.resize_target_template,
                                        );
                                    }
                                } else {
                                    apply_page_resize_and_template(
                                        nb,
                                        self.resize_target_page_index,
                                        w,
                                        h,
                                        self.resize_target_template,
                                    );
                                }
                                self.mark_dirty(notebook_id);
                            }
                        }
                        self.show_page_resize_modal = false;
                    }
                    if theme::secondary_action_button(
                        ui,
                        &palette,
                        lang.tr("Batal", "Cancel"),
                        88.0,
                    )
                    .clicked()
                    {
                        self.show_page_resize_modal = false;
                    }
                });
            });
        });
    }
}

pub(super) fn apply_page_resize_and_template(
    nb: &mut crate::model::Notebook,
    idx: usize,
    w: f32,
    h: f32,
    template: PageTemplate,
) {
    if !nb.resize_page(idx, w, h) {
        return;
    }
    if let Some(p) = nb.pages.get_mut(idx) {
        p.template = template;
        if matches!(
            p.background,
            Some(crate::model::PageBackground::Template(_))
        ) {
            p.background = Some(crate::model::PageBackground::Template(template));
        }
    }
}
