mod cache;
mod eraser;
mod selection_ops;
pub mod texture_loader;
mod undo;

pub use texture_loader::target_canvas_texture_side;

use super::highlighter_renderer::HighlighterLayerCache;
use super::sampling::{RawPointerSample, RawScreenEvent};
use super::types::{ActiveTool, EraserMode, ResizeCorner};
use crate::geometry::SpatialGrid;
use crate::model::{DrawObject, StrokePoint, StrokeStyle};
use eframe::egui::{Color32, Mesh, Pos2, Rect, TextureHandle, Vec2};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

pub struct TextureCacheEntry {
    pub handle: TextureHandle,
    pub bytes: usize,
    pub last_used: u64,
    pub max_side: u32,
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
    pub(crate) visible_texture_keys: HashSet<(String, String)>,
    pub(crate) pending_texture_loads: HashMap<(String, String), u32>,
    pub(crate) async_texture_loader: Option<texture_loader::AsyncTextureLoader>,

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
            visible_texture_keys: HashSet::new(),
            pending_texture_loads: HashMap::new(),
            async_texture_loader: None,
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
