use super::highlighter_renderer::HighlighterLayerCache;
use super::sampling::{RawPointerSample, RawScreenEvent};
use super::types::{ActiveTool, EraserMode, LaserTrailPoint, ResizeCorner};
use crate::geometry::{
    SpatialGrid, combined_bounds, distance_to_object, hit_test_object, split_stroke_by_eraser,
};
use crate::model::{DrawObject, Page, StrokePoint, StrokeStyle};
use eframe::egui::{self, Color32, Mesh, Pos2, Rect, TextureHandle, Vec2};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;
use uuid::Uuid;

pub struct TextureCacheEntry {
    pub handle: TextureHandle,
    pub bytes: usize,
    pub last_used: u64,
}

pub struct CanvasState {
    pub current_tool: ActiveTool,
    pub stroke_color: Color32,
    pub stroke_width: f32,
    pub stroke_style: StrokeStyle,
    pub zoom: f32,
    pub pan_offset: Vec2,
    pub smoothing_steps: usize,

    // Undo / Redo stacks: page_id -> Vec<Vec<Arc<DrawObject>>> (Structural sharing per-objek)
    pub undo_stacks: HashMap<String, Vec<Vec<Arc<DrawObject>>>>,
    pub redo_stacks: HashMap<String, Vec<Vec<Arc<DrawObject>>>>,
    pub undo_page_order: Vec<String>,
    pub redo_page_order: Vec<String>,

    // Active stroke / shape draft & high-precision raw input samples
    pub active_stroke_page_id: Option<String>,
    pub draft_stroke: Option<Vec<StrokePoint>>,
    pub raw_stroke_samples: Vec<RawPointerSample>,
    pub last_completed_raw_samples: Vec<RawPointerSample>,
    pub pending_press_event: Option<RawScreenEvent>,
    pub pointer_sample_seq: u64,
    pub pointer_gesture_active: bool,
    pub stroke_committed_this_frame: bool,
    pub draft_shape_start: Option<Pos2>,
    pub draft_shape_current: Option<Pos2>,
    pub last_stroke_move_time: Option<Instant>,
    pub recognized_draft_shape: Option<crate::geometry::RecognizedShape>,
    pub snap_initial_shape: Option<crate::geometry::RecognizedShape>,
    pub snap_flash_time: Option<Instant>,
    pub auto_shape_enabled: bool,

    // Lasso selection
    pub lasso_points: Vec<Pos2>,
    pub selected_ids: Vec<String>,
    pub is_dragging_selection: bool,
    pub selection_drag_page_id: Option<String>,
    pub drag_start_pos: Option<Pos2>,
    pub resize_corner: Option<ResizeCorner>,
    pub resize_initial_bounds: Option<Rect>,
    pub resize_initial_frame: Option<crate::geometry::SelectionFrame>,
    pub resize_handle_offset: Vec2,
    pub resize_initial_objects: Vec<(String, DrawObject)>,

    // Laser pointer (glowing neon multi-stroke trail with idle decay)
    pub laser_strokes: Vec<Vec<Pos2>>,
    pub current_laser_stroke: Vec<Pos2>,
    pub laser_last_active: Instant,
    pub laser_is_drawing: bool,
    pub laser_points: Vec<LaserTrailPoint>,
    pub laser_color: Color32,
    pub laser_color_mode: crate::model::LaserColorMode,

    // Performance optimizations: Mesh caching (beranggaran memori), Highlighter Layer caching & Spatial Index
    pub mesh_cache: HashMap<(String, u32), Mesh>,
    pub mesh_cache_bytes: usize,
    pub highlighter_cache: HighlighterLayerCache,
    pub spatial_grid: SpatialGrid,
    pub spatial_grid_page_id: Option<String>,

    // Fase 3: Texture cache & sidebar thumbnail cache (beranggaran memori LRU) & Active notebook ID
    pub texture_cache: HashMap<(String, String), TextureCacheEntry>,
    pub texture_cache_bytes: usize,
    pub texture_cache_tick: u64,
    pub sidebar_thumb_cache: HashMap<(String, String), TextureCacheEntry>,
    pub sidebar_thumb_bytes: usize,
    pub sidebar_thumb_tick: u64,
    pub failed_texture_loads: HashSet<(String, String)>,
    pub active_notebook_id: Option<String>,

    // Fase 4: Object clipboard
    pub object_clipboard: Vec<DrawObject>,
    pub app_clipboard_timestamp: Option<Instant>,
    pub request_paste_image: Option<(String, Pos2)>,
    pub hovered_page_id: Option<String>,
    pub hovered_page_pos: Option<Pos2>,
    pub last_interacted_page_id: Option<String>,

    // Fase 8.2: Eraser mode & undo tracking per drag gesture
    pub eraser_mode: EraserMode,
    pub eraser_undo_pushed: bool,
    pub last_whole_erase_pos: Option<Pos2>,
    pub last_erase_sample_pos: Option<Pos2>,

    // Fase 8.3: Zoom Window state
    pub show_zoom_window: bool,
    pub zoom_target_rect: Rect,
    pub zoom_draft_stroke: Option<Vec<StrokePoint>>,
    pub zoom_raw_stroke_samples: Vec<RawPointerSample>,
    pub zoom_wrote_in_advance_zone: bool,

    // Fase 8.5: Palm Rejection state
    pub palm_rejection_enabled: bool,

    // Task 1 & Settings: Pressure Sensitivity
    pub pressure_sensitivity_enabled: bool,
    pub pressure_min: f32,
    pub pressure_multiplier: f32,
    pub active_touch_id: Option<egui::TouchId>,

    // Task 3: Highlighter system configuration
    pub highlighter_opacity: f32,
    pub highlighter_pressure_enabled: bool,

    // Inline text editing
    pub editing_text_id: Option<String>,
    pub focus_text_edit: bool,
    #[allow(dead_code)]
    pub text_buffer: String,

    // Task 5: Text & Sticky Note formatting defaults
    pub text_font_size: f32,
    pub text_font_family: crate::model::FontFamilyPreset,
    pub text_bold: bool,
    pub text_italic: bool,
    pub text_alignment: crate::model::TextAlign,
    pub text_color: Color32,
    pub sticky_bg_color: Color32,

    // Task 6: Lasso selection mode (Containment vs Intersection)
    pub lasso_selection_mode: crate::model::LassoSelectionMode,

    // Task 10: Equation Tool State & Modal Dialog
    pub show_equation_dialog: bool,
    pub equation_latex_buffer: String,
    pub editing_equation_id: Option<String>,
    pub equation_insert_pos: Pos2,
    pub equation_target_page_id: Option<String>,
    pub equation_font_size: f32,

    // Fase G7: Connector interactive creation & snapping state
    pub draft_connector_start: Option<crate::model::ConnectorEnd>,
    pub draft_connector_current: Option<crate::model::Point2D>,
    pub connector_snap_candidate:
        Option<(String, crate::model::ConnectionSite, crate::model::Point2D)>,

    // Fase G11: Grid & Ruler Snapping, Smart Alignment Guides
    pub snap_to_grid: bool,
    pub smart_guides: bool,
    pub grid_spacing: f32,
    pub active_alignment_guides: Vec<crate::geometry::AlignmentGuide>,

    // Sinkronisasi konfigurasi shortcut & bahasa untuk menu konteks dan dialog kanvas
    pub shortcuts: crate::model::ShortcutSettings,
    pub language: crate::model::AppLanguage,
}

impl Default for CanvasState {
    fn default() -> Self {
        Self {
            current_tool: ActiveTool::Pen,
            stroke_color: Color32::from_rgb(25, 27, 32),
            stroke_width: 3.0,
            stroke_style: StrokeStyle::Solid,
            zoom: 1.0,
            pan_offset: Vec2::ZERO,
            smoothing_steps: 3,
            undo_stacks: HashMap::new(),
            redo_stacks: HashMap::new(),
            undo_page_order: Vec::new(),
            redo_page_order: Vec::new(),
            active_stroke_page_id: None,
            draft_stroke: None,
            raw_stroke_samples: Vec::new(),
            last_completed_raw_samples: Vec::new(),
            pending_press_event: None,
            pointer_sample_seq: 0,
            pointer_gesture_active: false,
            stroke_committed_this_frame: false,
            draft_shape_start: None,
            draft_shape_current: None,
            last_stroke_move_time: None,
            recognized_draft_shape: None,
            snap_initial_shape: None,
            snap_flash_time: None,
            auto_shape_enabled: true,
            lasso_points: Vec::new(),
            selected_ids: Vec::new(),
            is_dragging_selection: false,
            selection_drag_page_id: None,
            drag_start_pos: None,
            resize_corner: None,
            resize_initial_bounds: None,
            resize_initial_frame: None,
            resize_handle_offset: Vec2::ZERO,
            resize_initial_objects: Vec::new(),
            laser_strokes: Vec::new(),
            current_laser_stroke: Vec::new(),
            laser_last_active: Instant::now(),
            laser_is_drawing: false,
            laser_points: Vec::new(),
            laser_color: crate::model::default_laser_color().to_color32(),
            laser_color_mode: crate::model::LaserColorMode::Solid,
            mesh_cache: HashMap::new(),
            mesh_cache_bytes: 0,
            highlighter_cache: HighlighterLayerCache::new(),
            spatial_grid: SpatialGrid::new(100.0),
            spatial_grid_page_id: None,
            texture_cache: HashMap::new(),
            texture_cache_bytes: 0,
            texture_cache_tick: 0,
            sidebar_thumb_cache: HashMap::new(),
            sidebar_thumb_bytes: 0,
            sidebar_thumb_tick: 0,
            failed_texture_loads: HashSet::new(),
            active_notebook_id: None,
            object_clipboard: Vec::new(),
            app_clipboard_timestamp: None,
            request_paste_image: None,
            hovered_page_id: None,
            hovered_page_pos: None,
            last_interacted_page_id: None,
            eraser_mode: EraserMode::Partial,
            eraser_undo_pushed: false,
            last_whole_erase_pos: None,
            last_erase_sample_pos: None,
            show_zoom_window: false,
            zoom_target_rect: Rect::from_min_size(Pos2::new(40.0, 90.0), Vec2::new(220.0, 80.0)),
            zoom_draft_stroke: None,
            zoom_raw_stroke_samples: Vec::new(),
            zoom_wrote_in_advance_zone: false,
            palm_rejection_enabled: true,
            pressure_sensitivity_enabled: true,
            pressure_min: 0.2,
            pressure_multiplier: 1.0,
            active_touch_id: None,
            highlighter_opacity: crate::model::HIGHLIGHTER_OPACITY_F32,
            highlighter_pressure_enabled: false,
            editing_text_id: None,
            focus_text_edit: false,
            text_buffer: String::new(),
            text_font_size: 16.0,
            text_font_family: crate::model::FontFamilyPreset::SansSerif,
            text_bold: false,
            text_italic: false,
            text_alignment: crate::model::TextAlign::Left,
            text_color: Color32::from_rgb(35, 35, 35),
            sticky_bg_color: Color32::from_rgb(254, 243, 189),
            lasso_selection_mode: crate::model::LassoSelectionMode::default(),
            show_equation_dialog: false,
            equation_latex_buffer: String::new(),
            editing_equation_id: None,
            equation_insert_pos: Pos2::new(100.0, 100.0),
            equation_target_page_id: None,
            equation_font_size: 22.0,
            draft_connector_start: None,
            draft_connector_current: None,
            connector_snap_candidate: None,
            snap_to_grid: false,
            smart_guides: true,
            grid_spacing: 30.0,
            active_alignment_guides: Vec::new(),
            shortcuts: crate::model::ShortcutSettings::default(),
            language: crate::model::AppLanguage::Indonesian,
        }
    }
}

impl CanvasState {
    pub const MAX_UNDO_DEPTH: usize = 60;
    pub const MAX_UNDO_PAGES: usize = 4;
    pub const MIN_ZOOM: f32 = 0.4;
    pub const MAX_ZOOM: f32 = 10.0;
    pub const MAX_TEXTURE_CACHE_BYTES: usize = 16 * 1024 * 1024;
    pub const MAX_TEXTURE_CACHE_ENTRIES: usize = 32;
    pub const MAX_CANVAS_TEXTURE_SIDE: u32 = 1600;
    pub const MAX_SIDEBAR_THUMB_BYTES: usize = 4 * 1024 * 1024;
    pub const MAX_SIDEBAR_THUMB_ENTRIES: usize = 48;
    pub const MAX_SIDEBAR_THUMB_SIDE: u32 = 220;
    pub const MAX_MESH_CACHE_BYTES: usize = 6 * 1024 * 1024;
    pub const MAX_MESH_CACHE_ENTRIES: usize = 300;
    pub const MAX_FAILED_TEXTURE_LOADS: usize = 128;

    #[inline]
    pub fn effective_pressure(&self, raw: f32) -> f32 {
        crate::model::calculate_effective_pressure(
            self.pressure_sensitivity_enabled,
            self.pressure_min,
            self.pressure_multiplier,
            raw,
        )
    }

    /// Menghitung tekanan efektif untuk sampel pointer dengan memperhitungkan jenis tool,
    /// konfigurasi pressure sensitivity, dan fallback perangkat (mouse vs stylus/touch).
    #[inline]
    pub fn resolve_sample_pressure(
        &self,
        raw_pressure: Option<f32>,
        is_highlighter: bool,
        previous_pressure: Option<f32>,
    ) -> f32 {
        if (is_highlighter && !self.highlighter_pressure_enabled)
            || !self.pressure_sensitivity_enabled
        {
            1.0
        } else if let Some(f) = raw_pressure {
            self.effective_pressure(f.clamp(0.0, 1.0))
        } else if self.active_touch_id.is_some() {
            previous_pressure.unwrap_or_else(|| self.effective_pressure(1.0))
        } else {
            self.effective_pressure(1.0)
        }
    }

    pub fn insert_texture_entry(
        &mut self,
        notebook_id: &str,
        asset_id: &str,
        handle: TextureHandle,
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
            if let Some(oldest_key) = self
                .texture_cache
                .iter()
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(k, _)| k.clone())
            {
                if let Some(removed) = self.texture_cache.remove(&oldest_key) {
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
    }

    pub fn release_editor_caches(&mut self) {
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

    pub fn purge_pages_undo(&mut self, page_ids: &[String]) {
        if page_ids.is_empty() {
            return;
        }
        for pid in page_ids {
            self.undo_stacks.remove(pid);
            self.redo_stacks.remove(pid);
        }
        self.undo_page_order
            .retain(|id| !page_ids.iter().any(|p| p == id));
        self.redo_page_order
            .retain(|id| !page_ids.iter().any(|p| p == id));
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
    pub fn copy_selected(&mut self, objects: &[DrawObject]) {
        self.object_clipboard = objects
            .iter()
            .filter(|o| self.selected_ids.contains(&o.id().to_string()))
            .cloned()
            .collect();
        if !self.object_clipboard.is_empty() {
            self.app_clipboard_timestamp = Some(Instant::now());
        }
    }

    pub fn cut_selected(&mut self, page: &mut Page) {
        self.copy_selected(&page.objects);
        self.delete_selected(page);
    }

    pub fn delete_selected(&mut self, page: &mut Page) {
        if self.selected_ids.is_empty() {
            return;
        }
        let ids_to_delete: Vec<String> = page
            .objects
            .iter()
            .filter(|o| self.selected_ids.contains(&o.id().to_string()) && !o.is_locked())
            .map(|o| o.id().to_string())
            .collect();
        if ids_to_delete.is_empty() {
            return;
        }
        self.push_undo(&page.id, &page.objects);
        // Lepaskan connector yang terikat pada bentuk yang akan dihapus (Asumsi A5 / Task 7.5)
        crate::geometry::detach_connectors_from_shapes(&mut page.objects, &ids_to_delete);
        for id in &ids_to_delete {
            self.mesh_cache.retain(|(k, _), _| k != id);
        }
        page.objects
            .retain(|o| !ids_to_delete.contains(&o.id().to_string()));
        self.selected_ids.retain(|id| !ids_to_delete.contains(id));
        self.rebuild_spatial_grid(&page.id, &page.objects);
    }

    pub fn duplicate_selected(&mut self, page: &mut Page) {
        if self.selected_ids.is_empty() {
            return;
        }
        self.push_undo(&page.id, &page.objects);
        let mut new_ids = Vec::new();
        let mut duplicated = Vec::new();
        let mut id_map = std::collections::HashMap::new();

        for obj in &page.objects {
            if self.selected_ids.contains(&obj.id().to_string()) {
                let mut clone = obj.clone();
                let old_id = obj.id().to_string();
                let new_id = Uuid::new_v4().to_string();
                id_map.insert(old_id, new_id.clone());
                crate::geometry::translate_object(&mut clone, 20.0, 20.0);
                match &mut clone {
                    DrawObject::Stroke { id, .. }
                    | DrawObject::Shape { id, .. }
                    | DrawObject::Text { id, .. }
                    | DrawObject::StickyNote { id, .. }
                    | DrawObject::Image { id, .. }
                    | DrawObject::Connector { id, .. }
                    | DrawObject::Equation { id, .. } => *id = new_id.clone(),
                }
                new_ids.push(new_id);
                duplicated.push(clone);
            }
        }

        // Remap connector endpoints (Task 7.5)
        crate::geometry::remap_connector_endpoints_on_copy(&mut duplicated, &id_map, &page.objects);

        page.objects.extend(duplicated);
        self.selected_ids = new_ids;
        self.rebuild_spatial_grid(&page.id, &page.objects);
    }

    pub fn paste_clipboard(&mut self, page: &mut Page, target_pos: Option<Pos2>) {
        if self.object_clipboard.is_empty() {
            return;
        }
        self.push_undo(&page.id, &page.objects);
        let mut new_ids = Vec::new();
        let mut pasted = self.object_clipboard.clone();
        let mut id_map = std::collections::HashMap::new();

        let offset = if let Some(target) = target_pos {
            let b = combined_bounds(&pasted.iter().collect::<Vec<_>>()).unwrap_or(Rect::NOTHING);
            target - b.center()
        } else {
            Vec2::new(20.0, 20.0)
        };

        for obj in &mut pasted {
            let old_id = obj.id().to_string();
            let new_id = Uuid::new_v4().to_string();
            id_map.insert(old_id, new_id.clone());
            crate::geometry::translate_object(obj, offset.x, offset.y);
            match obj {
                DrawObject::Stroke { id, .. }
                | DrawObject::Shape { id, .. }
                | DrawObject::Text { id, .. }
                | DrawObject::StickyNote { id, .. }
                | DrawObject::Image { id, .. }
                | DrawObject::Connector { id, .. }
                | DrawObject::Equation { id, .. } => *id = new_id.clone(),
            }
            new_ids.push(new_id);
        }

        // Remap connector endpoints (Task 7.5)
        crate::geometry::remap_connector_endpoints_on_copy(
            &mut pasted,
            &id_map,
            &self.object_clipboard,
        );

        page.objects.extend(pasted);
        self.selected_ids = new_ids;
        self.rebuild_spatial_grid(&page.id, &page.objects);
    }

    /// Menghitung radius penghapus dalam satuan koordinat halaman untuk skala tampilan tertentu
    /// (`state.zoom` pada kanvas utama atau `scale` pada Zoom Window).
    pub fn eraser_page_radius_for_scale(&self, scale: f32) -> f32 {
        let safe_scale = scale.max(0.05);
        match self.eraser_mode {
            EraserMode::WholeStroke => (3.8 / safe_scale).clamp(1.8, 4.5),
            EraserMode::Partial => (10.0 / safe_scale).clamp(4.0, 16.0),
        }
    }

    /// Radius penghapus aktif pada kanvas utama dalam satuan koordinat halaman.
    pub fn eraser_page_radius(&self) -> f32 {
        self.eraser_page_radius_for_scale(self.zoom)
    }

    /// Radius visual kursor penghapus dalam piksel layar untuk skala tampilan tertentu
    /// (cocok 1:1 dengan area hit-test `erase_at` / `erase_along_segment`).
    pub fn eraser_screen_radius_for_scale(&self, scale: f32) -> f32 {
        let safe_scale = scale.max(0.05);
        self.eraser_page_radius_for_scale(safe_scale) * safe_scale
    }

    /// Radius visual kursor penghapus aktif pada kanvas utama dalam piksel layar.
    pub fn eraser_screen_radius(&self) -> f32 {
        self.eraser_screen_radius_for_scale(self.zoom)
    }

    /// Fase 8.2: Menghapus atau memotong objek pada titik `page_p` sesuai `self.eraser_mode`.
    /// Mengembalikan `true` jika ada objek yang terpotong atau terhapus.
    pub fn erase_at(&mut self, page: &mut Page, page_p: Pos2, radius: f32) -> bool {
        if self.spatial_grid_page_id.as_deref() != Some(&page.id) {
            self.rebuild_spatial_grid(&page.id, &page.objects);
        }
        let candidate_indices = self.spatial_grid.query_point(page_p, radius);
        if candidate_indices.is_empty() {
            return false;
        }

        match self.eraser_mode {
            EraserMode::WholeStroke => {
                // Cegah penghapusan beruntun di titik persimpangan/sambungan yang sama akibat gerakan mikro (1-2px)
                if let Some(prev_pos) = self.last_whole_erase_pos
                    && (page_p - prev_pos).length() < 9.0
                {
                    return false;
                }

                // Gunakan toleransi presisi ketat dan pilih HANYA 1 stroke terdekat di bawah ujung penghapus
                let precision_tol = radius.min(4.5);
                let mut best_match: Option<(usize, f32)> = None;

                for &idx in &candidate_indices {
                    if idx < page.objects.len()
                        && !page.objects[idx].is_locked()
                        && let Some(dist) = distance_to_object(&page.objects[idx], page_p)
                        && dist <= precision_tol
                    {
                        match best_match {
                            None => best_match = Some((idx, dist)),
                            Some((best_idx, best_dist)) => {
                                if dist + 0.25 < best_dist
                                    || ((dist - best_dist).abs() <= 0.25 && idx > best_idx)
                                {
                                    best_match = Some((idx, dist));
                                }
                            }
                        }
                    }
                }

                if let Some((target_idx, _)) = best_match {
                    if !self.eraser_undo_pushed {
                        self.push_undo(&page.id, &page.objects);
                        self.eraser_undo_pushed = true;
                    }
                    let rem_id = page.objects[target_idx].id().to_string();
                    crate::geometry::detach_connectors_from_shapes(
                        &mut page.objects,
                        std::slice::from_ref(&rem_id),
                    );
                    self.mesh_cache.retain(|(k, _), _| k != &rem_id);
                    self.selected_ids.retain(|id| id != &rem_id);
                    page.objects.remove(target_idx);
                    self.rebuild_spatial_grid(&page.id, &page.objects);
                    self.last_whole_erase_pos = Some(page_p);
                    return true;
                }
                false
            }
            EraserMode::Partial => {
                let mut modifications: HashMap<usize, Option<Vec<Vec<StrokePoint>>>> =
                    HashMap::new();

                for &idx in &candidate_indices {
                    if idx >= page.objects.len() {
                        continue;
                    }
                    match &page.objects[idx] {
                        DrawObject::Stroke { points, width, .. } => {
                            let eff_radius = radius + width * 0.5;
                            if let Some(segments) =
                                split_stroke_by_eraser(points, page_p, eff_radius)
                            {
                                modifications.insert(idx, Some(segments));
                            }
                        }
                        other => {
                            if !other.is_locked() && hit_test_object(other, page_p, radius) {
                                modifications.insert(idx, None);
                            }
                        }
                    }
                }

                if modifications.is_empty() {
                    return false;
                }

                if !self.eraser_undo_pushed {
                    self.push_undo(&page.id, &page.objects);
                    self.eraser_undo_pushed = true;
                }

                let mut deleted_shape_ids = Vec::new();
                let mut new_objects = Vec::with_capacity(page.objects.len() + modifications.len());
                for (idx, obj) in page.objects.drain(..).enumerate() {
                    if let Some(mod_entry) = modifications.remove(&idx) {
                        let old_id = obj.id().to_string();
                        self.mesh_cache.retain(|(k, _), _| k != &old_id);
                        self.selected_ids.retain(|id| id != &old_id);
                        if let DrawObject::Shape { id, .. } = &obj {
                            deleted_shape_ids.push(id.clone());
                        }

                        if let (
                            Some(segments),
                            DrawObject::Stroke {
                                color,
                                width,
                                is_highlighter,
                                style,
                                ..
                            },
                        ) = (mod_entry, obj)
                        {
                            for seg in segments {
                                new_objects.push(DrawObject::Stroke {
                                    id: Uuid::new_v4().to_string(),
                                    points: seg,
                                    color: color.clone(),
                                    width,
                                    is_highlighter,
                                    style,
                                });
                            }
                        }
                    } else {
                        new_objects.push(obj);
                    }
                }

                if !deleted_shape_ids.is_empty() {
                    crate::geometry::detach_connectors_from_shapes(
                        &mut new_objects,
                        &deleted_shape_ids,
                    );
                }

                page.objects = new_objects;
                self.rebuild_spatial_grid(&page.id, &page.objects);
                true
            }
        }
    }

    /// Menghapus objek secara kontinu di sepanjang segmen pergerakan pointer (`from` -> `to`)
    /// agar pergerakan penghapus yang cepat tidak melompati goresan di antara sampel.
    pub fn erase_along_segment(
        &mut self,
        page: &mut Page,
        from: Pos2,
        to: Pos2,
        radius: f32,
    ) -> bool {
        let delta = to - from;
        let dist = delta.length();
        let step_dist = (radius * 0.5).max(1.0);
        if dist <= step_dist {
            return self.erase_at(page, to, radius);
        }
        let steps = (dist / step_dist).ceil() as usize;
        let mut any_erased = false;
        for step in 1..=steps {
            let t = step as f32 / steps as f32;
            let p = from + delta * t;
            if self.erase_at(page, p, radius) {
                any_erased = true;
            }
        }
        any_erased
    }

    pub fn advance_zoom_target(&mut self, page_width: f32, page_height: f32) {
        let w = self.zoom_target_rect.width();
        let h = self.zoom_target_rect.height();
        let step_x = w * 0.65;
        let left_margin = 30.0_f32.min((page_width - w).max(0.0));
        let max_x = (page_width - w - 15.0).max(left_margin);

        let mut new_min = self.zoom_target_rect.min;
        if new_min.x + step_x <= max_x {
            new_min.x += step_x;
        } else {
            new_min.x = left_margin;
            new_min.y = (new_min.y + h * 0.80).min((page_height - h - 15.0).max(0.0));
        }
        self.zoom_target_rect = Rect::from_min_size(new_min, Vec2::new(w, h));
    }

    pub fn newline_zoom_target(&mut self, page_width: f32, page_height: f32) {
        let w = self.zoom_target_rect.width();
        let h = self.zoom_target_rect.height();
        let left_margin = 30.0_f32.min((page_width - w).max(0.0));
        let new_y = (self.zoom_target_rect.min.y + h * 0.80).min((page_height - h - 15.0).max(0.0));
        self.zoom_target_rect = Rect::from_min_size(Pos2::new(left_margin, new_y), Vec2::new(w, h));
    }

    pub fn is_selected_locked(&self, page: &Page) -> bool {
        if self.selected_ids.is_empty() {
            return false;
        }
        page.objects
            .iter()
            .any(|o| self.selected_ids.contains(&o.id().to_string()) && o.is_locked())
    }

    pub fn toggle_lock_selected(&mut self, page: &mut Page) -> bool {
        if self.selected_ids.is_empty() {
            return false;
        }
        let lockable_count = page
            .objects
            .iter()
            .filter(|o| {
                self.selected_ids.contains(&o.id().to_string())
                    && matches!(o, DrawObject::Shape { .. } | DrawObject::Connector { .. })
            })
            .count();
        if lockable_count == 0 {
            return false;
        }

        let all_locked = page.objects.iter().all(|o| {
            if self.selected_ids.contains(&o.id().to_string())
                && matches!(o, DrawObject::Shape { .. } | DrawObject::Connector { .. })
            {
                o.is_locked()
            } else {
                true
            }
        });

        self.push_undo(&page.id, &page.objects);
        let new_locked = !all_locked;
        for obj in &mut page.objects {
            if self.selected_ids.contains(&obj.id().to_string()) {
                obj.set_locked(new_locked);
            }
        }
        true
    }

    pub fn flip_selected_horizontal(&mut self, page: &mut Page) {
        let selected: Vec<&DrawObject> = page
            .objects
            .iter()
            .filter(|o| self.selected_ids.contains(&o.id().to_string()) && !o.is_locked())
            .collect();
        if let Some(b) = combined_bounds(&selected) {
            self.push_undo(&page.id, &page.objects);
            let center_x = b.center().x;
            for obj in &mut page.objects {
                if self.selected_ids.contains(&obj.id().to_string()) && !obj.is_locked() {
                    crate::geometry::flip_object_horizontal(obj, center_x);
                    let id = obj.id().to_string();
                    self.mesh_cache.retain(|(k, _), _| k != &id);
                }
            }
            self.rebuild_spatial_grid(&page.id, &page.objects);
        }
    }

    pub fn flip_selected_vertical(&mut self, page: &mut Page) {
        let selected: Vec<&DrawObject> = page
            .objects
            .iter()
            .filter(|o| self.selected_ids.contains(&o.id().to_string()) && !o.is_locked())
            .collect();
        if let Some(b) = combined_bounds(&selected) {
            self.push_undo(&page.id, &page.objects);
            let center_y = b.center().y;
            for obj in &mut page.objects {
                if self.selected_ids.contains(&obj.id().to_string()) && !obj.is_locked() {
                    crate::geometry::flip_object_vertical(obj, center_y);
                    let id = obj.id().to_string();
                    self.mesh_cache.retain(|(k, _), _| k != &id);
                }
            }
            self.rebuild_spatial_grid(&page.id, &page.objects);
        }
    }

    pub fn bring_selected_to_front(&mut self, page: &mut Page) {
        if self.selected_ids.is_empty() {
            return;
        }
        self.push_undo(&page.id, &page.objects);
        let mut selected = Vec::new();
        let mut unselected = Vec::new();
        for obj in page.objects.drain(..) {
            if self.selected_ids.contains(&obj.id().to_string()) {
                selected.push(obj);
            } else {
                unselected.push(obj);
            }
        }
        unselected.extend(selected);
        page.objects = unselected;
        self.rebuild_spatial_grid(&page.id, &page.objects);
    }

    pub fn send_selected_to_back(&mut self, page: &mut Page) {
        if self.selected_ids.is_empty() {
            return;
        }
        self.push_undo(&page.id, &page.objects);
        let mut selected = Vec::new();
        let mut unselected = Vec::new();
        for obj in page.objects.drain(..) {
            if self.selected_ids.contains(&obj.id().to_string()) {
                selected.push(obj);
            } else {
                unselected.push(obj);
            }
        }
        selected.extend(unselected);
        page.objects = selected;
        self.rebuild_spatial_grid(&page.id, &page.objects);
    }

    fn make_shared_object_snapshot(
        objects: &[DrawObject],
        prev: Option<&[Arc<DrawObject>]>,
    ) -> Vec<Arc<DrawObject>> {
        let Some(prev_slice) = prev else {
            return objects.iter().cloned().map(Arc::new).collect();
        };
        let prev_by_id: HashMap<&str, &Arc<DrawObject>> =
            prev_slice.iter().map(|a| (a.id(), a)).collect();
        objects
            .iter()
            .map(|obj| {
                if let Some(&prev_arc) = prev_by_id.get(obj.id())
                    && prev_arc.as_ref() == obj
                {
                    Arc::clone(prev_arc)
                } else {
                    Arc::new(obj.clone())
                }
            })
            .collect()
    }

    #[inline]
    fn snapshot_matches_objects(snapshot: &[Arc<DrawObject>], objects: &[DrawObject]) -> bool {
        snapshot.len() == objects.len()
            && snapshot
                .iter()
                .zip(objects.iter())
                .all(|(a, b)| a.as_ref() == b)
    }

    pub fn push_undo(&mut self, page_id: &str, objects: &[DrawObject]) {
        let stack = self.undo_stacks.entry(page_id.to_string()).or_default();
        if let Some(top) = stack.last()
            && Self::snapshot_matches_objects(top, objects)
        {
            return;
        }
        let snapshot = Self::make_shared_object_snapshot(objects, stack.last().map(Vec::as_slice));
        stack.push(snapshot);
        if stack.len() > Self::MAX_UNDO_DEPTH {
            stack.remove(0);
        }
        self.undo_page_order.push(page_id.to_string());
        if self.undo_page_order.len() > Self::MAX_UNDO_DEPTH * Self::MAX_UNDO_PAGES {
            self.undo_page_order.remove(0);
        }
        self.redo_stacks
            .entry(page_id.to_string())
            .or_default()
            .clear();
        self.redo_page_order.retain(|id| id != page_id);

        if self.undo_stacks.len() > Self::MAX_UNDO_PAGES
            && let Some(victim_id) = self
                .undo_stacks
                .keys()
                .filter(|k| k.as_str() != page_id)
                .min_by_key(|k| {
                    self.undo_page_order
                        .iter()
                        .rposition(|id| id == *k)
                        .unwrap_or(0)
                })
                .cloned()
        {
            self.purge_pages_undo(&[victim_id]);
        }
    }

    pub fn clean_redundant_top_undo(&mut self, page_id: &str, objects: &[DrawObject]) {
        if let Some(stack) = self.undo_stacks.get_mut(page_id)
            && let Some(top) = stack.last()
            && Self::snapshot_matches_objects(top, objects)
        {
            stack.pop();
            if let Some(pos) = self.undo_page_order.iter().rposition(|id| id == page_id) {
                self.undo_page_order.remove(pos);
            }
        }
    }

    pub fn last_undo_page_id(&self) -> Option<&str> {
        for id in self.undo_page_order.iter().rev() {
            if self.can_undo(id) {
                return Some(id.as_str());
            }
        }
        None
    }

    pub fn last_redo_page_id(&self) -> Option<&str> {
        for id in self.redo_page_order.iter().rev() {
            if self.can_redo(id) {
                return Some(id.as_str());
            }
        }
        None
    }

    pub fn can_undo(&self, page_id: &str) -> bool {
        self.undo_stacks.get(page_id).is_some_and(|s| !s.is_empty())
    }

    pub fn can_redo(&self, page_id: &str) -> bool {
        self.redo_stacks.get(page_id).is_some_and(|s| !s.is_empty())
    }

    pub fn undo(&mut self, page: &mut Page) {
        if let Some(stack) = self.undo_stacks.get_mut(&page.id)
            && let Some(previous) = stack.pop()
        {
            let prev_ref = stack.last().map(Vec::as_slice);
            let current_snapshot = Self::make_shared_object_snapshot(&page.objects, prev_ref);
            let redo_stack = self.redo_stacks.entry(page.id.clone()).or_default();
            redo_stack.push(current_snapshot);
            if redo_stack.len() > Self::MAX_UNDO_DEPTH {
                redo_stack.remove(0);
            }
            if let Some(pos) = self.undo_page_order.iter().rposition(|id| id == &page.id) {
                self.undo_page_order.remove(pos);
            }
            self.redo_page_order.push(page.id.clone());
            if self.redo_page_order.len() > Self::MAX_UNDO_DEPTH * 2 {
                self.redo_page_order.remove(0);
            }

            page.objects = previous.into_iter().map(Arc::unwrap_or_clone).collect();
            self.selected_ids.clear();
            self.clear_mesh_cache();
            self.highlighter_cache.clear();
            self.rebuild_spatial_grid(&page.id, &page.objects);
        }
    }

    pub fn redo(&mut self, page: &mut Page) {
        if let Some(stack) = self.redo_stacks.get_mut(&page.id)
            && let Some(next) = stack.pop()
        {
            let undo_stack = self.undo_stacks.entry(page.id.clone()).or_default();
            let current_snapshot = Self::make_shared_object_snapshot(
                &page.objects,
                undo_stack.last().map(Vec::as_slice),
            );
            undo_stack.push(current_snapshot);
            if undo_stack.len() > Self::MAX_UNDO_DEPTH {
                undo_stack.remove(0);
            }
            if let Some(pos) = self.redo_page_order.iter().rposition(|id| id == &page.id) {
                self.redo_page_order.remove(pos);
            }
            self.undo_page_order.push(page.id.clone());
            if self.undo_page_order.len() > Self::MAX_UNDO_DEPTH * 2 {
                self.undo_page_order.remove(0);
            }

            page.objects = next.into_iter().map(Arc::unwrap_or_clone).collect();
            self.selected_ids.clear();
            self.clear_mesh_cache();
            self.highlighter_cache.clear();
            self.rebuild_spatial_grid(&page.id, &page.objects);
        }
    }

    /// Membersihkan seluruh state draft sementara alat kanvas tanpa memengaruhi zoom window atau undo history.
    pub fn clear_active_draft_state(&mut self) {
        self.active_stroke_page_id = None;
        self.selection_drag_page_id = None;
        self.draft_stroke = None;
        self.raw_stroke_samples.clear();
        self.pending_press_event = None;
        self.pointer_sample_seq = 0;
        self.pointer_gesture_active = false;
        self.draft_shape_start = None;
        self.draft_shape_current = None;
        self.last_stroke_move_time = None;
        self.recognized_draft_shape = None;
        self.snap_initial_shape = None;
        self.snap_flash_time = None;
        self.active_touch_id = None;
        self.draft_connector_start = None;
        self.draft_connector_current = None;
        self.connector_snap_candidate = None;
        self.last_erase_sample_pos = None;
        self.lasso_points.clear();
        self.resize_initial_bounds = None;
        self.resize_initial_frame = None;
        self.resize_handle_offset = Vec2::ZERO;
        self.resize_initial_objects.clear();
    }
}
