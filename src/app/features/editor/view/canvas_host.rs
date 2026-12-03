use crate::app::state::RustNotesApp;
use crate::app::types::ViewMode;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{
    self, RADIUS_SM, ROW_COMPACT, SPACE_MD, SPACE_SM, SPACE_XS, TYPE_META, TYPE_SECONDARY,
    UiPalette,
};
use crate::canvas::{render_page_canvas, render_zoom_window_canvas};
use crate::model::AppLanguage;
use eframe::egui::{
    self, Align, Button, Color32, Layout, Pos2, Rect, RichText, ScrollArea, Sense, Stroke, Vec2,
};

impl RustNotesApp {
    pub(super) fn render_zoom_window_panel(
        &mut self,
        ctx: &egui::Context,
        nb_idx: usize,
        notebook_id: &str,
        palette: UiPalette,
        lang: AppLanguage,
    ) {
        // Floating / Bottom Zoom Window Panel for detailed writing with auto-advance
        if self.canvas_state.show_zoom_window {
            let scale = self.settings.zoom_window_scale.clamp(1.5, 4.0);
            let panel_height = self.canvas_state.zoom_target_rect.height() * scale + 52.0;
            egui::TopBottomPanel::bottom("zoom_window_panel")
                .exact_height(panel_height)
                .frame(
                    egui::Frame::NONE
                        .fill(palette.bg_card)
                        .stroke(Stroke::NONE)
                        .inner_margin(egui::Margin::symmetric(SPACE_MD as i8, SPACE_SM as i8)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.set_height(ROW_COMPACT);
                        ui.spacing_mut().item_spacing.x = SPACE_XS;
                        let (ic_rect, _) =
                            ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::hover());
                        icons::paint_icon(
                            ui.painter(),
                            ic_rect.center(),
                            14.0,
                            palette.accent_text,
                            Icon::ZoomIn,
                        );
                        ui.label(
                            theme::ui_medium(
                                ctx,
                                lang.tr(
                                    "Jendela Pembesar (Geser Otomatis)",
                                    "Zoom Window (Auto-Advance)",
                                ),
                                TYPE_SECONDARY,
                            )
                            .color(palette.text_primary),
                        );
                        ui.separator();
                        let cur_idx = self.current_page_index;
                        let (pw, ph) = {
                            let p = &self.library.notebooks[nb_idx].pages[cur_idx];
                            (p.width, p.height)
                        };
                        if icons::icon_button(
                            ui,
                            &palette,
                            Icon::ChevronLeft,
                            false,
                            Vec2::splat(26.0),
                            13.0,
                        )
                        .on_hover_text(lang.tr("Geser kiri", "Pan left"))
                        .clicked()
                        {
                            let w = self.canvas_state.zoom_target_rect.width();
                            let h = self.canvas_state.zoom_target_rect.height();
                            let mut min = self.canvas_state.zoom_target_rect.min;
                            min.x = (min.x - 40.0).max(0.0);
                            self.canvas_state.zoom_target_rect =
                                Rect::from_min_size(min, Vec2::new(w, h));
                        }
                        if icons::icon_button(
                            ui,
                            &palette,
                            Icon::ChevronRight,
                            false,
                            Vec2::splat(26.0),
                            13.0,
                        )
                        .on_hover_text(lang.tr("Geser kanan", "Pan right"))
                        .clicked()
                        {
                            self.canvas_state.advance_zoom_target(pw, ph);
                        }
                        if icons::icon_button(
                            ui,
                            &palette,
                            Icon::ChevronUp,
                            false,
                            Vec2::splat(26.0),
                            13.0,
                        )
                        .on_hover_text(lang.tr("Geser atas", "Pan up"))
                        .clicked()
                        {
                            let w = self.canvas_state.zoom_target_rect.width();
                            let h = self.canvas_state.zoom_target_rect.height();
                            let mut min = self.canvas_state.zoom_target_rect.min;
                            min.y = (min.y - 30.0).max(0.0);
                            self.canvas_state.zoom_target_rect =
                                Rect::from_min_size(min, Vec2::new(w, h));
                        }
                        if icons::icon_button(
                            ui,
                            &palette,
                            Icon::ChevronDown,
                            false,
                            Vec2::splat(26.0),
                            13.0,
                        )
                        .on_hover_text(lang.tr("Geser bawah", "Pan down"))
                        .clicked()
                        {
                            let w = self.canvas_state.zoom_target_rect.width();
                            let h = self.canvas_state.zoom_target_rect.height();
                            let mut min = self.canvas_state.zoom_target_rect.min;
                            min.y = (min.y + 30.0).min((ph - h).max(0.0));
                            self.canvas_state.zoom_target_rect =
                                Rect::from_min_size(min, Vec2::new(w, h));
                        }
                        if icons::icon_text_button(
                            ui,
                            &palette,
                            Icon::CornerDownLeft,
                            lang.tr("Baris Baru", "New Line"),
                            false,
                            96.0,
                        )
                        .on_hover_text(lang.tr(
                            "Pindah ke awal baris berikutnya",
                            "Move to start of next line",
                        ))
                        .clicked()
                        {
                            self.canvas_state.newline_zoom_target(pw, ph);
                        }
                        ui.separator();
                        ui.label(
                            RichText::new(lang.tr("Skala", "Scale"))
                                .size(TYPE_META)
                                .color(palette.text_muted),
                        );
                        for &s in &[2.0_f32, 2.5_f32, 3.0_f32] {
                            let is_sel = (self.settings.zoom_window_scale - s).abs() < 0.1;
                            let scale_btn = Button::new(
                                theme::ui_mono(format!("{s:.1}x"), TYPE_META).color(if is_sel {
                                    palette.accent_text
                                } else {
                                    palette.btn_neutral_text
                                }),
                            )
                            .fill(if is_sel {
                                palette.accent_soft_bg
                            } else {
                                palette.btn_neutral_bg
                            })
                            .stroke(Stroke::NONE)
                            .corner_radius(RADIUS_SM)
                            .min_size(Vec2::new(42.0, 26.0));
                            if ui.add(scale_btn).clicked() {
                                self.settings.zoom_window_scale = s;
                                self.persist_settings();
                            }
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icons::icon_button(
                                ui,
                                &palette,
                                Icon::Close,
                                false,
                                Vec2::splat(26.0),
                                13.0,
                            )
                            .on_hover_text(lang.tr("Tutup jendela pembesar", "Close zoom window"))
                            .clicked()
                            {
                                self.canvas_state.show_zoom_window = false;
                            }
                        });
                    });
                    ui.add_space(SPACE_XS);
                    ui.separator();
                    ui.vertical_centered(|ui| {
                        let cur_idx = self.current_page_index;
                        let page = &mut self.library.notebooks[nb_idx].pages[cur_idx];
                        if render_zoom_window_canvas(ui, page, &mut self.canvas_state, scale) {
                            self.mark_dirty(notebook_id);
                        }
                    });
                });
        }
    }

    pub(super) fn render_editor_canvas_panel(
        &mut self,
        ctx: &egui::Context,
        nb_idx: usize,
        notebook_id: &str,
        palette: UiPalette,
    ) -> Rect {
        // Drawing Canvas Central View (Desk Backdrop mengikuti tema Dark / Light)
        let mut canvas_top_rect = Rect::NOTHING;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(palette.bg_canvas_desk))
            .show(ctx, |ui| {
                canvas_top_rect = ui.max_rect();
                self.last_canvas_viewport_rect = canvas_top_rect;
                ui.painter()
                    .rect_filled(ui.max_rect(), 0.0, palette.bg_canvas_desk);
                self.canvas_state.active_notebook_id = Some(notebook_id.to_string());
                self.canvas_state.begin_canvas_texture_frame(ui.ctx(), 2);

                match self.view_mode {
                    ViewMode::SinglePage => {
                        let _ = self.pending_scroll_offset.take();
                        let cur_idx = self
                            .current_page_index
                            .min(self.library.notebooks[nb_idx].pages.len().saturating_sub(1));
                        self.current_page_index = cur_idx;
                        let prev_obj_count =
                            self.library.notebooks[nb_idx].pages[cur_idx].objects.len();
                        let (pw, ph) = {
                            let p = &self.library.notebooks[nb_idx].pages[cur_idx];
                            (p.width, p.height)
                        };
                        let desired_size =
                            Vec2::new(pw * self.canvas_state.zoom, ph * self.canvas_state.zoom);
                        let top_pad = self.editor_navbar_inset() + 12.0;
                        let default_left = canvas_top_rect.center().x - desired_size.x * 0.5;
                        let default_top = canvas_top_rect.top() + top_pad;

                        let min_pan_x =
                            (canvas_top_rect.left() + 80.0 - desired_size.x) - default_left;
                        let max_pan_x = (canvas_top_rect.right() - 80.0) - default_left;
                        if min_pan_x <= max_pan_x {
                            self.canvas_pan_offset.x =
                                self.canvas_pan_offset.x.clamp(min_pan_x, max_pan_x);
                        }
                        let min_pan_y =
                            (canvas_top_rect.top() + 80.0 - desired_size.y) - default_top;
                        let max_pan_y = (canvas_top_rect.bottom() - 80.0) - default_top;
                        if min_pan_y <= max_pan_y {
                            self.canvas_pan_offset.y =
                                self.canvas_pan_offset.y.clamp(min_pan_y, max_pan_y);
                        }

                        let page_rect = Rect::from_min_size(
                            Pos2::new(
                                default_left + self.canvas_pan_offset.x,
                                default_top + self.canvas_pan_offset.y,
                            ),
                            desired_size,
                        );
                        if !palette.is_dark {
                            ui.painter().rect_filled(
                                page_rect.translate(Vec2::new(0.0, 2.0)).expand(2.0),
                                4.0,
                                Color32::from_rgba_unmultiplied(30, 32, 38, 18),
                            );
                        }
                        let page = &mut self.library.notebooks[nb_idx].pages[cur_idx];
                        let mut page_ui = ui.new_child(
                            egui::UiBuilder::new()
                                .max_rect(page_rect)
                                .layout(Layout::top_down(Align::Min)),
                        );
                        page_ui.set_clip_rect(canvas_top_rect);
                        page_ui.push_id(cur_idx, |ui| {
                            render_page_canvas(ui, page, &mut self.canvas_state);
                        });
                        if self.library.notebooks[nb_idx].pages[cur_idx].objects.len()
                            != prev_obj_count
                        {
                            self.mark_dirty(notebook_id);
                        }
                    }
                    ViewMode::ContinuousVertical => {
                        let mut scroll_area = ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .scroll_bar_visibility(
                                egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded,
                            );
                        let just_jumped = if let Some(off) = self.pending_scroll_offset.take() {
                            scroll_area = scroll_area.vertical_scroll_offset(off.y);
                            self.canvas_scroll_offset = off;
                            true
                        } else {
                            false
                        };
                        let scroll_out = scroll_area.show_viewport(ui, |ui, viewport| {
                            let pages_count = self.library.notebooks[nb_idx].pages.len();
                            let top_pad = self.editor_navbar_inset() + 12.0;
                            let bottom_pad = (canvas_top_rect.height() * 0.65).max(160.0);
                            let (page_ranges, pages_bottom) = compute_continuous_page_layout(
                                &self.library.notebooks[nb_idx].pages,
                                self.canvas_state.zoom,
                                top_pad,
                            );
                            let (_, content_rect) = ui.allocate_space(Vec2::new(
                                canvas_top_rect.width().max(1.0),
                                pages_bottom + bottom_pad,
                            ));

                            let vis_range = visible_page_range(
                                &page_ranges,
                                viewport.min.y - 40.0,
                                viewport.max.y + 40.0,
                            );

                            let mut clicked_page_idx: Option<usize> = None;
                            let mut most_visible_page_idx =
                                self.current_page_index.min(pages_count.saturating_sub(1));
                            let mut max_visible_h = 0.0f32;

                            for p_i in vis_range {
                                let (page_top_local, page_bottom_local) = page_ranges[p_i];
                                let prev_obj_count =
                                    self.library.notebooks[nb_idx].pages[p_i].objects.len();
                                let pw = self.library.notebooks[nb_idx].pages[p_i].width;
                                let desired_size = Vec2::new(
                                    pw * self.canvas_state.zoom,
                                    (page_bottom_local - page_top_local).max(1.0),
                                );
                                let default_left =
                                    canvas_top_rect.center().x - desired_size.x * 0.5;
                                let min_pan_x =
                                    (canvas_top_rect.left() + 80.0 - desired_size.x) - default_left;
                                let max_pan_x = (canvas_top_rect.right() - 80.0) - default_left;
                                if min_pan_x <= max_pan_x {
                                    self.canvas_pan_offset.x =
                                        self.canvas_pan_offset.x.clamp(min_pan_x, max_pan_x);
                                }
                                let next_page_rect = Rect::from_min_size(
                                    Pos2::new(
                                        default_left + self.canvas_pan_offset.x,
                                        content_rect.top() + page_top_local,
                                    ),
                                    desired_size,
                                );

                                let visible_rect = canvas_top_rect.intersect(next_page_rect);
                                let visible_h = if visible_rect.is_positive() {
                                    visible_rect.height()
                                } else {
                                    0.0
                                };
                                if visible_h > max_visible_h {
                                    max_visible_h = visible_h;
                                    most_visible_page_idx = p_i;
                                }

                                if !canvas_top_rect.intersects(next_page_rect) {
                                    continue;
                                }

                                if !palette.is_dark {
                                    ui.painter().rect_filled(
                                        next_page_rect.translate(Vec2::new(0.0, 2.0)).expand(2.0),
                                        4.0,
                                        Color32::from_rgba_unmultiplied(30, 32, 38, 18),
                                    );
                                }
                                let page = &mut self.library.notebooks[nb_idx].pages[p_i];
                                let mut page_ui = ui.new_child(
                                    egui::UiBuilder::new()
                                        .max_rect(next_page_rect)
                                        .layout(Layout::top_down(Align::Min)),
                                );
                                page_ui.set_clip_rect(canvas_top_rect);
                                let page_resp = page_ui
                                    .push_id(p_i, |ui| {
                                        render_page_canvas(ui, page, &mut self.canvas_state)
                                    })
                                    .inner;

                                if page_resp.clicked()
                                    || page_resp.secondary_clicked()
                                    || page_resp.drag_started()
                                    || (clicked_page_idx.is_none()
                                        && self.canvas_state.last_interacted_page_id.as_deref()
                                            == Some(
                                                self.library.notebooks[nb_idx].pages[p_i]
                                                    .id
                                                    .as_str(),
                                            ))
                                {
                                    clicked_page_idx = Some(p_i);
                                }

                                if self.library.notebooks[nb_idx].pages[p_i].objects.len()
                                    != prev_obj_count
                                {
                                    self.mark_dirty(notebook_id);
                                }
                            }

                            let best_idx = clicked_page_idx.unwrap_or(most_visible_page_idx);
                            if !just_jumped && best_idx < pages_count {
                                self.current_page_index = best_idx;
                            }
                        });
                        if !just_jumped {
                            self.canvas_scroll_offset = scroll_out.state.offset;
                        }
                    }
                }
            });
        canvas_top_rect
    }
}

/// Computes `(top, bottom)` content-local vertical ranges per page in `ContinuousVertical` mode
/// and returns `(ranges, total_pages_bottom)`.
///
/// Matches `navigation::page_y_offset`: `ranges[i].0 - top_pad == page_y_offset(nb_idx, i, zoom)`.
pub(crate) fn compute_continuous_page_layout(
    pages: &[crate::model::Page],
    zoom: f32,
    top_pad: f32,
) -> (Vec<(f32, f32)>, f32) {
    let mut ranges = Vec::with_capacity(pages.len());
    let mut y = top_pad;
    let gap = 24.0 * zoom;
    for page in pages {
        let h = page.height * zoom;
        ranges.push((y, y + h));
        y += h + gap;
    }
    (ranges, y)
}

/// Binary-searches the index range of pages/items intersecting `[viewport_min_y, viewport_max_y]`.
pub(crate) fn visible_page_range(
    ranges: &[(f32, f32)],
    viewport_min_y: f32,
    viewport_max_y: f32,
) -> std::ops::Range<usize> {
    if ranges.is_empty() || viewport_max_y < viewport_min_y {
        return 0..0;
    }
    let start = ranges.partition_point(|&(_, bottom)| bottom < viewport_min_y);
    let end = ranges.partition_point(|&(top, _)| top <= viewport_max_y);
    start..end.max(start)
}
