use crate::app::state::RustNotesApp;
use crate::app::types::{LibraryDragPayload, NavView};
use crate::app::ui::cover::fit_title_to_width;
use crate::app::ui::icons::{Icon, icon_button, paint_icon};
use crate::app::ui::theme::{
    RADIUS_MD, RADIUS_SM, ROW_COMPACT, ROW_DEFAULT, SPACE_2XL, SPACE_LG, SPACE_MD, SPACE_SM,
    SPACE_XL, SPACE_XS, TYPE_BODY, TYPE_HEADING, TYPE_META, TYPE_SECONDARY, UiPalette, ui_medium,
    ui_mono,
};
use crate::model::AppLanguage;
use eframe::egui::{
    self, Align, Color32, FontId, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

impl RustNotesApp {
    pub(super) fn render_library_sidebar(
        &mut self,
        ctx: &egui::Context,
        palette: UiPalette,
        lang: AppLanguage,
        compact_sidebar: bool,
        sidebar_w: f32,
        pointer_released: bool,
    ) {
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
    }
}
