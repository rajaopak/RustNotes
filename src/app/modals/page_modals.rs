use super::super::icons::{self, Icon};
use super::super::state::RustNotesApp;
use super::super::theme::{
    self, RADIUS_SM, SPACE_MD, SPACE_SM, SPACE_XS, TYPE_META, TYPE_SECONDARY, UiPalette,
};
use super::super::types::{AddPagePosition, PAPER_COLOR_PRESETS};
use crate::model::{CustomTemplate, Page, PageOrientation, PageTemplate, PaperSizePreset};
use crate::storage::{app_storage_dir, save_asset_to_notebook, save_custom_template};
use eframe::egui::{self, Align, Color32, Layout, RichText, Sense, Stroke, StrokeKind, Vec2};

impl RustNotesApp {
    pub(crate) fn render_add_page_modal(&mut self, ctx: &egui::Context, nb_idx: usize) {
        if !self.show_add_page_modal {
            return;
        }
        let Some(nb) = self.library.notebooks.get(nb_idx) else {
            self.show_add_page_modal = false;
            return;
        };
        let page_count = nb.pages.len();
        let current_page_display = if page_count == 0 {
            0
        } else {
            self.current_page_index.min(page_count - 1) + 1
        };
        let (cur_tmpl, cur_w, cur_h) = {
            if let Some(p) = nb.pages.get(self.current_page_index) {
                (p.template, p.width, p.height)
            } else {
                (PageTemplate::Ruled, 595.0, 842.0)
            }
        };

        let lang = self.settings.language;
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        let mut close_modal = ctx.input(|i| i.key_pressed(egui::Key::Escape));

        egui::Window::new(lang.tr(
            "Atur & Tambah Halaman Baru",
            "Configure & Add New Page",
        ))
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .frame(theme::modal_frame(&palette))
        .show(ctx, |ui| {
            ui.set_width(472.0);
            ui.spacing_mut().item_spacing.y = SPACE_SM;

            // Info Template & Format Saat Ini
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        theme::ui_medium(
                            ctx,
                            lang.tr("Halaman Aktif:", "Current Page:"),
                            TYPE_SECONDARY,
                        )
                        .color(palette.text_primary),
                    );
                    ui.label(
                        theme::ui_mono(
                            format!("{current_page_display}/{page_count}"),
                            TYPE_META,
                        )
                        .color(palette.text_secondary),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icons::icon_text_button(
                            ui,
                            &palette,
                            Icon::Copy,
                            lang.tr("Samakan Format", "Match Current"),
                            false,
                            132.0,
                        )
                        .on_hover_text(lang.tr(
                            "Salin templat, ukuran kertas, orientasi, dan warna kertas halaman aktif",
                            "Copy pattern template, paper size, orientation, and color from current page",
                        ))
                        .clicked()
                        {
                            let current_page = self
                                .library
                                .notebooks
                                .get(nb_idx)
                                .and_then(|nb| nb.pages.get(self.current_page_index));
                            if let Some(p) = current_page {
                                self.add_page_template = p.template;
                                self.add_page_paper_color = p.paper_color.to_color32();
                                self.add_page_custom_width = p.width;
                                self.add_page_custom_height = p.height;
                                if let Some((preset, orient)) =
                                    PaperSizePreset::match_dimensions(p.width, p.height)
                                {
                                    self.add_page_preset = preset;
                                    self.add_page_orientation = orient;
                                    self.add_page_use_custom_size = false;
                                } else {
                                    self.add_page_use_custom_size = true;
                                    self.add_page_orientation = if p.width > p.height {
                                        PageOrientation::Landscape
                                    } else {
                                        PageOrientation::Portrait
                                    };
                                }
                            }
                        }
                    });
                });
                ui.label(
                    RichText::new(format!(
                        "{}: {}  |  {:.0} × {:.0} pt",
                        lang.tr("Templat", "Template"),
                        cur_tmpl.name_tr(lang),
                        cur_w,
                        cur_h
                    ))
                    .size(TYPE_META)
                    .color(palette.accent_text),
                );
            });

            // Opsi Penempatan Halaman
            ui.horizontal(|ui| {
                ui.label(
                    theme::ui_medium(ctx, lang.tr("Posisi:", "Position:"), TYPE_SECONDARY)
                        .color(palette.text_primary),
                );
                ui.radio_value(
                    &mut self.add_page_target_pos,
                    AddPagePosition::AfterCurrent,
                    lang.tr("Setelah halaman ini", "After current"),
                );
                ui.radio_value(
                    &mut self.add_page_target_pos,
                    AddPagePosition::BeforeCurrent,
                    lang.tr("Sebelum halaman ini", "Before current"),
                );
                ui.radio_value(
                    &mut self.add_page_target_pos,
                    AddPagePosition::AtEnd,
                    lang.tr("Di akhir dokumen", "At document end"),
                );
            });

            ui.separator();

            // 1. Template Standar & Kustom
            ui.group(|ui| {
                ui.label(
                    theme::ui_medium(
                        ctx,
                        lang.tr("1. Templat Pola Kertas", "1. Paper Pattern Template"),
                        TYPE_SECONDARY,
                    )
                    .color(palette.text_primary),
                );
                ui.horizontal_wrapped(|ui| {
                    for tmpl in PageTemplate::ALL {
                        let is_sel = self.add_page_template == tmpl;
                        if ui
                            .selectable_label(is_sel, tmpl.name_tr(lang))
                            .on_hover_text(tmpl.description_tr(lang))
                            .clicked()
                        {
                            self.add_page_template = tmpl;
                        }
                    }
                });

                if !self.custom_templates.is_empty() {
                    ui.add_space(SPACE_XS);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(lang.tr("Kustom:", "Custom:"))
                                .size(TYPE_META)
                                .color(palette.ribbon),
                        );
                        for ctmpl in &self.custom_templates {
                            let is_sel = self.add_page_template == ctmpl.template;
                            if ui.selectable_label(is_sel, &ctmpl.name).clicked() {
                                self.add_page_template = ctmpl.template;
                                self.add_page_custom_width = ctmpl.width;
                                self.add_page_custom_height = ctmpl.height;
                                self.add_page_use_custom_size = true;
                                self.add_page_paper_color = ctmpl.paper_color.to_color32();
                            }
                        }
                    });
                }

                ui.add_space(SPACE_XS);
                ui.label(
                    theme::ui_medium(
                        ctx,
                        lang.tr("Ukuran & Proporsi Kertas", "Paper Size & Ratio"),
                        TYPE_SECONDARY,
                    )
                    .color(palette.text_primary),
                );
                ui.horizontal_wrapped(|ui| {
                    for preset in PaperSizePreset::ALL {
                        let is_sel =
                            !self.add_page_use_custom_size && self.add_page_preset == preset;
                        if ui
                            .selectable_label(is_sel, preset.short_name())
                            .on_hover_text(preset.name())
                            .clicked()
                        {
                            self.add_page_use_custom_size = false;
                            self.add_page_preset = preset;
                            let (pw, ph) =
                                preset.dimensions(self.add_page_orientation);
                            self.add_page_custom_width = pw;
                            self.add_page_custom_height = ph;
                        }
                    }
                    if ui
                        .selectable_label(self.add_page_use_custom_size, lang.tr("Kustom", "Custom"))
                        .on_hover_text(lang.tr(
                            "Atur lebar dan tinggi secara bebas",
                            "Customize page width and height freely",
                        ))
                        .clicked()
                    {
                        self.add_page_use_custom_size = true;
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(lang.tr("Orientasi:", "Orientation:"));
                    if ui
                        .selectable_label(
                            !self.add_page_use_custom_size
                                && self.add_page_orientation == PageOrientation::Portrait,
                            lang.tr("Potret", "Portrait"),
                        )
                        .clicked()
                    {
                        self.add_page_use_custom_size = false;
                        self.add_page_orientation = PageOrientation::Portrait;
                        let (pw, ph) =
                            self.add_page_preset.dimensions(self.add_page_orientation);
                        self.add_page_custom_width = pw;
                        self.add_page_custom_height = ph;
                    }
                    if ui
                        .selectable_label(
                            !self.add_page_use_custom_size
                                && self.add_page_orientation == PageOrientation::Landscape,
                            lang.tr("Lanskap", "Landscape"),
                        )
                        .clicked()
                    {
                        self.add_page_use_custom_size = false;
                        self.add_page_orientation = PageOrientation::Landscape;
                        let (pw, ph) =
                            self.add_page_preset.dimensions(self.add_page_orientation);
                        self.add_page_custom_width = pw;
                        self.add_page_custom_height = ph;
                    }
                    if icons::icon_text_button(
                        ui,
                        &palette,
                        Icon::Swap,
                        lang.tr("Tukar W×H", "Swap W×H"),
                        false,
                        102.0,
                    )
                    .on_hover_text(lang.tr(
                        "Tukar lebar dan tinggi kertas",
                        "Swap paper width and height",
                    ))
                    .clicked()
                    {
                        self.add_page_use_custom_size = true;
                        std::mem::swap(
                            &mut self.add_page_custom_width,
                            &mut self.add_page_custom_height,
                        );
                        self.add_page_orientation =
                            if self.add_page_custom_width > self.add_page_custom_height {
                                PageOrientation::Landscape
                            } else {
                                PageOrientation::Portrait
                            };
                    }
                });

                ui.horizontal(|ui| {
                    ui.label("W:");
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.add_page_custom_width)
                                .range(200.0..=4000.0)
                                .speed(2.0)
                                .suffix(" pt"),
                        )
                        .changed()
                    {
                        self.add_page_use_custom_size = true;
                    }
                    ui.label("× H:");
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.add_page_custom_height)
                                .range(200.0..=4000.0)
                                .speed(2.0)
                                .suffix(" pt"),
                        )
                        .changed()
                    {
                        self.add_page_use_custom_size = true;
                    }

                    let (calc_w, calc_h) = if self.add_page_use_custom_size {
                        (self.add_page_custom_width, self.add_page_custom_height)
                    } else {
                        self.add_page_preset.dimensions(self.add_page_orientation)
                    };
                    ui.label(
                        theme::ui_mono(format!("({calc_w:.0} × {calc_h:.0} pt)"), TYPE_META)
                            .color(palette.text_muted),
                    );
                });

                ui.add_space(SPACE_XS);
                ui.horizontal(|ui| {
                    ui.label(lang.tr("Warna Kertas:", "Paper Color:"));
                    for (label_id, label_en, col) in PAPER_COLOR_PRESETS {
                        let is_sel = self.add_page_paper_color == col;
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(20.0, 20.0), Sense::click());
                        let resp = resp.on_hover_text(lang.tr(label_id, label_en));
                        if resp.clicked() {
                            self.add_page_paper_color = col;
                        }
                        let border = if is_sel {
                            Stroke::new(2.0_f32, palette.border_accent)
                        } else {
                            Stroke::new(1.0_f32, palette.border_strong)
                        };
                        ui.painter()
                            .rect(rect, RADIUS_SM, col, border, StrokeKind::Outside);
                        if is_sel {
                            let check_col = if col.r() < 100 {
                                Color32::WHITE
                            } else {
                                Color32::BLACK
                            };
                            icons::paint_icon(
                                ui.painter(),
                                rect.center(),
                                11.0,
                                check_col,
                                Icon::Check,
                            );
                        }
                    }
                });
            });

            // 2. Impor PDF sebagai Halaman
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        theme::ui_medium(
                            ctx,
                            lang.tr("2. Sisipkan Berkas PDF", "2. Insert PDF File"),
                            TYPE_SECONDARY,
                        )
                        .color(palette.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icons::icon_text_button(
                            ui,
                            &palette,
                            Icon::Download,
                            lang.tr("Pilih PDF...", "Choose PDF..."),
                            false,
                            132.0,
                        )
                        .clicked()
                            && let Some(path) = rfd::FileDialog::new()
                                .add_filter("PDF Document", &["pdf"])
                                .pick_file()
                        {
                            self.import_pdf_pages_to_active(nb_idx, &path);
                            close_modal = true;
                        }
                    });
                });
            });

            // 3. Gunakan Gambar sebagai Halaman
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        theme::ui_medium(
                            ctx,
                            lang.tr("3. Gunakan Gambar Latar", "3. Use Background Image"),
                            TYPE_SECONDARY,
                        )
                        .color(palette.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icons::icon_text_button(
                            ui,
                            &palette,
                            Icon::Image,
                            lang.tr("Pilih Gambar...", "Choose Image..."),
                            false,
                            132.0,
                        )
                        .clicked()
                            && let Some(nb_id) =
                                self.library.notebooks.get(nb_idx).map(|nb| nb.id.clone())
                            && let Some(path) = rfd::FileDialog::new()
                                .add_filter("Image", &["png", "jpg", "jpeg", "webp"])
                                .pick_file()
                            && let Ok(img_bytes) = std::fs::read(&path)
                        {
                            let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("png");
                            let storage_dir = app_storage_dir();
                            if let Ok(asset_id) =
                                save_asset_to_notebook(&storage_dir, &nb_id, &img_bytes, ext)
                                && let Ok(dyn_img) = image::load_from_memory(&img_bytes)
                            {
                                let page_w = dyn_img.width() as f32;
                                let page_h = dyn_img.height() as f32;
                                let mut new_page =
                                    Page::with_size(PageTemplate::Blank, page_w, page_h);
                                new_page.background =
                                    Some(crate::model::PageBackground::Image { asset_id });

                                if nb_idx < self.library.notebooks.len() {
                                    self.push_doc_undo(nb_idx);
                                    if let Some(clamped_pos) =
                                        self.library.notebooks.get_mut(nb_idx).map(|nb| {
                                            let insert_pos = match self.add_page_target_pos {
                                                AddPagePosition::BeforeCurrent => {
                                                    self.current_page_index
                                                }
                                                AddPagePosition::AfterCurrent => {
                                                    self.current_page_index.saturating_add(1)
                                                }
                                                AddPagePosition::AtEnd => nb.pages.len(),
                                            };
                                            let clamped_pos = insert_pos.min(nb.pages.len());
                                            nb.pages.insert(clamped_pos, new_page);
                                            clamped_pos
                                        })
                                    {
                                        self.navigate_to_page(nb_idx, clamped_pos);
                                        self.mark_dirty(&nb_id);
                                        self.set_toast_success(lang.tr(
                                            "Halaman berlatar gambar ditambahkan",
                                            "Image background page added",
                                        ));
                                    }
                                }
                                close_modal = true;
                            }
                        }
                    });
                });
            });

            ui.add_space(SPACE_XS);
            ui.separator();
            ui.add_space(SPACE_XS);

            // Tombol Batal & Tambah
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = SPACE_SM;
                    if theme::primary_action_button(
                        ui,
                        &palette,
                        lang.tr("Tambah Halaman", "Add Page"),
                        136.0,
                    )
                    .clicked()
                    {
                        let (w, h) = if self.add_page_use_custom_size {
                            (
                                self.add_page_custom_width.clamp(200.0, 4000.0),
                                self.add_page_custom_height.clamp(200.0, 4000.0),
                            )
                        } else {
                            self.add_page_preset.dimensions(self.add_page_orientation)
                        };

                        if nb_idx < self.library.notebooks.len() {
                            self.push_doc_undo(nb_idx);
                            if let Some((new_idx, nb_id)) =
                                self.library.notebooks.get_mut(nb_idx).map(|nb| {
                                    let target_idx = match self.add_page_target_pos {
                                        AddPagePosition::BeforeCurrent => self.current_page_index,
                                        AddPagePosition::AfterCurrent => {
                                            self.current_page_index.saturating_add(1)
                                        }
                                        AddPagePosition::AtEnd => nb.pages.len(),
                                    };
                                    let new_idx = nb.insert_page_with_color(
                                        target_idx,
                                        self.add_page_template,
                                        w,
                                        h,
                                        self.add_page_paper_color,
                                    );
                                    (new_idx, nb.id.clone())
                                })
                            {
                                self.navigate_to_page(nb_idx, new_idx);
                                self.mark_dirty(&nb_id);
                            }
                        }

                        // Simpan ke memori template terakhir
                        self.last_created_template = self.add_page_template;
                        self.last_created_preset = self.add_page_preset;
                        self.last_created_orientation = self.add_page_orientation;
                        self.last_created_use_custom = self.add_page_use_custom_size;
                        self.last_created_width = w;
                        self.last_created_height = h;
                        self.last_created_paper_color = self.add_page_paper_color;

                        close_modal = true;
                    }

                    if theme::secondary_action_button(
                        ui,
                        &palette,
                        lang.tr("Batal", "Cancel"),
                        88.0,
                    )
                    .clicked()
                    {
                        close_modal = true;
                    }
                });
            });
        });

        if close_modal {
            self.show_add_page_modal = false;
        }
    }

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::types::ToastKind;
    use crate::model::Notebook;
    use crate::storage::load_custom_templates;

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
