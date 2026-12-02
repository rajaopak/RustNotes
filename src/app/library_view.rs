use super::cover::{
    compute_page_preview_rect, draw_page_preview_card, fit_title_to_width, page_preview_inner_slot,
};
use super::icons::{
    Icon, icon_button, icon_text_button, paint_empty_state_illustration, paint_icon,
};
use super::library_layout::{
    can_move_folder_into, cmp_ascii_case_insensitive, compute_folder_grid, compute_responsive_grid,
    folder_breadcrumb_chain, folder_path_label, format_relative_time,
    sort_notebook_items_with_counts,
};
use super::state::RustNotesApp;
use super::theme::{
    RADIUS_LG, RADIUS_MD, RADIUS_SM, ROW_COMPACT, ROW_DEFAULT, SIDEBAR_LIBRARY_COLLAPSED,
    SIDEBAR_LIBRARY_WIDTH, SPACE_2XL, SPACE_LG, SPACE_MD, SPACE_SM, SPACE_XL, SPACE_XS, TYPE_BODY,
    TYPE_HEADING, TYPE_META, TYPE_SECONDARY, TYPE_TITLE, UiPalette, danger_action_button,
    floating_card_frame, primary_action_button, secondary_action_button, ui_medium, ui_mono,
};
use super::types::{LibraryDragPayload, LibraryFilter, LibrarySortBy, LibraryViewStyle, NavView};
use crate::model::{AppLanguage, Notebook, ThemeMode};
use crate::storage::{app_storage_dir, export_notebook_to_rnote};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Layout, Order, Pos2, Rect, RichText, ScrollArea,
    Sense, Stroke, StrokeKind, Vec2,
};

impl RustNotesApp {
    /// Memindahkan daftar buku ke folder target (atau `None` untuk root).
    pub(crate) fn move_notebooks_to_folder(
        &mut self,
        nb_ids: &[String],
        dest_folder: Option<&str>,
    ) -> usize {
        let mut moved_ids = Vec::new();
        for nb in &mut self.library.notebooks {
            if nb_ids.contains(&nb.id) && nb.folder_id.as_deref() != dest_folder {
                nb.folder_id = dest_folder.map(str::to_string);
                moved_ids.push(nb.id.clone());
            }
        }
        let count = moved_ids.len();
        for id in moved_ids {
            self.mark_dirty(&id);
        }
        if count > 0 {
            self.sync_library_index();
        }
        count
    }

    /// Memindahkan folder ke parent folder target dengan proteksi anti-siklus.
    pub(crate) fn move_folder_to_parent(
        &mut self,
        folder_id: &str,
        dest_parent: Option<&str>,
    ) -> bool {
        if !can_move_folder_into(&self.library.folders, folder_id, dest_parent) {
            return false;
        }
        let mut changed = false;
        if let Some(f) = self.library.folders.iter_mut().find(|f| f.id == folder_id)
            && f.parent_id.as_deref() != dest_parent
        {
            f.parent_id = dest_parent.map(str::to_string);
            changed = true;
        }
        if changed {
            self.persist_library();
        }
        changed
    }

    /// Membuat buku catatan baru dalam 1 klik memakai konfigurasi template/ukuran kertas terakhir.
    fn create_quick_notebook(&mut self) {
        let lang = self.settings.language;
        let base_title = lang.tr("Catatan Cepat", "Quick Note");
        let existing_quick = self
            .library
            .notebooks
            .iter()
            .filter(|n| !n.trashed && n.title.starts_with(base_title))
            .count();
        let title = if existing_quick == 0 {
            base_title.to_string()
        } else {
            format!("{base_title} {}", existing_quick + 1)
        };
        let (w, h) = if self.last_created_use_custom {
            (
                self.last_created_width.clamp(200.0, 4000.0),
                self.last_created_height.clamp(200.0, 4000.0),
            )
        } else {
            self.last_created_preset
                .dimensions(self.last_created_orientation)
        };
        let mut nb = Notebook::new_with_size(
            &title,
            self.last_created_template,
            self.new_notebook_cover,
            w,
            h,
        );
        if let Some(p) = nb.pages.first_mut() {
            p.paper_color = self.last_created_paper_color.into();
        }
        if self.current_nav_view == NavView::Documents {
            nb.folder_id = self.current_folder_id.clone();
        }
        let new_id = nb.id.clone();
        self.library.notebooks.push(nb);
        self.force_save_notebook(&new_id);
        if !self.open_notebook_ids.contains(&new_id) {
            self.open_notebook_ids.push(new_id.clone());
        }
        self.release_cover_thumb_cache();
        self.active_notebook_id = Some(new_id);
        self.current_page_index = 0;
    }

    pub(crate) fn render_library_view(&mut self, ctx: &egui::Context) {
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        let lang = self.settings.language;
        let pointer_released = ctx.input(|i| i.pointer.any_released());

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.library_drag_payload = None;
            if self.library_select_mode || !self.library_selected_ids.is_empty() {
                self.library_select_mode = false;
                self.library_selected_ids.clear();
            }
        }

        // Bersihkan ID terpilih bila buku sudah tidak ada di library
        self.library_selected_ids
            .retain(|id| self.library.notebooks.iter().any(|n| &n.id == id));

        let viewport_w = ctx.screen_rect().width();
        let compact_sidebar = self.library_sidebar_collapsed || viewport_w < 720.0;
        let sidebar_w = if compact_sidebar {
            SIDEBAR_LIBRARY_COLLAPSED
        } else {
            SIDEBAR_LIBRARY_WIDTH
        };

        let mut drop_to_root = false;
        let mut drop_to_favorites = false;
        let mut drop_to_trash = false;

        // Left Sidebar (My library + Open now + Utilities)
        egui::SidePanel::left("library_sidebar")
            .resizable(false)
            .exact_width(sidebar_w)
            .frame(
                egui::Frame::NONE
                    .fill(palette.bg_sidebar)
                    .stroke(Stroke::NONE)
                    .inner_margin(egui::Margin::symmetric(
                        if compact_sidebar {
                            SPACE_SM as i8
                        } else {
                            SPACE_MD as i8
                        },
                        SPACE_LG as i8,
                    )),
            )
            .show(ctx, |ui| {
                // Header Brand & Collapse Toggle
                ui.horizontal(|ui| {
                    if !compact_sidebar {
                        let (logo_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(24.0), Sense::hover());
                        paint_icon(
                            ui.painter(),
                            logo_rect.center(),
                            20.0,
                            palette.text_primary,
                            Icon::BrandNotebook,
                        );
                        ui.add_space(SPACE_XS);
                        ui.label(
                            ui_medium(ctx, "RustNotes", TYPE_HEADING).color(palette.text_primary),
                        );
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let toggle_icon = if compact_sidebar {
                            Icon::ChevronRight
                        } else {
                            Icon::ChevronLeft
                        };
                        let toggle_tip = if compact_sidebar {
                            lang.tr("Perluas sidebar", "Expand sidebar")
                        } else {
                            lang.tr("Perkecil sidebar", "Collapse sidebar")
                        };
                        if icon_button(
                            ui,
                            &palette,
                            toggle_icon,
                            false,
                            Vec2::splat(ROW_COMPACT),
                            14.0,
                        )
                        .on_hover_text(toggle_tip)
                        .clicked()
                        {
                            self.library_sidebar_collapsed = !self.library_sidebar_collapsed;
                        }
                    });
                });

                if !compact_sidebar {
                    ui.add_space(SPACE_2XL);
                    ui.label(
                        ui_medium(ctx, lang.tr("Pustaka saya", "My library"), TYPE_META)
                            .color(palette.text_muted),
                    );
                    ui.add_space(SPACE_SM);
                } else {
                    ui.add_space(SPACE_LG);
                }

                let btn_w = ui.available_width();
                let dragging_nb = matches!(
                    self.library_drag_payload,
                    Some(LibraryDragPayload::Notebooks(_))
                );
                let dragging_any = self.library_drag_payload.is_some();

                let nav_btn = |ui: &mut egui::Ui,
                               id_salt: &str,
                               selected: bool,
                               icon: Icon,
                               label: &str,
                               count: Option<usize>,
                               accept_drop: bool,
                               drop_hint: Option<&str>|
                 -> (bool, bool) {
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(btn_w, ROW_DEFAULT), Sense::click());
                    let is_drop_hover = accept_drop && resp.hovered();
                    let anim_active = ui.ctx().animate_bool_with_time(
                        ui.make_persistent_id(id_salt),
                        selected || is_drop_hover,
                        0.15,
                    );
                    let bg = if is_drop_hover || selected {
                        palette.accent_soft_bg
                    } else if resp.hovered() {
                        palette.bg_card_hover
                    } else {
                        Color32::TRANSPARENT
                    };
                    let text_color = if selected || is_drop_hover {
                        palette.accent_text
                    } else {
                        palette.text_primary
                    };
                    let icon_color = if selected || is_drop_hover {
                        palette.accent_text
                    } else if icon == Icon::BookmarkRibbon && anim_active > 0.0 {
                        palette.ribbon
                    } else {
                        palette.text_secondary
                    };
                    ui.painter().rect_filled(rect, RADIUS_MD, bg);
                    if is_drop_hover {
                        ui.painter().rect_stroke(
                            rect,
                            RADIUS_MD,
                            Stroke::new(1.0_f32, palette.accent),
                            StrokeKind::Inside,
                        );
                    }
                    if compact_sidebar {
                        paint_icon(ui.painter(), rect.center(), 16.0, icon_color, icon);
                    } else {
                        // Kolom ikon tetap 20px + gap 8px agar semua label sejajar satu kolom
                        let icon_center = Pos2::new(rect.left() + SPACE_MD + 8.0, rect.center().y);
                        paint_icon(ui.painter(), icon_center, 16.0, icon_color, icon);
                        ui.painter().text(
                            Pos2::new(rect.left() + SPACE_MD + 26.0, rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            label,
                            FontId::proportional(TYPE_BODY),
                            text_color,
                        );
                        if is_drop_hover && let Some(hint) = drop_hint {
                            ui.painter().text(
                                rect.right_center() - Vec2::new(SPACE_MD, 0.0),
                                egui::Align2::RIGHT_CENTER,
                                hint,
                                FontId::proportional(TYPE_META),
                                palette.accent_text,
                            );
                        } else if let Some(c) = count
                            && c > 0
                        {
                            ui.painter().text(
                                rect.right_center() - Vec2::new(SPACE_MD, 0.0),
                                egui::Align2::RIGHT_CENTER,
                                format!("{c}"),
                                FontId::monospace(TYPE_META),
                                palette.text_muted,
                            );
                        }
                    }
                    ui.add_space(SPACE_XS);
                    (resp.clicked(), is_drop_hover && pointer_released)
                };

                let docs_count = self.library.notebooks.iter().filter(|n| !n.trashed).count();
                let fav_count = self
                    .library
                    .notebooks
                    .iter()
                    .filter(|n| !n.trashed && n.favorite)
                    .count();
                let trash_count = self.library.notebooks.iter().filter(|n| n.trashed).count();

                let (recent_click, _) = nav_btn(
                    ui,
                    "lib_nav_recent",
                    self.current_nav_view == NavView::Recent,
                    Icon::Clock,
                    lang.tr("Terbaru", "Recent"),
                    Some(docs_count),
                    false,
                    None,
                );
                if recent_click {
                    self.current_nav_view = NavView::Recent;
                    self.library_selected_ids.clear();
                    self.library_select_mode = false;
                }

                let (docs_click, docs_drop) = nav_btn(
                    ui,
                    "lib_nav_docs",
                    self.current_nav_view == NavView::Documents,
                    Icon::Folder,
                    lang.tr("Dokumen", "Documents"),
                    Some(docs_count),
                    dragging_any,
                    Some(lang.tr("Ke Root", "To Root")),
                );
                if docs_click {
                    self.current_nav_view = NavView::Documents;
                    self.library_selected_ids.clear();
                    self.library_select_mode = false;
                }
                if docs_drop {
                    drop_to_root = true;
                }

                let (fav_click, fav_drop) = nav_btn(
                    ui,
                    "lib_nav_fav",
                    self.current_nav_view == NavView::Favorites,
                    Icon::BookmarkRibbon,
                    lang.tr("Favorit", "Favorites"),
                    Some(fav_count),
                    dragging_nb,
                    Some(lang.tr("Favorit", "Favorite")),
                );
                if fav_click {
                    self.current_nav_view = NavView::Favorites;
                    self.library_selected_ids.clear();
                    self.library_select_mode = false;
                }
                if fav_drop {
                    drop_to_favorites = true;
                }

                let (trash_click, trash_drop) = nav_btn(
                    ui,
                    "lib_nav_trash",
                    self.current_nav_view == NavView::Trash,
                    Icon::Trash,
                    lang.tr("Sampah", "Trash"),
                    Some(trash_count),
                    dragging_nb,
                    Some(lang.tr("Ke Sampah", "To Trash")),
                );
                if trash_click {
                    self.current_nav_view = NavView::Trash;
                    self.library_selected_ids.clear();
                    self.library_select_mode = false;
                }
                if trash_drop {
                    drop_to_trash = true;
                }

                // Daftar dokumen yang sedang terbuka pada Sidebar (`Open now`)
                if !compact_sidebar && !self.open_notebook_ids.is_empty() {
                    ui.add_space(SPACE_XL);
                    ui.label(
                        ui_medium(ctx, lang.tr("Sedang dibuka", "Open now"), TYPE_META)
                            .color(palette.text_muted),
                    );
                    ui.add_space(SPACE_SM);
                    let mut reopen_id = None;
                    let mut close_tab_id = None;
                    let open_ids = self.open_notebook_ids.clone();
                    for id in open_ids.into_iter().take(6) {
                        if let Some(nb) = self
                            .library
                            .notebooks
                            .iter()
                            .find(|n| n.id == id && !n.trashed)
                        {
                            let row_w = ui.available_width();
                            let (row_rect, row_resp) = ui
                                .allocate_exact_size(Vec2::new(row_w, ROW_COMPACT), Sense::click());
                            let close_rect = Rect::from_center_size(
                                row_rect.right_center() - Vec2::new(14.0, 0.0),
                                Vec2::splat(20.0),
                            );
                            if row_resp.hovered() {
                                ui.painter().rect_filled(
                                    row_rect,
                                    RADIUS_MD,
                                    palette.bg_card_hover,
                                );
                            }
                            let icon_c =
                                Pos2::new(row_rect.left() + SPACE_MD + 4.0, row_rect.center().y);
                            paint_icon(
                                ui.painter(),
                                icon_c,
                                14.0,
                                palette.text_secondary,
                                Icon::FileText,
                            );
                            let font = FontId::proportional(TYPE_SECONDARY);
                            let fitted = fit_title_to_width(
                                ui.painter(),
                                &nb.title,
                                &font,
                                palette.text_primary,
                                (row_w - 60.0).max(40.0),
                            );
                            ui.painter().text(
                                Pos2::new(row_rect.left() + SPACE_MD + 20.0, row_rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                fitted,
                                font,
                                palette.text_primary,
                            );
                            let close_hovered = ctx
                                .input(|i| i.pointer.hover_pos())
                                .is_some_and(|p| close_rect.contains(p));
                            if close_hovered {
                                ui.painter().rect_filled(
                                    close_rect,
                                    RADIUS_SM,
                                    palette.btn_neutral_hover,
                                );
                            }
                            paint_icon(
                                ui.painter(),
                                close_rect.center(),
                                11.0,
                                if close_hovered {
                                    palette.danger
                                } else {
                                    palette.text_muted
                                },
                                Icon::Close,
                            );
                            if row_resp.clicked() {
                                if close_hovered {
                                    close_tab_id = Some(id.clone());
                                } else {
                                    reopen_id = Some(id.clone());
                                }
                            }
                            ui.add_space(2.0);
                        }
                    }
                    if let Some(id) = close_tab_id {
                        if self.active_notebook_id.as_deref() == Some(id.as_str()) {
                            self.active_notebook_id = None;
                        }
                        if self.dirty_notebooks.contains(&id) {
                            self.force_save_notebook(&id);
                        }
                        self.open_notebook_ids.retain(|i| i != &id);
                        self.unload_notebook(&id);
                        self.canvas_state.remove_notebook_textures(&id);
                        if self.open_notebook_ids.is_empty() {
                            self.canvas_state.release_editor_caches();
                        }
                    } else if let Some(id) = reopen_id
                        && self.ensure_notebook_loaded(&id)
                    {
                        self.release_cover_thumb_cache();
                        self.active_notebook_id = Some(id);
                        self.current_page_index = 0;
                    }
                }

                // Bottom Sidebar: Keyboard Shortcuts + Backup Import/Export + Local storage info
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    if !compact_sidebar {
                        ui.label(
                            ui_mono("%LOCALAPPDATA%\\RustNotes", TYPE_META)
                                .color(palette.text_muted),
                        );
                        ui.add_space(SPACE_SM);
                    }

                    let sidebar_util_btn =
                        |ui: &mut egui::Ui, icon: Icon, label: &str, hover: &str| -> bool {
                            let resp = if compact_sidebar {
                                icon_button(
                                    ui,
                                    &palette,
                                    icon,
                                    false,
                                    Vec2::new(btn_w, ROW_COMPACT),
                                    15.0,
                                )
                            } else {
                                let (rect, resp) = ui.allocate_exact_size(
                                    Vec2::new(btn_w, ROW_COMPACT),
                                    Sense::click(),
                                );
                                if ui.is_rect_visible(rect) {
                                    let hovered = resp.hovered();
                                    ui.painter().rect(
                                        rect,
                                        RADIUS_MD,
                                        if hovered {
                                            palette.btn_neutral_hover
                                        } else {
                                            palette.btn_neutral_bg
                                        },
                                        Stroke::NONE,
                                        StrokeKind::Inside,
                                    );
                                    paint_icon(
                                        ui.painter(),
                                        Pos2::new(rect.left() + SPACE_MD + 6.0, rect.center().y),
                                        15.0,
                                        palette.text_secondary,
                                        icon,
                                    );
                                    ui.painter().text(
                                        Pos2::new(rect.left() + SPACE_MD + 22.0, rect.center().y),
                                        egui::Align2::LEFT_CENTER,
                                        label,
                                        FontId::proportional(TYPE_META),
                                        palette.btn_neutral_text,
                                    );
                                }
                                resp
                            };
                            resp.on_hover_text(hover).clicked()
                        };

                    if sidebar_util_btn(
                        ui,
                        Icon::Keyboard,
                        lang.tr("Pintasan Keyboard", "Keyboard Shortcuts"),
                        lang.tr(
                            "Buka pengaturan pintasan keyboard & stylus (F1)",
                            "Open keyboard shortcut & stylus settings (F1)",
                        ),
                    ) {
                        self.show_shortcut_modal = true;
                    }
                    ui.add_space(SPACE_XS);

                    if sidebar_util_btn(
                        ui,
                        Icon::Upload,
                        lang.tr("Ekspor Cadangan (.json)", "Export Backup (.json)"),
                        lang.tr(
                            "Ekspor seluruh pustaka ke berkas cadangan JSON",
                            "Export entire library to a JSON backup file",
                        ),
                    ) && let Some(path) = rfd::FileDialog::new()
                        .set_file_name("RustNotes-backup.json")
                        .save_file()
                    {
                        let mut export_lib = crate::model::Library {
                            schema_version: self.library.schema_version,
                            notebooks: Vec::with_capacity(self.library.notebooks.len()),
                            folders: self.library.folders.clone(),
                        };
                        for nb in &self.library.notebooks {
                            if self.lazy_notebook_metas.contains_key(&nb.id) {
                                if let Ok(mut disk_nb) = crate::storage::load_notebook_from_dir(
                                    &self.storage_dir,
                                    &nb.id,
                                ) {
                                    disk_nb.title = nb.title.clone();
                                    disk_nb.cover_color = nb.cover_color.clone();
                                    disk_nb.folder_id = nb.folder_id.clone();
                                    disk_nb.trashed = nb.trashed;
                                    disk_nb.favorite = nb.favorite;
                                    disk_nb.updated_at = disk_nb.updated_at.max(nb.updated_at);
                                    export_lib.notebooks.push(disk_nb);
                                } else {
                                    export_lib.notebooks.push(nb.clone());
                                }
                            } else {
                                export_lib.notebooks.push(nb.clone());
                            }
                        }
                        match serde_json::to_string_pretty(&export_lib) {
                            Ok(data) => {
                                if let Err(e) =
                                    crate::storage::atomic_write_file(&path, &data, None)
                                {
                                    self.set_toast_error(format!(
                                        "{}: {e}",
                                        lang.tr(
                                            "Gagal mengekspor cadangan",
                                            "Failed to export backup"
                                        )
                                    ));
                                } else {
                                    self.set_toast_success(lang.tr(
                                        "Cadangan pustaka berhasil diekspor",
                                        "Library backup exported",
                                    ));
                                }
                            }
                            Err(e) => {
                                self.set_toast_error(format!(
                                    "{}: {e}",
                                    lang.tr(
                                        "Gagal memproses data cadangan",
                                        "Failed to serialize backup data"
                                    )
                                ));
                            }
                        }
                    }
                    ui.add_space(SPACE_XS);

                    if sidebar_util_btn(
                        ui,
                        Icon::Download,
                        lang.tr("Impor Cadangan (.json)", "Import Backup (.json)"),
                        lang.tr(
                            "Impor cadangan pustaka dari berkas JSON",
                            "Import library backup from a JSON file",
                        ),
                    ) && let Some(path) = rfd::FileDialog::new()
                        .add_filter("JSON", &["json"])
                        .pick_file()
                        && let Err(e) = self.import_library_backup_from_path(&path)
                    {
                        self.set_toast_error(format!(
                            "{}: {e}",
                            lang.tr("Gagal mengimpor cadangan", "Failed to import backup")
                        ));
                    }
                });
            });

        // Apply sidebar drag drops immediately before rendering content
        if let Some(payload) = self.library_drag_payload.clone()
            && pointer_released
            && (drop_to_root || drop_to_favorites || drop_to_trash)
        {
            match payload {
                LibraryDragPayload::Notebooks(ids) => {
                    if drop_to_root {
                        let moved = self.move_notebooks_to_folder(&ids, None);
                        if moved > 0 {
                            self.set_toast_success(match lang {
                                AppLanguage::Indonesian => {
                                    format!("{moved} buku dipindahkan ke Semua Dokumen")
                                }
                                AppLanguage::English => {
                                    format!("Moved {moved} notebook(s) to All Documents")
                                }
                            });
                        }
                    } else if drop_to_favorites {
                        let mut changed = 0usize;
                        for nb in &mut self.library.notebooks {
                            if ids.contains(&nb.id) && !nb.favorite {
                                nb.favorite = true;
                                changed += 1;
                            }
                        }
                        if changed > 0 {
                            self.persist_library();
                            self.set_toast_success(match lang {
                                AppLanguage::Indonesian => {
                                    format!("{changed} buku ditambahkan ke Favorit")
                                }
                                AppLanguage::English => {
                                    format!("Added {changed} notebook(s) to Favorites")
                                }
                            });
                        }
                    } else if drop_to_trash {
                        let mut changed = 0usize;
                        for nb in &mut self.library.notebooks {
                            if ids.contains(&nb.id) && !nb.trashed {
                                nb.trashed = true;
                                changed += 1;
                            }
                        }
                        if changed > 0 {
                            self.library_selected_ids.clear();
                            self.library_select_mode = false;
                            self.persist_library();
                            self.set_toast_info(match lang {
                                AppLanguage::Indonesian => {
                                    format!("{changed} buku dipindahkan ke Sampah")
                                }
                                AppLanguage::English => {
                                    format!("Moved {changed} notebook(s) to Trash")
                                }
                            });
                        }
                    }
                }
                LibraryDragPayload::Folder(fid) => {
                    if drop_to_root && self.move_folder_to_parent(&fid, None) {
                        self.set_toast_success(lang.tr(
                            "Folder dipindahkan ke Semua Dokumen",
                            "Folder moved to All Documents",
                        ));
                    }
                }
            }
            self.library_drag_payload = None;
        }

        // Main Library Central Panel
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(palette.bg_panel)
                    .inner_margin(egui::Margin::symmetric(SPACE_2XL as i8, SPACE_XL as i8)),
            )
            .show(ctx, |ui| {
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
                                    let (s_rect, _) = ui
                                        .allocate_exact_size(Vec2::splat(16.0), Sense::hover());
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
                                        .on_hover_text(
                                            lang.tr("Hapus pencarian", "Clear search"),
                                        )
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

                        if icon_text_button(
                            ui,
                            &palette,
                            Icon::Globe,
                            lang.badge(),
                            false,
                            64.0,
                        )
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
                        if primary_action_button(
                            ui,
                            &palette,
                            lang.tr("Buku Baru", "New Notebook"),
                            116.0,
                        )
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

                // --- DIRECTORY PATH & INTERACTIVE DROP-TARGET BREADCRUMB BAR ---
                let mut nav_target_folder: Option<Option<String>> = None;
                let mut drop_to_folder: Option<Option<String>> = None;
                let dragging_any = self.library_drag_payload.is_some();

                if self.current_nav_view == NavView::Documents {
                    let chain = folder_breadcrumb_chain(
                        &self.library.folders,
                        self.current_folder_id.as_deref(),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(SPACE_SM, SPACE_XS);

                        if self.current_folder_id.is_some() {
                            let parent_of_cur = self
                                .current_folder_id
                                .as_deref()
                                .and_then(|cid| {
                                    self.library.folders.iter().find(|f| f.id == cid)
                                })
                                .and_then(|f| f.parent_id.clone());
                            if icon_button(
                                ui,
                                &palette,
                                Icon::ArrowUp,
                                false,
                                Vec2::splat(28.0),
                                14.0,
                            )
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
                                drop_to_folder = Some(None);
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
                                    drop_to_folder = Some(Some(fid.clone()));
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

                // Filter Subfolder untuk directory aktif
                let query = self.search_query.trim().to_lowercase();
                let current_subfolders: Vec<crate::model::Folder> =
                    if self.current_nav_view == NavView::Documents && query.is_empty() {
                        let mut subs: Vec<_> = self
                            .library
                            .folders
                            .iter()
                            .filter(|f| f.parent_id == self.current_folder_id)
                            .cloned()
                            .collect();
                        subs.sort_by(|a, b| cmp_ascii_case_insensitive(&a.name, &b.name));
                        subs
                    } else {
                        Vec::new()
                    };

                // Kumpulkan & urutkan daftar buku catatan sesuai nav view, filter, dan pencarian
                let mut notebooks_to_show: Vec<(usize, Option<String>)> = Vec::new();
                for (i, n) in self.library.notebooks.iter().enumerate() {
                    let matches_view = match self.current_nav_view {
                        NavView::Recent => !n.trashed,
                        NavView::Documents => {
                            !n.trashed
                                && ((query.is_empty() && n.folder_id == self.current_folder_id)
                                    || !query.is_empty())
                        }
                        NavView::Favorites => !n.trashed && n.favorite,
                        NavView::Trash => n.trashed,
                    };
                    if !matches_view {
                        continue;
                    }
                    let matches_filter = match self.library_filter {
                        LibraryFilter::All => true,
                        LibraryFilter::PdfOnly => self.notebook_has_pdf_pages(n),
                        LibraryFilter::FavoritesOnly => n.favorite,
                    };
                    if !matches_filter {
                        continue;
                    }

                    if query.is_empty() || n.title.to_lowercase().contains(&query) {
                        notebooks_to_show.push((i, None));
                    } else {
                        let mut found_snippet = None;
                        for (p_idx, page) in n.pages.iter().enumerate() {
                            if !page.ocr_text.is_empty()
                                && page.ocr_text.to_lowercase().contains(&query)
                            {
                                let snip: String = page.ocr_text.chars().take(28).collect();
                                found_snippet = Some(format!(
                                    "OCR {} {}: \"{snip}\"",
                                    lang.tr("Hal.", "Page"),
                                    p_idx + 1
                                ));
                                break;
                            }
                            for obj in &page.objects {
                                match obj {
                                    crate::model::DrawObject::Text { text, .. }
                                    | crate::model::DrawObject::StickyNote { text, .. }
                                        if text.to_lowercase().contains(&query) =>
                                    {
                                        let snip: String = text.chars().take(28).collect();
                                        found_snippet = Some(format!(
                                            "{} {}: \"{snip}\"",
                                            lang.tr("Hal.", "Page"),
                                            p_idx + 1
                                        ));
                                        break;
                                    }
                                    crate::model::DrawObject::Shape {
                                        label: Some(lbl), ..
                                    } if lbl.text.to_lowercase().contains(&query) => {
                                        let snip: String = lbl.text.chars().take(28).collect();
                                        found_snippet = Some(format!(
                                            "{} {}: \"{snip}\"",
                                            lang.tr("Hal.", "Page"),
                                            p_idx + 1
                                        ));
                                        break;
                                    }
                                    _ => {}
                                }
                            }
                            if found_snippet.is_some() {
                                break;
                            }
                        }
                        if let Some(snippet) = found_snippet {
                            notebooks_to_show.push((i, Some(snippet)));
                        }
                    }
                }

                let effective_sort = if self.current_nav_view == NavView::Recent
                    && self.library_sort_by == LibrarySortBy::LastModified
                {
                    LibrarySortBy::LastModified
                } else {
                    self.library_sort_by
                };
                sort_notebook_items_with_counts(
                    &self.library.notebooks,
                    &mut notebooks_to_show,
                    effective_sort,
                    |nb| Self::notebook_page_count_from_map(&self.lazy_notebook_metas, nb),
                );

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
                                        ctx,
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
                                                let was_lazy =
                                                    !self.is_notebook_loaded(orig_id);
                                                if !self.ensure_notebook_loaded(orig_id) {
                                                    continue;
                                                }
                                                if let Some(orig) = self
                                                    .library
                                                    .notebooks
                                                    .iter()
                                                    .find(|n| &n.id == orig_id)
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
                                                if was_lazy
                                                    && !self.open_notebook_ids.contains(orig_id)
                                                {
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

                // --- AREA KONTEN TERPADU DALAM SATU VERTICAL SCROLL AREA (ANTI-OVERLAP) ---
                let mut action_open_folder: Option<String> = None;
                let mut action_rename_folder: Option<(String, String, Color32)> = None;
                let mut action_delete_folder: Option<String> = None;

                let mut to_open: Option<String> = None;
                let mut to_toggle_select: Option<String> = None;
                let mut to_toggle_fav: Option<usize> = None;
                let mut to_rename_nb: Option<(String, String, Color32)> = None;
                let mut to_trash: Option<usize> = None;
                let mut to_restore: Option<usize> = None;
                let mut to_delete_perm: Option<(String, String)> = None;
                let mut to_duplicate: Option<usize> = None;
                let mut action_move_nb: Option<String> = None;
                let mut to_export_zip: Option<(String, String)> = None;
                let mut start_drag: Option<LibraryDragPayload> = None;

                let now_ms = chrono::Utc::now().timestamp_millis();
                let show_folder_badge = self.current_nav_view == NavView::Recent
                    || self.current_nav_view == NavView::Favorites
                    || !query.is_empty();

                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let avail_w = ui.available_width().max(120.0);

                        // 1. Subfolders Grid (Responsif per baris, juga Drop Target untuk Drag & Drop!)
                        if !current_subfolders.is_empty() {
                            ui.label(
                                ui_medium(ctx, lang.tr("Folder", "Folders"), TYPE_META)
                                    .color(palette.text_muted),
                            );
                            ui.add_space(SPACE_SM);

                            let folder_gap = SPACE_MD;
                            let (f_cols, f_card_w) = compute_folder_grid(avail_w, 0.0, folder_gap);
                            let f_card_h = 68.0;

                            let mut folder_nb_counts: std::collections::HashMap<&str, usize> =
                                std::collections::HashMap::new();
                            for n in &self.library.notebooks {
                                if !n.trashed
                                    && let Some(fid) = n.folder_id.as_deref()
                                {
                                    *folder_nb_counts.entry(fid).or_insert(0) += 1;
                                }
                            }
                            let mut folder_sub_counts: std::collections::HashMap<&str, usize> =
                                std::collections::HashMap::new();
                            for f in &self.library.folders {
                                if let Some(pid) = f.parent_id.as_deref() {
                                    *folder_sub_counts.entry(pid).or_insert(0) += 1;
                                }
                            }

                            for row in current_subfolders.chunks(f_cols) {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = folder_gap;
                                    for folder in row {
                                        let item_cnt = folder_nb_counts
                                            .get(folder.id.as_str())
                                            .copied()
                                            .unwrap_or(0);
                                        let sub_cnt = folder_sub_counts
                                            .get(folder.id.as_str())
                                            .copied()
                                            .unwrap_or(0);

                                        let (rect, resp) = ui.allocate_exact_size(
                                            Vec2::new(f_card_w, f_card_h),
                                            Sense::click_and_drag(),
                                        );
                                        let can_accept_drop = match &self.library_drag_payload {
                                            Some(LibraryDragPayload::Notebooks(_)) => true,
                                            Some(LibraryDragPayload::Folder(src_fid)) => {
                                                src_fid != &folder.id
                                                    && can_move_folder_into(
                                                        &self.library.folders,
                                                        src_fid,
                                                        Some(&folder.id),
                                                    )
                                            }
                                            None => false,
                                        };
                                        let is_drop_target = can_accept_drop && resp.hovered();

                                        if resp.drag_started() {
                                            start_drag =
                                                Some(LibraryDragPayload::Folder(folder.id.clone()));
                                        }
                                        if is_drop_target && pointer_released {
                                            drop_to_folder = Some(Some(folder.id.clone()));
                                        }

                                        if ui.clip_rect().expand(200.0).intersects(rect) {
                                            let painter = ui.painter_at(rect);
                                            let bg_col = if is_drop_target {
                                                palette.bg_card_selected
                                            } else if resp.hovered() {
                                                palette.bg_card_hover
                                            } else {
                                                palette.bg_card
                                            };
                                            painter.rect_filled(rect, RADIUS_LG, bg_col);
                                            if is_drop_target {
                                                painter.rect_stroke(
                                                    rect,
                                                    RADIUS_LG,
                                                    Stroke::new(1.5_f32, palette.accent),
                                                    StrokeKind::Inside,
                                                );
                                            }
                                            painter.rect_filled(
                                                Rect::from_min_size(
                                                    rect.min,
                                                    Vec2::new(rect.width(), 4.0),
                                                ),
                                                CornerRadius {
                                                    nw: 12,
                                                    ne: 12,
                                                    se: 0,
                                                    sw: 0,
                                                },
                                                folder.color.to_color32(),
                                            );

                                            paint_icon(
                                                &painter,
                                                Pos2::new(rect.left() + 20.0, rect.center().y),
                                                18.0,
                                                palette.text_secondary,
                                                Icon::Folder,
                                            );

                                            let name_font = FontId::proportional(TYPE_BODY);
                                            let fitted_name = fit_title_to_width(
                                                &painter,
                                                &folder.name,
                                                &name_font,
                                                palette.text_primary,
                                                (f_card_w - 52.0).max(40.0),
                                            );
                                            painter.text(
                                                rect.left_top() + Vec2::new(40.0, 16.0),
                                                egui::Align2::LEFT_TOP,
                                                fitted_name,
                                                name_font,
                                                palette.text_primary,
                                            );

                                            let sub_label = if is_drop_target {
                                                lang.tr("Lepas di sini", "Drop here").to_string()
                                            } else if sub_cnt > 0 {
                                                match lang {
                                                    AppLanguage::Indonesian => {
                                                        format!("{item_cnt} buku · {sub_cnt} folder")
                                                    }
                                                    AppLanguage::English => {
                                                        format!("{item_cnt} notes · {sub_cnt} folders")
                                                    }
                                                }
                                            } else {
                                                match lang {
                                                    AppLanguage::Indonesian => {
                                                        format!("{item_cnt} buku")
                                                    }
                                                    AppLanguage::English => {
                                                        format!("{item_cnt} items")
                                                    }
                                                }
                                            };
                                            painter.text(
                                                rect.left_top() + Vec2::new(40.0, 38.0),
                                                egui::Align2::LEFT_TOP,
                                                sub_label,
                                                FontId::proportional(TYPE_META),
                                                if is_drop_target {
                                                    palette.accent_text
                                                } else {
                                                    palette.text_muted
                                                },
                                            );
                                        }

                                        if resp.clicked() && !dragging_any {
                                            action_open_folder = Some(folder.id.clone());
                                        }
                                        resp.context_menu(|ui| {
                                            if ui
                                                .button(lang.tr("Buka Folder", "Open Folder"))
                                                .clicked()
                                            {
                                                action_open_folder = Some(folder.id.clone());
                                                ui.close_menu();
                                            }
                                            if ui
                                                .button(lang.tr(
                                                    "Ubah Nama & Warna",
                                                    "Rename & Color",
                                                ))
                                                .clicked()
                                            {
                                                action_rename_folder = Some((
                                                    folder.id.clone(),
                                                    folder.name.clone(),
                                                    folder.color.to_color32(),
                                                ));
                                                ui.close_menu();
                                            }
                                            ui.separator();
                                            if ui
                                                .button(
                                                    RichText::new(lang.tr(
                                                        "Hapus Folder",
                                                        "Delete Folder",
                                                    ))
                                                    .color(palette.danger),
                                                )
                                                .clicked()
                                            {
                                                action_delete_folder = Some(folder.id.clone());
                                                ui.close_menu();
                                            }
                                        });
                                    }
                                });
                                ui.add_space(SPACE_MD);
                            }
                            ui.add_space(SPACE_SM);
                        }

                        // 2. Context-aware Empty State
                        if notebooks_to_show.is_empty() {
                            if current_subfolders.is_empty() {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(64.0);
                                    let (empty_icon, empty_title, empty_sub, show_create_cta) =
                                        if !query.is_empty() {
                                            (
                                                Icon::Search,
                                                lang.tr(
                                                    "Tidak ditemukan hasil cocok",
                                                    "No matching notes found",
                                                ),
                                                lang.tr(
                                                    "Coba kata kunci lain atau bersihkan kolom pencarian",
                                                    "Try a different keyword or clear the search filter",
                                                ),
                                                false,
                                            )
                                        } else if self.current_nav_view == NavView::Trash {
                                            (
                                                Icon::Trash,
                                                lang.tr("Sampah kosong", "Trash is empty"),
                                                lang.tr(
                                                    "Buku catatan yang dihapus akan tampil di sini sebelum dihapus permanen",
                                                    "Deleted notebooks appear here before permanent removal",
                                                ),
                                                false,
                                            )
                                        } else if self.current_nav_view == NavView::Favorites {
                                            (
                                                Icon::BookmarkRibbon,
                                                lang.tr(
                                                    "Belum ada buku favorit",
                                                    "No favorite notebooks yet",
                                                ),
                                                lang.tr(
                                                    "Tandai buku penting dengan pita pembatas untuk akses cepat",
                                                    "Bookmark important notebooks with the ribbon for quick access",
                                                ),
                                                false,
                                            )
                                        } else {
                                            (
                                                Icon::BrandNotebook,
                                                lang.tr(
                                                    "Belum ada buku catatan",
                                                    "No notebooks yet",
                                                ),
                                                lang.tr(
                                                    "Buat buku catatan baru atau seret berkas PDF ke jendela ini",
                                                    "Create a new notebook or drop a PDF file into this window",
                                                ),
                                                true,
                                            )
                                        };
                                    let (ill_rect, _) =
                                        ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                                    paint_empty_state_illustration(
                                        ui.painter(),
                                        ill_rect.center(),
                                        &palette,
                                        empty_icon,
                                    );
                                    ui.add_space(SPACE_MD);
                                    ui.label(
                                        ui_medium(ctx, empty_title, TYPE_HEADING)
                                            .color(palette.text_primary),
                                    );
                                    ui.add_space(SPACE_XS);
                                    ui.label(
                                        RichText::new(empty_sub)
                                            .size(TYPE_SECONDARY)
                                            .color(palette.text_muted),
                                    );
                                    if show_create_cta {
                                        ui.add_space(SPACE_LG);
                                        if primary_action_button(
                                            ui,
                                            &palette,
                                            lang.tr("Buat Buku Catatan", "Create Notebook"),
                                            156.0,
                                        )
                                        .clicked()
                                        {
                                            self.show_new_notebook_modal = true;
                                            self.new_notebook_title.clear();
                                        }
                                    }
                                });
                            }
                            return;
                        }

                        if !current_subfolders.is_empty() {
                            ui.label(
                                ui_medium(ctx, lang.tr("Buku Catatan", "Notebooks"), TYPE_META)
                                    .color(palette.text_muted),
                            );
                            ui.add_space(SPACE_SM);
                        }

                        let ctrl_held =
                            ctx.input(|i| i.modifiers.command || i.modifiers.ctrl);

                        let show_nb_context_menu =
                            |ui: &mut egui::Ui,
                             orig_idx: usize,
                             note: &Notebook,
                             to_restore: &mut Option<usize>,
                             to_delete_perm: &mut Option<(String, String)>,
                             to_open: &mut Option<String>,
                             to_rename_nb: &mut Option<(String, String, Color32)>,
                             to_toggle_fav: &mut Option<usize>,
                             to_duplicate: &mut Option<usize>,
                             action_move_nb: &mut Option<String>,
                             to_export_zip: &mut Option<(String, String)>,
                             to_trash: &mut Option<usize>| {
                                if note.trashed {
                                    if ui
                                        .button(lang.tr("Pulihkan Buku", "Restore Notebook"))
                                        .clicked()
                                    {
                                        *to_restore = Some(orig_idx);
                                        ui.close_menu();
                                    }
                                    if ui
                                        .button(
                                            RichText::new(
                                                lang.tr("Hapus Permanen", "Delete Permanently"),
                                            )
                                            .color(palette.danger),
                                        )
                                        .clicked()
                                    {
                                        *to_delete_perm =
                                            Some((note.id.clone(), note.title.clone()));
                                        ui.close_menu();
                                    }
                                } else {
                                    if ui.button(lang.tr("Buka", "Open")).clicked() {
                                        *to_open = Some(note.id.clone());
                                        ui.close_menu();
                                    }
                                    if ui
                                        .button(lang.tr(
                                            "Ubah Nama & Sampul",
                                            "Rename & Edit Cover",
                                        ))
                                        .clicked()
                                    {
                                        *to_rename_nb = Some((
                                            note.id.clone(),
                                            note.title.clone(),
                                            note.cover_color.to_color32(),
                                        ));
                                        ui.close_menu();
                                    }
                                    let fav_text = if note.favorite {
                                        lang.tr("Hapus dari Favorit", "Remove Favorite")
                                    } else {
                                        lang.tr("Tambah ke Favorit", "Add to Favorites")
                                    };
                                    if ui.button(fav_text).clicked() {
                                        *to_toggle_fav = Some(orig_idx);
                                        ui.close_menu();
                                    }
                                    if ui.button(lang.tr("Duplikasi", "Duplicate")).clicked() {
                                        *to_duplicate = Some(orig_idx);
                                        ui.close_menu();
                                    }
                                    ui.separator();
                                    if ui
                                        .button(lang.tr("Pindah ke Folder", "Move to Folder"))
                                        .clicked()
                                    {
                                        *action_move_nb = Some(note.id.clone());
                                        ui.close_menu();
                                    }
                                    ui.separator();
                                    if ui
                                        .button(lang.tr(
                                            "Ekspor sebagai .rnote",
                                            "Export as .rnote",
                                        ))
                                        .clicked()
                                    {
                                        *to_export_zip =
                                            Some((note.id.clone(), note.title.clone()));
                                        ui.close_menu();
                                    }
                                    ui.separator();
                                    if ui
                                        .button(
                                            RichText::new(
                                                lang.tr("Pindah ke Sampah", "Move to Trash"),
                                            )
                                            .color(palette.danger),
                                        )
                                        .clicked()
                                    {
                                        *to_trash = Some(orig_idx);
                                        ui.close_menu();
                                    }
                                }
                            };

                        match self.library_view_style {
                            LibraryViewStyle::Grid => {
                                let gap_x = SPACE_LG;
                                let metrics = compute_responsive_grid(
                                    avail_w, 0.0, gap_x, 132.0, 152.0, 184.0, 1.24,
                                );
                                let mut disk_loads_remaining =
                                    crate::app::document_ops::COVER_THUMB_MAX_DISK_LOADS_PER_FRAME;
                                let mut allow_backfill = true;
                                let mut needs_more_backfill = false;

                                for row in notebooks_to_show.chunks(metrics.cols) {
                                    ui.horizontal_top(|ui| {
                                        ui.spacing_mut().item_spacing.x = gap_x;
                                        for (orig_idx, snippet) in row {
                                            let (
                                                nb_id,
                                                nb_title,
                                                nb_trashed,
                                                nb_favorite,
                                                page_count,
                                                first_page_dims,
                                                paper_color_hint,
                                            ) = {
                                                let note = &self.library.notebooks[*orig_idx];
                                                let dims = Self::notebook_first_page_size_from_map(
                                                    &self.lazy_notebook_metas,
                                                    note,
                                                );
                                                let page_count = Self::notebook_page_count_from_map(
                                                    &self.lazy_notebook_metas,
                                                    note,
                                                );
                                                let paper_col = note
                                                    .pages
                                                    .first()
                                                    .map(|p| p.paper_color.to_color32())
                                                    .unwrap_or(Color32::from_rgb(252, 250, 245));
                                                (
                                                    note.id.clone(),
                                                    note.title.clone(),
                                                    note.trashed,
                                                    note.favorite,
                                                    page_count,
                                                    dims,
                                                    paper_col,
                                                )
                                            };
                                            let is_selected =
                                                self.library_selected_ids.contains(&nb_id);
                                            let is_being_dragged =
                                                match &self.library_drag_payload {
                                                    Some(LibraryDragPayload::Notebooks(ids)) => {
                                                        ids.contains(&nb_id)
                                                    }
                                                    _ => false,
                                                };

                                            ui.vertical(|ui| {
                                                ui.set_width(metrics.card_width);

                                                let (rect, resp) = ui.allocate_exact_size(
                                                    Vec2::new(
                                                        metrics.card_width,
                                                        metrics.card_height,
                                                    ),
                                                    Sense::click_and_drag(),
                                                );

                                                if resp.drag_started() && !nb_trashed {
                                                    let ids = if is_selected
                                                        && !self.library_selected_ids.is_empty()
                                                    {
                                                        self.library_selected_ids
                                                            .iter()
                                                            .cloned()
                                                            .collect()
                                                    } else {
                                                        vec![nb_id.clone()]
                                                    };
                                                    start_drag =
                                                        Some(LibraryDragPayload::Notebooks(ids));
                                                }

                                                let is_card_visible = ui
                                                    .clip_rect()
                                                    .expand(200.0)
                                                    .intersects(rect);
                                                let thumb = if is_card_visible {
                                                    let t = self.get_or_load_cover_thumb(
                                                        ctx,
                                                        &nb_id,
                                                        &mut disk_loads_remaining,
                                                        &mut allow_backfill,
                                                    );
                                                    if t.is_none()
                                                        && !self.cover_thumb_missing.contains(&nb_id)
                                                        && (disk_loads_remaining == 0
                                                            || !allow_backfill)
                                                    {
                                                        needs_more_backfill = true;
                                                    }
                                                    t
                                                } else {
                                                    None
                                                };

                                                let (page_w, page_h) = first_page_dims
                                                    .or_else(|| {
                                                        thumb.as_ref().map(|t| {
                                                            let s = t.size_vec2();
                                                            (s.x, s.y)
                                                        })
                                                    })
                                                    .unwrap_or((595.0, 842.0));
                                                let inner_slot =
                                                    page_preview_inner_slot(rect, page_count);
                                                let preview_rect = compute_page_preview_rect(
                                                    inner_slot, page_w, page_h,
                                                );
                                                let fav_rect = Rect::from_min_size(
                                                    Pos2::new(
                                                        preview_rect.right() - 28.0,
                                                        preview_rect.top() + 4.0,
                                                    ),
                                                    Vec2::splat(24.0),
                                                );
                                                let ptr_pos = ctx.input(|i| i.pointer.hover_pos());
                                                let card_hovered = resp.hovered()
                                                    || ptr_pos.is_some_and(|p| rect.contains(p));
                                                let fav_hovered =
                                                    ptr_pos.is_some_and(|p| fav_rect.contains(p));
                                                let mut handled_overlay_click = false;

                                                if is_card_visible {
                                                    let painter = ui.painter_at(rect);
                                                    let drawn_rect = draw_page_preview_card(
                                                        &painter,
                                                        rect,
                                                        page_w,
                                                        page_h,
                                                        page_count,
                                                        thumb.as_ref(),
                                                        paper_color_hint,
                                                        palette.is_dark,
                                                    );

                                                    let preview_rounding = CornerRadius::same(6);
                                                    if is_being_dragged {
                                                        painter.rect_filled(
                                                            drawn_rect,
                                                            preview_rounding,
                                                            Color32::from_rgba_unmultiplied(
                                                                0, 0, 0, 90,
                                                            ),
                                                        );
                                                    }

                                                    if is_selected {
                                                        painter.rect_stroke(
                                                            drawn_rect,
                                                            preview_rounding,
                                                            Stroke::new(2.0_f32, palette.accent),
                                                            StrokeKind::Inside,
                                                        );
                                                    }

                                                    // Selection Checkbox Badge
                                                    if self.library_select_mode || is_selected {
                                                        let cb_rect = Rect::from_min_size(
                                                            drawn_rect.left_top()
                                                                + Vec2::new(6.0, 6.0),
                                                            Vec2::splat(20.0),
                                                        );
                                                        painter.rect_filled(
                                                            cb_rect,
                                                            RADIUS_SM,
                                                            if is_selected {
                                                                palette.accent
                                                            } else {
                                                                Color32::from_rgba_unmultiplied(
                                                                    20, 20, 22, 180,
                                                                )
                                                            },
                                                        );
                                                        painter.rect_stroke(
                                                            cb_rect,
                                                            RADIUS_SM,
                                                            Stroke::new(1.0_f32, Color32::WHITE),
                                                            StrokeKind::Outside,
                                                        );
                                                        if is_selected {
                                                            paint_icon(
                                                                &painter,
                                                                cb_rect.center(),
                                                                12.0,
                                                                Color32::WHITE,
                                                                Icon::Check,
                                                            );
                                                        }
                                                    }

                                                    if (nb_favorite || card_hovered)
                                                        && !nb_trashed
                                                        && !self.library_select_mode
                                                    {
                                                        painter.rect_filled(
                                                            fav_rect,
                                                            RADIUS_SM,
                                                            Color32::from_rgba_unmultiplied(
                                                                20, 20, 22, 170,
                                                            ),
                                                        );
                                                        paint_icon(
                                                            &painter,
                                                            fav_rect.center(),
                                                            13.0,
                                                            if nb_favorite {
                                                                Color32::from_rgb(229, 182, 58)
                                                            } else {
                                                                Color32::WHITE
                                                            },
                                                            if nb_favorite {
                                                                Icon::BookmarkRibbonFilled
                                                            } else {
                                                                Icon::BookmarkRibbon
                                                            },
                                                        );
                                                    }
                                                }
                                                if card_hovered
                                                    && !nb_trashed
                                                    && !self.library_select_mode
                                                    && resp.clicked()
                                                    && fav_hovered
                                                {
                                                    to_toggle_fav = Some(*orig_idx);
                                                    handled_overlay_click = true;
                                                }

                                                if !handled_overlay_click && resp.clicked() {
                                                    if self.library_select_mode || ctrl_held {
                                                        to_toggle_select = Some(nb_id.clone());
                                                    } else if !nb_trashed {
                                                        to_open = Some(nb_id.clone());
                                                    }
                                                }

                                                let note = &self.library.notebooks[*orig_idx];
                                                resp.context_menu(|ui| {
                                                    show_nb_context_menu(
                                                        ui,
                                                        *orig_idx,
                                                        note,
                                                        &mut to_restore,
                                                        &mut to_delete_perm,
                                                        &mut to_open,
                                                        &mut to_rename_nb,
                                                        &mut to_toggle_fav,
                                                        &mut to_duplicate,
                                                        &mut action_move_nb,
                                                        &mut to_export_zip,
                                                        &mut to_trash,
                                                    );
                                                });

                                                ui.add_space(SPACE_SM);
                                                let title_font = FontId::proportional(TYPE_BODY);
                                                let card_title = fit_title_to_width(
                                                    ui.painter(),
                                                    &nb_title,
                                                    &title_font,
                                                    palette.text_primary,
                                                    metrics.card_width,
                                                );
                                                ui.label(
                                                    ui_medium(ctx, card_title, TYPE_BODY)
                                                        .color(palette.text_primary),
                                                );

                                                let page_str = if page_count == 1 {
                                                    lang.tr("hal.", "page")
                                                } else {
                                                    lang.tr("hal.", "pages")
                                                };
                                                let rel_time = format_relative_time(
                                                    note.updated_at,
                                                    now_ms,
                                                    lang,
                                                );
                                                ui.label(
                                                    ui_mono(
                                                        format!(
                                                            "{page_count} {page_str} · {rel_time}",
                                                        ),
                                                        TYPE_META,
                                                    )
                                                    .color(palette.text_muted),
                                                );
                                                if show_folder_badge && note.folder_id.is_some() {
                                                    let path_txt = folder_path_label(
                                                        &self.library.folders,
                                                        note.folder_id.as_deref(),
                                                        lang.tr("Dokumen", "Docs"),
                                                    );
                                                    let path_font =
                                                        FontId::proportional(TYPE_META);
                                                    let fitted_path = fit_title_to_width(
                                                        ui.painter(),
                                                        &path_txt,
                                                        &path_font,
                                                        palette.text_secondary,
                                                        metrics.card_width - 16.0,
                                                    );
                                                    ui.horizontal(|ui| {
                                                        ui.spacing_mut().item_spacing.x = SPACE_XS;
                                                        let (ic_r, _) = ui.allocate_exact_size(
                                                            Vec2::splat(12.0),
                                                            Sense::hover(),
                                                        );
                                                        paint_icon(
                                                            ui.painter(),
                                                            ic_r.center(),
                                                            11.0,
                                                            palette.text_muted,
                                                            Icon::Folder,
                                                        );
                                                        ui.label(
                                                            RichText::new(fitted_path)
                                                                .size(TYPE_META)
                                                                .color(palette.text_secondary),
                                                        );
                                                    });
                                                }
                                                if let Some(snip) = snippet {
                                                    ui.label(
                                                        RichText::new(snip)
                                                            .size(TYPE_META)
                                                            .color(palette.accent_text),
                                                    );
                                                }
                                            });
                                        }
                                    });
                                    ui.add_space(SPACE_LG);
                                }
                                if needs_more_backfill {
                                    ctx.request_repaint();
                                }
                            }
                            LibraryViewStyle::List => {
                                let row_w = avail_w;
                                let show_meta_cols = row_w >= 540.0;
                                for (orig_idx, snippet) in &notebooks_to_show {
                                    let note = &self.library.notebooks[*orig_idx];
                                    let nb_id = note.id.clone();
                                    let is_selected = self.library_selected_ids.contains(&nb_id);
                                    let row_h = if snippet.is_some() { 60.0 } else { 48.0 };

                                    let (rect, resp) = ui.allocate_exact_size(
                                        Vec2::new(row_w, row_h),
                                        Sense::click_and_drag(),
                                    );
                                    if resp.drag_started() && !note.trashed {
                                        let ids = if is_selected
                                            && !self.library_selected_ids.is_empty()
                                        {
                                            self.library_selected_ids.iter().cloned().collect()
                                        } else {
                                            vec![nb_id.clone()]
                                        };
                                        start_drag = Some(LibraryDragPayload::Notebooks(ids));
                                    }

                                    let fav_rect = Rect::from_center_size(
                                        rect.right_center() - Vec2::new(22.0, 0.0),
                                        Vec2::splat(24.0),
                                    );
                                    let ptr_pos = ctx.input(|i| i.pointer.hover_pos());
                                    let fav_hovered =
                                        ptr_pos.is_some_and(|p| fav_rect.contains(p));

                                    if ui.clip_rect().expand(200.0).intersects(rect) {
                                        let painter = ui.painter_at(rect);
                                        let row_bg = if is_selected {
                                            palette.bg_card_selected
                                        } else if resp.hovered() {
                                            palette.bg_card_hover
                                        } else {
                                            palette.bg_card
                                        };
                                        painter.rect_filled(rect, RADIUS_MD, row_bg);
                                        if is_selected {
                                            painter.rect_stroke(
                                                rect,
                                                RADIUS_MD,
                                                Stroke::new(1.5_f32, palette.border_accent),
                                                StrokeKind::Inside,
                                            );
                                        }
                                        // Cover color strip at left edge
                                        painter.rect_filled(
                                            Rect::from_min_size(rect.min, Vec2::new(6.0, row_h)),
                                            CornerRadius {
                                                nw: 8,
                                                ne: 0,
                                                se: 0,
                                                sw: 8,
                                            },
                                            note.cover_color.to_color32(),
                                        );

                                        let mut left_x = rect.left() + SPACE_LG;
                                        if self.library_select_mode || is_selected {
                                            let cb = Rect::from_center_size(
                                                Pos2::new(left_x + 8.0, rect.center().y),
                                                Vec2::splat(16.0),
                                            );
                                            painter.rect_filled(
                                                cb,
                                                RADIUS_SM,
                                                if is_selected {
                                                    palette.accent
                                                } else {
                                                    palette.btn_neutral_bg
                                                },
                                            );
                                            painter.rect_stroke(
                                                cb,
                                                RADIUS_SM,
                                                Stroke::new(1.0_f32, palette.border_strong),
                                                StrokeKind::Outside,
                                            );
                                            if is_selected {
                                                paint_icon(
                                                    &painter,
                                                    cb.center(),
                                                    11.0,
                                                    Color32::WHITE,
                                                    Icon::Check,
                                                );
                                            }
                                            left_x += 24.0;
                                        }

                                        let max_title_w = if show_meta_cols {
                                            (row_w - 288.0).max(120.0)
                                        } else {
                                            (row_w - 96.0).max(80.0)
                                        };
                                        let title_font = FontId::proportional(TYPE_BODY);
                                        let fitted_title = fit_title_to_width(
                                            &painter,
                                            &note.title,
                                            &title_font,
                                            palette.text_primary,
                                            max_title_w,
                                        );
                                        if let Some(snip) = snippet {
                                            painter.text(
                                                Pos2::new(left_x, rect.top() + 12.0),
                                                egui::Align2::LEFT_TOP,
                                                fitted_title,
                                                title_font,
                                                palette.text_primary,
                                            );
                                            painter.text(
                                                Pos2::new(left_x, rect.top() + 34.0),
                                                egui::Align2::LEFT_TOP,
                                                snip,
                                                FontId::proportional(TYPE_META),
                                                palette.accent_text,
                                            );
                                        } else {
                                            painter.text(
                                                Pos2::new(left_x, rect.center().y),
                                                egui::Align2::LEFT_CENTER,
                                                fitted_title,
                                                title_font,
                                                palette.text_primary,
                                            );
                                        }

                                        paint_icon(
                                            &painter,
                                            fav_rect.center(),
                                            15.0,
                                            if note.favorite {
                                                palette.ribbon
                                            } else if fav_hovered {
                                                palette.text_primary
                                            } else {
                                                palette.text_muted
                                            },
                                            if note.favorite {
                                                Icon::BookmarkRibbonFilled
                                            } else {
                                                Icon::BookmarkRibbon
                                            },
                                        );

                                        if show_meta_cols {
                                            let page_count = Self::notebook_page_count_from_map(
                                                &self.lazy_notebook_metas,
                                                note,
                                            );
                                            let page_str = if page_count == 1 {
                                                lang.tr("hal.", "page")
                                            } else {
                                                lang.tr("hal.", "pages")
                                            };
                                            let rel =
                                                format_relative_time(note.updated_at, now_ms, lang);
                                            let folder_txt = if note.folder_id.is_some() {
                                                format!(
                                                    "{} · ",
                                                    folder_path_label(
                                                        &self.library.folders,
                                                        note.folder_id.as_deref(),
                                                        lang.tr("Dokumen", "Docs"),
                                                    )
                                                )
                                            } else {
                                                String::new()
                                            };
                                            painter.text(
                                                rect.right_center() - Vec2::new(48.0, 0.0),
                                                egui::Align2::RIGHT_CENTER,
                                                format!(
                                                    "{folder_txt}{page_count} {page_str} · {rel}",
                                                ),
                                                FontId::monospace(TYPE_META),
                                                palette.text_muted,
                                            );
                                        }
                                    }

                                    if resp.clicked() {
                                        if fav_hovered && !note.trashed {
                                            to_toggle_fav = Some(*orig_idx);
                                        } else if self.library_select_mode || ctrl_held {
                                            to_toggle_select = Some(nb_id.clone());
                                        } else if !note.trashed {
                                            to_open = Some(nb_id.clone());
                                        }
                                    }

                                    resp.context_menu(|ui| {
                                        show_nb_context_menu(
                                            ui,
                                            *orig_idx,
                                            note,
                                            &mut to_restore,
                                            &mut to_delete_perm,
                                            &mut to_open,
                                            &mut to_rename_nb,
                                            &mut to_toggle_fav,
                                            &mut to_duplicate,
                                            &mut action_move_nb,
                                            &mut to_export_zip,
                                            &mut to_trash,
                                        );
                                    });
                                    ui.add_space(SPACE_SM);
                                }
                            }
                        }
                    });

                // --- PROSES MUTASI TERTUNDA (DEFERRED ACTIONS & DRAG DROP) ---
                if let Some(drag) = start_drag {
                    self.library_drag_payload = Some(drag);
                }

                if let Some(target_folder_opt) = drop_to_folder
                    && let Some(payload) = self.library_drag_payload.take()
                {
                    match payload {
                        LibraryDragPayload::Notebooks(ids) => {
                            let moved =
                                self.move_notebooks_to_folder(&ids, target_folder_opt.as_deref());
                            if moved > 0 {
                                self.set_toast_success(match lang {
                                    AppLanguage::Indonesian => {
                                        format!("{moved} buku catatan dipindahkan")
                                    }
                                    AppLanguage::English => {
                                        format!("Moved {moved} notebook(s)")
                                    }
                                });
                            }
                        }
                        LibraryDragPayload::Folder(fid) => {
                            if self.move_folder_to_parent(&fid, target_folder_opt.as_deref()) {
                                self.set_toast_success(lang.tr(
                                    "Folder berhasil dipindahkan",
                                    "Folder moved",
                                ));
                            }
                        }
                    }
                }

                if let Some(fid) = action_open_folder {
                    self.current_folder_id = Some(fid);
                    self.library_selected_ids.clear();
                }
                if let Some((fid, name, col)) = action_rename_folder {
                    self.renaming_folder_id = Some(fid);
                    self.rename_folder_name = name;
                    self.rename_folder_color = col;
                }
                if let Some(del_id) = action_delete_folder {
                    let parent = self
                        .library
                        .folders
                        .iter()
                        .find(|f| f.id == del_id)
                        .and_then(|f| f.parent_id.clone());
                    let mut moved_nb_ids = Vec::new();
                    for nb in &mut self.library.notebooks {
                        if nb.folder_id.as_deref() == Some(&del_id) {
                            nb.folder_id = parent.clone();
                            moved_nb_ids.push(nb.id.clone());
                        }
                    }
                    for id in moved_nb_ids {
                        self.mark_dirty(&id);
                    }
                    for f in &mut self.library.folders {
                        if f.parent_id.as_deref() == Some(&del_id) {
                            f.parent_id = parent.clone();
                        }
                    }
                    self.library.folders.retain(|f| f.id != del_id);
                    if self.current_folder_id.as_deref() == Some(&del_id) {
                        self.current_folder_id = parent;
                    }
                    self.persist_library();
                }

                if let Some(id) = to_toggle_select {
                    self.library_select_mode = true;
                    if self.library_selected_ids.contains(&id) {
                        self.library_selected_ids.remove(&id);
                    } else {
                        self.library_selected_ids.insert(id);
                    }
                }
                if let Some((id, title, col)) = to_rename_nb {
                    self.renaming_notebook_id = Some(id);
                    self.rename_notebook_title = title;
                    self.rename_notebook_cover = col;
                }
                if let Some(id) = action_move_nb {
                    self.moving_notebook_id = Some(id);
                }
                if let Some(id) = to_open
                    && self.ensure_notebook_loaded(&id)
                {
                    if !self.open_notebook_ids.contains(&id) {
                        self.open_notebook_ids.push(id.clone());
                    }
                    self.release_cover_thumb_cache();
                    self.active_notebook_id = Some(id);
                    self.current_page_index = 0;
                }
                if let Some(idx) = to_toggle_fav {
                    self.library.notebooks[idx].favorite = !self.library.notebooks[idx].favorite;
                    self.persist_library();
                }
                if let Some(idx) = to_duplicate {
                    let orig_id = self.library.notebooks[idx].id.clone();
                    let storage_dir = self.storage_dir.clone();
                    if self.dirty_notebooks.contains(&orig_id) {
                        self.force_save_notebook(&orig_id);
                    }
                    let was_lazy = !self.is_notebook_loaded(&orig_id);
                    if self.ensure_notebook_loaded(&orig_id) {
                        let mut clone = self.library.notebooks[idx].clone();
                        clone.id = uuid::Uuid::new_v4().to_string();
                        clone.title = format!("{} {}", clone.title, lang.tr("salinan", "copy"));
                        let clone_id = clone.id.clone();

                        match crate::storage::duplicate_notebook_storage(
                            &storage_dir,
                            &orig_id,
                            &clone,
                        ) {
                            Ok(()) => {
                                let title = clone.title.clone();
                                self.library.notebooks.push(clone);
                                self.unload_notebook(&clone_id);
                                if was_lazy && !self.open_notebook_ids.contains(&orig_id) {
                                    self.unload_notebook(&orig_id);
                                }
                                self.sync_library_index();
                                self.set_toast_success(format!(
                                    "{} {title}",
                                    lang.tr("Buku catatan diduplikasi:", "Notebook duplicated:")
                                ));
                            }
                            Err(e) => {
                                if was_lazy && !self.open_notebook_ids.contains(&orig_id) {
                                    self.unload_notebook(&orig_id);
                                }
                                self.set_toast_error(format!(
                                    "{}: {e}",
                                    lang.tr("Gagal menduplikasi buku", "Failed to duplicate")
                                ));
                            }
                        }
                    }
                }
                if let Some(idx) = to_trash {
                    let removed_id = self.library.notebooks[idx].id.clone();
                    self.library.notebooks[idx].trashed = true;
                    self.library_selected_ids.remove(&removed_id);
                    self.persist_library();
                }
                if let Some(idx) = to_restore {
                    self.library.notebooks[idx].trashed = false;
                    self.persist_library();
                }
                if let Some(target) = to_delete_perm {
                    self.confirm_delete_notebook = Some(target);
                }
                if let Some((nb_id, nb_title)) = to_export_zip {
                    let storage_dir = app_storage_dir();
                    if self.dirty_notebooks.contains(&nb_id) {
                        self.force_save_notebook(&nb_id);
                    }
                    let safe_title =
                        nb_title.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_");
                    let default_name = format!("{safe_title}.rnote");
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name(&default_name)
                        .add_filter("RustNotes Document (*.rnote)", &["rnote"])
                        .add_filter("ZIP Archive (*.zip)", &["zip"])
                        .save_file()
                    {
                        match export_notebook_to_rnote(&storage_dir, &nb_id, &path) {
                            Ok(()) => {
                                self.set_toast_success(format!(
                                    "{} '{nb_title}' {}",
                                    lang.tr("Buku", "Notebook"),
                                    lang.tr("diekspor ke .rnote", "exported to .rnote")
                                ));
                            }
                            Err(e) => {
                                self.set_toast_error(format!(
                                    "{}: {e}",
                                    lang.tr("Gagal ekspor .rnote", "Failed to export .rnote")
                                ));
                            }
                        }
                    }
                }
            });

        // Floating Drag & Drop Ghost Overlay + Cleanup
        if let Some(payload) = &self.library_drag_payload {
            if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) {
                let (drag_icon, drag_label) = match payload {
                    LibraryDragPayload::Notebooks(ids) if ids.len() == 1 => {
                        let title = self
                            .library
                            .notebooks
                            .iter()
                            .find(|n| n.id == ids[0])
                            .map(|n| n.title.as_str())
                            .unwrap_or("Notebook");
                        (Icon::BrandNotebook, title.to_string())
                    }
                    LibraryDragPayload::Notebooks(ids) => (
                        Icon::Copy,
                        match lang {
                            AppLanguage::Indonesian => format!("Memindahkan {} buku", ids.len()),
                            AppLanguage::English => format!("Moving {} notebooks", ids.len()),
                        },
                    ),
                    LibraryDragPayload::Folder(fid) => {
                        let name = self
                            .library
                            .folders
                            .iter()
                            .find(|f| f.id == *fid)
                            .map(|f| f.name.as_str())
                            .unwrap_or("Folder");
                        (Icon::Folder, name.to_string())
                    }
                };
                egui::Area::new(egui::Id::new("library_drag_ghost"))
                    .fixed_pos(pos + Vec2::new(SPACE_MD, SPACE_MD))
                    .order(Order::Tooltip)
                    .interactable(false)
                    .show(ctx, |ui| {
                        floating_card_frame(&palette)
                            .stroke(Stroke::new(1.5_f32, palette.accent))
                            .inner_margin(egui::Margin::symmetric(SPACE_MD as i8, SPACE_SM as i8))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = SPACE_XS;
                                    let (ic_r, _) =
                                        ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                    paint_icon(
                                        ui.painter(),
                                        ic_r.center(),
                                        15.0,
                                        palette.accent_text,
                                        drag_icon,
                                    );
                                    ui.label(
                                        ui_medium(ctx, drag_label, TYPE_SECONDARY)
                                            .color(palette.text_primary),
                                    );
                                });
                            });
                    });
            }
            if pointer_released {
                self.library_drag_payload = None;
            }
        }

        // Render seluruh modal Home Page & global modals
        self.render_library_modals(ctx);

        if ctx.input(|i| i.key_pressed(egui::Key::F1)) {
            self.show_shortcut_modal = !self.show_shortcut_modal;
        }

        self.render_shortcut_modal(ctx);
        self.render_about_modal(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{AppLanguage, PageTemplate, ThemeMode};

    #[test]
    fn test_library_view_renders_cleanly_in_light_and_dark_themes_and_both_languages() {
        for theme in [ThemeMode::Light, ThemeMode::Dark] {
            for lang in [AppLanguage::Indonesian, AppLanguage::English] {
                for style in [LibraryViewStyle::Grid, LibraryViewStyle::List] {
                    let mut app = RustNotesApp::default();
                    app.settings.theme_mode = theme;
                    app.settings.language = lang;
                    app.library_view_style = style;
                    app.library.notebooks.push(Notebook::new(
                        "Very Long Notebook Title For Responsive Check",
                        PageTemplate::Ruled,
                        Color32::from_rgb(49, 85, 119),
                    ));

                    let ctx = egui::Context::default();
                    // Uji di ukuran jendela sempit (520x480) dan lebar (1360x820)
                    for size in [Vec2::new(520.0, 480.0), Vec2::new(1360.0, 820.0)] {
                        let raw = egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                            ..Default::default()
                        };
                        let _ = ctx.run(raw, |ctx| {
                            crate::app::setup_rustnotes_theme(ctx, theme);
                            app.render_library_view(ctx);
                        });
                    }
                }
            }
        }
    }

    #[test]
    fn test_library_drag_move_notebooks_and_folder_cycle_guard() {
        let mut app = RustNotesApp::default();
        let mut f1 = crate::model::Folder::new("Kuliah", None);
        f1.id = "f1".to_string();
        let mut f2 = crate::model::Folder::new("Kalkulus", Some("f1".to_string()));
        f2.id = "f2".to_string();
        app.library.folders = vec![f1, f2];

        let mut nb = Notebook::new("Catatan 1", PageTemplate::Blank, Color32::WHITE);
        nb.id = "nb1".to_string();
        app.library.notebooks.push(nb);

        // Move notebook into subfolder
        assert_eq!(
            app.move_notebooks_to_folder(&["nb1".to_string()], Some("f2")),
            1
        );
        assert_eq!(app.library.notebooks[0].folder_id.as_deref(), Some("f2"));

        // Moving folder into its own descendant must be blocked
        assert!(!app.move_folder_to_parent("f1", Some("f2")));
        assert_eq!(app.library.folders[0].parent_id, None);
    }
}
