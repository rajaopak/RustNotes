use crate::app::state::RustNotesApp;
use crate::app::types::{AddPagePosition, PAPER_COLOR_PRESETS};
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{
    self, RADIUS_SM, SPACE_SM, SPACE_XS, TYPE_META, TYPE_SECONDARY, UiPalette,
};
use crate::model::{Page, PageOrientation, PageTemplate, PaperSizePreset};
use crate::storage::{app_storage_dir, save_asset_to_notebook};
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
}
