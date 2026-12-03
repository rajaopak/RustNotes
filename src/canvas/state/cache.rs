use super::{CanvasState, TextureCacheEntry};
use crate::geometry::SpatialGrid;
use crate::model::DrawObject;
use eframe::egui::{self, Mesh, TextureHandle};

impl CanvasState {
    pub fn insert_texture_entry(
        &mut self,
        notebook_id: &str,
        asset_id: &str,
        handle: TextureHandle,
    ) {
        self.insert_texture_entry_with_lod(
            notebook_id,
            asset_id,
            handle,
            Self::MAX_CANVAS_TEXTURE_SIDE,
        );
    }

    pub fn insert_texture_entry_with_lod(
        &mut self,
        notebook_id: &str,
        asset_id: &str,
        handle: TextureHandle,
        max_side: u32,
    ) {
        let [w, h] = handle.size();
        let bytes = w.saturating_mul(h).saturating_mul(4);
        let key = (notebook_id.to_string(), asset_id.to_string());
        if let Some(prev) = self.texture_cache.remove(&key) {
            self.texture_cache_bytes = self.texture_cache_bytes.saturating_sub(prev.bytes);
        }
        while !self.texture_cache.is_empty()
            && (self.texture_cache.len() >= Self::MAX_TEXTURE_CACHE_ENTRIES
                || self.texture_cache_bytes.saturating_add(bytes) > Self::MAX_TEXTURE_CACHE_BYTES)
        {
            let oldest_non_visible = self
                .texture_cache
                .iter()
                .filter(|(k, _)| !self.visible_texture_keys.contains(*k))
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(k, _)| k.clone());
            let oldest_key = oldest_non_visible.or_else(|| {
                self.texture_cache
                    .iter()
                    .min_by_key(|(_, entry)| entry.last_used)
                    .map(|(k, _)| k.clone())
            });
            if let Some(evict_key) = oldest_key {
                if let Some(removed) = self.texture_cache.remove(&evict_key) {
                    self.texture_cache_bytes =
                        self.texture_cache_bytes.saturating_sub(removed.bytes);
                }
            } else {
                break;
            }
        }
        self.texture_cache_tick = self.texture_cache_tick.wrapping_add(1);
        self.texture_cache.insert(
            key,
            TextureCacheEntry {
                handle,
                bytes,
                last_used: self.texture_cache_tick,
                max_side,
            },
        );
        self.texture_cache_bytes = self.texture_cache_bytes.saturating_add(bytes);
    }

    fn record_failed_texture_load(&mut self, key: (String, String)) {
        if self.failed_texture_loads.len() >= Self::MAX_FAILED_TEXTURE_LOADS {
            self.failed_texture_loads.clear();
        }
        self.failed_texture_loads.insert(key);
    }

    pub fn remove_notebook_textures(&mut self, notebook_id: &str) {
        let mut removed_bytes = 0usize;
        self.texture_cache.retain(|(nid, _), entry| {
            if nid == notebook_id {
                removed_bytes = removed_bytes.saturating_add(entry.bytes);
                false
            } else {
                true
            }
        });
        self.texture_cache_bytes = self.texture_cache_bytes.saturating_sub(removed_bytes);

        let mut removed_thumb_bytes = 0usize;
        self.sidebar_thumb_cache.retain(|(nid, _), entry| {
            if nid == notebook_id {
                removed_thumb_bytes = removed_thumb_bytes.saturating_add(entry.bytes);
                false
            } else {
                true
            }
        });
        self.sidebar_thumb_bytes = self.sidebar_thumb_bytes.saturating_sub(removed_thumb_bytes);

        self.failed_texture_loads
            .retain(|(nid, _)| nid != notebook_id);
        self.visible_texture_keys
            .retain(|(nid, _)| nid != notebook_id);
        if self
            .pending_texture_loads
            .keys()
            .any(|(nid, _)| nid == notebook_id)
        {
            if let Some(loader) = &self.async_texture_loader {
                loader.cancel_all();
            }
            self.pending_texture_loads.clear();
        }
    }

    pub fn release_editor_caches(&mut self) {
        if let Some(loader) = &self.async_texture_loader {
            loader.cancel_all();
        }
        self.pending_texture_loads.clear();
        self.visible_texture_keys.clear();
        self.mesh_cache.clear();
        self.mesh_cache.shrink_to_fit();
        self.mesh_cache_bytes = 0;
        self.highlighter_cache.clear();
        self.texture_cache.clear();
        self.texture_cache.shrink_to_fit();
        self.texture_cache_bytes = 0;
        self.sidebar_thumb_cache.clear();
        self.sidebar_thumb_cache.shrink_to_fit();
        self.sidebar_thumb_bytes = 0;
        self.failed_texture_loads.clear();
        self.spatial_grid = SpatialGrid::new(100.0);
        self.spatial_grid_page_id = None;
    }

    /// Menyiapkan frame rendering kanvas: mereset penanda visibilitas dan mengunggah
    /// paling banyak `max_uploads` tekstur hasil dekode asinkron ke GPU per frame.
    pub fn begin_canvas_texture_frame(&mut self, ctx: &egui::Context, max_uploads: usize) {
        self.visible_texture_keys.clear();
        let mut drained = Vec::new();
        let mut hit_cap = false;
        if let Some(loader) = &self.async_texture_loader {
            let active_gen = loader.generation();
            let mut uploads = 0usize;
            while uploads < max_uploads {
                let Some(res) = loader.try_recv() else {
                    break;
                };
                if res.generation != active_gen {
                    continue;
                }
                uploads += 1;
                drained.push(res);
            }
            if uploads >= max_uploads && !self.pending_texture_loads.is_empty() {
                hit_cap = true;
            }
        }
        for res in drained {
            match res.image {
                Some(color_image) => {
                    if self
                        .pending_texture_loads
                        .get(&res.key)
                        .is_some_and(|&req| req <= res.max_side)
                    {
                        self.pending_texture_loads.remove(&res.key);
                    }
                    let already_sharper = self
                        .texture_cache
                        .get(&res.key)
                        .is_some_and(|entry| entry.max_side > res.max_side);
                    if !already_sharper {
                        let handle = ctx.load_texture(
                            format!("{}:{}", res.key.0, res.key.1),
                            color_image,
                            Default::default(),
                        );
                        self.insert_texture_entry_with_lod(
                            &res.key.0,
                            &res.key.1,
                            handle,
                            res.max_side,
                        );
                    }
                }
                None => {
                    self.pending_texture_loads.remove(&res.key);
                    self.record_failed_texture_load(res.key);
                }
            }
        }
        if hit_cap {
            ctx.request_repaint();
        }
    }

    /// Meminta tekstur latar/gambar untuk halaman aktif secara non-blocking dengan resolusi LOD `target_side`.
    pub fn request_canvas_texture_async(
        &mut self,
        ctx: &egui::Context,
        asset_id: &str,
        target_side: u32,
    ) {
        let Some(nb_id) = self.active_notebook_id.clone() else {
            return;
        };
        let key = (nb_id, asset_id.to_string());
        self.visible_texture_keys.insert(key.clone());
        if self.failed_texture_loads.contains(&key) {
            return;
        }
        if let Some(entry) = self.texture_cache.get_mut(&key) {
            self.texture_cache_tick = self.texture_cache_tick.wrapping_add(1);
            entry.last_used = self.texture_cache_tick;
            if entry.max_side >= target_side {
                return;
            }
        }
        if self
            .pending_texture_loads
            .get(&key)
            .is_some_and(|&pending_side| pending_side >= target_side)
        {
            return;
        }
        self.pending_texture_loads.insert(key.clone(), target_side);
        let loader = self
            .async_texture_loader
            .get_or_insert_with(super::texture_loader::AsyncTextureLoader::new);
        loader.enqueue(ctx.clone(), key, target_side);
    }

    pub fn get_or_load_texture(
        &mut self,
        ctx: &egui::Context,
        asset_id: &str,
    ) -> Option<&TextureHandle> {
        let nb_id = self.active_notebook_id.clone()?;
        self.get_or_load_texture_for_notebook(ctx, &nb_id, asset_id)
    }

    pub fn get_or_load_texture_for_notebook(
        &mut self,
        ctx: &egui::Context,
        notebook_id: &str,
        asset_id: &str,
    ) -> Option<&TextureHandle> {
        let key = (notebook_id.to_string(), asset_id.to_string());
        if self.failed_texture_loads.contains(&key) {
            return None;
        }

        if let Some(entry) = self.texture_cache.get_mut(&key) {
            self.texture_cache_tick = self.texture_cache_tick.wrapping_add(1);
            entry.last_used = self.texture_cache_tick;
            return self.texture_cache.get(&key).map(|e| &e.handle);
        }

        match crate::storage::load_asset_from_notebook(
            &crate::storage::app_storage_dir(),
            notebook_id,
            asset_id,
        ) {
            Ok(bytes) => {
                let decoded = image::load_from_memory(&bytes);
                drop(bytes);
                match decoded {
                    Ok(dyn_img) => {
                        let w = dyn_img.width();
                        let h = dyn_img.height();
                        let scaled = if w.max(h) > Self::MAX_CANVAS_TEXTURE_SIDE {
                            dyn_img.resize(
                                Self::MAX_CANVAS_TEXTURE_SIDE,
                                Self::MAX_CANVAS_TEXTURE_SIDE,
                                image::imageops::FilterType::Triangle,
                            )
                        } else {
                            dyn_img
                        };
                        let rgba = scaled.into_rgba8();
                        let size = [rgba.width() as usize, rgba.height() as usize];
                        let color_image =
                            egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                        drop(rgba);
                        let handle = ctx.load_texture(
                            format!("{notebook_id}:{asset_id}"),
                            color_image,
                            Default::default(),
                        );
                        self.insert_texture_entry(notebook_id, asset_id, handle);
                    }
                    Err(_) => {
                        self.record_failed_texture_load(key.clone());
                    }
                }
            }
            Err(_) => {
                self.record_failed_texture_load(key.clone());
            }
        }
        self.texture_cache.get(&key).map(|e| &e.handle)
    }

    pub fn insert_sidebar_thumb_entry(
        &mut self,
        notebook_id: &str,
        asset_id: &str,
        handle: TextureHandle,
    ) {
        let [w, h] = handle.size();
        let bytes = w.saturating_mul(h).saturating_mul(4);
        let key = (notebook_id.to_string(), asset_id.to_string());
        if let Some(prev) = self.sidebar_thumb_cache.remove(&key) {
            self.sidebar_thumb_bytes = self.sidebar_thumb_bytes.saturating_sub(prev.bytes);
        }
        while !self.sidebar_thumb_cache.is_empty()
            && (self.sidebar_thumb_cache.len() >= Self::MAX_SIDEBAR_THUMB_ENTRIES
                || self.sidebar_thumb_bytes.saturating_add(bytes) > Self::MAX_SIDEBAR_THUMB_BYTES)
        {
            if let Some(oldest_key) = self
                .sidebar_thumb_cache
                .iter()
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(k, _)| k.clone())
            {
                if let Some(removed) = self.sidebar_thumb_cache.remove(&oldest_key) {
                    self.sidebar_thumb_bytes =
                        self.sidebar_thumb_bytes.saturating_sub(removed.bytes);
                }
            } else {
                break;
            }
        }
        self.sidebar_thumb_tick = self.sidebar_thumb_tick.wrapping_add(1);
        self.sidebar_thumb_cache.insert(
            key,
            TextureCacheEntry {
                handle,
                bytes,
                last_used: self.sidebar_thumb_tick,
                max_side: Self::MAX_SIDEBAR_THUMB_SIDE,
            },
        );
        self.sidebar_thumb_bytes = self.sidebar_thumb_bytes.saturating_add(bytes);
    }

    pub fn get_sidebar_thumb(&self, notebook_id: &str, asset_id: &str) -> Option<&TextureHandle> {
        let key = (notebook_id.to_string(), asset_id.to_string());
        self.sidebar_thumb_cache.get(&key).map(|e| &e.handle)
    }

    /// Memuat thumbnail ringan (maks 220 px) untuk panel sidebar dengan kuota pemuatan per frame
    /// agar scrolling daftar halaman tidak mengonsumsi puluhan megabyte RAM tekstur penuh.
    pub fn get_or_load_sidebar_thumb_throttled(
        &mut self,
        ctx: &egui::Context,
        notebook_id: &str,
        asset_id: &str,
        budget_remaining: &mut usize,
    ) -> Option<&TextureHandle> {
        let key = (notebook_id.to_string(), asset_id.to_string());
        if self.failed_texture_loads.contains(&key) {
            return None;
        }
        if let Some(entry) = self.sidebar_thumb_cache.get_mut(&key) {
            self.sidebar_thumb_tick = self.sidebar_thumb_tick.wrapping_add(1);
            entry.last_used = self.sidebar_thumb_tick;
            return self.sidebar_thumb_cache.get(&key).map(|e| &e.handle);
        }
        if *budget_remaining == 0 {
            ctx.request_repaint();
            return None;
        }
        *budget_remaining = budget_remaining.saturating_sub(1);

        match crate::storage::load_asset_from_notebook(
            &crate::storage::app_storage_dir(),
            notebook_id,
            asset_id,
        ) {
            Ok(bytes) => {
                let decoded = image::load_from_memory(&bytes);
                drop(bytes);
                match decoded {
                    Ok(dyn_img) => {
                        let thumb = dyn_img
                            .thumbnail(Self::MAX_SIDEBAR_THUMB_SIDE, Self::MAX_SIDEBAR_THUMB_SIDE);
                        let rgba = thumb.into_rgba8();
                        let size = [rgba.width() as usize, rgba.height() as usize];
                        let color_image =
                            egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                        drop(rgba);
                        let handle = ctx.load_texture(
                            format!("sb_thumb:{notebook_id}:{asset_id}"),
                            color_image,
                            Default::default(),
                        );
                        self.insert_sidebar_thumb_entry(notebook_id, asset_id, handle);
                    }
                    Err(_) => {
                        self.record_failed_texture_load(key.clone());
                    }
                }
            }
            Err(_) => {
                self.record_failed_texture_load(key.clone());
            }
        }
        self.sidebar_thumb_cache.get(&key).map(|e| &e.handle)
    }

    pub fn get_texture(&self, asset_id: &str) -> Option<&TextureHandle> {
        let nb_id = self.active_notebook_id.as_deref()?;
        self.get_texture_for_notebook(nb_id, asset_id)
    }

    pub fn get_texture_for_notebook(
        &self,
        notebook_id: &str,
        asset_id: &str,
    ) -> Option<&TextureHandle> {
        let key = (notebook_id.to_string(), asset_id.to_string());
        self.texture_cache.get(&key).map(|e| &e.handle)
    }

    pub fn rebuild_spatial_grid(&mut self, page_id: &str, objects: &[DrawObject]) {
        self.spatial_grid.rebuild(objects);
        self.spatial_grid_page_id = Some(page_id.to_string());
    }

    #[inline]
    fn estimate_mesh_bytes(mesh: &Mesh) -> usize {
        mesh.vertices
            .len()
            .saturating_mul(std::mem::size_of::<egui::epaint::Vertex>())
            .saturating_add(
                mesh.indices
                    .len()
                    .saturating_mul(std::mem::size_of::<u32>()),
            )
    }

    pub fn insert_mesh_cached(&mut self, key: (String, u32), mesh: Mesh) {
        if self.mesh_cache.is_empty() {
            self.mesh_cache_bytes = 0;
        }
        if let Some(prev) = self.mesh_cache.remove(&key) {
            self.mesh_cache_bytes = self
                .mesh_cache_bytes
                .saturating_sub(Self::estimate_mesh_bytes(&prev));
        }
        let bytes = Self::estimate_mesh_bytes(&mesh);
        while !self.mesh_cache.is_empty()
            && (self.mesh_cache.len() >= Self::MAX_MESH_CACHE_ENTRIES
                || self.mesh_cache_bytes.saturating_add(bytes) > Self::MAX_MESH_CACHE_BYTES)
        {
            let batch: Vec<(String, u32)> = self.mesh_cache.keys().take(16).cloned().collect();
            if batch.is_empty() {
                break;
            }
            for old_key in batch {
                if let Some(removed) = self.mesh_cache.remove(&old_key) {
                    self.mesh_cache_bytes = self
                        .mesh_cache_bytes
                        .saturating_sub(Self::estimate_mesh_bytes(&removed));
                }
            }
        }
        self.mesh_cache.insert(key, mesh);
        self.mesh_cache_bytes = self.mesh_cache_bytes.saturating_add(bytes);
    }

    pub fn clear_mesh_cache(&mut self) {
        self.mesh_cache.clear();
        self.mesh_cache_bytes = 0;
    }

    pub fn invalidate_mesh_for_selection(&mut self) {
        if self.selected_ids.is_empty() {
            return;
        }
        let selected = &self.selected_ids;
        let mut removed_bytes = 0usize;
        self.mesh_cache.retain(|(k, _), m| {
            if selected.contains(k) {
                removed_bytes = removed_bytes.saturating_add(Self::estimate_mesh_bytes(m));
                false
            } else {
                true
            }
        });
        self.mesh_cache_bytes = self.mesh_cache_bytes.saturating_sub(removed_bytes);
    }

    pub fn invalidate_mesh_for_id(&mut self, id: &str) {
        let mut removed_bytes = 0usize;
        self.mesh_cache.retain(|(k, _), m| {
            if k == id {
                removed_bytes = removed_bytes.saturating_add(Self::estimate_mesh_bytes(m));
                false
            } else {
                true
            }
        });
        self.mesh_cache_bytes = self.mesh_cache_bytes.saturating_sub(removed_bytes);
    }

    // Fase 4: Clipboard & Selection helpers
}
