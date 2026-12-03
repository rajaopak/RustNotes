use crate::app::state::RustNotesApp;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{self, RADIUS_LG, RADIUS_MD, SPACE_SM, SPACE_XS, TYPE_META, UiPalette};
use crate::model::{AppLanguage, ShortcutAction};
use eframe::egui::{self, Button, Color32, Pos2, Rect, Sense, Stroke, Vec2};

impl RustNotesApp {
    pub(super) fn render_editor_floating_controls(
        &mut self,
        ctx: &egui::Context,
        nb_idx: usize,
        notebook_id: &str,
        palette: UiPalette,
        lang: AppLanguage,
        canvas_top_rect: Rect,
    ) {
        if canvas_top_rect.is_positive() {
            let safe_overlay_rect = Rect::from_min_max(
                Pos2::new(
                    canvas_top_rect.left(),
                    (canvas_top_rect.top() + self.editor_navbar_inset())
                        .min(canvas_top_rect.bottom()),
                ),
                canvas_top_rect.max,
            );
            self.render_floating_tool_bar(ctx, nb_idx, safe_overlay_rect);

            let floating_palette = UiPalette::for_editor_surface(
                &palette,
                self.settings.editor_floating_accent_enabled,
                self.settings.editor_floating_accent_color.to_color32(),
            );
            let floating_low_alpha = floating_palette.is_low_alpha_surface();
            let pill_frame = || {
                egui::Frame::NONE
                    .fill(floating_palette.bg_elevated)
                    .stroke(Stroke::NONE)
                    .corner_radius(RADIUS_LG)
                    .shadow(palette.floating_shadow_scaled(floating_palette.bg_elevated))
                    .inner_margin(egui::Margin::symmetric(SPACE_SM as i8, SPACE_XS as i8))
            };

            let pill_pos = safe_overlay_rect.left_top() + Vec2::new(12.0, 8.0);
            egui::Area::new(egui::Id::new("goodnotes_floating_undo_pill"))
                .fixed_pos(pill_pos)
                .order(egui::Order::Middle)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = SPACE_SM;
                        // Pill 1: Undo & Redo
                        pill_frame().show(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;
                            let current_page_id = self.library.notebooks[nb_idx].pages
                                [self.current_page_index]
                                .id
                                .clone();
                            let can_undo_stroke = self.canvas_state.can_undo(&current_page_id)
                                || self.canvas_state.last_undo_page_id().is_some();
                            let can_undo_doc = self
                                .doc_undo_stacks
                                .get(notebook_id)
                                .map(|s| !s.is_empty())
                                .unwrap_or(false);
                            let undo_enabled = can_undo_stroke || can_undo_doc;
                            let (u_rect, u_resp) = ui.allocate_exact_size(
                                Vec2::new(26.0, 26.0),
                                if undo_enabled {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                },
                            );
                            if ui.is_rect_visible(u_rect) {
                                let u_fill = if undo_enabled && u_resp.hovered() {
                                    Some(floating_palette.btn_neutral_hover)
                                } else if floating_low_alpha {
                                    Some(floating_palette.btn_neutral_bg)
                                } else {
                                    None
                                };
                                if let Some(fill) = u_fill {
                                    ui.painter().rect_filled(u_rect, RADIUS_MD, fill);
                                }
                                icons::paint_icon(
                                    ui.painter(),
                                    u_rect.center(),
                                    14.0,
                                    if undo_enabled {
                                        floating_palette.text_primary
                                    } else {
                                        floating_palette.text_muted
                                    },
                                    Icon::Undo,
                                );
                            }
                            if u_resp
                                .on_hover_text(self.action_hover_text(
                                    ShortcutAction::Undo,
                                    "Batalkan",
                                    "Undo",
                                ))
                                .clicked()
                                && undo_enabled
                            {
                                self.perform_undo(nb_idx);
                            }

                            if !floating_low_alpha {
                                ui.separator();
                            }

                            let can_redo_stroke = self.canvas_state.can_redo(&current_page_id)
                                || self.canvas_state.last_redo_page_id().is_some();
                            let can_redo_doc = self
                                .doc_redo_stacks
                                .get(notebook_id)
                                .map(|s| !s.is_empty())
                                .unwrap_or(false);
                            let redo_enabled = can_redo_stroke || can_redo_doc;
                            let (r_rect, r_resp) = ui.allocate_exact_size(
                                Vec2::new(26.0, 26.0),
                                if redo_enabled {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                },
                            );
                            if ui.is_rect_visible(r_rect) {
                                let r_fill = if redo_enabled && r_resp.hovered() {
                                    Some(floating_palette.btn_neutral_hover)
                                } else if floating_low_alpha {
                                    Some(floating_palette.btn_neutral_bg)
                                } else {
                                    None
                                };
                                if let Some(fill) = r_fill {
                                    ui.painter().rect_filled(r_rect, RADIUS_MD, fill);
                                }
                                icons::paint_icon(
                                    ui.painter(),
                                    r_rect.center(),
                                    14.0,
                                    if redo_enabled {
                                        floating_palette.text_primary
                                    } else {
                                        floating_palette.text_muted
                                    },
                                    Icon::Redo,
                                );
                            }
                            if r_resp
                                .on_hover_text(self.action_hover_text(
                                    ShortcutAction::Redo,
                                    "Ulangi",
                                    "Redo",
                                ))
                                .clicked()
                                && redo_enabled
                            {
                                self.perform_redo(nb_idx);
                            }
                        });

                        // Pill 2: Page Navigation Stepper
                        let page_count = self.library.notebooks[nb_idx].pages.len();
                        pill_frame().show(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;
                            let has_prev = self.current_page_index > 0;
                            let (p_rect, p_resp) = ui.allocate_exact_size(
                                Vec2::new(22.0, 26.0),
                                if has_prev {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                },
                            );
                            if ui.is_rect_visible(p_rect) {
                                let p_fill = if has_prev && p_resp.hovered() {
                                    Some(floating_palette.btn_neutral_hover)
                                } else if floating_low_alpha {
                                    Some(floating_palette.btn_neutral_bg)
                                } else {
                                    None
                                };
                                if let Some(fill) = p_fill {
                                    ui.painter().rect_filled(p_rect, RADIUS_MD, fill);
                                }
                                icons::paint_icon(
                                    ui.painter(),
                                    p_rect.center(),
                                    13.0,
                                    if has_prev {
                                        floating_palette.text_primary
                                    } else {
                                        floating_palette.text_muted
                                    },
                                    Icon::ChevronLeft,
                                );
                            }
                            if p_resp
                                .on_hover_text(
                                    lang.tr(
                                        "Halaman sebelumnya (PageUp)",
                                        "Previous page (PageUp)",
                                    ),
                                )
                                .clicked()
                                && has_prev
                            {
                                let prev_idx = self.current_page_index - 1;
                                self.navigate_to_page(nb_idx, prev_idx);
                            }
                            let page_label =
                                format!("{}/{}", self.current_page_index + 1, page_count);
                            if floating_low_alpha {
                                let pg_font = egui::FontId::monospace(TYPE_META);
                                let pg_galley = ui.painter().layout_no_wrap(
                                    page_label.clone(),
                                    pg_font.clone(),
                                    floating_palette.text_primary,
                                );
                                let (pg_rect, _) = ui.allocate_exact_size(
                                    Vec2::new((pg_galley.size().x + 12.0).max(32.0), 26.0),
                                    Sense::hover(),
                                );
                                ui.painter().rect_filled(
                                    pg_rect,
                                    RADIUS_MD,
                                    floating_palette.btn_neutral_bg,
                                );
                                ui.painter().text(
                                    pg_rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    page_label,
                                    pg_font,
                                    floating_palette.text_primary,
                                );
                            } else {
                                ui.label(
                                    theme::ui_mono(page_label, TYPE_META)
                                        .color(floating_palette.text_primary),
                                );
                            }
                            let has_next = self.current_page_index + 1 < page_count;
                            let (n_rect, n_resp) = ui.allocate_exact_size(
                                Vec2::new(22.0, 26.0),
                                if has_next {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                },
                            );
                            if ui.is_rect_visible(n_rect) {
                                let n_fill = if has_next && n_resp.hovered() {
                                    Some(floating_palette.btn_neutral_hover)
                                } else if floating_low_alpha {
                                    Some(floating_palette.btn_neutral_bg)
                                } else {
                                    None
                                };
                                if let Some(fill) = n_fill {
                                    ui.painter().rect_filled(n_rect, RADIUS_MD, fill);
                                }
                                icons::paint_icon(
                                    ui.painter(),
                                    n_rect.center(),
                                    13.0,
                                    if has_next {
                                        floating_palette.text_primary
                                    } else {
                                        floating_palette.text_muted
                                    },
                                    Icon::ChevronRight,
                                );
                            }
                            if n_resp
                                .on_hover_text(
                                    lang.tr(
                                        "Halaman berikutnya (PageDown)",
                                        "Next page (PageDown)",
                                    ),
                                )
                                .clicked()
                                && has_next
                            {
                                let next_idx = self.current_page_index + 1;
                                self.navigate_to_page(nb_idx, next_idx);
                            }
                        });
                    });
                });

            // Floating Bottom-Left Collapsible Zoom Capsule
            let expand_t = ctx.animate_bool_with_time(
                egui::Id::new("zoom_pill_expand"),
                self.show_zoom_slider_expanded,
                0.15,
            );
            let zoom_pill_pos = canvas_top_rect.left_bottom() + Vec2::new(12.0, -48.0);
            egui::Area::new(egui::Id::new("goodnotes_floating_zoom_pill"))
                .fixed_pos(zoom_pill_pos)
                .order(egui::Order::Middle)
                .show(ctx, |ui| {
                    pill_frame().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;

                            let zoom_pct = (self.canvas_state.zoom * 100.0).round() as i32;
                            let (z_rect, z_resp) =
                                ui.allocate_exact_size(Vec2::new(26.0, 26.0), Sense::click());
                            if ui.is_rect_visible(z_rect) {
                                let z_fill = if self.show_zoom_slider_expanded {
                                    Some(floating_palette.accent_soft_bg)
                                } else if z_resp.hovered() {
                                    Some(floating_palette.btn_neutral_hover)
                                } else if floating_low_alpha {
                                    Some(floating_palette.btn_neutral_bg)
                                } else {
                                    None
                                };
                                if let Some(fill) = z_fill {
                                    ui.painter().rect_filled(z_rect, RADIUS_MD, fill);
                                }
                                icons::paint_icon(
                                    ui.painter(),
                                    z_rect.center(),
                                    14.0,
                                    if self.show_zoom_slider_expanded {
                                        floating_palette.accent_text
                                    } else {
                                        floating_palette.text_primary
                                    },
                                    Icon::ZoomIn,
                                );
                            }

                            if z_resp
                                .on_hover_text(if self.show_zoom_slider_expanded {
                                    format!(
                                        "Zoom: {zoom_pct}% — {}",
                                        lang.tr("Klik untuk ringkas", "Click to collapse")
                                    )
                                } else {
                                    format!(
                                        "Zoom: {zoom_pct}% — {}",
                                        lang.tr(
                                            "Klik untuk menampilkan pengatur zoom",
                                            "Click to show zoom slider"
                                        )
                                    )
                                })
                                .clicked()
                            {
                                self.show_zoom_slider_expanded = !self.show_zoom_slider_expanded;
                            }

                            if expand_t > 0.05 {
                                if !floating_low_alpha {
                                    ui.separator();
                                }

                                if icons::icon_button(
                                    ui,
                                    &floating_palette,
                                    Icon::Minus,
                                    false,
                                    Vec2::splat(24.0),
                                    12.0,
                                )
                                .on_hover_text(lang.tr("Perkecil zoom (-10%)", "Zoom out (-10%)"))
                                .clicked()
                                {
                                    let z = (self.canvas_state.zoom - 0.1)
                                        .max(crate::canvas::CanvasState::MIN_ZOOM);
                                    self.apply_zoom_anchored(nb_idx, z, None);
                                }

                                ui.spacing_mut().slider_width = (92.0 * expand_t).max(16.0);
                                let mut slider_zoom = self.canvas_state.zoom;
                                let slider_changed = ui
                                    .scope(|ui| {
                                        let v = ui.visuals_mut();
                                        v.widgets.inactive.bg_fill =
                                            floating_palette.btn_neutral_bg;
                                        v.widgets.hovered.bg_fill =
                                            floating_palette.btn_neutral_hover;
                                        v.selection.bg_fill = floating_palette.accent;
                                        ui.add(
                                            egui::Slider::new(
                                                &mut slider_zoom,
                                                crate::canvas::CanvasState::MIN_ZOOM
                                                    ..=crate::canvas::CanvasState::MAX_ZOOM,
                                            )
                                            .show_value(false),
                                        )
                                        .on_hover_text(lang.tr(
                                            "Geser untuk mengatur tingkat zoom kanvas",
                                            "Drag to adjust canvas zoom level",
                                        ))
                                        .changed()
                                    })
                                    .inner;
                                if slider_changed {
                                    self.apply_zoom_anchored(nb_idx, slider_zoom, None);
                                }

                                if icons::icon_button(
                                    ui,
                                    &floating_palette,
                                    Icon::Plus,
                                    false,
                                    Vec2::splat(24.0),
                                    12.0,
                                )
                                .on_hover_text(lang.tr("Perbesar zoom (+10%)", "Zoom in (+10%)"))
                                .clicked()
                                {
                                    let z = (self.canvas_state.zoom + 0.1)
                                        .min(crate::canvas::CanvasState::MAX_ZOOM);
                                    self.apply_zoom_anchored(nb_idx, z, None);
                                }

                                if !floating_low_alpha {
                                    ui.separator();
                                }

                                let reset_btn = Button::new(
                                    theme::ui_mono(format!("{zoom_pct}%"), TYPE_META)
                                        .color(floating_palette.text_primary),
                                )
                                .fill(if floating_low_alpha {
                                    floating_palette.btn_neutral_bg
                                } else {
                                    Color32::TRANSPARENT
                                })
                                .stroke(Stroke::NONE)
                                .corner_radius(RADIUS_MD)
                                .min_size(Vec2::new(40.0, 24.0));
                                if ui
                                    .add(reset_btn)
                                    .on_hover_text(self.action_hover_text(
                                        ShortcutAction::ResetZoom,
                                        "Klik untuk reset zoom ke 100%",
                                        "Click to reset zoom to 100%",
                                    ))
                                    .clicked()
                                {
                                    self.apply_zoom_anchored(nb_idx, 1.0, None);
                                    self.canvas_pan_offset = Vec2::ZERO;
                                }
                            }
                        });
                    });
                });
        }
    }
}
