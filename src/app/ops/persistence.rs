use crate::app::state::RustNotesApp;
use crate::storage::{
    app_storage_dir, load_notebook_from_dir, save_library_index_to_dir,
    save_notebook_json_only_to_dir, save_notebook_to_dir,
};
use std::time::Instant;

impl RustNotesApp {
    /// Memuat isi halaman notebook secara lazy dari disk jika belum dimuat ke memori.
    pub(crate) fn ensure_notebook_loaded(&mut self, nb_id: &str) -> bool {
        if !self.lazy_notebook_metas.contains_key(nb_id) {
            return true;
        }
        match load_notebook_from_dir(&self.storage_dir, nb_id) {
            Ok(mut loaded) => {
                if let Some(slot) = self.library.notebooks.iter_mut().find(|n| n.id == nb_id) {
                    loaded.title = slot.title.clone();
                    loaded.cover_color = slot.cover_color.clone();
                    loaded.folder_id = slot.folder_id.clone();
                    loaded.trashed = slot.trashed;
                    loaded.favorite = slot.favorite;
                    loaded.updated_at = loaded.updated_at.max(slot.updated_at);
                    *slot = loaded;
                } else {
                    self.library.notebooks.push(loaded);
                }
                self.lazy_notebook_metas.remove(nb_id);
                true
            }
            Err(_) => {
                if let Some(meta) = self.lazy_notebook_metas.remove(nb_id)
                    && !self.unloaded_notebook_metas.iter().any(|m| m.id == meta.id)
                {
                    self.unloaded_notebook_metas.push(meta);
                }
                self.library.notebooks.retain(|n| n.id != nb_id);
                self.open_notebook_ids.retain(|id| id != nb_id);
                if self.active_notebook_id.as_deref() == Some(nb_id) {
                    self.active_notebook_id = None;
                }
                let lang = self.settings.language;
                self.set_toast_warning(lang.tr(
                    "Catatan gagal dimuat (metadata tetap dipertahankan)",
                    "Notebook failed to load (metadata preserved)",
                ));
                false
            }
        }
    }

    /// Melepas data halaman & undo notebook non-dirty dari RAM ketika ditutup / kembali ke library.
    pub(crate) fn unload_notebook(&mut self, nb_id: &str) {
        if self.dirty_notebooks.contains(nb_id)
            || self.active_notebook_id.as_deref() == Some(nb_id)
            || self.lazy_notebook_metas.contains_key(nb_id)
        {
            return;
        }
        let mut page_ids = Vec::new();
        let mut meta_opt = None;
        if let Some(nb) = self.library.notebooks.iter_mut().find(|n| n.id == nb_id) {
            meta_opt = Some(crate::model::NotebookMeta::from_notebook(nb));
            page_ids = nb.pages.iter().map(|p| p.id.clone()).collect();
            nb.pages = Vec::new();
            nb.outline = Vec::new();
        }
        if let Some(meta) = meta_opt {
            self.canvas_state.purge_pages_undo(&page_ids);
            self.doc_undo_stacks.remove(nb_id);
            self.doc_redo_stacks.remove(nb_id);
            self.lazy_notebook_metas.insert(nb_id.to_string(), meta);
        }
    }

    /// Menyimpan notebook ke disk dengan pengaman agar stub lazy tidak pernah menimpa isi halaman.
    pub(crate) fn save_notebook_entry_to_dir(&mut self, notebook_id: &str) -> Result<(), String> {
        self.save_notebook_entry_to_dir_with_thumb(notebook_id, true)
    }

    /// Menyimpan notebook ke disk tanpa clone penuh struct `Notebook` dan dengan opsi melewati
    /// rendering ulang `cover_thumb.png` pada jalur autosave debounced.
    pub(crate) fn save_notebook_entry_to_dir_with_thumb(
        &mut self,
        notebook_id: &str,
        update_cover_thumb: bool,
    ) -> Result<(), String> {
        if self.lazy_notebook_metas.contains_key(notebook_id) {
            let Some(stub_meta) = self
                .library
                .notebooks
                .iter()
                .find(|n| n.id == notebook_id)
                .map(|n| {
                    (
                        n.title.clone(),
                        n.cover_color.clone(),
                        n.folder_id.clone(),
                        n.trashed,
                        n.favorite,
                        n.updated_at,
                    )
                })
            else {
                return Ok(());
            };
            let mut disk_nb = load_notebook_from_dir(&self.storage_dir, notebook_id)?;
            disk_nb.title = stub_meta.0;
            disk_nb.cover_color = stub_meta.1;
            disk_nb.folder_id = stub_meta.2;
            disk_nb.trashed = stub_meta.3;
            disk_nb.favorite = stub_meta.4;
            disk_nb.updated_at = disk_nb.updated_at.max(stub_meta.5);
            if update_cover_thumb {
                save_notebook_to_dir(&self.storage_dir, &disk_nb)?;
            } else {
                save_notebook_json_only_to_dir(&self.storage_dir, &disk_nb)?;
            }
            self.lazy_notebook_metas.insert(
                notebook_id.to_string(),
                crate::model::NotebookMeta::from_notebook(&disk_nb),
            );
            if update_cover_thumb {
                self.invalidate_cover_thumb(notebook_id);
            }
            Ok(())
        } else {
            let Some(nb) = self.library.notebooks.iter().find(|n| n.id == notebook_id) else {
                return Ok(());
            };
            if update_cover_thumb {
                save_notebook_to_dir(&self.storage_dir, nb)?;
                self.invalidate_cover_thumb(notebook_id);
            } else {
                save_notebook_json_only_to_dir(&self.storage_dir, nb)?;
            }
            Ok(())
        }
    }

    /// Fase 6: Tandai notebook sebagai perlu disimpan (debounced).
    pub(crate) fn mark_dirty(&mut self, notebook_id: &str) {
        if self.is_read_only {
            return;
        }
        self.dirty_notebooks.insert(notebook_id.to_string());
        self.last_modified
            .insert(notebook_id.to_string(), Instant::now());
    }

    /// Fase 6: Simpan satu notebook segera (force-save, bypass debounce).
    pub(crate) fn force_save_notebook(&mut self, notebook_id: &str) -> bool {
        if self.is_read_only {
            return false;
        }
        let nb_title = self
            .library
            .notebooks
            .iter()
            .find(|n| n.id == notebook_id)
            .map(|n| n.title.clone());
        if let Some(title) = nb_title
            && let Err(e) = self.save_notebook_entry_to_dir(notebook_id)
        {
            eprintln!("[Storage] Force-save failed for {notebook_id}: {e}");
            let lang = self.settings.language;
            self.set_toast_error(format!(
                "{} '{title}' ({e})",
                lang.tr("Gagal menyimpan catatan", "Failed to save notebook"),
            ));
            return false;
        }
        self.dirty_notebooks.remove(notebook_id);
        self.last_modified.remove(notebook_id);
        let storage_dir = self.storage_dir.clone();
        self.sync_library_index_to_dir(&storage_dir);
        true
    }

    /// Fase 6: Force-save semua notebook yang dirty (dipanggil saat tutup/pindah tab).
    pub(crate) fn flush_all_dirty(&mut self) {
        if self.is_read_only {
            return;
        }
        let ids: Vec<String> = self.dirty_notebooks.iter().cloned().collect();
        for id in ids {
            self.force_save_notebook(&id);
        }
    }

    /// Fase 6: Sinkronkan library_index.json dari state library saat ini.
    pub(crate) fn sync_library_index(&self) {
        self.sync_library_index_to_dir(&self.storage_dir);
    }

    pub(crate) fn sync_library_index_to_dir(&self, storage_dir: &std::path::Path) {
        if self.is_read_only {
            return;
        }
        let mut index = crate::model::LibraryIndex::default();
        let mut seen_ids = std::collections::HashSet::new();
        for nb in &self.library.notebooks {
            seen_ids.insert(nb.id.clone());
            let mut meta = crate::model::NotebookMeta::from_notebook(nb);
            if let Some(lazy_meta) = self.lazy_notebook_metas.get(&nb.id) {
                meta.page_count = lazy_meta.page_count;
                meta.has_pdf_pages = lazy_meta.has_pdf_pages;
                meta.first_page_width = lazy_meta.first_page_width;
                meta.first_page_height = lazy_meta.first_page_height;
            }
            index.notebooks.push(meta);
        }
        // Pertahankan metadata notebook yang gagal dimuat agar tidak terhapus
        for meta in &self.unloaded_notebook_metas {
            if seen_ids.insert(meta.id.clone()) {
                index.notebooks.push(meta.clone());
            }
        }
        index.folders = self.library.folders.clone();
        let _ = save_library_index_to_dir(storage_dir, &index);
    }

    /// Impor cadangan library (.json) secara aman melalui jalur validasi & migrasi standar.
    pub(crate) fn import_library_backup_from_path(
        &mut self,
        path: &std::path::Path,
    ) -> Result<(), String> {
        self.import_library_backup_to_dir(path, &app_storage_dir())
    }

    pub(crate) fn import_library_backup_to_dir(
        &mut self,
        path: &std::path::Path,
        storage_dir: &std::path::Path,
    ) -> Result<(), String> {
        if self.is_read_only {
            return Err(
                "Mode Baca-Saja aktif: tidak dapat mengimpor cadangan library.".to_string(),
            );
        }

        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("Gagal membaca berkas cadangan: {e}"))?;
        let raw_value: serde_json::Value = serde_json::from_str(&content)
            .map_err(|e| format!("Format JSON cadangan tidak valid: {e}"))?;

        let lib = crate::storage::migrate(raw_value)?;

        for nb in &lib.notebooks {
            if nb.schema_version > crate::model::CURRENT_NOTEBOOK_SCHEMA_VERSION {
                return Err(format!(
                    "Notebook '{}' menggunakan skema versi {} yang lebih baru dari dukungan aplikasi (v{}).",
                    nb.title,
                    nb.schema_version,
                    crate::model::CURRENT_NOTEBOOK_SCHEMA_VERSION
                ));
            }
        }

        // Simpan seluruh notebook ke disk terlebih dahulu sebelum mengganti state di memori
        for nb in &lib.notebooks {
            save_notebook_to_dir(storage_dir, nb)?;
        }

        let mut new_index = crate::model::LibraryIndex::default();
        for nb in &lib.notebooks {
            new_index
                .notebooks
                .push(crate::model::NotebookMeta::from_notebook(nb));
        }
        new_index.folders = lib.folders.clone();
        save_library_index_to_dir(storage_dir, &new_index)?;

        let mut missing_assets_count = 0usize;
        for nb in &lib.notebooks {
            missing_assets_count += crate::storage::validate_notebook_assets(storage_dir, nb).len();
        }

        // Segarkan state aplikasi secara konsisten
        self.open_notebook_ids.clear();
        self.active_notebook_id = None;
        self.current_page_index = 0;
        self.current_folder_id = None;
        self.dirty_notebooks.clear();
        self.last_modified.clear();
        self.doc_undo_stacks.clear();
        self.doc_redo_stacks.clear();
        self.unloaded_notebook_metas.clear();
        self.lazy_notebook_metas.clear();
        self.canvas_state.selected_ids.clear();
        self.canvas_state.release_editor_caches();
        self.release_cover_thumb_cache();
        self.library = lib;

        let lang = self.settings.language;
        if missing_assets_count > 0 {
            self.set_toast_warning(format!(
                "{missing_assets_count} {}",
                lang.tr(
                    "aset gambar atau PDF tidak ditemukan saat impor cadangan",
                    "image or PDF assets were missing during backup import"
                )
            ));
        } else {
            self.set_toast_success(lang.tr("Cadangan pustaka diimpor", "Library backup imported"));
        }

        Ok(())
    }

    /// Menghapus permanen satu buku catatan yang berada di Sampah beserta direktori disknya.
    pub(crate) fn permanently_delete_notebook(&mut self, nb_id: &str) -> Result<(), String> {
        self.permanently_delete_notebook_from_dir(nb_id, &app_storage_dir())
    }

    pub(crate) fn permanently_delete_notebook_from_dir(
        &mut self,
        nb_id: &str,
        storage_dir: &std::path::Path,
    ) -> Result<(), String> {
        if self.is_read_only {
            return Err("Mode Baca-Saja aktif: tidak dapat menghapus buku catatan.".to_string());
        }
        let Some(pos) = self.library.notebooks.iter().position(|n| n.id == nb_id) else {
            return Err(format!("Buku catatan '{nb_id}' tidak ditemukan."));
        };
        if !self.library.notebooks[pos].trashed {
            return Err(
                "Hanya buku catatan di dalam Sampah yang dapat dihapus permanen.".to_string(),
            );
        }

        let safe_id = crate::storage::sanitize_path_component(nb_id)?;
        let nb_dir = storage_dir.join("notebooks").join(safe_id);
        if nb_dir.exists() {
            std::fs::remove_dir_all(&nb_dir)
                .map_err(|e| format!("Gagal menghapus berkas buku catatan di disk: {e}"))?;
        }

        let deleted_page_ids: Vec<String> = self.library.notebooks[pos]
            .pages
            .iter()
            .map(|p| p.id.clone())
            .collect();
        self.library.notebooks.remove(pos);
        self.open_notebook_ids.retain(|id| id != nb_id);
        if self.active_notebook_id.as_deref() == Some(nb_id) {
            self.active_notebook_id = self.open_notebook_ids.last().cloned();
            self.current_page_index = 0;
        }
        self.dirty_notebooks.remove(nb_id);
        self.last_modified.remove(nb_id);
        self.lazy_notebook_metas.remove(nb_id);
        self.invalidate_cover_thumb(nb_id);
        self.doc_undo_stacks.remove(nb_id);
        self.doc_redo_stacks.remove(nb_id);
        self.canvas_state.purge_pages_undo(&deleted_page_ids);
        self.canvas_state.remove_notebook_textures(nb_id);
        if self.active_notebook_id.is_none() {
            self.canvas_state.release_editor_caches();
        }

        self.sync_library_index_to_dir(storage_dir);
        Ok(())
    }

    /// Mengosongkan seluruh buku catatan yang berada di Sampah secara permanen.
    pub(crate) fn empty_trash(&mut self) -> Result<usize, String> {
        self.empty_trash_from_dir(&app_storage_dir())
    }

    pub(crate) fn empty_trash_from_dir(
        &mut self,
        storage_dir: &std::path::Path,
    ) -> Result<usize, String> {
        if self.is_read_only {
            return Err("Mode Baca-Saja aktif: tidak dapat mengosongkan Sampah.".to_string());
        }
        let trashed_ids: Vec<String> = self
            .library
            .notebooks
            .iter()
            .filter(|n| n.trashed)
            .map(|n| n.id.clone())
            .collect();
        let mut deleted = 0usize;
        for id in trashed_ids {
            self.permanently_delete_notebook_from_dir(&id, storage_dir)?;
            deleted += 1;
        }
        Ok(deleted)
    }

    /// Lama: persist seluruh library sekaligus (dipakai untuk operasi metadata non-notebook).
    pub(crate) fn persist_library(&mut self) {
        if self.is_read_only {
            return;
        }
        // Untuk operasi metadata (favorite/trash/reorder), simpan index + force-save semua dirty
        self.flush_all_dirty();
        self.sync_library_index();
    }

    /// Fase 7: Buka berkas eksternal (.rnote atau .zip) dari argumen baris perintah atau file dialog.
    pub fn open_external_file(&mut self, path: &std::path::Path) {
        let storage_dir = app_storage_dir();
        let lang = self.settings.language;
        match crate::storage::import_notebook_from_rnote(&storage_dir, path) {
            Ok(nb) => {
                let id = nb.id.clone();
                if !self.library.notebooks.iter().any(|n| n.id == id) {
                    self.library.notebooks.push(nb);
                }
                if !self.open_notebook_ids.contains(&id) {
                    self.open_notebook_ids.push(id.clone());
                }
                self.active_notebook_id = Some(id);
                self.current_page_index = 0;
                self.set_toast_success(format!(
                    "{} '{}'",
                    lang.tr("Berkas dibuka:", "Opened file:"),
                    path.file_name().unwrap_or_default().to_string_lossy()
                ));
            }
            Err(e) => {
                self.set_toast_error(format!(
                    "{}: {e}",
                    lang.tr(
                        "Gagal membuka berkas catatan",
                        "Failed to open notebook file"
                    )
                ));
            }
        }
    }
}
