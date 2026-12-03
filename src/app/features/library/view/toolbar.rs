use crate::app::features::library::layout::{can_move_folder_into, folder_breadcrumb_chain};
use crate::app::state::RustNotesApp;
use crate::app::types::{
    LibraryDragPayload, LibraryFilter, LibrarySortBy, LibraryViewStyle, NavView,
};
use crate::app::ui::icons::{Icon, icon_button, icon_text_button, paint_icon};
use crate::app::ui::theme::{
    RADIUS_LG, RADIUS_MD, RADIUS_SM, ROW_COMPACT, SPACE_MD, SPACE_SM, SPACE_XS, TYPE_META,
    TYPE_SECONDARY, TYPE_TITLE, UiPalette, danger_action_button, primary_action_button,
    secondary_action_button, ui_medium,
};
use crate::model::{AppLanguage, ThemeMode};
use eframe::egui::{self, Align, Color32, Layout, RichText, Sense, Stroke, StrokeKind, Vec2};

impl RustNotesApp {
    pub(super) fn render_library_toolbar(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        palette: UiPalette,
        lang: AppLanguage,
        pointer_released: bool,
        drop_to_folder: &mut Option<Option<String>>,
    ) {
        // --- HEADER BARIS 1: Judul Halaman & Kontrol Global (Search, Theme, Lang, About) ---
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(SPACE_SM, SPACE_SM);
            let title = match self.current_nav_view {
                NavView::Recent => lang.tr("Terbaru", "Recent"),
                NavView::Documents => lang.tr("Dokumen", "Documents"),
                NavView::Favorites => lang.tr("Favorit", "Favorites"),
                NavView::Trash => lang.tr("Sampah", "Trash"),
            };
            ui.label(ui_medium(ctx, title, TYPE_TITLE).color(palette.text_primary));

            let draw_global_controls = |ui: &mut egui::Ui, this: &mut Self| {
                let search_w = if ui.available_width() > 600.0 {
                    220.0
                } else {
                    152.0
                };
                egui::Frame::NONE
                    .fill(palette.bg_input)
                    .stroke(Stroke::NONE)
                    .corner_radius(RADIUS_MD)
                    .inner_margin(egui::Margin::symmetric(SPACE_SM as i8, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;
                            let (s_rect, _) =
                                ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                            paint_icon(
                                ui.painter(),
                                s_rect.center(),
                                14.0,
                                palette.text_muted,
                                Icon::Search,
                            );
                            ui.add(
                                egui::TextEdit::singleline(&mut this.search_query)
                                    .hint_text(lang.tr("Cari catatan", "Search notes"))
                                    .frame(false)
                                    .desired_width(search_w),
                            );
                            if !this.search_query.is_empty()
                                && icon_button(
                                    ui,
                                    &palette,
                                    Icon::Close,
                                    false,
                                    Vec2::splat(20.0),
                                    11.0,
                                )
                                .on_hover_text(lang.tr("Hapus pencarian", "Clear search"))
                                .clicked()
                            {
                                this.search_query.clear();
                            }
                        });
                    });

                let theme_icon = match this.settings.theme_mode {
                    ThemeMode::Dark => Icon::Moon,
                    ThemeMode::Light => Icon::Sun,
                    ThemeMode::System => Icon::Monitor,
                };
                if icon_text_button(
                    ui,
                    &palette,
                    theme_icon,
                    this.settings.theme_mode.label_tr(lang),
                    false,
                    84.0,
                )
                .on_hover_text(lang.tr(
                    "Siklus tema: Gelap, Terang, atau Ikuti Sistem",
                    "Cycle theme: Dark, Light, or System",
                ))
                .clicked()
                {
                    this.settings.theme_mode = this.settings.theme_mode.next();
                    this.persist_settings();
                }

                if icon_text_button(ui, &palette, Icon::Globe, lang.badge(), false, 64.0)
                    .on_hover_text(lang.tr(
                        "Ganti bahasa antarmuka (ID / EN)",
                        "Switch interface language (ID / EN)",
                    ))
                    .clicked()
                {
                    this.settings.language = this.settings.language.toggle();
                    this.persist_settings();
                }

                if icon_text_button(
                    ui,
                    &palette,
                    Icon::Info,
                    lang.tr("Tentang", "About"),
                    this.show_about_modal,
                    84.0,
                )
                .clicked()
                {
                    this.show_about_modal = true;
                }
            };

            if ui.available_width() >= 540.0 {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = SPACE_SM;
                    // right_to_left renders items from right edge inward, so reverse order inside a left_to_right group
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = SPACE_SM;
                        draw_global_controls(ui, self);
                    });
                });
            } else {
                draw_global_controls(ui, self);
            }
        });

        ui.add_space(SPACE_MD);

        // --- HEADER BARIS 2: Tombol Aksi + Filter, Sort, Grid/List, Bulk Select (tinggi seragam 32px) ---
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(SPACE_SM, SPACE_SM);

            if self.current_nav_view == NavView::Trash {
                let has_trash = self.library.notebooks.iter().any(|n| n.trashed);
                if has_trash
                    && danger_action_button(
                        ui,
                        &palette,
                        lang.tr("Kosongkan Sampah", "Empty Trash"),
                        136.0,
                    )
                    .clicked()
                {
                    self.confirm_empty_trash = true;
                }
            } else {
                if primary_action_button(ui, &palette, lang.tr("Buku Baru", "New Notebook"), 116.0)
                    .clicked()
                {
                    self.show_new_notebook_modal = true;
                    self.new_notebook_title.clear();
                }

                if icon_text_button(
                    ui,
                    &palette,
                    Icon::Zap,
                    lang.tr("Catatan Cepat", "Quick Note"),
                    false,
                    116.0,
                )
                .on_hover_text(lang.tr(
                    "Buat buku catatan seketika dengan template & ukuran terakhir",
                    "Instantly create a notebook with your last template & size",
                ))
                .clicked()
                {
                    self.create_quick_notebook();
                }

                if self.current_nav_view == NavView::Documents
                    && icon_text_button(
                        ui,
                        &palette,
                        Icon::FolderPlus,
                        lang.tr("Folder Baru", "New Folder"),
                        false,
                        108.0,
                    )
                    .clicked()
                {
                    self.show_new_folder_modal = true;
                    self.new_folder_name.clear();
                }

                if icon_text_button(
                    ui,
                    &palette,
                    Icon::Download,
                    lang.tr("Impor PDF", "Import PDF"),
                    false,
                    104.0,
                )
                .clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .add_filter("PDF Document", &["pdf"])
                        .pick_file()
                {
                    self.import_pdf_as_notebook(&path);
                }

                if icon_text_button(
                    ui,
                    &palette,
                    Icon::Package,
                    lang.tr("Impor .rnote", "Import .rnote"),
                    false,
                    112.0,
                )
                .clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .add_filter("RustNotes Document (*.rnote)", &["rnote", "zip"])
                        .pick_file()
                {
                    self.open_external_file(&path);
                }
            }

            ui.separator();

            // Segmented Filter (Semua / PDF / Favorit)
            egui::Frame::NONE
                .fill(palette.bg_raised)
                .stroke(Stroke::NONE)
                .corner_radius(RADIUS_MD)
                .inner_margin(egui::Margin::same(2))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for f in LibraryFilter::ALL {
                            if self.current_nav_view == NavView::Favorites
                                && f == LibraryFilter::FavoritesOnly
                            {
                                continue;
                            }
                            let is_sel = self.library_filter == f;
                            let resp = ui.add(
                                egui::Button::new(
                                    RichText::new(f.label(lang))
                                        .size(TYPE_META)
                                        .color(if is_sel {
                                            palette.accent_text
                                        } else {
                                            palette.text_secondary
                                        }),
                                )
                                .fill(if is_sel {
                                    palette.bg_card
                                } else {
                                    Color32::TRANSPARENT
                                })
                                .stroke(Stroke::NONE)
                                .corner_radius(6.0)
                                .min_size(Vec2::new(52.0, 28.0)),
                            );
                            if resp.clicked() {
                                self.library_filter = f;
                            }
                        }
                    });
                });

            // Sort Menu (32px tall matching siblings)
            ui.scope(|ui| {
                ui.spacing_mut().button_padding = Vec2::new(SPACE_MD, 7.0);
                ui.menu_button(
                    RichText::new(self.library_sort_by.label(lang))
                        .size(TYPE_SECONDARY)
                        .color(palette.btn_neutral_text),
                    |ui| {
                        for s in LibrarySortBy::ALL {
                            if ui
                                .selectable_label(self.library_sort_by == s, s.label(lang))
                                .clicked()
                            {
                                self.library_sort_by = s;
                                ui.close_menu();
                            }
                        }
                    },
                );
            });

            // Grid / List View Switcher
            let grid_active = self.library_view_style == LibraryViewStyle::Grid;
            if icon_button(
                ui,
                &palette,
                Icon::Grid,
                grid_active,
                Vec2::splat(ROW_COMPACT),
                15.0,
            )
            .on_hover_text(lang.tr("Tampilan grid sampul", "Grid cover view"))
            .clicked()
            {
                self.library_view_style = LibraryViewStyle::Grid;
            }
            if icon_button(
                ui,
                &palette,
                Icon::List,
                !grid_active,
                Vec2::splat(ROW_COMPACT),
                15.0,
            )
            .on_hover_text(lang.tr("Tampilan daftar", "List view"))
            .clicked()
            {
                self.library_view_style = LibraryViewStyle::List;
            }

            // Bulk Select Toggle
            if icon_text_button(
                ui,
                &palette,
                Icon::CheckSquare,
                if self.library_select_mode {
                    lang.tr("Selesai Pilih", "Done Selecting")
                } else {
                    lang.tr("Pilih", "Select")
                },
                self.library_select_mode,
                84.0,
            )
            .on_hover_text(lang.tr(
                "Mode seleksi massal (Ctrl+Klik kartu untuk memilih cepat)",
                "Bulk selection mode (Ctrl+Click cards to select quickly)",
            ))
            .clicked()
            {
                self.library_select_mode = !self.library_select_mode;
                if !self.library_select_mode {
                    self.library_selected_ids.clear();
                }
            }
        });

        ui.add_space(SPACE_MD);
        ui.separator();
        ui.add_space(SPACE_SM);

        let mut nav_target_folder: Option<Option<String>> = None;
        let dragging_any = self.library_drag_payload.is_some();
        if self.current_nav_view == NavView::Documents {
            let chain =
                folder_breadcrumb_chain(&self.library.folders, self.current_folder_id.as_deref());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(SPACE_SM, SPACE_XS);

                if self.current_folder_id.is_some() {
                    let parent_of_cur = self
                        .current_folder_id
                        .as_deref()
                        .and_then(|cid| self.library.folders.iter().find(|f| f.id == cid))
                        .and_then(|f| f.parent_id.clone());
                    if icon_button(ui, &palette, Icon::ArrowUp, false, Vec2::splat(28.0), 14.0)
                        .on_hover_text(lang.tr("Naik ke folder induk", "Up to parent folder"))
                        .clicked()
                    {
                        nav_target_folder = Some(parent_of_cur);
                    }
                }

                // Segmen Root (All Documents) — juga sebagai Drop Target
                let is_root = self.current_folder_id.is_none();
                let root_resp = ui.selectable_label(
                    is_root,
                    RichText::new(lang.tr("Semua Dokumen", "All Documents"))
                        .size(TYPE_SECONDARY)
                        .color(if is_root {
                            palette.accent_text
                        } else {
                            palette.text_primary
                        }),
                );
                if dragging_any && root_resp.hovered() {
                    ui.painter().rect_stroke(
                        root_resp.rect.expand(2.0),
                        RADIUS_SM,
                        Stroke::new(1.5_f32, palette.accent),
                        StrokeKind::Outside,
                    );
                    if pointer_released {
                        *drop_to_folder = Some(None);
                    }
                }
                if root_resp.clicked() {
                    nav_target_folder = Some(None);
                }

                for (fid, fname) in &chain {
                    ui.label(RichText::new("/").color(palette.text_muted));
                    let is_active = self.current_folder_id.as_ref() == Some(fid);
                    let seg_resp = ui.selectable_label(
                        is_active,
                        RichText::new(fname)
                            .size(TYPE_SECONDARY)
                            .color(if is_active {
                                palette.accent_text
                            } else {
                                palette.text_primary
                            }),
                    );
                    let valid_folder_drop = match &self.library_drag_payload {
                        Some(LibraryDragPayload::Notebooks(_)) => true,
                        Some(LibraryDragPayload::Folder(src_f)) => {
                            src_f != fid
                                && can_move_folder_into(
                                    &self.library.folders,
                                    src_f,
                                    Some(fid.as_str()),
                                )
                        }
                        None => false,
                    };
                    if valid_folder_drop && seg_resp.hovered() {
                        ui.painter().rect_stroke(
                            seg_resp.rect.expand(2.0),
                            RADIUS_SM,
                            Stroke::new(1.5_f32, palette.accent),
                            StrokeKind::Outside,
                        );
                        if pointer_released {
                            *drop_to_folder = Some(Some(fid.clone()));
                        }
                    }
                    if seg_resp.clicked() {
                        nav_target_folder = Some(Some(fid.clone()));
                    }
                }

                if dragging_any {
                    ui.label(
                        RichText::new(lang.tr(
                            "Lepas pada folder atau jalur untuk memindahkan",
                            "Drop onto a folder or path segment to move",
                        ))
                        .size(TYPE_META)
                        .color(palette.accent_text),
                    );
                }
            });
            ui.add_space(SPACE_SM);
        }

        if let Some(target) = nav_target_folder {
            self.current_folder_id = target;
            self.library_selected_ids.clear();
        }
    }

    pub(super) fn render_library_bulk_action_bar(
        &mut self,
        ui: &mut egui::Ui,
        palette: UiPalette,
        lang: AppLanguage,
        notebooks_to_show: &[(usize, Option<String>)],
    ) {
        // --- BULK ACTION TOOLBAR ---
        if self.library_select_mode || !self.library_selected_ids.is_empty() {
            let sel_count = self.library_selected_ids.len();
            let visible_ids: Vec<String> = notebooks_to_show
                .iter()
                .map(|(idx, _)| self.library.notebooks[*idx].id.clone())
                .collect();

            egui::Frame::NONE
                .fill(palette.bg_raised)
                .stroke(Stroke::NONE)
                .corner_radius(RADIUS_LG)
                .inner_margin(egui::Margin::symmetric(SPACE_MD as i8, SPACE_SM as i8))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(SPACE_SM, SPACE_XS);
                        ui.label(
                            ui_medium(
                                ui.ctx(),
                                match lang {
                                    AppLanguage::Indonesian => {
                                        format!("{sel_count} buku dipilih")
                                    }
                                    AppLanguage::English => {
                                        format!("{sel_count} selected")
                                    }
                                },
                                TYPE_SECONDARY,
                            )
                            .color(palette.accent_text),
                        );

                        if secondary_action_button(
                            ui,
                            &palette,
                            lang.tr("Pilih Semua", "Select All"),
                            88.0,
                        )
                        .clicked()
                        {
                            for id in &visible_ids {
                                self.library_selected_ids.insert(id.clone());
                            }
                            self.library_select_mode = true;
                        }

                        if secondary_action_button(
                            ui,
                            &palette,
                            lang.tr("Bersihkan", "Clear"),
                            80.0,
                        )
                        .clicked()
                        {
                            self.library_selected_ids.clear();
                        }

                        if sel_count > 0 {
                            let selected_vec: Vec<String> =
                                self.library_selected_ids.iter().cloned().collect();
                            if self.current_nav_view == NavView::Trash {
                                if icon_text_button(
                                    ui,
                                    &palette,
                                    Icon::RotateCcw,
                                    lang.tr("Pulihkan", "Restore"),
                                    false,
                                    92.0,
                                )
                                .clicked()
                                {
                                    let mut restored = 0usize;
                                    for nb in &mut self.library.notebooks {
                                        if selected_vec.contains(&nb.id) && nb.trashed {
                                            nb.trashed = false;
                                            restored += 1;
                                        }
                                    }
                                    if restored > 0 {
                                        self.persist_library();
                                        self.library_selected_ids.clear();
                                        self.library_select_mode = false;
                                        self.set_toast_success(match lang {
                                            AppLanguage::Indonesian => {
                                                format!("{restored} buku dipulihkan")
                                            }
                                            AppLanguage::English => {
                                                format!("{restored} notebook(s) restored")
                                            }
                                        });
                                    }
                                }
                                if danger_action_button(
                                    ui,
                                    &palette,
                                    lang.tr("Hapus Permanen", "Delete Forever"),
                                    124.0,
                                )
                                .clicked()
                                {
                                    self.confirm_bulk_delete_ids = selected_vec;
                                }
                            } else {
                                if icon_text_button(
                                    ui,
                                    &palette,
                                    Icon::Folder,
                                    lang.tr("Pindah", "Move"),
                                    false,
                                    80.0,
                                )
                                .clicked()
                                {
                                    self.bulk_moving_notebook_ids = selected_vec.clone();
                                }
                                if icon_text_button(
                                    ui,
                                    &palette,
                                    Icon::BookmarkRibbon,
                                    lang.tr("Favorit", "Favorite"),
                                    false,
                                    84.0,
                                )
                                .clicked()
                                {
                                    let all_fav = self
                                        .library
                                        .notebooks
                                        .iter()
                                        .filter(|n| selected_vec.contains(&n.id))
                                        .all(|n| n.favorite);
                                    for nb in &mut self.library.notebooks {
                                        if selected_vec.contains(&nb.id) {
                                            nb.favorite = !all_fav;
                                        }
                                    }
                                    self.persist_library();
                                }
                                if icon_text_button(
                                    ui,
                                    &palette,
                                    Icon::Copy,
                                    lang.tr("Duplikasi", "Duplicate"),
                                    false,
                                    92.0,
                                )
                                .clicked()
                                {
                                    let storage_dir = self.storage_dir.clone();
                                    let mut clones = Vec::new();
                                    let mut unload_after = Vec::new();
                                    for orig_id in &selected_vec {
                                        if self.dirty_notebooks.contains(orig_id) {
                                            self.force_save_notebook(orig_id);
                                        }
                                        let was_lazy = !self.is_notebook_loaded(orig_id);
                                        if !self.ensure_notebook_loaded(orig_id) {
                                            continue;
                                        }
                                        if let Some(orig) =
                                            self.library.notebooks.iter().find(|n| &n.id == orig_id)
                                        {
                                            let mut clone = orig.clone();
                                            clone.id = uuid::Uuid::new_v4().to_string();
                                            clone.title = format!(
                                                "{} {}",
                                                clone.title,
                                                lang.tr("salinan", "copy")
                                            );
                                            if crate::storage::duplicate_notebook_storage(
                                                &storage_dir,
                                                orig_id,
                                                &clone,
                                            )
                                            .is_ok()
                                            {
                                                clones.push(clone);
                                            }
                                        }
                                        if was_lazy && !self.open_notebook_ids.contains(orig_id) {
                                            unload_after.push(orig_id.clone());
                                        }
                                    }
                                    for id in unload_after {
                                        self.unload_notebook(&id);
                                    }
                                    let dup_cnt = clones.len();
                                    for clone in &clones {
                                        if !self.open_notebook_ids.contains(&clone.id) {
                                            let id = clone.id.clone();
                                            self.library.notebooks.push(clone.clone());
                                            self.unload_notebook(&id);
                                        } else {
                                            self.library.notebooks.push(clone.clone());
                                        }
                                    }
                                    if dup_cnt > 0 {
                                        self.sync_library_index();
                                        self.set_toast_success(match lang {
                                            AppLanguage::Indonesian => {
                                                format!("{dup_cnt} buku diduplikasi")
                                            }
                                            AppLanguage::English => {
                                                format!("{dup_cnt} notebook(s) duplicated")
                                            }
                                        });
                                    }
                                }
                                if icon_text_button(
                                    ui,
                                    &palette,
                                    Icon::Trash,
                                    lang.tr("Buang", "Trash"),
                                    false,
                                    80.0,
                                )
                                .clicked()
                                {
                                    let mut moved = 0usize;
                                    for nb in &mut self.library.notebooks {
                                        if selected_vec.contains(&nb.id) && !nb.trashed {
                                            nb.trashed = true;
                                            moved += 1;
                                        }
                                    }
                                    if moved > 0 {
                                        self.library_selected_ids.clear();
                                        self.library_select_mode = false;
                                        self.persist_library();
                                        self.set_toast_info(match lang {
                                            AppLanguage::Indonesian => {
                                                format!("{moved} buku dipindahkan ke Sampah")
                                            }
                                            AppLanguage::English => {
                                                format!("Moved {moved} notebook(s) to Trash")
                                            }
                                        });
                                    }
                                }
                            }
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon_button(
                                ui,
                                &palette,
                                Icon::Close,
                                false,
                                Vec2::splat(ROW_COMPACT),
                                14.0,
                            )
                            .on_hover_text(lang.tr("Tutup seleksi", "Close selection"))
                            .clicked()
                            {
                                self.library_select_mode = false;
                                self.library_selected_ids.clear();
                            }
                        });
                    });
                });
            ui.add_space(SPACE_MD);
        }
    }
}
