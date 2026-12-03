use super::layout::VERTICAL_BAR_INNER_WIDTH;
use crate::app::state::RustNotesApp;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{RADIUS_MD, TYPE_META, UiPalette};
use crate::model::StrokeStyle;
use eframe::egui::{self, Color32, FontId, Pos2, Sense, Stroke, StrokeKind, Vec2};

impl RustNotesApp {
    pub(super) fn render_quick_stroke_color_swatches(
        &mut self,
        ui: &mut egui::Ui,
        is_horiz: bool,
        pal: &UiPalette,
        max_count: usize,
    ) {
        let swatches: Vec<Color32> = self
            .settings
            .color_swatches
            .iter()
            .take(max_count)
            .map(crate::model::ColorData::to_color32)
            .collect();
        self.render_color_circle_list(
            ui,
            &swatches,
            self.canvas_state.stroke_color,
            is_horiz,
            pal,
            |app, c| app.canvas_state.stroke_color = c,
        );
    }

    pub(super) fn render_color_circle_list(
        &mut self,
        ui: &mut egui::Ui,
        colors: &[Color32],
        active_color: Color32,
        is_horiz: bool,
        pal: &UiPalette,
        mut on_select: impl FnMut(&mut Self, Color32),
    ) {
        let mut draw_row = |ui: &mut egui::Ui, slice: &[Color32]| {
            let low_alpha = pal.is_low_alpha_surface();
            for &c in slice {
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::click());
                let is_sel = active_color == c;
                let stroke = if is_sel {
                    Stroke::new(2.0_f32, pal.border_accent)
                } else {
                    Stroke::new(1.0_f32, pal.border_strong)
                };
                let p = ui.painter_at(rect);
                if low_alpha {
                    p.circle_filled(rect.center(), 9.0, pal.btn_neutral_bg);
                }
                p.circle(rect.center(), if low_alpha { 6.5 } else { 7.5 }, c, stroke);
                if resp.clicked() {
                    on_select(self, c);
                }
            }
        };
        if is_horiz {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                draw_row(ui, colors);
            });
        } else {
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                for row in colors.chunks(2) {
                    let row_w =
                        row.len() as f32 * 18.0 + (row.len().saturating_sub(1)) as f32 * 4.0;
                    ui.allocate_ui(Vec2::new(row_w, 18.0), |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            draw_row(ui, row);
                        });
                    });
                }
            });
        }
    }

    pub(super) fn render_quick_width_presets(
        &mut self,
        ui: &mut egui::Ui,
        is_horiz: bool,
        pal: &UiPalette,
    ) {
        let lang = self.settings.language;
        let widths: Vec<f32> = self.settings.pen_widths.iter().copied().take(4).collect();
        let draw_widths = |ui: &mut egui::Ui| {
            for w in widths {
                let is_sel = (self.canvas_state.stroke_width - w).abs() < 0.1;
                if self
                    .quick_pill_button(ui, &format!("{w:.1}"), is_sel, is_horiz, pal)
                    .on_hover_text(format!(
                        "{} {w:.1} px",
                        lang.tr("Ketebalan garis", "Stroke width")
                    ))
                    .clicked()
                {
                    self.canvas_state.stroke_width = w;
                }
            }
            if is_horiz {
                if icons::icon_button(ui, pal, Icon::Minus, false, Vec2::splat(26.0), 12.0)
                    .clicked()
                {
                    self.canvas_state.stroke_width =
                        (self.canvas_state.stroke_width - 0.5).max(0.5);
                }
                if icons::icon_button(ui, pal, Icon::Plus, false, Vec2::splat(26.0), 12.0).clicked()
                {
                    self.canvas_state.stroke_width =
                        (self.canvas_state.stroke_width + 0.5).min(28.0);
                }
            }
        };
        if is_horiz {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                draw_widths(ui);
            });
        } else {
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                draw_widths(ui);
            });
        }
    }

    pub(super) fn render_quick_stroke_style_buttons(
        &mut self,
        ui: &mut egui::Ui,
        nb_idx: usize,
        is_horiz: bool,
        pal: &UiPalette,
    ) {
        let lang = self.settings.language;
        let btn_size = if is_horiz {
            Vec2::new(28.0, 26.0)
        } else {
            Vec2::new(34.0, 26.0)
        };
        let mut draw_styles = |ui: &mut egui::Ui| {
            for style in StrokeStyle::ALL {
                let is_sel = self.canvas_state.stroke_style == style;
                let (rect, resp) = ui.allocate_exact_size(btn_size, Sense::click());
                if ui.is_rect_visible(rect) {
                    let hovered = resp.hovered();
                    let fill = if is_sel {
                        pal.accent_soft_bg
                    } else if hovered {
                        pal.btn_neutral_hover
                    } else {
                        pal.btn_neutral_bg
                    };
                    let border = Stroke::NONE;
                    let fg = if is_sel {
                        pal.accent_text
                    } else {
                        pal.text_primary
                    };
                    ui.painter()
                        .rect(rect, RADIUS_MD, fill, border, StrokeKind::Inside);
                    let p = ui.painter_at(rect);
                    let y = rect.center().y;
                    let x0 = rect.left() + 6.0;
                    let x1 = rect.right() - 6.0;
                    let st = Stroke::new(1.8_f32, fg);
                    match style {
                        StrokeStyle::Solid => {
                            p.line_segment([Pos2::new(x0, y), Pos2::new(x1, y)], st);
                        }
                        StrokeStyle::Dashed => {
                            p.line_segment([Pos2::new(x0, y), Pos2::new(x0 + 6.5, y)], st);
                            p.line_segment([Pos2::new(x1 - 6.5, y), Pos2::new(x1, y)], st);
                        }
                        StrokeStyle::DashDot => {
                            p.line_segment([Pos2::new(x0, y), Pos2::new(x0 + 6.0, y)], st);
                            p.circle_filled(Pos2::new(rect.center().x, y), 1.2, fg);
                            p.line_segment([Pos2::new(x1 - 5.0, y), Pos2::new(x1, y)], st);
                        }
                        StrokeStyle::Dotted => {
                            for dx in [-6.0, -2.0, 2.0, 6.0] {
                                p.circle_filled(Pos2::new(rect.center().x + dx, y), 1.25, fg);
                            }
                        }
                    }
                }
                if resp.on_hover_text(style.name_tr(lang)).clicked() {
                    self.canvas_state.stroke_style = style;
                    if let Some(page) = self.library.notebooks[nb_idx]
                        .pages
                        .get_mut(self.current_page_index)
                    {
                        let mut changed = false;
                        for obj in &mut page.objects {
                            if self
                                .canvas_state
                                .selected_ids
                                .contains(&obj.id().to_string())
                                && let crate::model::DrawObject::Stroke {
                                    style: stroke_st, ..
                                } = obj
                            {
                                *stroke_st = style;
                                changed = true;
                            }
                        }
                        if changed {
                            self.canvas_state.mesh_cache.clear();
                            self.canvas_state.push_undo(&page.id, &page.objects);
                        }
                    }
                }
            }
        };
        if is_horiz {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                draw_styles(ui);
            });
        } else {
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                draw_styles(ui);
            });
        }
    }

    pub(super) fn render_quick_snap_toggles(&mut self, ui: &mut egui::Ui, pal: &UiPalette) {
        let lang = self.settings.language;
        if self
            .quick_icon_chip(
                ui,
                Icon::Magnet,
                self.canvas_state.smart_guides,
                pal,
                lang.tr("Garis pemandu magnetik (Smart Guides)", "Smart Guides"),
            )
            .clicked()
        {
            self.canvas_state.smart_guides = !self.canvas_state.smart_guides;
            if !self.canvas_state.smart_guides {
                self.canvas_state.active_alignment_guides.clear();
            }
        }
        if self
            .quick_icon_chip(
                ui,
                Icon::GridSnap,
                self.canvas_state.snap_to_grid,
                pal,
                lang.tr("Tempel ke kisi (Snap to Grid)", "Snap to Grid"),
            )
            .clicked()
        {
            self.canvas_state.snap_to_grid = !self.canvas_state.snap_to_grid;
        }
    }

    pub(super) fn quick_pill_button(
        &self,
        ui: &mut egui::Ui,
        label: &str,
        selected: bool,
        is_horiz: bool,
        pal: &UiPalette,
    ) -> egui::Response {
        let font = FontId::monospace(TYPE_META);
        let text_galley =
            ui.painter()
                .layout_no_wrap(label.to_string(), font.clone(), pal.text_primary);
        let pill_w = if is_horiz {
            (text_galley.size().x + 14.0).max(28.0)
        } else {
            (text_galley.size().x + 10.0).clamp(38.0, VERTICAL_BAR_INNER_WIDTH)
        };
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(pill_w, 26.0), Sense::click());
        if ui.is_rect_visible(rect) {
            let hovered = resp.hovered();
            let txt_col = if selected {
                pal.accent_text
            } else if hovered {
                pal.text_primary
            } else {
                pal.btn_neutral_text
            };
            let bg = if selected {
                pal.accent_soft_bg
            } else if hovered {
                pal.btn_neutral_hover
            } else {
                pal.btn_neutral_bg
            };
            let border = Stroke::NONE;
            ui.painter()
                .rect(rect, RADIUS_MD, bg, border, StrokeKind::Inside);
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                label,
                font,
                txt_col,
            );
        }
        resp
    }

    pub(super) fn quick_icon_chip(
        &self,
        ui: &mut egui::Ui,
        icon: Icon,
        active: bool,
        pal: &UiPalette,
        hover: &str,
    ) -> egui::Response {
        icons::icon_button(ui, pal, icon, active, Vec2::splat(28.0), 14.0).on_hover_text(hover)
    }
}
