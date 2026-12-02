use super::cover::draw_rustnotes_cover;
use super::icons::{Icon, paint_icon};
use super::library_layout::folder_path_label;
use super::state::RustNotesApp;
use super::theme::{
    RADIUS_MD, RADIUS_SM, ROW_COMPACT, SPACE_LG, SPACE_MD, SPACE_SM, SPACE_XS, TYPE_META,
    TYPE_SECONDARY, UiPalette, danger_action_button, modal_frame, primary_action_button,
    secondary_action_button, ui_medium, ui_mono,
};
use super::types::{COVER_PALETTE, PAPER_COLOR_PRESETS};
use crate::model::{AppLanguage, Notebook, PageOrientation, PageTemplate, PaperSizePreset};
use eframe::egui::{
    self, Align, Layout, Pos2, RichText, ScrollArea, Sense, Stroke, StrokeKind, Vec2,
};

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

    fn render_new_notebook_modal(&mut self, ctx: &egui::Context, palette: &UiPalette) {
        if !self.show_new_notebook_modal {
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_new_notebook_modal = false;
            return;
        }
        let lang = self.settings.language;
        egui::Window::new(lang.tr("Buat Buku Catatan", "Create Notebook"))
            .frame(modal_frame(palette))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(560.0);
                ui.add_space(SPACE_XS);

                ui.columns(2, |cols| {
                    // Left Column: Cover & Title & Paper Size
                    cols[0].vertical(|ui| {
                        ui.label(
                            ui_medium(ui.ctx(), lang.tr("Judul", "Title"), TYPE_SECONDARY)
                                .color(palette.text_primary),
                        );
                        ui.add_space(SPACE_XS);
                        ui.text_edit_singleline(&mut self.new_notebook_title);
                        ui.add_space(SPACE_MD);

                        ui.label(
                            ui_medium(
                                ui.ctx(),
                                lang.tr("Pratinjau sampul", "Cover preview"),
                                TYPE_SECONDARY,
                            )
                            .color(palette.text_primary),
                        );
                        ui.add_space(SPACE_XS);
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::new(120.0, 156.0), Sense::hover());
                        let title_preview = if self.new_notebook_title.trim().is_empty() {
                            lang.tr("Buku Tanpa Judul", "Untitled Notebook")
                        } else {
                            self.new_notebook_title.trim()
                        };
                        draw_rustnotes_cover(
                            &ui.painter_at(rect),
                            rect,
                            title_preview,
                            self.new_notebook_cover,
                            false,
                        );

                        ui.add_space(SPACE_MD);
                        ui.label(
                            ui_medium(
                                ui.ctx(),
                                lang.tr("Warna sampul", "Cover color"),
                                TYPE_SECONDARY,
                            )
                            .color(palette.text_primary),
                        );
                        ui.add_space(SPACE_XS);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::splat(SPACE_SM);
                            for c in COVER_PALETTE {
                                let (rect, resp) =
                                    ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                                let stroke = if self.new_notebook_cover == c {
                                    Stroke::new(2.0_f32, palette.accent)
                                } else {
                                    Stroke::new(1.0_f32, palette.border_strong)
                                };
                                ui.painter_at(rect).rect(
                                    rect,
                                    RADIUS_SM,
                                    c,
                                    stroke,
                                    StrokeKind::Outside,
                                );
                                if resp.clicked() {
                                    self.new_notebook_cover = c;
                                }
                            }
                        });
                        ui.add_space(SPACE_MD);
                        ui.label(
                            ui_medium(
                                ui.ctx(),
                                lang.tr("Ukuran kertas", "Paper size"),
                                TYPE_SECONDARY,
                            )
                            .color(palette.text_primary),
                        );
                        ui.add_space(SPACE_XS);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::splat(SPACE_XS);
                            for preset in PaperSizePreset::ALL {
                                let is_sel = !self.new_notebook_use_custom_size
                                    && self.new_notebook_preset == preset;
                                if ui
                                    .selectable_label(is_sel, preset.short_name())
                                    .on_hover_text(preset.name())
                                    .clicked()
                                {
                                    self.new_notebook_use_custom_size = false;
                                    self.new_notebook_preset = preset;
                                    let (w, h) = preset.dimensions(self.new_notebook_orientation);
                                    self.new_notebook_custom_width = w;
                                    self.new_notebook_custom_height = h;
                                }
                            }
                            if ui
                                .selectable_label(
                                    self.new_notebook_use_custom_size,
                                    lang.tr("Kustom", "Custom"),
                                )
                                .on_hover_text(lang.tr(
                                    "Atur lebar dan tinggi secara bebas",
                                    "Customize width and height freely",
                                ))
                                .clicked()
                            {
                                self.new_notebook_use_custom_size = true;
                            }
                        });
                        ui.add_space(SPACE_XS);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::splat(SPACE_XS);
                            if ui
                                .selectable_label(
                                    !self.new_notebook_use_custom_size
                                        && self.new_notebook_orientation
                                            == PageOrientation::Portrait,
                                    lang.tr("Potret", "Portrait"),
                                )
                                .clicked()
                            {
                                self.new_notebook_use_custom_size = false;
                                self.new_notebook_orientation = PageOrientation::Portrait;
                                let (w, h) = self
                                    .new_notebook_preset
                                    .dimensions(self.new_notebook_orientation);
                                self.new_notebook_custom_width = w;
                                self.new_notebook_custom_height = h;
                            }
                            if ui
                                .selectable_label(
                                    !self.new_notebook_use_custom_size
                                        && self.new_notebook_orientation
                                            == PageOrientation::Landscape,
                                    lang.tr("Lanskap", "Landscape"),
                                )
                                .clicked()
                            {
                                self.new_notebook_use_custom_size = false;
                                self.new_notebook_orientation = PageOrientation::Landscape;
                                let (w, h) = self
                                    .new_notebook_preset
                                    .dimensions(self.new_notebook_orientation);
                                self.new_notebook_custom_width = w;
                                self.new_notebook_custom_height = h;
                            }
                            let (swap_rect, swap_resp) =
                                ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                            ui.painter().rect(
                                swap_rect,
                                RADIUS_SM,
                                if swap_resp.hovered() {
                                    palette.btn_neutral_hover
                                } else {
                                    palette.btn_neutral_bg
                                },
                                Stroke::new(1.0_f32, palette.border_subtle),
                                StrokeKind::Inside,
                            );
                            paint_icon(
                                ui.painter(),
                                swap_rect.center(),
                                13.0,
                                palette.text_secondary,
                                Icon::Swap,
                            );
                            if swap_resp
                                .on_hover_text(
                                    lang.tr("Tukar lebar dan tinggi", "Swap width and height"),
                                )
                                .clicked()
                            {
                                self.new_notebook_use_custom_size = true;
                                std::mem::swap(
                                    &mut self.new_notebook_custom_width,
                                    &mut self.new_notebook_custom_height,
                                );
                            }
                        });
                        ui.add_space(SPACE_XS);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("W")
                                    .size(TYPE_META)
                                    .color(palette.text_secondary),
                            );
                            if ui
                                .add(
                                    egui::DragValue::new(&mut self.new_notebook_custom_width)
                                        .range(200.0..=4000.0)
                                        .speed(2.0)
                                        .suffix(" pt"),
                                )
                                .changed()
                            {
                                self.new_notebook_use_custom_size = true;
                            }
                            ui.label(
                                RichText::new("× H")
                                    .size(TYPE_META)
                                    .color(palette.text_secondary),
                            );
                            if ui
                                .add(
                                    egui::DragValue::new(&mut self.new_notebook_custom_height)
                                        .range(200.0..=4000.0)
                                        .speed(2.0)
                                        .suffix(" pt"),
                                )
                                .changed()
                            {
                                self.new_notebook_use_custom_size = true;
                            }
                        });
                        let (pw, ph) = if self.new_notebook_use_custom_size {
                            (
                                self.new_notebook_custom_width.clamp(200.0, 4000.0),
                                self.new_notebook_custom_height.clamp(200.0, 4000.0),
                            )
                        } else {
                            self.new_notebook_preset
                                .dimensions(self.new_notebook_orientation)
                        };
                        ui.add_space(SPACE_XS);
                        ui.label(
                            ui_mono(format!("{pw:.0} × {ph:.0} pt"), TYPE_META)
                                .color(palette.text_muted),
                        );
                    });

                    // Right Column: Paper Templates & Colors
                    cols[1].vertical(|ui| {
                        ui.label(
                            ui_medium(
                                ui.ctx(),
                                lang.tr("Template kertas", "Paper template"),
                                TYPE_SECONDARY,
                            )
                            .color(palette.text_primary),
                        );
                        ui.add_space(SPACE_SM);

                        ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                            let card_w = ui.available_width().max(200.0);
                            for tmpl in PageTemplate::ALL {
                                let is_selected = self.new_notebook_template == tmpl;
                                let (rect, resp) =
                                    ui.allocate_exact_size(Vec2::new(card_w, 48.0), Sense::click());
                                let bg = if is_selected {
                                    palette.bg_card_selected
                                } else if resp.hovered() {
                                    palette.bg_card_hover
                                } else {
                                    palette.bg_raised
                                };
                                let border_stroke = if is_selected {
                                    Stroke::new(1.5_f32, palette.border_accent)
                                } else {
                                    Stroke::new(1.0_f32, palette.border_subtle)
                                };
                                ui.painter().rect(
                                    rect,
                                    RADIUS_MD,
                                    bg,
                                    border_stroke,
                                    StrokeKind::Inside,
                                );
                                ui.painter().text(
                                    rect.left_top() + Vec2::new(SPACE_MD, 8.0),
                                    egui::Align2::LEFT_TOP,
                                    tmpl.name_tr(lang),
                                    egui::FontId::proportional(TYPE_SECONDARY),
                                    if is_selected {
                                        palette.accent_text
                                    } else {
                                        palette.text_primary
                                    },
                                );
                                ui.painter().text(
                                    rect.left_top() + Vec2::new(SPACE_MD, 26.0),
                                    egui::Align2::LEFT_TOP,
                                    tmpl.description_tr(lang),
                                    egui::FontId::proportional(TYPE_META),
                                    palette.text_muted,
                                );
                                if resp.clicked() {
                                    self.new_notebook_template = tmpl;
                                }
                                ui.add_space(SPACE_XS);
                            }

                            if !self.custom_templates.is_empty() {
                                ui.add_space(SPACE_SM);
                                ui.label(
                                    ui_medium(
                                        ui.ctx(),
                                        lang.tr("Template kustom", "Custom templates"),
                                        TYPE_META,
                                    )
                                    .color(palette.ribbon),
                                );
                                ui.add_space(SPACE_XS);
                                for ctmpl in &self.custom_templates {
                                    let is_cur = self.new_notebook_template == ctmpl.template;
                                    let (rect, resp) = ui.allocate_exact_size(
                                        Vec2::new(card_w, ROW_COMPACT + 4.0),
                                        Sense::click(),
                                    );
                                    let bg = if is_cur {
                                        palette.bg_card_selected
                                    } else if resp.hovered() {
                                        palette.bg_card_hover
                                    } else {
                                        palette.bg_raised
                                    };
                                    ui.painter().rect(
                                        rect,
                                        RADIUS_MD,
                                        bg,
                                        Stroke::new(1.0_f32, palette.border_subtle),
                                        StrokeKind::Inside,
                                    );
                                    paint_icon(
                                        ui.painter(),
                                        Pos2::new(rect.left() + SPACE_MD + 6.0, rect.center().y),
                                        14.0,
                                        if is_cur {
                                            palette.accent_text
                                        } else {
                                            palette.text_secondary
                                        },
                                        Icon::FileText,
                                    );
                                    ui.painter().text(
                                        Pos2::new(rect.left() + SPACE_MD + 22.0, rect.center().y),
                                        egui::Align2::LEFT_CENTER,
                                        &ctmpl.name,
                                        egui::FontId::proportional(TYPE_META),
                                        if is_cur {
                                            palette.accent_text
                                        } else {
                                            palette.text_primary
                                        },
                                    );
                                    if resp.clicked() {
                                        self.new_notebook_template = ctmpl.template;
                                    }
                                    ui.add_space(SPACE_XS);
                                }
                            }
                        });

                        ui.add_space(SPACE_SM);
                        ui.label(
                            ui_medium(
                                ui.ctx(),
                                lang.tr("Warna kertas", "Paper color"),
                                TYPE_SECONDARY,
                            )
                            .color(palette.text_primary),
                        );
                        ui.add_space(SPACE_XS);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::splat(SPACE_SM);
                            for (name_id, name_en, col) in PAPER_COLOR_PRESETS {
                                let is_sel = self.new_notebook_paper_color == col;
                                let (rect, resp) =
                                    ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                                let stroke = if is_sel {
                                    Stroke::new(2.0_f32, palette.accent)
                                } else {
                                    Stroke::new(1.0_f32, palette.border_strong)
                                };
                                ui.painter_at(rect).rect(
                                    rect,
                                    RADIUS_SM,
                                    col,
                                    stroke,
                                    StrokeKind::Outside,
                                );
                                if resp.on_hover_text(lang.tr(name_id, name_en)).clicked() {
                                    self.new_notebook_paper_color = col;
                                }
                            }
                        });
                    });
                });

                ui.add_space(SPACE_LG);
                ui.separator();
                ui.add_space(SPACE_SM);

                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if primary_action_button(
                            ui,
                            palette,
                            lang.tr("Buat Buku Catatan", "Create Notebook"),
                            148.0,
                        )
                        .clicked()
                        {
                            let title = if self.new_notebook_title.trim().is_empty() {
                                lang.tr("Buku Tanpa Judul", "Untitled Notebook")
                            } else {
                                self.new_notebook_title.trim()
                            };
                            let (w, h) = if self.new_notebook_use_custom_size {
                                (
                                    self.new_notebook_custom_width.clamp(200.0, 4000.0),
                                    self.new_notebook_custom_height.clamp(200.0, 4000.0),
                                )
                            } else {
                                self.new_notebook_preset
                                    .dimensions(self.new_notebook_orientation)
                            };
                            let mut nb = Notebook::new_with_size(
                                title,
                                self.new_notebook_template,
                                self.new_notebook_cover,
                                w,
                                h,
                            );
                            if let Some(first_page) = nb.pages.first_mut() {
                                first_page.paper_color = self.new_notebook_paper_color.into();
                            }
                            self.last_created_template = self.new_notebook_template;
                            self.last_created_preset = self.new_notebook_preset;
                            self.last_created_orientation = self.new_notebook_orientation;
                            self.last_created_use_custom = self.new_notebook_use_custom_size;
                            self.last_created_width = w;
                            self.last_created_height = h;
                            self.last_created_paper_color = self.new_notebook_paper_color;

                            nb.folder_id = self.current_folder_id.clone();
                            let new_id = nb.id.clone();
                            self.library.notebooks.push(nb);
                            self.force_save_notebook(&new_id);
                            self.show_new_notebook_modal = false;

                            if !self.open_notebook_ids.contains(&new_id) {
                                self.open_notebook_ids.push(new_id.clone());
                            }
                            self.active_notebook_id = Some(new_id);
                            self.current_page_index = 0;
                        }

                        if secondary_action_button(ui, palette, lang.tr("Batal", "Cancel"), 84.0)
                            .clicked()
                        {
                            self.show_new_notebook_modal = false;
                        }
                    });
                });
            });
    }

    fn render_new_folder_modal(&mut self, ctx: &egui::Context, palette: &UiPalette) {
        if !self.show_new_folder_modal {
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_new_folder_modal = false;
            return;
        }
        let lang = self.settings.language;
        egui::Window::new(lang.tr("Folder Baru", "New Folder"))
            .frame(modal_frame(palette))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(360.0);
                ui.label(
                    ui_medium(
                        ui.ctx(),
                        lang.tr("Nama folder", "Folder name"),
                        TYPE_SECONDARY,
                    )
                    .color(palette.text_primary),
                );
                ui.add_space(SPACE_XS);
                ui.text_edit_singleline(&mut self.new_folder_name);
                ui.add_space(SPACE_MD);
                ui.label(
                    ui_medium(
                        ui.ctx(),
                        lang.tr("Warna folder", "Folder color"),
                        TYPE_SECONDARY,
                    )
                    .color(palette.text_primary),
                );
                ui.add_space(SPACE_XS);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(SPACE_SM);
                    for c in COVER_PALETTE {
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                        let stroke = if self.new_folder_color == c {
                            Stroke::new(2.0_f32, palette.accent)
                        } else {
                            Stroke::new(1.0_f32, palette.border_strong)
                        };
                        ui.painter_at(rect)
                            .rect(rect, RADIUS_SM, c, stroke, StrokeKind::Outside);
                        if resp.clicked() {
                            self.new_folder_color = c;
                        }
                    }
                });
                ui.add_space(SPACE_LG);
                ui.separator();
                ui.add_space(SPACE_SM);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if primary_action_button(ui, palette, lang.tr("Buat", "Create"), 88.0)
                            .clicked()
                        {
                            let name = if self.new_folder_name.trim().is_empty() {
                                lang.tr("Folder Baru", "New Folder").to_string()
                            } else {
                                self.new_folder_name.trim().to_string()
                            };
                            let mut f =
                                crate::model::Folder::new(&name, self.current_folder_id.clone());
                            f.color = self.new_folder_color.into();
                            self.library.folders.push(f);
                            self.persist_library();
                            self.show_new_folder_modal = false;
                            self.new_folder_name.clear();
                        }
                        if secondary_action_button(ui, palette, lang.tr("Batal", "Cancel"), 80.0)
                            .clicked()
                        {
                            self.show_new_folder_modal = false;
                        }
                    });
                });
            });
    }

    fn render_rename_notebook_modal(&mut self, ctx: &egui::Context, palette: &UiPalette) {
        let Some(nb_id) = self.renaming_notebook_id.clone() else {
            return;
        };
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.renaming_notebook_id = None;
            return;
        }
        let lang = self.settings.language;
        egui::Window::new(lang.tr("Ubah Nama & Sampul", "Rename & Edit Cover"))
            .frame(modal_frame(palette))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_width(360.0);
                ui.label(
                    ui_medium(
                        ui.ctx(),
                        lang.tr("Judul buku catatan", "Notebook title"),
                        TYPE_SECONDARY,
                    )
                    .color(palette.text_primary),
                );
                ui.add_space(SPACE_XS);
                ui.text_edit_singleline(&mut self.rename_notebook_title);
                ui.add_space(SPACE_MD);
                ui.label(
                    ui_medium(
                        ui.ctx(),
                        lang.tr("Warna sampul", "Cover color"),
                        TYPE_SECONDARY,
                    )
                    .color(palette.text_primary),
                );
                ui.add_space(SPACE_XS);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(SPACE_SM);
                    for c in COVER_PALETTE {
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                        let stroke = if self.rename_notebook_cover == c {
                            Stroke::new(2.0_f32, palette.accent)
                        } else {
                            Stroke::new(1.0_f32, palette.border_strong)
                        };
                        ui.painter_at(rect)
                            .rect(rect, RADIUS_SM, c, stroke, StrokeKind::Outside);
                        if resp.clicked() {
                            self.rename_notebook_cover = c;
                        }
                    }
                });
                ui.add_space(SPACE_LG);
                ui.separator();
                ui.add_space(SPACE_SM);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if primary_action_button(ui, palette, lang.tr("Simpan", "Save"), 88.0)
                            .clicked()
                        {
                            let trimmed = self.rename_notebook_title.trim();
                            if !trimmed.is_empty()
                                && let Some(nb) =
                                    self.library.notebooks.iter_mut().find(|n| n.id == nb_id)
                            {
                                nb.title = trimmed.to_string();
                                nb.cover_color = self.rename_notebook_cover.into();
                                nb.updated_at = chrono::Utc::now().timestamp_millis();
                                self.mark_dirty(&nb_id);
                                self.sync_library_index();
                            }
                            self.renaming_notebook_id = None;
                        }
                        if secondary_action_button(ui, palette, lang.tr("Batal", "Cancel"), 80.0)
                            .clicked()
                        {
                            self.renaming_notebook_id = None;
                        }
                    });
                });
            });
    }

    fn render_rename_folder_modal(&mut self, ctx: &egui::Context, palette: &UiPalette) {
        let Some(fid) = self.renaming_folder_id.clone() else {
            return;
        };
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.renaming_folder_id = None;
            return;
        }
        let lang = self.settings.language;
        egui::Window::new(lang.tr("Ubah Nama & Warna Folder", "Rename & Color Folder"))
            .frame(modal_frame(palette))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_width(360.0);
                ui.label(
                    ui_medium(
                        ui.ctx(),
                        lang.tr("Nama folder", "Folder name"),
                        TYPE_SECONDARY,
                    )
                    .color(palette.text_primary),
                );
                ui.add_space(SPACE_XS);
                ui.text_edit_singleline(&mut self.rename_folder_name);
                ui.add_space(SPACE_MD);
                ui.label(
                    ui_medium(
                        ui.ctx(),
                        lang.tr("Warna folder", "Folder color"),
                        TYPE_SECONDARY,
                    )
                    .color(palette.text_primary),
                );
                ui.add_space(SPACE_XS);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(SPACE_SM);
                    for c in COVER_PALETTE {
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                        let stroke = if self.rename_folder_color == c {
                            Stroke::new(2.0_f32, palette.accent)
                        } else {
                            Stroke::new(1.0_f32, palette.border_strong)
                        };
                        ui.painter_at(rect)
                            .rect(rect, RADIUS_SM, c, stroke, StrokeKind::Outside);
                        if resp.clicked() {
                            self.rename_folder_color = c;
                        }
                    }
                });
                ui.add_space(SPACE_LG);
                ui.separator();
                ui.add_space(SPACE_SM);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if primary_action_button(ui, palette, lang.tr("Simpan", "Save"), 88.0)
                            .clicked()
                        {
                            let trimmed = self.rename_folder_name.trim();
                            if !trimmed.is_empty()
                                && let Some(folder) =
                                    self.library.folders.iter_mut().find(|f| f.id == fid)
                            {
                                folder.name = trimmed.to_string();
                                folder.color = self.rename_folder_color.into();
                                self.persist_library();
                            }
                            self.renaming_folder_id = None;
                        }
                        if secondary_action_button(ui, palette, lang.tr("Batal", "Cancel"), 80.0)
                            .clicked()
                        {
                            self.renaming_folder_id = None;
                        }
                    });
                });
            });
    }

    fn render_move_notebooks_modal(&mut self, ctx: &egui::Context, palette: &UiPalette) {
        let mut target_ids: Vec<String> = Vec::new();
        if let Some(id) = self.moving_notebook_id.clone() {
            target_ids.push(id);
        } else if !self.bulk_moving_notebook_ids.is_empty() {
            target_ids = self.bulk_moving_notebook_ids.clone();
        }
        if target_ids.is_empty() {
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.moving_notebook_id = None;
            self.bulk_moving_notebook_ids.clear();
            return;
        }

        let lang = self.settings.language;
        let root_label = lang.tr("Semua Dokumen (Root)", "All Documents (Root)");
        let title = if target_ids.len() > 1 {
            match lang {
                AppLanguage::Indonesian => {
                    format!("Pindahkan {} Buku ke Folder", target_ids.len())
                }
                AppLanguage::English => {
                    format!("Move {} Notebooks to Folder", target_ids.len())
                }
            }
        } else {
            lang.tr("Pindahkan Buku ke Folder", "Move Notebook to Folder")
                .to_string()
        };

        egui::Window::new(title)
            .frame(modal_frame(palette))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(360.0);
                ui.label(
                    ui_medium(
                        ui.ctx(),
                        lang.tr("Pilih folder tujuan", "Select destination folder"),
                        TYPE_SECONDARY,
                    )
                    .color(palette.text_primary),
                );
                ui.add_space(SPACE_SM);
                let mut picked_dest: Option<Option<String>> = None;
                ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    let row_w = ui.available_width();
                    if folder_picker_row(ui, palette, row_w, root_label) {
                        picked_dest = Some(None);
                    }
                    if !self.library.folders.is_empty() {
                        ui.add_space(SPACE_XS);
                        ui.separator();
                        ui.add_space(SPACE_XS);
                    }
                    let folders = self.library.folders.clone();
                    for folder in &folders {
                        let path_text = folder_path_label(
                            &folders,
                            Some(&folder.id),
                            lang.tr("Dokumen", "Documents"),
                        );
                        if folder_picker_row(ui, palette, row_w, &path_text) {
                            picked_dest = Some(Some(folder.id.clone()));
                        }
                    }
                });

                if let Some(dest) = picked_dest {
                    let moved = self.move_notebooks_to_folder(&target_ids, dest.as_deref());
                    let dest_name = match dest.as_deref() {
                        None => lang.tr("Semua Dokumen", "All Documents").to_string(),
                        Some(fid) => self
                            .library
                            .folders
                            .iter()
                            .find(|f| f.id == fid)
                            .map(|f| f.name.clone())
                            .unwrap_or_default(),
                    };
                    self.set_toast_success(match lang {
                        AppLanguage::Indonesian => {
                            format!("{moved} buku dipindahkan ke '{dest_name}'")
                        }
                        AppLanguage::English => {
                            format!("Moved {moved} notebook(s) to '{dest_name}'")
                        }
                    });
                    self.moving_notebook_id = None;
                    self.bulk_moving_notebook_ids.clear();
                }

                ui.add_space(SPACE_SM);
                ui.label(
                    RichText::new(lang.tr(
                        "Anda juga dapat menyeret buku langsung ke folder atau jalur direktori",
                        "You can also drag notebooks directly onto folders or path segments",
                    ))
                    .size(TYPE_META)
                    .color(palette.text_muted),
                );
                ui.add_space(SPACE_MD);
                ui.separator();
                ui.add_space(SPACE_SM);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if secondary_action_button(ui, palette, lang.tr("Batal", "Cancel"), 84.0)
                            .clicked()
                        {
                            self.moving_notebook_id = None;
                            self.bulk_moving_notebook_ids.clear();
                        }
                    });
                });
            });
    }
}

fn folder_picker_row(ui: &mut egui::Ui, palette: &UiPalette, width: f32, label: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, ROW_COMPACT), Sense::click());
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter()
                .rect_filled(rect, RADIUS_MD, palette.bg_card_hover);
        }
        paint_icon(
            ui.painter(),
            Pos2::new(rect.left() + SPACE_MD + 4.0, rect.center().y),
            15.0,
            if resp.hovered() {
                palette.accent_text
            } else {
                palette.text_secondary
            },
            Icon::Folder,
        );
        ui.painter().text(
            Pos2::new(rect.left() + SPACE_MD + 22.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(TYPE_SECONDARY),
            palette.text_primary,
        );
    }
    resp.clicked()
}
