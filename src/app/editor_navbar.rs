use super::icons::{self, Icon};
use super::state::RustNotesApp;
use super::theme::{
    self, RADIUS_LG, RADIUS_MD, RADIUS_SM, ROW_COMPACT, SPACE_LG, SPACE_MD, SPACE_SM, SPACE_XS,
    TYPE_META, TYPE_SECONDARY, UiPalette,
};
use super::types::{ShortcutModalTab, ViewMode};
use crate::canvas::{
    ActiveTool, EraserMode, hsv_to_rgb, rainbow_laser_color, tessellate_laser_neon_beam,
};
use crate::model::{LaserColorMode, ShapeKind};
use crate::storage::{
    app_storage_dir, export_notebook_to_pdf, export_page_to_png, export_page_to_svg_file,
};
use eframe::egui::{
    self, Align, Button, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, StrokeKind,
    Vec2,
};

/// Menggambar ikon lingkaran pelangi (12 segmen spektrum HSV) untuk tombol/indikator mode Rainbow.
pub(super) fn paint_rainbow_circle(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    stroke: Stroke,
) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, Color32::WHITE);
    const SEGMENTS: usize = 12;
    for i in 0..=SEGMENTS {
        let frac = i as f32 / SEGMENTS as f32;
        let angle = frac * std::f32::consts::TAU;
        let (r, g, b) = hsv_to_rgb(frac * 360.0, 0.95, 1.0);
        let pos = center + Vec2::new(angle.cos(), angle.sin()) * radius;
        mesh.colored_vertex(pos, Color32::from_rgb(r, g, b));
    }
    for i in 0..SEGMENTS as u32 {
        mesh.add_triangle(0, 1 + i, 2 + i);
    }
    painter.add(mesh);
    painter.circle_stroke(center, radius, stroke);
}

impl RustNotesApp {
    /// Render navbar editor beserta pop-up bawaannya (digunakan terpadu maupun oleh test).
    /// Mengembalikan `false` jika pengguna memilih kembali ke perpustakaan.
    pub fn render_editor_navbar(&mut self, ctx: &egui::Context, nb_idx: usize) -> bool {
        if !self.render_editor_navbar_bar(ctx, nb_idx) {
            return false;
        }
        self.render_navbar_popups(ctx, nb_idx);
        true
    }

    /// Render bilah atas editor (`TopBottomPanel::top`) tanpa merender pop-up overlay agar z-order
    /// pop-up dan Floating Quick Tool Bar tetap tertata bersih setelah `CentralPanel`.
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

        egui::TopBottomPanel::top("editor_navbar")
            .frame(
                egui::Frame::NONE
                    .fill(base_palette.bg_canvas_desk)
                    .inner_margin(egui::Margin::symmetric(SPACE_MD as i8, SPACE_SM as i8)),
            )
            .show(ctx, |ui| {
                let floating_frame = egui::Frame::NONE
                    .fill(palette.bg_elevated)
                    .stroke(Stroke::new(1.0_f32, palette.border_subtle))
                    .corner_radius(RADIUS_LG)
                    .shadow(base_palette.floating_shadow())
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
                            } else {
                                Color32::TRANSPARENT
                            };
                            let stroke = if active {
                                Stroke::new(1.0_f32, palette.border_accent)
                            } else if hovered {
                                Stroke::new(1.0_f32, palette.border_subtle)
                            } else {
                                Stroke::NONE
                            };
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
                            let stroke = if is_bm {
                                Stroke::new(1.0_f32, palette.ribbon)
                            } else if hovered {
                                Stroke::new(1.0_f32, palette.border_strong)
                            } else {
                                Stroke::new(1.0_f32, palette.border_subtle)
                            };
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
                            .stroke(Stroke::new(1.0_f32, palette.border_subtle))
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

        if return_to_library {
            let nb_id = notebook_id.clone();
            self.force_save_notebook(&nb_id);
            self.active_notebook_id = None;
            return false;
        }

        true
    }

    /// Render pop-up navbar (`Info Dokumen`, `Pengaturan Alat & Palet`, `More Menu`) pada lapisan atas
    /// setelah kanvas dan Floating Quick Tool Bar agar tidak pernah tertutup floating bar.
    pub(crate) fn render_navbar_popups(&mut self, ctx: &egui::Context, nb_idx: usize) {
        let Some(nb) = self.library.notebooks.get(nb_idx) else {
            return;
        };
        let notebook_id = nb.id.clone();
        self.render_doc_title_popup(ctx, nb_idx, &notebook_id);
        self.render_tool_popup(ctx, nb_idx, &notebook_id);
        self.render_more_menu_popup(ctx, nb_idx, &notebook_id);
    }

    fn render_doc_title_popup(&mut self, ctx: &egui::Context, nb_idx: usize, notebook_id: &str) {
        let lang = self.settings.language;
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        if self.show_doc_title_popup {
            egui::Window::new(lang.tr("Info & Judul Dokumen", "Document Title & Info"))
                .id(egui::Id::new("goodnotes_doc_title_popup"))
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::LEFT_TOP, [44.0, 56.0])
                .frame(theme::floating_card_frame(&palette))
                .show(ctx, |ui| {
                    ui.set_width(300.0);
                    ui.label(
                        theme::ui_medium(
                            ctx,
                            lang.tr("Judul Catatan", "Notebook Title"),
                            TYPE_META,
                        )
                        .color(palette.text_muted),
                    );
                    ui.add_space(SPACE_XS);
                    if ui
                        .text_edit_singleline(&mut self.library.notebooks[nb_idx].title)
                        .changed()
                    {
                        self.mark_dirty(notebook_id);
                    }
                    ui.add_space(SPACE_SM);
                    let page_cnt = self.library.notebooks[nb_idx].pages.len();
                    let cur_p = &self.library.notebooks[nb_idx].pages[self.current_page_index];
                    ui.label(
                        RichText::new(format!(
                            "{}: {} {} {} ({:.0} × {:.0} pt, {})",
                            lang.tr("Halaman aktif", "Active page"),
                            self.current_page_index + 1,
                            lang.tr("dari", "of"),
                            page_cnt,
                            cur_p.width,
                            cur_p.height,
                            cur_p.template.name_tr(lang)
                        ))
                        .size(TYPE_META)
                        .color(palette.text_secondary),
                    );
                    ui.add_space(SPACE_MD);
                    ui.separator();
                    ui.add_space(SPACE_SM);
                    ui.horizontal(|ui| {
                        if icons::icon_text_button(
                            ui,
                            &palette,
                            Icon::Sliders,
                            lang.tr("Ukuran Kertas...", "Paper Size..."),
                            false,
                            148.0,
                        )
                        .clicked()
                        {
                            self.show_doc_title_popup = false;
                            self.open_page_resize_modal(nb_idx, self.current_page_index);
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if theme::secondary_action_button(
                                ui,
                                &palette,
                                lang.tr("Tutup", "Close"),
                                72.0,
                            )
                            .clicked()
                            {
                                self.show_doc_title_popup = false;
                            }
                        });
                    });
                });
        }
    }

    fn render_tool_popup(&mut self, ctx: &egui::Context, nb_idx: usize, notebook_id: &str) {
        let lang = self.settings.language;
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        if self.show_tool_popup {
            let top_y = if self.settings.floating_tool_bar_visible
                && self.settings.floating_tool_bar_dock == crate::model::FloatingToolBarDock::Top
            {
                104.0
            } else {
                56.0
            };
            egui::Window::new(lang.tr("Pengaturan Alat & Palet", "Tool & Palette Settings"))
                .id(egui::Id::new("goodnotes_tool_popup"))
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_TOP, [0.0, top_y])
                .frame(theme::floating_card_frame(&palette))
                .show(ctx, |ui| {
                    ui.set_width(368.0);
                    ui.spacing_mut().item_spacing.y = SPACE_SM;

                    if self.canvas_state.current_tool == ActiveTool::Laser {
                        self.render_laser_tool_settings(ui, ctx, &palette);
                        ui.separator();
                    }

                    // Ketebalan Goresan (Stroke Width Presets + Slider)
                    ui.label(
                        theme::ui_medium(
                            ctx,
                            lang.tr("Ketebalan Goresan", "Stroke Width"),
                            TYPE_META,
                        )
                        .color(palette.text_secondary),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = SPACE_XS;
                        let mut remove_width_idx = None;
                        let widths = self.settings.pen_widths.clone();
                        for (idx, &w) in widths.iter().enumerate() {
                            let is_sel = (self.canvas_state.stroke_width - w).abs() < 0.1;
                            let btn = Button::new(
                                theme::ui_mono(format!("{w:.1} px"), TYPE_META).color(if is_sel {
                                    palette.accent_text
                                } else {
                                    palette.btn_neutral_text
                                }),
                            )
                            .fill(if is_sel {
                                palette.accent_soft_bg
                            } else {
                                palette.btn_neutral_bg
                            })
                            .stroke(Stroke::new(
                                1.0_f32,
                                if is_sel {
                                    palette.border_accent
                                } else {
                                    palette.border_subtle
                                },
                            ))
                            .corner_radius(RADIUS_MD)
                            .min_size(Vec2::new(56.0, 28.0));
                            let resp = ui.add(btn);
                            if resp.clicked() {
                                self.canvas_state.stroke_width = w;
                            }
                            if resp.secondary_clicked() && self.settings.pen_widths.len() > 1 {
                                remove_width_idx = Some(idx);
                            }
                            resp.on_hover_text(lang.tr(
                                "Klik kiri: pilih ketebalan | Klik kanan: hapus preset",
                                "Left-click: pick width | Right-click: remove preset",
                            ));
                        }
                        if let Some(rem) = remove_width_idx {
                            self.settings.pen_widths.remove(rem);
                            self.persist_settings();
                        }
                        if icons::icon_button(
                            ui,
                            &palette,
                            Icon::Plus,
                            false,
                            Vec2::splat(28.0),
                            13.0,
                        )
                        .on_hover_text(lang.tr(
                            "Tambah preset ketebalan (+2.0 px)",
                            "Add width preset (+2.0 px)",
                        ))
                        .clicked()
                        {
                            let next_w = (self.settings.pen_widths.last().copied().unwrap_or(2.0)
                                + 2.0)
                                .min(24.0);
                            if !self
                                .settings
                                .pen_widths
                                .iter()
                                .any(|&x| (x - next_w).abs() < 0.1)
                            {
                                self.settings.pen_widths.push(next_w);
                                self.persist_settings();
                            }
                        }
                    });
                    ui.add(
                        egui::Slider::new(&mut self.canvas_state.stroke_width, 0.5..=28.0)
                            .text("px"),
                    );

                    ui.separator();

                    // Gaya Garis (Stroke Style: Solid, Dashed, DashDot, Dotted)
                    ui.label(
                        theme::ui_medium(ctx, lang.tr("Gaya Garis", "Stroke Style"), TYPE_META)
                            .color(palette.text_secondary),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = SPACE_XS;
                        for style in crate::model::StrokeStyle::ALL {
                            let is_sel = self.canvas_state.stroke_style == style;
                            let btn = Button::new(
                                RichText::new(style.name_tr(lang)).size(TYPE_META).color(
                                    if is_sel {
                                        palette.accent_text
                                    } else {
                                        palette.btn_neutral_text
                                    },
                                ),
                            )
                            .fill(if is_sel {
                                palette.accent_soft_bg
                            } else {
                                palette.btn_neutral_bg
                            })
                            .stroke(Stroke::new(
                                1.0_f32,
                                if is_sel {
                                    palette.border_accent
                                } else {
                                    palette.border_subtle
                                },
                            ))
                            .corner_radius(RADIUS_MD)
                            .min_size(Vec2::new(68.0, 28.0));
                            if ui.add(btn).clicked() {
                                self.canvas_state.stroke_style = style;
                                if let Some(nb_id) = &self.active_notebook_id
                                    && let Some(nb) =
                                        self.library.notebooks.iter_mut().find(|n| &n.id == nb_id)
                                    && let Some(page) = nb.pages.get_mut(self.current_page_index)
                                {
                                    let mut changed = false;
                                    for obj in &mut page.objects {
                                        if self
                                            .canvas_state
                                            .selected_ids
                                            .contains(&obj.id().to_string())
                                            && let crate::model::DrawObject::Stroke {
                                                style: stroke_st,
                                                ..
                                            } = obj
                                        {
                                            *stroke_st = style;
                                            changed = true;
                                        }
                                    }
                                    if changed {
                                        self.canvas_state.mesh_cache.clear();
                                        self.canvas_state.push_undo(&page.id, &page.objects);
                                    }
                                }
                            }
                        }
                    });

                    ui.separator();

                    // Palet Warna (Color Swatches + Color Picker)
                    ui.label(
                        theme::ui_medium(ctx, lang.tr("Palet Warna", "Color Swatches"), TYPE_META)
                            .color(palette.text_secondary),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = SPACE_XS;
                        let mut remove_swatch_idx = None;
                        let swatches = self.settings.color_swatches.clone();
                        for (idx, c_data) in swatches.iter().enumerate() {
                            let c = c_data.to_color32();
                            let (rect, resp) =
                                ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::click());
                            let stroke = if self.canvas_state.stroke_color == c {
                                Stroke::new(2.0_f32, palette.border_accent)
                            } else {
                                Stroke::new(1.0_f32, palette.border_strong)
                            };
                            ui.painter_at(rect)
                                .rect(rect, 11.0, c, stroke, StrokeKind::Outside);
                            if resp.clicked() {
                                self.canvas_state.stroke_color = c;
                            }
                            if resp.secondary_clicked() && self.settings.color_swatches.len() > 1 {
                                remove_swatch_idx = Some(idx);
                            }
                            resp.on_hover_text(lang.tr(
                                "Klik kiri: pilih warna | Klik kanan: hapus swatch",
                                "Left-click: pick color | Right-click: remove swatch",
                            ));
                        }
                        if let Some(rem) = remove_swatch_idx {
                            self.settings.color_swatches.remove(rem);
                            self.persist_settings();
                        }
                        ui.color_edit_button_srgba(&mut self.canvas_state.stroke_color);
                        if icons::icon_text_button(
                            ui,
                            &palette,
                            Icon::Plus,
                            lang.tr("Simpan", "Save"),
                            false,
                            72.0,
                        )
                        .on_hover_text(lang.tr(
                            "Simpan warna aktif ke palet swatch",
                            "Save active color to swatch palette",
                        ))
                        .clicked()
                        {
                            let new_sw: crate::model::ColorData =
                                self.canvas_state.stroke_color.into();
                            if !self.settings.color_swatches.contains(&new_sw) {
                                self.settings.color_swatches.push(new_sw);
                                self.persist_settings();
                            }
                        }
                    });

                    // Opsi Spesifik Bentuk Geometri (Shapes)
                    if matches!(self.canvas_state.current_tool, ActiveTool::Shape(_)) {
                        ui.separator();
                        ui.label(
                            theme::ui_medium(ctx, lang.tr("Jenis Bentuk", "Shape Type"), TYPE_META)
                                .color(palette.text_secondary),
                        );
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;
                            let scalene_preset = ShapeKind::ScaleneTriangle {
                                u0: 0.22,
                                v0: 0.0,
                                u1: 1.0,
                                v1: 0.72,
                                u2: 0.0,
                                v2: 1.0,
                            };
                            let shapes = [
                                (
                                    ShapeKind::Rectangle,
                                    Icon::ShapeRect,
                                    lang.tr("Persegi", "Rectangle"),
                                ),
                                (
                                    ShapeKind::Parallelogram,
                                    Icon::ShapeParallelogram,
                                    lang.tr("Jajar Genjang", "Parallelogram"),
                                ),
                                (
                                    ShapeKind::Ellipse,
                                    Icon::ShapeEllipse,
                                    lang.tr("Elips", "Ellipse"),
                                ),
                                (ShapeKind::Line, Icon::ShapeLine, lang.tr("Garis", "Line")),
                                (
                                    ShapeKind::Triangle,
                                    Icon::ShapeTriangle,
                                    lang.tr("Sama Kaki", "Isosceles"),
                                ),
                                (
                                    ShapeKind::RightTriangle,
                                    Icon::ShapeRightTriangle,
                                    lang.tr("Siku-Siku", "Right Triangle"),
                                ),
                                (
                                    scalene_preset,
                                    Icon::ShapeTriangle,
                                    lang.tr("Sembarang", "Scalene"),
                                ),
                            ];
                            for (kind, icon, name) in shapes {
                                let is_sel = match (self.canvas_state.current_tool, kind) {
                                    (
                                        ActiveTool::Shape(ShapeKind::ScaleneTriangle { .. }),
                                        ShapeKind::ScaleneTriangle { .. },
                                    ) => true,
                                    (ActiveTool::Shape(cur), k) => cur == k,
                                    _ => false,
                                };
                                if icons::icon_text_button(ui, &palette, icon, name, is_sel, 96.0)
                                    .clicked()
                                {
                                    self.canvas_state.current_tool = ActiveTool::Shape(kind);
                                }
                            }
                        });

                        ui.add_space(SPACE_XS);
                        ui.label(
                            theme::ui_medium(
                                ctx,
                                lang.tr("Templat Diagram Awal", "Starter Diagram Templates"),
                                TYPE_META,
                            )
                            .color(palette.text_secondary),
                        );
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;
                            for kind in crate::geometry::DiagramStarterKind::ALL {
                                let btn = Button::new(
                                    RichText::new(kind.title_tr(lang))
                                        .size(TYPE_META)
                                        .color(palette.btn_neutral_text),
                                )
                                .fill(palette.btn_neutral_bg)
                                .stroke(Stroke::new(1.0_f32, palette.border_subtle))
                                .corner_radius(RADIUS_MD)
                                .min_size(Vec2::new(100.0, 28.0));
                                if ui
                                    .add(btn)
                                    .on_hover_text(kind.description_tr(lang))
                                    .clicked()
                                {
                                    let cur_p = &self.library.notebooks[nb_idx].pages
                                        [self.current_page_index];
                                    let new_objs = crate::geometry::generate_diagram_starter(
                                        kind,
                                        cur_p.width,
                                        cur_p.height,
                                    );
                                    let added_count = new_objs.len();
                                    self.canvas_state.push_undo(&cur_p.id, &cur_p.objects);
                                    let new_ids =
                                        new_objs.iter().map(|o| o.id().to_string()).collect();
                                    self.library.notebooks[nb_idx].pages[self.current_page_index]
                                        .objects
                                        .extend(new_objs);
                                    self.canvas_state.selected_ids = new_ids;
                                    self.canvas_state.current_tool = ActiveTool::Lasso;
                                    self.canvas_state.mesh_cache.clear();
                                    self.canvas_state.spatial_grid.rebuild(
                                        &self.library.notebooks[nb_idx].pages
                                            [self.current_page_index]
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
                                    self.show_tool_popup = false;
                                }
                            }
                        });
                    }

                    // Opsi Spesifik Penghapus (Eraser Mode)
                    if self.canvas_state.current_tool == ActiveTool::Eraser {
                        ui.separator();
                        ui.label(
                            theme::ui_medium(
                                ctx,
                                lang.tr("Mode Penghapus", "Eraser Mode"),
                                TYPE_META,
                            )
                            .color(palette.text_secondary),
                        );
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;
                            let modes = [
                                (
                                    EraserMode::Partial,
                                    Icon::EraserPartial,
                                    lang.tr("Parsial", "Partial Stroke"),
                                ),
                                (
                                    EraserMode::WholeStroke,
                                    Icon::EraserWhole,
                                    lang.tr("Utuh", "Whole Stroke"),
                                ),
                            ];
                            for (mode, icon, label) in modes {
                                let is_sel = self.canvas_state.eraser_mode == mode;
                                if icons::icon_text_button(ui, &palette, icon, label, is_sel, 110.0)
                                    .clicked()
                                {
                                    self.canvas_state.eraser_mode = mode;
                                }
                            }
                        });
                    }

                    // Opsi Spesifik Lasso
                    if self.canvas_state.current_tool == ActiveTool::Lasso {
                        ui.separator();
                        ui.label(
                            theme::ui_medium(
                                ctx,
                                lang.tr("Mode Seleksi Lasso", "Lasso Selection Mode"),
                                TYPE_META,
                            )
                            .color(palette.text_secondary),
                        );
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;
                            for mode in crate::model::LassoSelectionMode::ALL {
                                let is_sel = self.canvas_state.lasso_selection_mode == mode;
                                let icon = match mode {
                                    crate::model::LassoSelectionMode::Containment => {
                                        Icon::LassoContain
                                    }
                                    crate::model::LassoSelectionMode::Intersection => {
                                        Icon::LassoIntersect
                                    }
                                };
                                if icons::icon_text_button(
                                    ui,
                                    &palette,
                                    icon,
                                    mode.label_tr(lang),
                                    is_sel,
                                    110.0,
                                )
                                .clicked()
                                {
                                    self.canvas_state.lasso_selection_mode = mode;
                                }
                            }
                        });
                    }

                    // Otomatis Koreksi Bentuk (Hold-to-Snap)
                    ui.separator();
                    if ui
                        .checkbox(
                            &mut self.settings.auto_shape_enabled,
                            lang.tr(
                                "Otomatis koreksi bentuk (Hold-to-Snap)",
                                "Auto-convert shapes (Hold-to-Snap)",
                            ),
                        )
                        .changed()
                    {
                        self.canvas_state.auto_shape_enabled = self.settings.auto_shape_enabled;
                        self.persist_settings();
                    }

                    // Snapping Options (Smart Guides & Snap to Grid)
                    if ui
                        .checkbox(
                            &mut self.canvas_state.smart_guides,
                            lang.tr("Garis pemandu magnetik", "Smart alignment guides"),
                        )
                        .changed()
                        && !self.canvas_state.smart_guides
                    {
                        self.canvas_state.active_alignment_guides.clear();
                    }
                    ui.checkbox(
                        &mut self.canvas_state.snap_to_grid,
                        lang.tr("Tempel ke kisi kertas", "Snap to grid"),
                    );

                    ui.separator();
                    ui.horizontal(|ui| {
                        if icons::icon_text_button(
                            ui,
                            &palette,
                            Icon::Keyboard,
                            lang.tr("Pintasan Keyboard...", "Keyboard Shortcuts..."),
                            false,
                            164.0,
                        )
                        .clicked()
                        {
                            self.show_tool_popup = false;
                            self.show_shortcut_modal = true;
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if theme::primary_action_button(
                                ui,
                                &palette,
                                lang.tr("Selesai", "Done"),
                                76.0,
                            )
                            .clicked()
                            {
                                self.show_tool_popup = false;
                            }
                        });
                    });
                });
        }
    }

    fn render_more_menu_popup(&mut self, ctx: &egui::Context, nb_idx: usize, notebook_id: &str) {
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
            .anchor(egui::Align2::RIGHT_TOP, [right_x, 56.0])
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
                        .stroke(Stroke::new(1.0_f32, palette.border_subtle))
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

    pub(crate) fn tool_shortcut_action(tool: ActiveTool) -> crate::model::ShortcutAction {
        use crate::model::ShortcutAction;
        match tool {
            ActiveTool::Pen => ShortcutAction::ToolPen,
            ActiveTool::Pencil => ShortcutAction::ToolPencil,
            ActiveTool::Highlighter => ShortcutAction::ToolHighlighter,
            ActiveTool::Eraser => ShortcutAction::ToolEraser,
            ActiveTool::Shape(_) => ShortcutAction::ToolShape,
            ActiveTool::Connector => ShortcutAction::ToolConnector,
            ActiveTool::Lasso => ShortcutAction::ToolLasso,
            ActiveTool::Text => ShortcutAction::ToolText,
            ActiveTool::StickyNote => ShortcutAction::ToolStickyNote,
            ActiveTool::Equation => ShortcutAction::ToolEquation,
            ActiveTool::Laser => ShortcutAction::ToolLaser,
            ActiveTool::Hand => ShortcutAction::ToolHand,
        }
    }

    pub(crate) fn action_hover_text(
        &self,
        action: crate::model::ShortcutAction,
        label_id: &str,
        label_en: &str,
    ) -> String {
        let lang = self.settings.language;
        let key = self.settings.shortcuts.get(action).display_string();
        format!("{} ({key})", lang.tr(label_id, label_en))
    }

    pub(crate) fn tool_hover_text(&self, tool: ActiveTool) -> String {
        let lang = self.settings.language;
        let key = self
            .settings
            .shortcuts
            .get(Self::tool_shortcut_action(tool))
            .display_string();
        match tool {
            ActiveTool::Pen => format!(
                "{} ({key}) — {}",
                lang.tr("Pena", "Pen"),
                lang.tr(
                    "Klik lagi untuk atur ketebalan & warna",
                    "Click again for width & color",
                )
            ),
            ActiveTool::Pencil => format!(
                "{} ({key}) — {}",
                lang.tr("Pensil", "Pencil"),
                lang.tr("Goresan pensil", "Pencil stroke")
            ),
            ActiveTool::Highlighter => format!(
                "{} ({key}) — {}",
                lang.tr("Highlighter", "Highlighter"),
                lang.tr("Stabilo transparan", "Transparent highlighter")
            ),
            ActiveTool::Eraser => format!(
                "{} ({key}) — {}",
                lang.tr("Penghapus", "Eraser"),
                lang.tr(
                    "Klik lagi untuk opsi Partial / Whole Stroke",
                    "Click again for Partial / Whole Stroke",
                )
            ),
            ActiveTool::Shape(_) => format!(
                "{} ({key}) — {}",
                lang.tr("Bentuk", "Shapes"),
                lang.tr("Klik lagi untuk pilih bentuk", "Click again to pick shape")
            ),
            ActiveTool::Connector => format!(
                "{} ({key}) — {}",
                lang.tr("Konektor", "Connector"),
                lang.tr(
                    "Tarik garis penghubung antar bentuk",
                    "Connect shapes with smart lines",
                )
            ),
            ActiveTool::Lasso => format!("{} ({key})", lang.tr("Seleksi Lasso", "Lasso Selection")),
            ActiveTool::Text => format!("{} ({key})", lang.tr("Kotak Teks", "Text Box")),
            ActiveTool::StickyNote => {
                format!("{} ({key})", lang.tr("Catatan Tempel", "Sticky Note"))
            }
            ActiveTool::Equation => format!(
                "{} ({key})",
                lang.tr("Alat Rumus / LaTeX", "Equation / LaTeX Tool")
            ),
            ActiveTool::Laser => format!("{} ({key})", lang.tr("Penunjuk Laser", "Laser Pointer")),
            ActiveTool::Hand => format!(
                "{} ({key})",
                lang.tr("Mode Tangan / Geser Kanvas", "Hand / Pan Mode")
            ),
        }
    }

    fn render_editor_tools_strip(
        &mut self,
        ui: &mut egui::Ui,
        nb_idx: usize,
        navbar_palette: &UiPalette,
    ) {
        let lang = self.settings.language;
        let palette = *navbar_palette;
        let active_shape_kind = match self.canvas_state.current_tool {
            ActiveTool::Shape(k) => k,
            _ => ShapeKind::Rectangle,
        };
        let tools = [
            (ActiveTool::Pen, Icon::Pen),
            (ActiveTool::Pencil, Icon::Pencil),
            (ActiveTool::Highlighter, Icon::Highlighter),
            (ActiveTool::Eraser, Icon::Eraser),
            (ActiveTool::Shape(active_shape_kind), Icon::Shapes),
            (ActiveTool::Connector, Icon::Connector),
            (ActiveTool::Lasso, Icon::Lasso),
            (ActiveTool::Text, Icon::TypeText),
            (ActiveTool::StickyNote, Icon::StickyNote),
            (ActiveTool::Equation, Icon::Sigma),
            (ActiveTool::Laser, Icon::Laser),
            (ActiveTool::Hand, Icon::Hand),
        ];

        for (tool_var, icon) in tools {
            let tooltip = self.tool_hover_text(tool_var);
            let is_sel = match (self.canvas_state.current_tool, tool_var) {
                (ActiveTool::Shape(_), ActiveTool::Shape(_)) => true,
                (a, b) => a == b,
            };
            let resp = icons::icon_button(ui, &palette, icon, is_sel, Vec2::splat(30.0), 15.0)
                .on_hover_text(tooltip);

            if resp.clicked() {
                if tool_var == ActiveTool::Equation {
                    self.canvas_state.current_tool = ActiveTool::Equation;
                    self.canvas_state.show_equation_dialog = true;
                    self.canvas_state.editing_equation_id = None;
                    self.canvas_state.equation_latex_buffer.clear();
                    self.canvas_state.equation_target_page_id = self.library.notebooks[nb_idx]
                        .pages
                        .get(self.current_page_index)
                        .map(|p| p.id.clone());
                    self.show_tool_popup = false;
                } else if is_sel {
                    self.show_tool_popup = !self.show_tool_popup;
                    self.show_more_menu_popup = false;
                    self.show_doc_title_popup = false;
                } else {
                    self.canvas_state.current_tool = tool_var;
                }
            }
        }

        // Insert Image
        if icons::icon_button(ui, &palette, Icon::Image, false, Vec2::splat(30.0), 15.0)
            .on_hover_text(lang.tr("Sisipkan Gambar ke Halaman", "Insert Image to Page"))
            .clicked()
            && let Some(path) = rfd::FileDialog::new()
                .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
                .pick_file()
            && let Ok(bytes) = std::fs::read(&path)
        {
            let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("png");
            if self.insert_image_to_page(nb_idx, self.current_page_index, &bytes, ext, None) {
                self.set_toast_success(
                    lang.tr("Gambar disisipkan ke halaman", "Image inserted onto page"),
                );
            }
        }

        // Active Stroke & Color Pop-up Pill (`● 3.0 px ▾`)
        let (sw_rect, sw_resp) =
            ui.allocate_exact_size(Vec2::new(84.0, ROW_COMPACT), Sense::click());
        let open = self.show_tool_popup;
        let hovered = sw_resp.hovered();
        let pill_bg = if open {
            palette.accent_soft_bg
        } else if hovered {
            palette.btn_neutral_hover
        } else {
            palette.btn_neutral_bg
        };
        let pill_stroke = if open {
            Stroke::new(1.0_f32, palette.border_accent)
        } else if hovered {
            Stroke::new(1.0_f32, palette.border_strong)
        } else {
            Stroke::new(1.0_f32, palette.border_subtle)
        };
        let pill_fg = if open {
            palette.accent_text
        } else {
            palette.text_primary
        };
        ui.painter()
            .rect(sw_rect, RADIUS_MD, pill_bg, pill_stroke, StrokeKind::Inside);
        let dot_center = Pos2::new(sw_rect.left() + 13.0, sw_rect.center().y);
        if self.canvas_state.current_tool == ActiveTool::Laser {
            if self.canvas_state.laser_color_mode == LaserColorMode::Rainbow {
                paint_rainbow_circle(
                    ui.painter(),
                    dot_center,
                    6.5,
                    Stroke::new(1.0_f32, palette.border_strong),
                );
            } else {
                ui.painter().circle(
                    dot_center,
                    6.5,
                    self.canvas_state.laser_color,
                    Stroke::new(1.0_f32, palette.border_strong),
                );
            }
            let pill_label = if self.canvas_state.laser_color_mode == LaserColorMode::Rainbow {
                "RGB"
            } else {
                "Laser"
            };
            ui.painter().text(
                Pos2::new(sw_rect.left() + 24.0, sw_rect.center().y),
                egui::Align2::LEFT_CENTER,
                pill_label,
                FontId::monospace(TYPE_META),
                pill_fg,
            );
        } else {
            ui.painter().circle(
                dot_center,
                6.5,
                self.canvas_state.stroke_color,
                Stroke::new(1.0_f32, palette.border_strong),
            );
            ui.painter().text(
                Pos2::new(sw_rect.left() + 24.0, sw_rect.center().y),
                egui::Align2::LEFT_CENTER,
                format!("{:.1} px", self.canvas_state.stroke_width),
                FontId::monospace(TYPE_META),
                pill_fg,
            );
        }
        icons::paint_icon(
            ui.painter(),
            Pos2::new(sw_rect.right() - 10.0, sw_rect.center().y),
            11.0,
            palette.text_muted,
            Icon::ChevronDown,
        );
        if sw_resp
            .on_hover_text(lang.tr(
                "Pengaturan ketebalan pena, warna & opsi alat",
                "Stroke width, color palette & tool options",
            ))
            .clicked()
        {
            self.show_tool_popup = !self.show_tool_popup;
            self.show_more_menu_popup = false;
            self.show_doc_title_popup = false;
        }
    }

    /// Merender pengaturan khusus Penunjuk Laser (mode Solid/Rainbow, pratinjau langsung, preset & picker warna).
    fn render_laser_tool_settings(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        palette: &UiPalette,
    ) {
        let lang = self.settings.language;
        ui.label(
            theme::ui_medium(
                ctx,
                lang.tr("Warna Penunjuk Laser", "Laser Pointer Color"),
                TYPE_META,
            )
            .color(palette.text_secondary),
        );

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = SPACE_XS;
            let modes = [
                (LaserColorMode::Solid, lang.tr("Solid", "Solid")),
                (LaserColorMode::Rainbow, lang.tr("Pelangi", "Rainbow")),
            ];
            for (mode, label) in modes {
                let is_sel = self.canvas_state.laser_color_mode == mode;
                let btn = Button::new(RichText::new(label).size(TYPE_META).color(if is_sel {
                    palette.accent_text
                } else {
                    palette.btn_neutral_text
                }))
                .fill(if is_sel {
                    palette.accent_soft_bg
                } else {
                    palette.btn_neutral_bg
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if is_sel {
                        palette.border_accent
                    } else {
                        palette.border_subtle
                    },
                ))
                .corner_radius(RADIUS_MD)
                .min_size(Vec2::new(82.0, 28.0));
                if ui.add(btn).clicked() {
                    self.settings.laser_color_mode = mode;
                    self.canvas_state.laser_color_mode = mode;
                    self.persist_settings();
                }
            }
        });

        // Pratinjau efek neon laser langsung pada latar gelap kontras tinggi agar berkas laser terbaca jelas
        let (preview_rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::hover());
        let p = ui.painter_at(preview_rect);
        let stage_bg = if palette.is_dark {
            palette.bg_input
        } else {
            Color32::from_rgb(28, 32, 42)
        };
        p.rect_filled(preview_rect, RADIUS_MD, stage_bg);
        p.rect_stroke(
            preview_rect,
            RADIUS_MD,
            Stroke::new(1.0_f32, palette.border_subtle),
            StrokeKind::Inside,
        );
        let pad_x = 18.0;
        let x0 = preview_rect.left() + pad_x;
        let x1 = (preview_rect.right() - pad_x).max(x0 + 20.0);
        let cy = preview_rect.center().y;
        let preview_pts: Vec<Pos2> = (0..=16)
            .map(|i| {
                let t = i as f32 / 16.0;
                let x = x0 + (x1 - x0) * t;
                let y = cy + (t * std::f32::consts::TAU).sin() * 5.0;
                Pos2::new(x, y)
            })
            .collect();
        let time_secs = ctx.input(|i| i.time) as f32;
        let preview_mesh = match self.canvas_state.laser_color_mode {
            LaserColorMode::Solid => {
                let c = self.canvas_state.laser_color;
                let rgb = (c.r(), c.g(), c.b());
                tessellate_laser_neon_beam(&preview_pts, 0.72, 1.0, |_| rgb)
            }
            LaserColorMode::Rainbow => {
                ctx.request_repaint();
                tessellate_laser_neon_beam(&preview_pts, 0.72, 1.0, |arc| {
                    let c = rainbow_laser_color(arc, time_secs, 255);
                    (c.r(), c.g(), c.b())
                })
            }
        };
        p.add(preview_mesh);

        ui.add_space(SPACE_XS);
        let neon_presets: [(Color32, &str); 8] = [
            (Color32::from_rgb(255, 0, 35), "Neon Red"),
            (Color32::from_rgb(0, 212, 255), "Electric Cyan"),
            (Color32::from_rgb(24, 232, 90), "Neon Green"),
            (Color32::from_rgb(255, 213, 0), "Solar Yellow"),
            (Color32::from_rgb(176, 66, 255), "Neon Purple"),
            (Color32::from_rgb(255, 46, 184), "Hot Pink"),
            (Color32::from_rgb(255, 106, 0), "Vivid Orange"),
            (Color32::from_rgb(41, 121, 255), "Royal Blue"),
        ];

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = SPACE_XS;
            for (preset_col, preset_name) in neon_presets {
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::click());
                let is_sel = self.canvas_state.laser_color_mode == LaserColorMode::Solid
                    && self.canvas_state.laser_color == preset_col;
                let stroke = if is_sel {
                    Stroke::new(2.0_f32, palette.border_accent)
                } else {
                    Stroke::new(1.0_f32, palette.border_strong)
                };
                ui.painter_at(rect)
                    .rect(rect, 11.0, preset_col, stroke, StrokeKind::Outside);
                if resp.on_hover_text(preset_name).clicked() {
                    self.canvas_state.laser_color = preset_col;
                    self.canvas_state.laser_color_mode = LaserColorMode::Solid;
                    self.settings.laser_color = preset_col.into();
                    self.settings.laser_color_mode = LaserColorMode::Solid;
                    self.persist_settings();
                }
            }

            // Swatch cepat untuk mode Rainbow
            let (rb_rect, rb_resp) = ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::click());
            let is_rb = self.canvas_state.laser_color_mode == LaserColorMode::Rainbow;
            let rb_stroke = if is_rb {
                Stroke::new(2.0_f32, palette.border_accent)
            } else {
                Stroke::new(1.0_f32, palette.border_strong)
            };
            paint_rainbow_circle(&ui.painter_at(rb_rect), rb_rect.center(), 9.5, rb_stroke);
            if rb_resp
                .on_hover_text(lang.tr("Mode Pelangi (Rainbow)", "Rainbow Spectrum Mode"))
                .clicked()
            {
                self.canvas_state.laser_color_mode = LaserColorMode::Rainbow;
                self.settings.laser_color_mode = LaserColorMode::Rainbow;
                self.persist_settings();
            }

            let mut custom_laser = self.canvas_state.laser_color;
            if ui
                .color_edit_button_srgba(&mut custom_laser)
                .on_hover_text(lang.tr("Pilih warna laser kustom", "Pick custom laser color"))
                .changed()
            {
                self.canvas_state.laser_color = custom_laser;
                self.canvas_state.laser_color_mode = LaserColorMode::Solid;
                self.settings.laser_color = custom_laser.into();
                self.settings.laser_color_mode = LaserColorMode::Solid;
                self.persist_settings();
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{KeyBinding, ShortcutAction};

    #[test]
    fn test_all_tool_and_navbar_hover_tooltips_follow_custom_keybinds() {
        let mut app = RustNotesApp::default();

        let all_tools = [
            (ActiveTool::Pen, "(P)"),
            (ActiveTool::Pencil, "(B)"),
            (ActiveTool::Highlighter, "(H)"),
            (ActiveTool::Eraser, "(E)"),
            (ActiveTool::Shape(ShapeKind::Rectangle), "(S)"),
            (ActiveTool::Connector, "(C)"),
            (ActiveTool::Lasso, "(L)"),
            (ActiveTool::Text, "(T)"),
            (ActiveTool::StickyNote, "(N)"),
            (ActiveTool::Equation, "(Alt + E)"),
            (ActiveTool::Laser, "(R)"),
            (ActiveTool::Hand, "(Space)"),
        ];

        for (tool, expected_key) in all_tools {
            let tip = app.tool_hover_text(tool);
            assert!(
                tip.contains(expected_key),
                "Tooltip '{tip}' for {tool:?} must contain default keybind '{expected_key}'"
            );
        }

        // Rebind several tools and navbar actions -> hover placeholders must update immediately
        app.settings
            .shortcuts
            .set(ShortcutAction::ToolPen, KeyBinding::plain("Q"));
        app.settings
            .shortcuts
            .set(ShortcutAction::ToolPencil, KeyBinding::plain("K"));
        app.settings
            .shortcuts
            .set(ShortcutAction::ToolLaser, KeyBinding::plain("J"));
        app.settings
            .shortcuts
            .set(ShortcutAction::ToolHand, KeyBinding::plain("M"));
        app.settings
            .shortcuts
            .set(ShortcutAction::ToolEquation, KeyBinding::alt("Q"));
        app.settings
            .shortcuts
            .set(ShortcutAction::ToggleSidebar, KeyBinding::ctrl("B"));
        app.settings
            .shortcuts
            .set(ShortcutAction::Search, KeyBinding::ctrl("K"));
        app.settings
            .shortcuts
            .set(ShortcutAction::ToggleZoomWindow, KeyBinding::alt("W"));
        app.settings
            .shortcuts
            .set(ShortcutAction::ResetZoom, KeyBinding::ctrl("1"));

        let pen_tip = app.tool_hover_text(ActiveTool::Pen);
        assert!(pen_tip.contains("(Q)") && !pen_tip.contains("(P)"));

        let pencil_tip = app.tool_hover_text(ActiveTool::Pencil);
        assert!(pencil_tip.contains("(K)") && !pencil_tip.contains("(B)"));

        let laser_tip = app.tool_hover_text(ActiveTool::Laser);
        assert!(laser_tip.contains("(J)") && !laser_tip.contains("(R)"));

        let hand_tip = app.tool_hover_text(ActiveTool::Hand);
        assert!(hand_tip.contains("(M)") && !hand_tip.contains("(Space)"));

        let eq_tip = app.tool_hover_text(ActiveTool::Equation);
        assert!(eq_tip.contains("(Alt + Q)") && !eq_tip.contains("(Alt + E)"));

        let sb_tip = app.action_hover_text(ShortcutAction::ToggleSidebar, "Panel", "Sidebar");
        assert!(sb_tip.contains("(Ctrl + B)") && !sb_tip.contains("(F6)"));

        let find_tip = app.action_hover_text(ShortcutAction::Search, "Cari", "Find");
        assert!(find_tip.contains("(Ctrl + K)") && !find_tip.contains("(Ctrl + F)"));

        let zw_tip = app.action_hover_text(ShortcutAction::ToggleZoomWindow, "Zoom", "Zoom");
        assert!(zw_tip.contains("(Alt + W)") && !zw_tip.contains("(Alt + Z)"));

        let rz_tip = app.action_hover_text(ShortcutAction::ResetZoom, "Reset", "Reset");
        assert!(rz_tip.contains("(Ctrl + 1)") && !rz_tip.contains("(Ctrl + 0)"));
    }

    #[test]
    fn test_laser_navbar_and_popup_render_for_solid_and_rainbow_modes() {
        let mut app = RustNotesApp::default();
        let nb = crate::model::Notebook::new(
            "Laser Test Notebook",
            crate::model::PageTemplate::Blank,
            Color32::WHITE,
        );
        app.active_notebook_id = Some(nb.id.clone());
        app.library.notebooks = vec![nb];
        app.canvas_state.current_tool = ActiveTool::Laser;
        app.show_tool_popup = true;

        // Solid custom color mode
        let cyan = Color32::from_rgb(0, 212, 255);
        app.settings.laser_color = cyan.into();
        app.settings.laser_color_mode = LaserColorMode::Solid;
        app.canvas_state.laser_color = cyan;
        app.canvas_state.laser_color_mode = LaserColorMode::Solid;

        let ctx = egui::Context::default();
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
                ..Default::default()
            },
            |ctx| {
                assert!(app.render_editor_navbar(ctx, 0));
            },
        );
        assert_eq!(app.canvas_state.laser_color, cyan);
        assert_eq!(app.canvas_state.laser_color_mode, LaserColorMode::Solid);

        // Rainbow mode
        app.settings.laser_color_mode = LaserColorMode::Rainbow;
        app.canvas_state.laser_color_mode = LaserColorMode::Rainbow;
        let out_rb = ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
                ..Default::default()
            },
            |ctx| {
                assert!(app.render_editor_navbar(ctx, 0));
            },
        );
        assert!(!out_rb.shapes.is_empty());
        assert_eq!(app.canvas_state.laser_color_mode, LaserColorMode::Rainbow);
    }
}
