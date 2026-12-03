use crate::app::state::RustNotesApp;
use crate::canvas::TextureCacheEntry;
use crate::model::Notebook;
use crate::storage::{
    COVER_THUMB_MAX_SIDE, load_cover_thumbnail_bytes, load_notebook_from_dir,
    render_page_thumbnail_rgba, save_cover_thumbnail_to_dir,
};
use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions};

pub(super) const COVER_THUMB_MAX_BYTES: usize = 4 * 1024 * 1024;
pub(super) const COVER_THUMB_MAX_ENTRIES: usize = 24;
pub(crate) const COVER_THUMB_MAX_DISK_LOADS_PER_FRAME: usize = 2;

impl RustNotesApp {
    pub(crate) fn is_notebook_loaded(&self, nb_id: &str) -> bool {
        !self.lazy_notebook_metas.contains_key(nb_id)
    }

    pub(crate) fn notebook_page_count_from_map(
        lazy_metas: &std::collections::HashMap<String, crate::model::NotebookMeta>,
        nb: &Notebook,
    ) -> usize {
        lazy_metas
            .get(&nb.id)
            .map(|m| m.page_count)
            .unwrap_or(nb.pages.len())
    }

    #[cfg(test)]
    pub(crate) fn notebook_page_count(&self, nb: &Notebook) -> usize {
        Self::notebook_page_count_from_map(&self.lazy_notebook_metas, nb)
    }

    pub(crate) fn notebook_has_pdf_pages(&self, nb: &Notebook) -> bool {
        self.lazy_notebook_metas
            .get(&nb.id)
            .map(|m| m.has_pdf_pages)
            .unwrap_or_else(|| crate::app::features::library::layout::notebook_has_pdf_pages(nb))
    }

    /// Mengembalikan dimensi kertas halaman pertama notebook (poin) dari state terload atau metadata lazy.
    pub(crate) fn notebook_first_page_size_from_map(
        lazy_metas: &std::collections::HashMap<String, crate::model::NotebookMeta>,
        nb: &Notebook,
    ) -> Option<(f32, f32)> {
        if let Some(p) = nb.pages.first()
            && p.width > 0.0
            && p.height > 0.0
        {
            return Some((p.width, p.height));
        }
        lazy_metas.get(&nb.id).and_then(|m| {
            if m.first_page_width > 0.0 && m.first_page_height > 0.0 {
                Some((m.first_page_width, m.first_page_height))
            } else {
                None
            }
        })
    }

    pub(crate) fn invalidate_cover_thumb(&mut self, notebook_id: &str) {
        if let Some(removed) = self.cover_thumb_cache.remove(notebook_id) {
            self.cover_thumb_bytes = self.cover_thumb_bytes.saturating_sub(removed.bytes);
        }
        self.cover_thumb_missing.remove(notebook_id);
    }

    pub(crate) fn release_cover_thumb_cache(&mut self) {
        self.cover_thumb_cache.clear();
        self.cover_thumb_bytes = 0;
        self.cover_thumb_missing.clear();
    }

    fn insert_cover_thumb_texture(
        &mut self,
        ctx: &egui::Context,
        nb_id: &str,
        rgba: image::RgbaImage,
    ) -> Option<TextureHandle> {
        let (w, h) = rgba.dimensions();
        if w == 0 || h == 0 {
            return None;
        }
        let bytes = (w as usize) * (h as usize) * 4;
        if let Some(old) = self.cover_thumb_cache.remove(nb_id) {
            self.cover_thumb_bytes = self.cover_thumb_bytes.saturating_sub(old.bytes);
        }
        while !self.cover_thumb_cache.is_empty()
            && (self.cover_thumb_bytes + bytes > COVER_THUMB_MAX_BYTES
                || self.cover_thumb_cache.len() >= COVER_THUMB_MAX_ENTRIES)
        {
            let oldest_id = self
                .cover_thumb_cache
                .iter()
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(k, _)| k.clone());
            let Some(evict_id) = oldest_id else {
                break;
            };
            if let Some(evicted) = self.cover_thumb_cache.remove(&evict_id) {
                self.cover_thumb_bytes = self.cover_thumb_bytes.saturating_sub(evicted.bytes);
            }
        }

        let color_img = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
        let handle = ctx.load_texture(
            format!("cover_thumb_{nb_id}"),
            color_img,
            TextureOptions::LINEAR,
        );
        self.cover_thumb_tick = self.cover_thumb_tick.wrapping_add(1);
        self.cover_thumb_cache.insert(
            nb_id.to_string(),
            TextureCacheEntry {
                handle: handle.clone(),
                bytes,
                last_used: self.cover_thumb_tick,
                max_side: COVER_THUMB_MAX_SIDE,
            },
        );
        self.cover_thumb_bytes += bytes;
        self.cover_thumb_missing.remove(nb_id);
        Some(handle)
    }

    /// Memuat tekstur thumbnail sampul halaman 1 dari cache RAM/disk dengan throttle unggahan & backfill bertahap.
    pub(crate) fn get_or_load_cover_thumb(
        &mut self,
        ctx: &egui::Context,
        nb_id: &str,
        disk_loads_remaining: &mut usize,
        allow_backfill: &mut bool,
    ) -> Option<TextureHandle> {
        if let Some(entry) = self.cover_thumb_cache.get_mut(nb_id) {
            self.cover_thumb_tick = self.cover_thumb_tick.wrapping_add(1);
            entry.last_used = self.cover_thumb_tick;
            return Some(entry.handle.clone());
        }
        if self.cover_thumb_missing.contains(nb_id) || *disk_loads_remaining == 0 {
            return None;
        }

        if let Some(bytes) = load_cover_thumbnail_bytes(&self.storage_dir, nb_id)
            && let Ok(img) = image::load_from_memory(&bytes)
        {
            *disk_loads_remaining = disk_loads_remaining.saturating_sub(1);
            let mut rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            let longest = w.max(h);
            if longest > COVER_THUMB_MAX_SIDE {
                let scale = COVER_THUMB_MAX_SIDE as f32 / longest as f32;
                let nw = ((w as f32) * scale).round().max(1.0) as u32;
                let nh = ((h as f32) * scale).round().max(1.0) as u32;
                rgba =
                    image::imageops::resize(&rgba, nw, nh, image::imageops::FilterType::Triangle);
            }
            return self.insert_cover_thumb_texture(ctx, nb_id, rgba);
        }

        if !*allow_backfill {
            return None;
        }
        *allow_backfill = false;
        *disk_loads_remaining = disk_loads_remaining.saturating_sub(1);

        // Backfill notebook yang sudah ada di memori (tanpa memuat ulang dari disk).
        if let Some(nb) = self.library.notebooks.iter().find(|n| n.id == nb_id)
            && !nb.pages.is_empty()
        {
            if let Ok(rgba) = render_page_thumbnail_rgba(
                &self.storage_dir,
                &nb.id,
                &nb.pages[0],
                COVER_THUMB_MAX_SIDE,
            ) {
                if !self.is_read_only
                    && crate::storage::sanitize_path_component(nb_id).is_ok_and(|safe| {
                        self.storage_dir
                            .join("notebooks")
                            .join(safe)
                            .join("notebook.json")
                            .exists()
                    })
                {
                    let _ = save_cover_thumbnail_to_dir(&self.storage_dir, nb);
                }
                return self.insert_cover_thumb_texture(ctx, nb_id, rgba);
            }
            self.cover_thumb_missing.insert(nb_id.to_string());
            return None;
        }

        // Backfill lazy: muat sebentar hanya ke variabel lokal, render thumbnail ringkas, lalu buang dari RAM.
        if let Ok(disk_nb) = load_notebook_from_dir(&self.storage_dir, nb_id)
            && let Some(first_page) = disk_nb.pages.first()
        {
            let mut dims_changed = false;
            if let Some(meta) = self.lazy_notebook_metas.get_mut(nb_id)
                && ((meta.first_page_width - first_page.width).abs() > 0.5
                    || (meta.first_page_height - first_page.height).abs() > 0.5)
            {
                meta.first_page_width = first_page.width;
                meta.first_page_height = first_page.height;
                dims_changed = true;
            }
            if dims_changed && !self.is_read_only {
                self.sync_library_index();
            }
            if let Ok(rgba) = render_page_thumbnail_rgba(
                &self.storage_dir,
                nb_id,
                first_page,
                COVER_THUMB_MAX_SIDE,
            ) {
                if !self.is_read_only {
                    let _ = save_cover_thumbnail_to_dir(&self.storage_dir, &disk_nb);
                }
                return self.insert_cover_thumb_texture(ctx, nb_id, rgba);
            }
        }

        self.cover_thumb_missing.insert(nb_id.to_string());
        None
    }
}
