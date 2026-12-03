mod grid;
mod list;
mod sidebar;
#[cfg(test)]
mod tests;
mod toolbar;
use crate::app::features::library::layout::{
    can_move_folder_into, cmp_ascii_case_insensitive, sort_notebook_items_with_counts,
};
use crate::app::state::RustNotesApp;
use crate::app::types::{
    LibraryDragPayload, LibraryFilter, LibrarySortBy, LibraryViewStyle, NavView,
};
use crate::app::ui::icons::{Icon, paint_icon};
use crate::app::ui::theme::{
    SIDEBAR_LIBRARY_COLLAPSED, SIDEBAR_LIBRARY_WIDTH, SPACE_2XL, SPACE_MD, SPACE_SM, SPACE_XL,
    SPACE_XS, TYPE_META, TYPE_SECONDARY, UiPalette, floating_card_frame, ui_medium,
};
use crate::model::{AppLanguage, Folder, Notebook};
use crate::storage::{app_storage_dir, export_notebook_to_rnote};
use eframe::egui::{self, Color32, Order, ScrollArea, Sense, Stroke, Vec2};

#[derive(Default)]
pub(super) struct LibraryContentActions {
    pub drop_to_folder: Option<Option<String>>,
    pub action_open_folder: Option<String>,
    pub action_rename_folder: Option<(String, String, Color32)>,
    pub action_delete_folder: Option<String>,
    pub to_open: Option<String>,
    pub to_toggle_select: Option<String>,
    pub to_toggle_fav: Option<usize>,
    pub to_rename_nb: Option<(String, String, Color32)>,
    pub to_trash: Option<usize>,
    pub to_restore: Option<usize>,
    pub to_delete_perm: Option<(String, String)>,
    pub to_duplicate: Option<usize>,
    pub action_move_nb: Option<String>,
    pub to_export_zip: Option<(String, String)>,
    pub start_drag: Option<LibraryDragPayload>,
}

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

        self.render_library_sidebar(
            ctx,
            palette,
            lang,
            compact_sidebar,
            sidebar_w,
            pointer_released,
        );

        // Main Library Central Panel
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(palette.bg_panel)
                    .inner_margin(egui::Margin::symmetric(SPACE_2XL as i8, SPACE_XL as i8)),
            )
            .show(ctx, |ui| {
                let mut actions = LibraryContentActions::default();
                let query = self.search_query.trim().to_lowercase();
                self.render_library_toolbar(
                    ui,
                    ctx,
                    palette,
                    lang,
                    pointer_released,
                    &mut actions.drop_to_folder,
                );

                // Filter Subfolder untuk directory aktif
                let current_subfolders: Vec<Folder> =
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

                let notebooks_to_show = self.collect_library_notebooks(lang, &query);
                self.render_library_bulk_action_bar(ui, palette, lang, &notebooks_to_show);

                let now_ms = chrono::Utc::now().timestamp_millis();
                let show_folder_badge = self.current_nav_view == NavView::Recent
                    || self.current_nav_view == NavView::Favorites
                    || !query.is_empty();
                let ctrl_held = ctx.input(|i| i.modifiers.command || i.modifiers.ctrl);

                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let avail_w = ui.available_width().max(120.0);
                        self.render_subfolders_grid(
                            ui,
                            ctx,
                            palette,
                            lang,
                            avail_w,
                            &current_subfolders,
                            pointer_released,
                            &mut actions,
                        );
                        if notebooks_to_show.is_empty() {
                            self.render_library_empty_state(
                                ui,
                                ctx,
                                palette,
                                lang,
                                current_subfolders.is_empty(),
                                query.is_empty(),
                            );
                            return;
                        }
                        if !current_subfolders.is_empty() {
                            ui.label(
                                ui_medium(ctx, lang.tr("Buku Catatan", "Notebooks"), TYPE_META)
                                    .color(palette.text_muted),
                            );
                            ui.add_space(SPACE_SM);
                        }
                        match self.library_view_style {
                            LibraryViewStyle::Grid => self.render_notebooks_grid(
                                ui,
                                ctx,
                                palette,
                                lang,
                                avail_w,
                                &notebooks_to_show,
                                now_ms,
                                show_folder_badge,
                                ctrl_held,
                                &mut actions,
                            ),
                            LibraryViewStyle::List => self.render_notebooks_list(
                                ui,
                                ctx,
                                palette,
                                lang,
                                avail_w,
                                &notebooks_to_show,
                                now_ms,
                                show_folder_badge,
                                ctrl_held,
                                &mut actions,
                            ),
                        }
                    });

                self.apply_library_content_actions(lang, actions);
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

impl RustNotesApp {
    fn collect_library_notebooks(
        &self,
        lang: AppLanguage,
        query: &str,
    ) -> Vec<(usize, Option<String>)> {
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

            if query.is_empty() || n.title.to_lowercase().contains(query) {
                notebooks_to_show.push((i, None));
            } else {
                let mut found_snippet = None;
                for (p_idx, page) in n.pages.iter().enumerate() {
                    if !page.ocr_text.is_empty() && page.ocr_text.to_lowercase().contains(query) {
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
                                if text.to_lowercase().contains(query) =>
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
                            } if lbl.text.to_lowercase().contains(query) => {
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
        notebooks_to_show
    }

    fn apply_library_content_actions(&mut self, lang: AppLanguage, actions: LibraryContentActions) {
        let LibraryContentActions {
            drop_to_folder,
            action_open_folder,
            action_rename_folder,
            action_delete_folder,
            to_open,
            to_toggle_select,
            to_toggle_fav,
            to_rename_nb,
            to_trash,
            to_restore,
            to_delete_perm,
            to_duplicate,
            action_move_nb,
            to_export_zip,
            start_drag,
        } = actions;
        if let Some(drag) = start_drag {
            self.library_drag_payload = Some(drag);
        }

        if let Some(target_folder_opt) = drop_to_folder
            && let Some(payload) = self.library_drag_payload.take()
        {
            match payload {
                LibraryDragPayload::Notebooks(ids) => {
                    let moved = self.move_notebooks_to_folder(&ids, target_folder_opt.as_deref());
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
                        self.set_toast_success(
                            lang.tr("Folder berhasil dipindahkan", "Folder moved"),
                        );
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

                match crate::storage::duplicate_notebook_storage(&storage_dir, &orig_id, &clone) {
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
            let safe_title = nb_title.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_");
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
    }
}
