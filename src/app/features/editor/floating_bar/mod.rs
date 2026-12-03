mod controls;
mod layout;
mod quick_widgets;
#[cfg(test)]
mod tests;

use crate::app::state::RustNotesApp;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{self, RADIUS_LG, RADIUS_SM, SPACE_XS, TYPE_META, UiPalette};
use crate::model::FloatingToolBarDock;
use eframe::egui::{self, Color32, CursorIcon, Rect, Sense, Stroke, Vec2};
use layout::VERTICAL_BAR_INNER_WIDTH;
pub(crate) use layout::{
    compute_floating_tool_bar_origin, nearest_dock_side, paint_drag_grip_icon,
};

impl RustNotesApp {
    /// Merender Floating Quick Tool Bar kontekstual per-tool pada salah satu dari 4 sisi kanvas.
    pub(crate) fn render_floating_tool_bar(
        &mut self,
        ctx: &egui::Context,
        nb_idx: usize,
        canvas_rect: Rect,
    ) {
        if !self.settings.floating_tool_bar_visible || !canvas_rect.is_positive() {
            self.floating_tool_bar_last_rect = None;
            self.dragging_floating_tool_bar = false;
            self.floating_tool_bar_drag_preview = None;
            return;
        }

        let dock = self.settings.floating_tool_bar_dock;
        let is_horiz = dock.is_horizontal();
        let fallback_size = if is_horiz {
            Vec2::new(430.0, 40.0)
        } else {
            Vec2::new(62.0, 320.0)
        };
        let estimated_size = self
            .floating_tool_bar_last_rect
            .filter(|r| {
                let rect_horiz = r.width() >= r.height();
                rect_horiz == is_horiz
            })
            .map(|r| r.size())
            .unwrap_or(fallback_size);

        let origin = compute_floating_tool_bar_origin(
            dock,
            canvas_rect,
            estimated_size,
            self.show_zoom_slider_expanded,
        );
        let base_pal = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        let pal = UiPalette::for_editor_surface(
            &base_pal,
            self.settings.editor_floating_accent_enabled,
            self.settings.editor_floating_accent_color.to_color32(),
        );
        let low_alpha = pal.is_low_alpha_surface();
        let lang = self.settings.language;

        let area_resp = egui::Area::new(egui::Id::new("rustnotes_floating_tool_bar"))
            .fixed_pos(origin)
            .order(egui::Order::Middle)
            .constrain_to(canvas_rect)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(pal.bg_elevated)
                    .stroke(Stroke::NONE)
                    .corner_radius(RADIUS_LG)
                    .shadow(base_pal.floating_shadow_scaled(pal.bg_elevated))
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::splat(SPACE_XS);
                        if !is_horiz {
                            ui.set_width(VERTICAL_BAR_INNER_WIDTH);
                            ui.set_max_width(VERTICAL_BAR_INNER_WIDTH);
                            ui.spacing_mut().interact_size = Vec2::new(32.0, 26.0);
                        }
                        let mut render_contents = |ui: &mut egui::Ui| {
                            // 1. Handle seret vektor (6-titik) untuk memindahkan posisi ke 4 sisi kanvas
                            let grip_size = if is_horiz {
                                Vec2::new(18.0, 28.0)
                            } else {
                                Vec2::new(36.0, 18.0)
                            };
                            let (grip_rect, grip_resp) =
                                ui.allocate_exact_size(grip_size, Sense::click_and_drag());
                            ui.painter().rect_filled(
                                grip_rect,
                                RADIUS_SM,
                                if grip_resp.hovered() || self.dragging_floating_tool_bar {
                                    pal.btn_neutral_hover
                                } else if low_alpha {
                                    pal.btn_neutral_bg
                                } else {
                                    Color32::TRANSPARENT
                                },
                            );
                            let grip_color =
                                if grip_resp.hovered() || self.dragging_floating_tool_bar {
                                    pal.text_primary
                                } else if low_alpha {
                                    pal.text_secondary
                                } else {
                                    pal.text_muted
                                };
                            paint_drag_grip_icon(ui.painter(), grip_rect, is_horiz, grip_color);
                            if grip_resp.hovered() {
                                ctx.set_cursor_icon(CursorIcon::Grab);
                            }
                            if grip_resp.drag_started() || grip_resp.dragged() {
                                self.dragging_floating_tool_bar = true;
                                ctx.set_cursor_icon(CursorIcon::Grabbing);
                                let ptr = ctx
                                    .input(|i| i.pointer.hover_pos().or(i.pointer.interact_pos()));
                                self.floating_tool_bar_drag_preview =
                                    ptr.map(|p| nearest_dock_side(p, canvas_rect));
                            }
                            grip_resp.on_hover_text(lang.tr(
                                "Seret ke 4 sisi kanvas (Atas, Bawah, Kiri, Kanan)",
                                "Drag to any of the 4 canvas edges",
                            ));

                            if !low_alpha {
                                ui.separator();
                            }

                            // 2. Pengaturan cepat kontekstual sesuai tool yang sedang aktif
                            self.render_floating_bar_tool_controls(ui, nb_idx, is_horiz, &pal);

                            if !low_alpha {
                                ui.separator();
                            }

                            // 3. Kontrol tata letak 4-sisi, akses setting lengkap, dan sembunyikan bar
                            self.render_floating_bar_management_controls(
                                ui, is_horiz, &pal, &base_pal,
                            );
                        };

                        if is_horiz {
                            ui.horizontal(|ui| {
                                render_contents(ui);
                            });
                        } else {
                            ui.vertical_centered(|ui| {
                                render_contents(ui);
                            });
                        }
                    });
            });

        self.floating_tool_bar_last_rect = Some(area_resp.response.rect);

        if self.dragging_floating_tool_bar {
            self.render_floating_dock_drop_zones(ctx, canvas_rect);
            let pointer_released = ctx.input(|i| !i.pointer.primary_down());
            if pointer_released {
                if let Some(target_dock) = self.floating_tool_bar_drag_preview.take()
                    && target_dock != self.settings.floating_tool_bar_dock
                {
                    self.settings.floating_tool_bar_dock = target_dock;
                    self.floating_tool_bar_last_rect = None;
                    self.persist_settings();
                }
                self.dragging_floating_tool_bar = false;
            }
        }
    }

    pub(super) fn render_floating_bar_management_controls(
        &mut self,
        ui: &mut egui::Ui,
        _is_horiz: bool,
        pal: &UiPalette,
        base_pal: &UiPalette,
    ) {
        let lang = self.settings.language;
        let dock_popup_id = ui.make_persistent_id("floating_bar_dock_popup");
        let dock_open = ui.memory(|m| m.is_popup_open(dock_popup_id));
        let dock_resp =
            icons::icon_button(ui, pal, Icon::PanelDock, dock_open, Vec2::splat(28.0), 14.0)
                .on_hover_text(lang.tr(
                    "Ubah posisi bilah (Atas / Bawah / Kiri / Kanan)",
                    "Change dock position (Top / Bottom / Left / Right)",
                ));
        if dock_resp.clicked() {
            ui.memory_mut(|m| m.toggle_popup(dock_popup_id));
        }
        egui::popup_below_widget(
            ui,
            dock_popup_id,
            &dock_resp,
            egui::PopupCloseBehavior::CloseOnClick,
            |ui| {
                ui.set_min_width(148.0);
                ui.spacing_mut().item_spacing.y = SPACE_XS;
                ui.label(
                    theme::ui_medium(
                        ui.ctx(),
                        lang.tr("Posisi Bilah", "Dock Position"),
                        TYPE_META,
                    )
                    .color(base_pal.text_muted),
                );
                for dock in FloatingToolBarDock::ALL {
                    let icon = match dock {
                        FloatingToolBarDock::Top => Icon::ArrowUp,
                        FloatingToolBarDock::Bottom => Icon::ChevronDown,
                        FloatingToolBarDock::Left => Icon::ArrowLeft,
                        FloatingToolBarDock::Right => Icon::ArrowRight,
                    };
                    let is_sel = self.settings.floating_tool_bar_dock == dock;
                    if icons::icon_text_button(ui, base_pal, icon, dock.label(lang), is_sel, 138.0)
                        .clicked()
                    {
                        self.settings.floating_tool_bar_dock = dock;
                        self.floating_tool_bar_last_rect = None;
                        self.persist_settings();
                        ui.close_menu();
                    }
                }
            },
        );

        if icons::icon_button(
            ui,
            pal,
            Icon::Settings,
            self.show_tool_popup,
            Vec2::splat(28.0),
            14.0,
        )
        .on_hover_text(lang.tr(
            "Buka pengaturan alat dan palet",
            "Open tool and palette settings",
        ))
        .clicked()
        {
            self.show_tool_popup = !self.show_tool_popup;
            self.show_more_menu_popup = false;
            self.show_doc_title_popup = false;
        }

        if icons::icon_button(ui, pal, Icon::Close, false, Vec2::splat(28.0), 13.0)
            .on_hover_text(lang.tr(
                "Sembunyikan bilah alat mengambang",
                "Hide floating tool bar",
            ))
            .clicked()
        {
            self.settings.floating_tool_bar_visible = false;
            self.floating_tool_bar_last_rect = None;
            self.persist_settings();
        }
    }
}
