use crate::app::state::RustNotesApp;
use crate::app::types::{AddPagePosition, ViewMode};
use crate::model::{PageOrientation, PaperSizePreset};
use eframe::egui::{Pos2, Vec2};

impl RustNotesApp {
    pub(crate) fn open_page_resize_modal(&mut self, nb_idx: usize, page_idx: usize) {
        if let Some(nb) = self.library.notebooks.get(nb_idx)
            && let Some(p) = nb.pages.get(page_idx)
        {
            self.resize_target_page_index = page_idx;
            self.resize_custom_width = p.width;
            self.resize_custom_height = p.height;
            self.resize_target_template = p.template;
            self.resize_apply_all_pages = false;
            if let Some((preset, orient)) = PaperSizePreset::match_dimensions(p.width, p.height) {
                self.resize_target_preset = preset;
                self.resize_target_orientation = orient;
                self.resize_use_custom_size = false;
            } else {
                self.resize_use_custom_size = true;
                self.resize_target_preset = PaperSizePreset::A4;
                self.resize_target_orientation = if p.width > p.height {
                    PageOrientation::Landscape
                } else {
                    PageOrientation::Portrait
                };
            }
            self.show_page_resize_modal = true;
        }
    }

    /// Buka modal penambahan halaman baru dengan menampilkan template aktif dan opsi kustomisasi.
    pub(crate) fn open_add_page_modal(&mut self, nb_idx: usize) {
        if let Some(nb) = self.library.notebooks.get(nb_idx) {
            // Prioritaskan format halaman yang sedang aktif (atau halaman terakhir jika di luar batas)
            let page_opt = nb
                .pages
                .get(self.current_page_index)
                .or_else(|| nb.pages.last());

            if let Some(p) = page_opt {
                self.add_page_template = p.template;
                self.add_page_paper_color = p.paper_color.to_color32();
                self.add_page_custom_width = p.width;
                self.add_page_custom_height = p.height;

                if let Some((preset, orient)) = PaperSizePreset::match_dimensions(p.width, p.height)
                {
                    self.add_page_preset = preset;
                    self.add_page_orientation = orient;
                    self.add_page_use_custom_size = false;
                } else {
                    self.add_page_use_custom_size = true;
                    self.add_page_preset = PaperSizePreset::A4;
                    self.add_page_orientation = if p.width > p.height {
                        PageOrientation::Landscape
                    } else {
                        PageOrientation::Portrait
                    };
                }
            } else {
                // Fallback ke memori pembuatan halaman / notebook terakhir
                self.add_page_template = self.last_created_template;
                self.add_page_preset = self.last_created_preset;
                self.add_page_orientation = self.last_created_orientation;
                self.add_page_use_custom_size = self.last_created_use_custom;
                self.add_page_custom_width = self.last_created_width;
                self.add_page_custom_height = self.last_created_height;
                self.add_page_paper_color = self.last_created_paper_color;
            }

            self.add_page_target_pos = AddPagePosition::AfterCurrent;
            self.show_add_page_modal = true;
        }
    }

    /// Hitung posisi vertikal (offset Y dalam `ScrollArea`) untuk halaman `page_idx`
    /// pada mode `ViewMode::ContinuousVertical`.
    pub(crate) fn page_y_offset(&self, nb_idx: usize, page_idx: usize, zoom: f32) -> f32 {
        if let Some(nb) = self.library.notebooks.get(nb_idx) {
            let mut y = 0.0_f32;
            for p in nb.pages.iter().take(page_idx) {
                y += p.height * zoom + 24.0 * zoom;
            }
            y
        } else {
            0.0
        }
    }

    /// Navigasi ke halaman `page_idx` dan sinkronkan posisi scroll kanvas.
    pub(crate) fn navigate_to_page(&mut self, nb_idx: usize, page_idx: usize) {
        let Some(nb) = self.library.notebooks.get(nb_idx) else {
            return;
        };
        if nb.pages.is_empty() {
            return;
        }
        let target_idx = page_idx.min(nb.pages.len() - 1);
        if self.current_page_index != target_idx {
            self.canvas_state.selected_ids.clear();
        }
        self.current_page_index = target_idx;
        match self.view_mode {
            ViewMode::ContinuousVertical => {
                let target_y = self.page_y_offset(nb_idx, target_idx, self.canvas_state.zoom);
                let off = Vec2::new(0.0, target_y);
                self.canvas_scroll_offset = off;
                self.pending_scroll_offset = Some(off);
            }
            ViewMode::SinglePage => {
                self.canvas_pan_offset.y = 0.0;
                self.canvas_scroll_offset = Vec2::ZERO;
                self.pending_scroll_offset = Some(Vec2::ZERO);
            }
        }
    }

    /// Ubah mode tampilan (`SinglePage` <-> `ContinuousVertical`) sambil mempertahankan
    /// halaman yang sedang tampil di layar.
    pub(crate) fn set_view_mode(&mut self, nb_idx: usize, new_mode: ViewMode) {
        if self.view_mode == new_mode {
            return;
        }
        self.view_mode = new_mode;
        match new_mode {
            ViewMode::SinglePage => {
                // `self.current_page_index` sudah mengarah ke halaman yang tertampil saat scroll;
                // reset pan/scroll agar halaman tunggal tersebut tampil rapi di tengah.
                self.canvas_pan_offset = Vec2::ZERO;
                self.canvas_scroll_offset = Vec2::ZERO;
                self.pending_scroll_offset = Some(Vec2::ZERO);
            }
            ViewMode::ContinuousVertical => {
                // Lompat langsung ke posisi vertikal `self.current_page_index` agar tidak kembali ke halaman 1.
                let target_y =
                    self.page_y_offset(nb_idx, self.current_page_index, self.canvas_state.zoom);
                self.canvas_pan_offset = Vec2::ZERO;
                let off = Vec2::new(0.0, target_y);
                self.canvas_scroll_offset = off;
                self.pending_scroll_offset = Some(off);
            }
        }
    }

    /// Ubah tingkat zoom dengan titik jangkar (`anchor_screen_pos`, misalnya posisi kursor mouse)
    /// sehingga titik pada kertas di bawah kursor tetap berada di posisi layar yang sama.
    pub(crate) fn apply_zoom_anchored(
        &mut self,
        nb_idx: usize,
        new_zoom: f32,
        anchor_screen_pos: Option<Pos2>,
    ) {
        let old_zoom = self.canvas_state.zoom;
        let clamped_zoom = new_zoom.clamp(
            crate::canvas::CanvasState::MIN_ZOOM,
            crate::canvas::CanvasState::MAX_ZOOM,
        );
        if (clamped_zoom - old_zoom).abs() < 1e-4 {
            return;
        }
        let v_rect = self.last_canvas_viewport_rect;
        if v_rect.is_positive()
            && let Some(nb) = self.library.notebooks.get(nb_idx)
            && !nb.pages.is_empty()
        {
            let raw_anchor = anchor_screen_pos.unwrap_or_else(|| v_rect.center());
            let anchor = Pos2::new(
                raw_anchor.x.clamp(v_rect.left(), v_rect.right()),
                raw_anchor.y.clamp(v_rect.top(), v_rect.bottom()),
            );
            let cur_idx = self.current_page_index.min(nb.pages.len() - 1);
            let pw = nb.pages[cur_idx].width;

            // Horizontal anchor (berlaku untuk SinglePage maupun ContinuousVertical)
            let old_origin_x = v_rect.center().x - pw * old_zoom * 0.5 + self.canvas_pan_offset.x;
            let page_pt_x = (anchor.x - old_origin_x) / old_zoom;
            let new_default_origin_x = v_rect.center().x - pw * clamped_zoom * 0.5;
            self.canvas_pan_offset.x = (anchor.x - page_pt_x * clamped_zoom) - new_default_origin_x;

            let top_pad = self.editor_navbar_inset() + 12.0;
            // Vertical anchor
            match self.view_mode {
                ViewMode::SinglePage => {
                    let old_origin_y = v_rect.top() + top_pad + self.canvas_pan_offset.y;
                    let page_pt_y = (anchor.y - old_origin_y) / old_zoom;
                    let new_default_origin_y = v_rect.top() + top_pad;
                    self.canvas_pan_offset.y =
                        (anchor.y - page_pt_y * clamped_zoom) - new_default_origin_y;
                }
                ViewMode::ContinuousVertical => {
                    let rel_y = anchor.y - (v_rect.top() + top_pad);
                    let doc_y_old = self.canvas_scroll_offset.y + rel_y;
                    let doc_y_new = doc_y_old * (clamped_zoom / old_zoom);
                    let new_scroll_y = (doc_y_new - rel_y).max(0.0);
                    self.canvas_scroll_offset.y = new_scroll_y;
                    self.pending_scroll_offset = Some(Vec2::new(0.0, new_scroll_y));
                }
            }
        }
        self.canvas_state.zoom = clamped_zoom;
    }

    pub(crate) const MAX_DOC_UNDO_DEPTH: usize = 20;
}
