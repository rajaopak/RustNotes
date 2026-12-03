use crate::app::state::RustNotesApp;
use crate::app::types::{ShortcutModalTab, ViewMode};
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{
    self, RADIUS_MD, RADIUS_SM, ROW_COMPACT, SPACE_XS, TYPE_META, TYPE_SECONDARY, UiPalette,
};
use crate::canvas::ActiveTool;
use eframe::egui::{
    self, Align, Button, Color32, FontId, Layout, Pos2, RichText, Sense, Stroke, StrokeKind, Vec2,
};

impl RustNotesApp {
    pub(super) fn render_more_menu_popup(
        &mut self,
        ctx: &egui::Context,
        nb_idx: usize,
        notebook_id: &str,
    ) {
        let lang = self.settings.language;
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        if self.show_more_menu_popup {
            let page_count = self.library.notebooks[nb_idx].pages.len();
            let right_x = if self.settings.floating_tool_bar_visible
                && self.settings.floating_tool_bar_dock == crate::model::FloatingToolBarDock::Right
            {
                -80.0
            } else {
                -12.0
            };

            let menu_row = |ui: &mut egui::Ui,
                            icon: Icon,
                            label: &str,
                            text_col: Color32,
                            icon_col: Color32|
             -> bool {
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::new(268.0, ROW_COMPACT), Sense::click());
                if ui.is_rect_visible(rect) {
                    if resp.hovered() {
                        ui.painter()
                            .rect_filled(rect, RADIUS_MD, palette.bg_card_hover);
                    }
                    icons::paint_icon(
                        ui.painter(),
                        Pos2::new(rect.left() + 14.0, rect.center().y),
                        15.0,
                        icon_col,
                        icon,
                    );
                    ui.painter().text(
                        Pos2::new(rect.left() + 34.0, rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        label,
                        FontId::proportional(TYPE_SECONDARY),
                        text_col,
                    );
                }
                resp.clicked()
            };

            egui::Window::new(format!(
                "{} {}",
                lang.tr("Halaman", "Page"),
                self.current_page_index + 1
            ))
            .id(egui::Id::new("goodnotes_more_menu_popup"))
            .order(egui::Order::Foreground)
            .collapsible(false)
            .resizable(false)
            .anchor(
                egui::Align2::RIGHT_TOP,
                [right_x, self.editor_navbar_inset() + 4.0],
            )
            .frame(theme::floating_card_frame(&palette))
            .show(ctx, |ui| {
                ui.set_width(276.0);
                ui.spacing_mut().item_spacing.y = SPACE_XS;

                // --- Section 1: Page Actions ---
                let is_bm =
                    self.library.notebooks[nb_idx].pages[self.current_page_index].bookmarked;
                if menu_row(
                    ui,
                    if is_bm {
                        Icon::BookmarkRibbonFilled
                    } else {
                        Icon::BookmarkRibbon
                    },
                    if is_bm {
                        lang.tr("Hapus Penanda Halaman", "Remove Page Bookmark")
                    } else {
                        lang.tr("Tandai Halaman", "Bookmark Page")
                    },
                    palette.text_primary,
                    if is_bm {
                        palette.ribbon
                    } else {
                        palette.text_secondary
                    },
                ) {
                    self.library.notebooks[nb_idx].pages[self.current_page_index].bookmarked =
                        !is_bm;
                    self.mark_dirty(notebook_id);
                    self.show_more_menu_popup = false;
                }

                if menu_row(
                    ui,
                    Icon::Copy,
                    lang.tr("Duplikasi Halaman", "Duplicate Page"),
                    palette.text_primary,
                    palette.text_secondary,
                ) {
                    self.push_doc_undo(nb_idx);
                    if let Some(new_idx) =
                        self.library.notebooks[nb_idx].duplicate_page(self.current_page_index)
                    {
                        self.navigate_to_page(nb_idx, new_idx);
                        self.mark_dirty(notebook_id);
                    }
                    self.show_more_menu_popup = false;
                }

                if menu_row(
                    ui,
                    Icon::RotateCw,
                    lang.tr("Putar 90° Searah Jarum Jam", "Rotate Page 90° CW"),
                    palette.text_primary,
                    palette.text_secondary,
                ) {
                    self.push_doc_undo(nb_idx);
                    self.library.notebooks[nb_idx].rotate_page(self.current_page_index, 90);
                    self.canvas_state.mesh_cache.clear();
                    if let Some(p) = self.library.notebooks[nb_idx]
                        .pages
                        .get(self.current_page_index)
                    {
                        self.canvas_state.spatial_grid.rebuild(&p.objects);
                    }
                    self.mark_dirty(notebook_id);
                    self.set_toast_info(lang.tr(
                        "Halaman diputar 90° searah jarum jam",
                        "Page rotated 90° clockwise",
                    ));
                    self.show_more_menu_popup = false;
                }

                if menu_row(
                    ui,
                    Icon::RotateCcw,
                    lang.tr("Putar 90° Berlawanan Jarum Jam", "Rotate Page 90° CCW"),
                    palette.text_primary,
                    palette.text_secondary,
                ) {
                    self.push_doc_undo(nb_idx);
                    self.library.notebooks[nb_idx].rotate_page(self.current_page_index, -90);
                    self.canvas_state.mesh_cache.clear();
                    if let Some(p) = self.library.notebooks[nb_idx]
                        .pages
                        .get(self.current_page_index)
                    {
                        self.canvas_state.spatial_grid.rebuild(&p.objects);
                    }
                    self.mark_dirty(notebook_id);
                    self.set_toast_info(lang.tr(
                        "Halaman diputar 90° berlawanan arah jarum jam",
                        "Page rotated 90° counter-clockwise",
                    ));
                    self.show_more_menu_popup = false;
                }

                if menu_row(
                    ui,
                    Icon::Rotate180,
                    lang.tr("Putar Halaman 180°", "Rotate Page 180°"),
                    palette.text_primary,
                    palette.text_secondary,
                ) {
                    self.push_doc_undo(nb_idx);
                    self.library.notebooks[nb_idx].rotate_page(self.current_page_index, 180);
                    self.canvas_state.mesh_cache.clear();
                    if let Some(p) = self.library.notebooks[nb_idx]
                        .pages
                        .get(self.current_page_index)
                    {
                        self.canvas_state.spatial_grid.rebuild(&p.objects);
                    }
                    self.mark_dirty(notebook_id);
                    self.set_toast_info(lang.tr("Halaman diputar 180°", "Page rotated 180°"));
                    self.show_more_menu_popup = false;
                }

                if menu_row(
                    ui,
                    Icon::Outline,
                    lang.tr("Tambah ke Daftar Isi...", "Add Page to Outline..."),
                    palette.text_primary,
                    palette.text_secondary,
                ) {
                    self.new_outline_title = format!(
                        "{} {}",
                        lang.tr("Halaman", "Page"),
                        self.current_page_index + 1
                    );
                    self.show_add_outline_modal = true;
                    self.show_more_menu_popup = false;
                }

                if menu_row(
                    ui,
                    Icon::Sliders,
                    lang.tr(
                        "Ubah Templat & Ukuran Kertas...",
                        "Change Template & Paper Size...",
                    ),
                    palette.text_primary,
                    palette.text_secondary,
                ) {
                    self.show_more_menu_popup = false;
                    self.open_page_resize_modal(nb_idx, self.current_page_index);
                }

                if menu_row(
                    ui,
                    Icon::FileText,
                    lang.tr(
                        "Simpan sebagai Templat Kustom...",
                        "Save Page as Custom Template...",
                    ),
                    palette.text_primary,
                    palette.text_secondary,
                ) {
                    self.show_more_menu_popup = false;
                    self.show_save_template_modal = true;
                    self.new_template_name = format!("Template {}", self.current_page_index + 1);
                }

                ui.menu_button(
                    RichText::new(lang.tr("Sisipkan Diagram Awal", "Insert Starter Diagram"))
                        .size(TYPE_SECONDARY)
                        .color(palette.text_primary),
                    |ui| {
                        for kind in crate::geometry::DiagramStarterKind::ALL {
                            if ui
                                .button(kind.title_tr(lang))
                                .on_hover_text(kind.description_tr(lang))
                                .clicked()
                            {
                                ui.close_menu();
                                let cur_p =
                                    &self.library.notebooks[nb_idx].pages[self.current_page_index];
                                let new_objs = crate::geometry::generate_diagram_starter(
                                    kind,
                                    cur_p.width,
                                    cur_p.height,
                                );
                                let added_count = new_objs.len();
                                self.canvas_state.push_undo(&cur_p.id, &cur_p.objects);
                                let new_ids = new_objs.iter().map(|o| o.id().to_string()).collect();
                                self.library.notebooks[nb_idx].pages[self.current_page_index]
                                    .objects
                                    .extend(new_objs);
                                self.canvas_state.selected_ids = new_ids;
                                self.canvas_state.current_tool = ActiveTool::Lasso;
                                self.canvas_state.mesh_cache.clear();
                                self.canvas_state.spatial_grid.rebuild(
                                    &self.library.notebooks[nb_idx].pages[self.current_page_index]
                                        .objects,
                                );
                                self.mark_dirty(notebook_id);
                                self.set_toast_success(format!(
                                    "{} {} ({} {})",
                                    lang.tr("Templat disisipkan:", "Inserted template:"),
                                    kind.title_tr(lang),
                                    added_count,
                                    lang.tr("objek", "objects")
                                ));
                                self.show_more_menu_popup = false;
                            }
                        }
                    },
                );

                // Go to Page row
                ui.horizontal(|ui| {
                    ui.set_height(ROW_COMPACT);
                    ui.label(
                        RichText::new(lang.tr("Lompat ke Halaman", "Go to Page"))
                            .size(TYPE_SECONDARY)
                            .color(palette.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = SPACE_XS;
                        if self.current_page_index + 1 < page_count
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
                            let next_idx = self.current_page_index + 1;
                            self.navigate_to_page(nb_idx, next_idx);
                        }
                        ui.label(
                            theme::ui_mono(
                                format!("{}/{}", self.current_page_index + 1, page_count),
                                TYPE_META,
                            )
                            .color(palette.text_muted),
                        );
                        if self.current_page_index > 0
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
                            let prev_idx = self.current_page_index - 1;
                            self.navigate_to_page(nb_idx, prev_idx);
                        }
                    });
                });

                ui.separator();

                // --- Section 2: Clear or Delete Page ---
                ui.label(
                    theme::ui_medium(
                        ctx,
                        lang.tr("Bersihkan atau Hapus Halaman", "Clear or Delete Page"),
                        TYPE_META,
                    )
                    .color(palette.text_muted),
                );
                if menu_row(
                    ui,
                    Icon::ClearPage,
                    lang.tr("Kosongkan Halaman Ini", "Clear Current Page"),
                    palette.danger,
                    palette.danger,
                ) {
                    if !self.library.notebooks[nb_idx].pages[self.current_page_index]
                        .objects
                        .is_empty()
                    {
                        self.push_doc_undo(nb_idx);
                        self.library.notebooks[nb_idx].pages[self.current_page_index]
                            .objects
                            .clear();
                        self.mark_dirty(notebook_id);
                    }
                    self.show_more_menu_popup = false;
                }

                if page_count > 1
                    && menu_row(
                        ui,
                        Icon::Trash,
                        lang.tr("Hapus Halaman Ini", "Delete Current Page"),
                        palette.danger,
                        palette.danger,
                    )
                {
                    self.push_doc_undo(nb_idx);
                    if let Ok(new_idx) =
                        self.library.notebooks[nb_idx].delete_page(self.current_page_index)
                    {
                        self.navigate_to_page(nb_idx, new_idx);
                        self.mark_dirty(notebook_id);
                    }
                    self.show_more_menu_popup = false;
                }

                ui.separator();

                // --- Section 3: Advanced Features ---
                ui.label(
                    theme::ui_medium(
                        ctx,
                        lang.tr("Fitur Lanjutan", "Advanced Features"),
                        TYPE_META,
                    )
                    .color(palette.text_muted),
                );
                if menu_row(
                    ui,
                    Icon::ScanText,
                    lang.tr("OCR Tulisan Tangan...", "Handwriting OCR..."),
                    palette.text_primary,
                    palette.text_secondary,
                ) {
                    let p = &mut self.library.notebooks[nb_idx].pages[self.current_page_index];
                    let extracted = crate::geometry::recognize_handwriting_from_strokes(&p.objects);
                    if !extracted.is_empty() {
                        p.ocr_text = extracted;
                        self.mark_dirty(notebook_id);
                    }
                    self.show_ocr_modal = true;
                    self.show_more_menu_popup = false;
                }

                ui.horizontal(|ui| {
                    ui.set_height(ROW_COMPACT);
                    ui.label(
                        RichText::new("Palm Rejection")
                            .size(TYPE_SECONDARY)
                            .color(palette.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.checkbox(&mut self.settings.palm_rejection, "").changed() {
                            self.canvas_state.palm_rejection_enabled = self.settings.palm_rejection;
                            self.persist_settings();
                        }
                    });
                });

                ui.horizontal(|ui| {
                    ui.set_height(ROW_COMPACT);
                    ui.label(
                        RichText::new("Zoom Window")
                            .size(TYPE_SECONDARY)
                            .color(palette.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.checkbox(&mut self.canvas_state.show_zoom_window, "");
                    });
                });

                ui.horizontal(|ui| {
                    ui.set_height(ROW_COMPACT);
                    ui.label(
                        RichText::new(lang.tr("Bilah Alat Mengambang", "Floating Tool Bar"))
                            .size(TYPE_SECONDARY)
                            .color(palette.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .checkbox(&mut self.settings.floating_tool_bar_visible, "")
                            .changed()
                        {
                            if !self.settings.floating_tool_bar_visible {
                                self.floating_tool_bar_last_rect = None;
                            }
                            self.persist_settings();
                        }
                    });
                });

                ui.separator();

                // --- Section 4: Settings ---
                ui.label(
                    theme::ui_medium(ctx, lang.tr("Pengaturan", "Settings"), TYPE_META)
                        .color(palette.text_muted),
                );

                ui.horizontal(|ui| {
                    ui.set_height(ROW_COMPACT);
                    ui.label(
                        RichText::new(lang.tr("Mode Halaman", "Page Mode"))
                            .size(TYPE_SECONDARY)
                            .color(palette.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = SPACE_XS;
                        if ui
                            .selectable_label(
                                self.view_mode == ViewMode::SinglePage,
                                lang.tr("1 Hal", "Single"),
                            )
                            .clicked()
                        {
                            self.set_view_mode(nb_idx, ViewMode::SinglePage);
                        }
                        if ui
                            .selectable_label(
                                self.view_mode == ViewMode::ContinuousVertical,
                                lang.tr("Gulir", "Scroll"),
                            )
                            .clicked()
                        {
                            self.set_view_mode(nb_idx, ViewMode::ContinuousVertical);
                        }
                    });
                });

                ui.horizontal(|ui| {
                    ui.set_height(ROW_COMPACT);
                    ui.label(
                        RichText::new(lang.tr("Zoom Kanvas", "Canvas Zoom"))
                            .size(TYPE_SECONDARY)
                            .color(palette.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = SPACE_XS;
                        if icons::icon_button(
                            ui,
                            &palette,
                            Icon::Plus,
                            false,
                            Vec2::splat(26.0),
                            13.0,
                        )
                        .clicked()
                        {
                            let z = (self.canvas_state.zoom + 0.1)
                                .min(crate::canvas::CanvasState::MAX_ZOOM);
                            self.apply_zoom_anchored(nb_idx, z, None);
                        }
                        let zoom_btn = Button::new(
                            theme::ui_mono(
                                format!("{}%", (self.canvas_state.zoom * 100.0).round() as i32),
                                TYPE_META,
                            )
                            .color(palette.btn_neutral_text),
                        )
                        .fill(palette.btn_neutral_bg)
                        .stroke(Stroke::NONE)
                        .corner_radius(RADIUS_SM)
                        .min_size(Vec2::new(48.0, 26.0));
                        if ui
                            .add(zoom_btn)
                            .on_hover_text(self.action_hover_text(
                                crate::model::ShortcutAction::ResetZoom,
                                "Klik untuk reset zoom ke 100%",
                                "Click to reset zoom to 100%",
                            ))
                            .clicked()
                        {
                            self.apply_zoom_anchored(nb_idx, 1.0, None);
                            self.canvas_pan_offset = Vec2::ZERO;
                        }
                        if icons::icon_button(
                            ui,
                            &palette,
                            Icon::Minus,
                            false,
                            Vec2::splat(26.0),
                            13.0,
                        )
                        .clicked()
                        {
                            let z = (self.canvas_state.zoom - 0.1)
                                .max(crate::canvas::CanvasState::MIN_ZOOM);
                            self.apply_zoom_anchored(nb_idx, z, None);
                        }
                    });
                });

                ui.horizontal(|ui| {
                    ui.set_height(ROW_COMPACT);
                    ui.label(
                        RichText::new(lang.tr("Tema", "Theme"))
                            .size(TYPE_SECONDARY)
                            .color(palette.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let theme_icon = match self.settings.theme_mode {
                            crate::model::ThemeMode::Dark => Icon::Moon,
                            crate::model::ThemeMode::Light => Icon::Sun,
                            crate::model::ThemeMode::System => Icon::Monitor,
                        };
                        if icons::icon_text_button(
                            ui,
                            &palette,
                            theme_icon,
                            self.settings.theme_mode.label_tr(lang),
                            false,
                            88.0,
                        )
                        .clicked()
                        {
                            self.settings.theme_mode = self.settings.theme_mode.next();
                            self.persist_settings();
                        }
                    });
                });

                ui.horizontal(|ui| {
                    ui.set_height(ROW_COMPACT);
                    ui.label(
                        RichText::new(lang.tr("Aksen Navbar", "Navbar Accent"))
                            .size(TYPE_SECONDARY)
                            .color(palette.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = SPACE_XS;
                        if ui
                            .checkbox(&mut self.settings.editor_navbar_accent_enabled, "")
                            .on_hover_text(lang.tr(
                                "Aktifkan atau matikan warna aksen khusus navbar editor",
                                "Toggle custom editor navbar accent color",
                            ))
                            .changed()
                        {
                            self.persist_settings();
                        }
                        let (sw_rect, sw_resp) =
                            ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::click());
                        let sw_fill = if self.settings.editor_navbar_accent_enabled {
                            self.settings.editor_navbar_accent_color.to_color32()
                        } else {
                            palette.btn_neutral_bg
                        };
                        let sw_border = if sw_resp.hovered() {
                            Stroke::new(1.5_f32, palette.border_accent)
                        } else {
                            Stroke::new(1.0_f32, palette.border_strong)
                        };
                        ui.painter().rect(
                            sw_rect,
                            RADIUS_SM,
                            sw_fill,
                            sw_border,
                            StrokeKind::Inside,
                        );
                        if sw_resp
                            .on_hover_text(lang.tr(
                                "Atur warna aksen navbar editor",
                                "Customize editor navbar accent color",
                            ))
                            .clicked()
                        {
                            self.show_more_menu_popup = false;
                            self.shortcut_modal_tab = ShortcutModalTab::Appearance;
                            self.show_shortcut_modal = true;
                        }
                    });
                });

                ui.horizontal(|ui| {
                    ui.set_height(ROW_COMPACT);
                    ui.label(
                        RichText::new(lang.tr("Bahasa", "Language"))
                            .size(TYPE_SECONDARY)
                            .color(palette.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icons::icon_text_button(
                            ui,
                            &palette,
                            Icon::Globe,
                            lang.badge(),
                            false,
                            68.0,
                        )
                        .clicked()
                        {
                            self.settings.language = self.settings.language.toggle();
                            self.persist_settings();
                        }
                    });
                });

                if menu_row(
                    ui,
                    Icon::Keyboard,
                    lang.tr(
                        "Pintasan Keyboard & Pengaturan (F1)",
                        "Keyboard Shortcuts & Settings (F1)",
                    ),
                    palette.text_primary,
                    palette.text_secondary,
                ) {
                    self.show_more_menu_popup = false;
                    self.show_shortcut_modal = true;
                }
            });
        }
    }
}
