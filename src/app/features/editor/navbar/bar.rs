use crate::app::state::RustNotesApp;
use crate::app::types::ViewMode;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{
    self, RADIUS_LG, RADIUS_MD, ROW_COMPACT, SPACE_LG, SPACE_MD, SPACE_SM, SPACE_XS, TYPE_META,
    TYPE_SECONDARY, UiPalette,
};
use crate::storage::{
    app_storage_dir, export_notebook_to_pdf, export_page_to_png, export_page_to_svg_file,
};
use eframe::egui::{
    self, Align, Button, Color32, FontId, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

impl RustNotesApp {
    pub(crate) fn render_editor_navbar_bar(&mut self, ctx: &egui::Context, nb_idx: usize) -> bool {
        let Some(nb) = self.library.notebooks.get(nb_idx) else {
            return false;
        };
        if nb.pages.is_empty() {
            return false;
        }
        if self.current_page_index >= nb.pages.len() {
            self.current_page_index = nb.pages.len() - 1;
        }
        let notebook_id = nb.id.clone();
        let lang = self.settings.language;
        let base_palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        let palette = UiPalette::for_editor_navbar(
            &base_palette,
            self.settings.editor_navbar_accent_enabled,
            self.settings.editor_navbar_accent_color.to_color32(),
        );

        let mut return_to_library = false;
        let tools_width = (13.0_f32 * 30.0) + (13.0_f32 * SPACE_XS) + 84.0;

        let screen_rect = ctx.screen_rect();
        let area_pos = Pos2::new(screen_rect.left() + SPACE_MD, screen_rect.top() + SPACE_SM);
        let area_w = (screen_rect.width() - SPACE_MD * 2.0).max(320.0);

        let area_resp = egui::Area::new(egui::Id::new("editor_navbar"))
            .fixed_pos(area_pos)
            .order(egui::Order::Middle)
            .show(ctx, |ui| {
                ui.set_width(area_w);
                let floating_frame = egui::Frame::NONE
                    .fill(palette.bg_elevated)
                    .stroke(Stroke::NONE)
                    .corner_radius(RADIUS_LG)
                    .shadow(base_palette.floating_shadow_scaled(palette.bg_elevated))
                    .inner_margin(egui::Margin::symmetric(SPACE_MD as i8, SPACE_XS as i8));

                floating_frame.show(ui, |ui| {
                    let total_w = ui.available_width();
                    let is_wide = total_w >= 1140.0;

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = SPACE_XS;

                        // --- 1. LEFT GROUP: Back, Document Title, Sidebar, Search, Zoom Window, Floating Bar, Bookmark ---
                        if icons::icon_button(
                            ui,
                            &palette,
                            Icon::ArrowLeft,
                            false,
                            Vec2::splat(ROW_COMPACT),
                            15.0,
                        )
                        .on_hover_text(lang.tr("Kembali ke Perpustakaan", "Back to Library"))
                        .clicked()
                        {
                            return_to_library = true;
                        }

                        // Document Title Pill + ChevronDown
                        let raw_title = &self.library.notebooks[nb_idx].title;
                        let max_chars = if total_w < 1220.0 { 14 } else { 22 };
                        let display_title = if raw_title.chars().count() > max_chars {
                            format!(
                                "{}…",
                                raw_title.chars().take(max_chars - 1).collect::<String>()
                            )
                        } else {
                            raw_title.clone()
                        };
                        let title_font = FontId::new(TYPE_SECONDARY, theme::ui_medium_family(ctx));
                        let title_galley = ui.painter().layout_no_wrap(
                            display_title.clone(),
                            title_font.clone(),
                            palette.text_primary,
                        );
                        let title_w = (title_galley.size().x + 34.0).clamp(96.0, 210.0);
                        let (title_rect, title_resp) =
                            ui.allocate_exact_size(Vec2::new(title_w, ROW_COMPACT), Sense::click());
                        if ui.is_rect_visible(title_rect) {
                            let active = self.show_doc_title_popup;
                            let hovered = title_resp.hovered();
                            let fill = if active {
                                palette.accent_soft_bg
                            } else if hovered {
                                palette.btn_neutral_hover
                            } else if palette.is_low_alpha_surface() {
                                palette.btn_neutral_bg
                            } else {
                                Color32::TRANSPARENT
                            };
                            let stroke = Stroke::NONE;
                            let fg = if active {
                                palette.accent_text
                            } else {
                                palette.text_primary
                            };
                            ui.painter().rect(
                                title_rect,
                                RADIUS_MD,
                                fill,
                                stroke,
                                StrokeKind::Inside,
                            );
                            ui.painter().text(
                                Pos2::new(title_rect.left() + 10.0, title_rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                &display_title,
                                title_font,
                                fg,
                            );
                            icons::paint_icon(
                                ui.painter(),
                                Pos2::new(title_rect.right() - 12.0, title_rect.center().y),
                                12.0,
                                palette.text_muted,
                                Icon::ChevronDown,
                            );
                        }
                        if title_resp
                            .on_hover_text(lang.tr(
                                "Klik untuk ubah judul dan info dokumen",
                                "Click to rename and view document info",
                            ))
                            .clicked()
                        {
                            self.show_doc_title_popup = !self.show_doc_title_popup;
                            self.show_tool_popup = false;
                            self.show_more_menu_popup = false;
                        }

                        if icons::icon_button(
                            ui,
                            &palette,
                            Icon::Sidebar,
                            self.show_thumbnail_sidebar,
                            Vec2::splat(ROW_COMPACT),
                            15.0,
                        )
                        .on_hover_text(self.action_hover_text(
                            crate::model::ShortcutAction::ToggleSidebar,
                            "Panel Halaman, Penanda & Daftar Isi",
                            "Pages, Bookmarks & Outline Sidebar",
                        ))
                        .clicked()
                        {
                            self.show_thumbnail_sidebar = !self.show_thumbnail_sidebar;
                        }

                        if icons::icon_button(
                            ui,
                            &palette,
                            Icon::Search,
                            self.show_in_doc_search,
                            Vec2::splat(ROW_COMPACT),
                            15.0,
                        )
                        .on_hover_text(self.action_hover_text(
                            crate::model::ShortcutAction::Search,
                            "Cari di Dokumen",
                            "Find in Document",
                        ))
                        .clicked()
                        {
                            self.show_in_doc_search = !self.show_in_doc_search;
                            self.doc_search_current_match = 0;
                        }

                        if icons::icon_button(
                            ui,
                            &palette,
                            Icon::ZoomIn,
                            self.canvas_state.show_zoom_window,
                            Vec2::splat(ROW_COMPACT),
                            15.0,
                        )
                        .on_hover_text(self.action_hover_text(
                            crate::model::ShortcutAction::ToggleZoomWindow,
                            "Jendela Pembesar Tulis",
                            "Zoom Window for Detailed Writing",
                        ))
                        .clicked()
                        {
                            self.canvas_state.show_zoom_window =
                                !self.canvas_state.show_zoom_window;
                        }

                        if icons::icon_button(
                            ui,
                            &palette,
                            Icon::PanelDock,
                            self.settings.floating_tool_bar_visible,
                            Vec2::splat(ROW_COMPACT),
                            15.0,
                        )
                        .on_hover_text(lang.tr(
                            "Tampilkan atau sembunyikan bilah alat mengambang",
                            "Toggle Floating Quick Tool Bar",
                        ))
                        .clicked()
                        {
                            self.settings.floating_tool_bar_visible =
                                !self.settings.floating_tool_bar_visible;
                            if !self.settings.floating_tool_bar_visible {
                                self.floating_tool_bar_last_rect = None;
                            }
                            self.persist_settings();
                        }

                        // Bookmark Ribbon Button (RustNotes signature ochre ribbon when active)
                        let is_bm = self.library.notebooks[nb_idx].pages[self.current_page_index]
                            .bookmarked;
                        let (bm_rect, bm_resp) =
                            ui.allocate_exact_size(Vec2::splat(ROW_COMPACT), Sense::click());
                        if ui.is_rect_visible(bm_rect) {
                            let hovered = bm_resp.hovered();
                            let fill = if is_bm {
                                palette.ribbon_soft_bg
                            } else if hovered {
                                palette.btn_neutral_hover
                            } else {
                                palette.btn_neutral_bg
                            };
                            let stroke = Stroke::NONE;
                            let fg = if is_bm {
                                palette.ribbon
                            } else if hovered {
                                palette.text_primary
                            } else {
                                palette.text_secondary
                            };
                            ui.painter()
                                .rect(bm_rect, RADIUS_MD, fill, stroke, StrokeKind::Inside);
                            icons::paint_icon(
                                ui.painter(),
                                bm_rect.center(),
                                15.0,
                                fg,
                                if is_bm {
                                    Icon::BookmarkRibbonFilled
                                } else {
                                    Icon::BookmarkRibbon
                                },
                            );
                        }
                        if bm_resp
                            .on_hover_text(lang.tr(
                                "Tandai halaman ini dengan pita penanda",
                                "Bookmark current page",
                            ))
                            .clicked()
                        {
                            self.library.notebooks[nb_idx].pages[self.current_page_index]
                                .bookmarked = !is_bm;
                            self.mark_dirty(&notebook_id);
                        }

                        if !palette.is_low_alpha_surface() {
                            let div_top = ui.cursor().top() + 5.0;
                            let div_bot = ui.cursor().bottom().max(div_top + 22.0) - 5.0;
                            let div_left_x = ui.cursor().min.x + 3.0;
                            ui.painter().line_segment(
                                [
                                    Pos2::new(div_left_x, div_top),
                                    Pos2::new(div_left_x, div_bot),
                                ],
                                Stroke::new(1.0_f32, palette.border_subtle),
                            );
                        }
                        ui.add_space(SPACE_SM);
                        let left_end_x = ui.cursor().min.x;

                        // --- 3. FAR RIGHT GROUP: More Menu, Export, Add Page, Paper Size, View Mode ---
                        let mut right_start_x = ui.max_rect().right();
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;

                            // More Menu / Settings Button
                            if icons::icon_button(
                                ui,
                                &palette,
                                Icon::Settings,
                                self.show_more_menu_popup,
                                Vec2::splat(ROW_COMPACT),
                                15.0,
                            )
                            .on_hover_text(
                                lang.tr("Pengaturan dan opsi halaman", "Settings and page options"),
                            )
                            .clicked()
                            {
                                self.show_more_menu_popup = !self.show_more_menu_popup;
                                self.show_tool_popup = false;
                                self.show_doc_title_popup = false;
                            }

                            // Export Menu Button (Popup)
                            let export_popup_id = ui.make_persistent_id("editor_export_popup");
                            let export_open = ui.memory(|m| m.is_popup_open(export_popup_id));
                            let export_resp = icons::icon_button(
                                ui,
                                &palette,
                                Icon::Upload,
                                export_open,
                                Vec2::splat(ROW_COMPACT),
                                15.0,
                            )
                            .on_hover_text(
                                lang.tr("Ekspor buku atau halaman", "Export notebook or page"),
                            );
                            if export_resp.clicked() {
                                ui.memory_mut(|m| m.toggle_popup(export_popup_id));
                            }
                            egui::popup_below_widget(
                                ui,
                                export_popup_id,
                                &export_resp,
                                egui::PopupCloseBehavior::CloseOnClick,
                                |ui| {
                                    ui.set_min_width(210.0);
                                    ui.spacing_mut().item_spacing.y = SPACE_XS;
                                    if icons::icon_text_button(
                                        ui,
                                        &base_palette,
                                        Icon::FileText,
                                        lang.tr("Ekspor Buku ke PDF", "Export Notebook to PDF"),
                                        false,
                                        200.0,
                                    )
                                    .clicked()
                                    {
                                        ui.close_menu();
                                        let nb = &self.library.notebooks[nb_idx];
                                        let default_name = format!(
                                            "{}.pdf",
                                            nb.title.replace(
                                                ['/', '\\', ':', '*', '?', '"', '<', '>', '|'],
                                                "_"
                                            )
                                        );
                                        if let Some(path) = rfd::FileDialog::new()
                                            .set_file_name(&default_name)
                                            .add_filter("PDF Document", &["pdf"])
                                            .save_file()
                                        {
                                            let storage_dir = app_storage_dir();
                                            match export_notebook_to_pdf(&storage_dir, nb, &path) {
                                                Ok(()) => {
                                                    self.set_toast_success(lang.tr(
                                                        "Dokumen PDF berhasil diekspor",
                                                        "PDF document exported",
                                                    ));
                                                }
                                                Err(e) => {
                                                    self.set_toast_error(format!(
                                                        "{}: {e}",
                                                        lang.tr(
                                                            "Gagal mengekspor PDF",
                                                            "Failed to export PDF",
                                                        )
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                    if icons::icon_text_button(
                                        ui,
                                        &base_palette,
                                        Icon::Image,
                                        lang.tr("Ekspor Halaman ke PNG", "Export Page to PNG"),
                                        false,
                                        200.0,
                                    )
                                    .clicked()
                                    {
                                        ui.close_menu();
                                        let page = &self.library.notebooks[nb_idx].pages
                                            [self.current_page_index];
                                        let default_name =
                                            format!("page_{}.png", self.current_page_index + 1);
                                        if let Some(path) = rfd::FileDialog::new()
                                            .set_file_name(&default_name)
                                            .add_filter("PNG Image", &["png"])
                                            .save_file()
                                        {
                                            let storage_dir = app_storage_dir();
                                            match export_page_to_png(
                                                &storage_dir,
                                                &notebook_id,
                                                page,
                                                &path,
                                            ) {
                                                Ok(()) => {
                                                    self.set_toast_success(lang.tr(
                                                        "Halaman berhasil diekspor ke PNG",
                                                        "Page exported to PNG",
                                                    ));
                                                }
                                                Err(e) => {
                                                    self.set_toast_error(format!(
                                                        "{}: {e}",
                                                        lang.tr(
                                                            "Gagal mengekspor PNG",
                                                            "Failed to export PNG",
                                                        )
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                    if icons::icon_text_button(
                                        ui,
                                        &base_palette,
                                        Icon::Shapes,
                                        lang.tr(
                                            "Ekspor Halaman ke SVG (Vektor)",
                                            "Export Page to SVG (Vector)",
                                        ),
                                        false,
                                        200.0,
                                    )
                                    .clicked()
                                    {
                                        ui.close_menu();
                                        let page = &self.library.notebooks[nb_idx].pages
                                            [self.current_page_index];
                                        let default_name =
                                            format!("page_{}.svg", self.current_page_index + 1);
                                        if let Some(path) = rfd::FileDialog::new()
                                            .set_file_name(&default_name)
                                            .add_filter("SVG Vector Graphic", &["svg"])
                                            .save_file()
                                        {
                                            match export_page_to_svg_file(&path, page) {
                                                Ok(()) => {
                                                    self.set_toast_success(lang.tr(
                                                        "Halaman berhasil diekspor ke SVG",
                                                        "Page exported to SVG",
                                                    ));
                                                }
                                                Err(e) => {
                                                    self.set_toast_error(format!(
                                                        "{}: {e}",
                                                        lang.tr(
                                                            "Gagal mengekspor SVG",
                                                            "Failed to export SVG",
                                                        )
                                                    ));
                                                }
                                            }
                                        }
                                    }
                                },
                            );

                            // Add Page
                            if icons::icon_button(
                                ui,
                                &palette,
                                Icon::FilePlus,
                                false,
                                Vec2::splat(ROW_COMPACT),
                                15.0,
                            )
                            .on_hover_text(lang.tr("Tambah halaman baru", "Add new page"))
                            .clicked()
                            {
                                self.open_add_page_modal(nb_idx);
                            }

                            // Paper Size Quick Badge (monospace) -> Per-Page / Custom Paper Size Modal
                            let (cur_pw, cur_ph) = {
                                let p =
                                    &self.library.notebooks[nb_idx].pages[self.current_page_index];
                                (p.width, p.height)
                            };
                            let size_btn = Button::new(
                                theme::ui_mono(format!("{cur_pw:.0}×{cur_ph:.0}"), TYPE_META)
                                    .color(palette.btn_neutral_text),
                            )
                            .fill(palette.btn_neutral_bg)
                            .stroke(Stroke::NONE)
                            .corner_radius(RADIUS_MD)
                            .min_size(Vec2::new(72.0, ROW_COMPACT));
                            if ui
                                .add(size_btn)
                                .on_hover_text(lang.tr(
                                    "Atur ukuran kertas dan templat halaman",
                                    "Configure page size and template",
                                ))
                                .clicked()
                            {
                                self.open_page_resize_modal(nb_idx, self.current_page_index);
                            }

                            // Scrollable vs Single Page Toggle
                            let (vm_icon, view_label, vm_active) = match self.view_mode {
                                ViewMode::ContinuousVertical => {
                                    (Icon::ScrollVertical, lang.tr("Scroll", "Scroll"), true)
                                }
                                ViewMode::SinglePage => {
                                    (Icon::SinglePage, lang.tr("1 Hal", "1 Page"), false)
                                }
                            };
                            if icons::icon_text_button(
                                ui, &palette, vm_icon, view_label, vm_active, 78.0,
                            )
                            .on_hover_text(lang.tr(
                                "Alihkan mode gulir halaman bersambung atau halaman tunggal",
                                "Toggle continuous scroll or single page mode",
                            ))
                            .clicked()
                            {
                                let next_mode = match self.view_mode {
                                    ViewMode::SinglePage => ViewMode::ContinuousVertical,
                                    ViewMode::ContinuousVertical => ViewMode::SinglePage,
                                };
                                self.set_view_mode(nb_idx, next_mode);
                            }

                            right_start_x = ui.cursor().max.x;

                            // --- 2. CENTER GROUP (pada layar lebar): Tools ditaruh tepat di tengah navbar ---
                            if is_wide {
                                let ideal_left = (total_w - tools_width) * 0.5;
                                let clamped_left = ideal_left.max(left_end_x + SPACE_SM).min(
                                    (right_start_x - tools_width - SPACE_SM)
                                        .max(left_end_x + SPACE_SM),
                                );
                                let center_rect = Rect::from_min_size(
                                    Pos2::new(clamped_left, ui.max_rect().top()),
                                    Vec2::new(tools_width, ROW_COMPACT),
                                );
                                let mut center_ui = ui.new_child(
                                    egui::UiBuilder::new()
                                        .max_rect(center_rect)
                                        .layout(Layout::left_to_right(Align::Center)),
                                );
                                center_ui.spacing_mut().item_spacing.x = SPACE_XS;
                                self.render_editor_tools_strip(&mut center_ui, nb_idx, &palette);
                            }
                        });
                    });

                    // Pada jendela sempit (< 1140px), baris kedua merender Tools tepat di tengah
                    if !is_wide {
                        ui.add_space(SPACE_XS);
                        ui.vertical_centered(|ui| {
                            let clamped_w = tools_width.min(total_w - SPACE_LG);
                            let start_x = ((total_w - clamped_w) * 0.5).max(SPACE_SM);
                            ui.horizontal_wrapped(|ui| {
                                ui.add_space(start_x);
                                ui.spacing_mut().item_spacing.x = SPACE_XS;
                                self.render_editor_tools_strip(ui, nb_idx, &palette);
                            });
                        });
                    }
                });
            });
        self.editor_navbar_height = area_resp.response.rect.height() + SPACE_SM * 2.0;

        if return_to_library {
            let nb_id = notebook_id.clone();
            self.force_save_notebook(&nb_id);
            self.active_notebook_id = None;
            self.unload_notebook(&nb_id);
            self.canvas_state.release_editor_caches();
            if ctx.fonts(|f| f.font_image_size()[1]) >= 512 {
                ctx.set_fonts(crate::model::build_app_font_definitions());
            }
            return false;
        }

        true
    }
}
