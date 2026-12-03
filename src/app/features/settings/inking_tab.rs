use crate::app::state::RustNotesApp;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{self, RADIUS_SM, SPACE_XS, TYPE_META, TYPE_SECONDARY, UiPalette};
use crate::model::AppLanguage;
use eframe::egui::{self, Align, Color32, Layout, Pos2, Rect, RichText, Sense, Vec2};

impl RustNotesApp {
    pub(super) fn render_inking_settings_tab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        palette: UiPalette,
        lang: AppLanguage,
    ) {
        ui.label(
            RichText::new(lang.tr(
                "Konfigurasi sensitivitas tekanan stylus, toleransi input, dan palm rejection",
                "Configure stylus pressure sensitivity, input thresholds, and palm rejection",
            ))
            .size(TYPE_META)
            .color(palette.text_muted),
        );

        let mut settings_changed = false;

        ui.group(|ui| {
            ui.label(
                theme::ui_medium(
                    ctx,
                    lang.tr(
                        "Sensitivitas Tekanan (Pressure Sensitivity)",
                        "Pressure Sensitivity",
                    ),
                    TYPE_SECONDARY,
                )
                .color(palette.text_primary),
            );
            ui.add_space(SPACE_XS);

            if ui
                .checkbox(
                    &mut self.settings.pressure_sensitivity_enabled,
                    lang.tr(
                        "Aktifkan sensitivitas tekanan",
                        "Enable pressure sensitivity",
                    ),
                )
                .changed()
            {
                settings_changed = true;
            }

            if self.settings.pressure_sensitivity_enabled {
                ui.add_space(SPACE_XS);
                ui.horizontal(|ui| {
                    ui.label(lang.tr("Tekanan Minimum:", "Minimum Pressure:"));
                    if ui
                        .add(
                            egui::Slider::new(&mut self.settings.pressure_min, 0.05..=0.8)
                                .step_by(0.05),
                        )
                        .changed()
                    {
                        settings_changed = true;
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(lang.tr("Faktor Sensitivitas:", "Sensitivity Multiplier:"));
                    if ui
                        .add(
                            egui::Slider::new(&mut self.settings.pressure_multiplier, 0.5..=3.0)
                                .step_by(0.1),
                        )
                        .changed()
                    {
                        settings_changed = true;
                    }
                });

                ui.add_space(SPACE_XS);
                ui.label(
                    RichText::new(
                        lang.tr("Pratinjau respons tekanan", "Pressure response preview"),
                    )
                    .size(TYPE_META)
                    .color(palette.text_secondary),
                );
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 16.0), Sense::hover());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, RADIUS_SM, palette.bg_input);
                let steps = 40;
                for s in 0..steps {
                    let raw = s as f32 / (steps - 1) as f32;
                    let eff = self.settings.effective_pressure(raw);
                    let x = rect.left() + (rect.width() * raw);
                    let bar_h = rect.height() * eff;
                    let y = rect.bottom() - bar_h;
                    painter.rect_filled(
                        Rect::from_min_max(
                            Pos2::new(x, y),
                            Pos2::new(x + (rect.width() / steps as f32), rect.bottom()),
                        ),
                        0.0,
                        palette.accent,
                    );
                }
            }
        });

        ui.group(|ui| {
            ui.label(
                theme::ui_medium(ctx, "Palm Rejection", TYPE_SECONDARY).color(palette.text_primary),
            );
            ui.add_space(SPACE_XS);
            if ui
                .checkbox(
                    &mut self.canvas_state.palm_rejection_enabled,
                    lang.tr(
                        "Aktifkan Palm Rejection otomatis",
                        "Enable automatic Palm Rejection",
                    ),
                )
                .changed()
            {
                self.settings.palm_rejection = self.canvas_state.palm_rejection_enabled;
                settings_changed = true;
            }
        });

        ui.group(|ui| {
            ui.label(
                theme::ui_medium(
                    ctx,
                    lang.tr("Highlighter & Transparansi", "Highlighter & Opacity"),
                    TYPE_SECONDARY,
                )
                .color(palette.text_primary),
            );
            ui.add_space(SPACE_XS);
            ui.horizontal(|ui| {
                ui.label(lang.tr("Transparansi:", "Opacity:"));
                let pct = (self.settings.highlighter_opacity * 100.0).round() as i32;
                let mut slider_val = self.settings.highlighter_opacity;
                if ui
                    .add(
                        egui::Slider::new(&mut slider_val, 0.15..=0.70)
                            .step_by(0.01)
                            .text(format!("{pct}%")),
                    )
                    .changed()
                {
                    self.settings.highlighter_opacity = slider_val;
                    settings_changed = true;
                }
            });

            if ui
                .checkbox(
                    &mut self.settings.highlighter_pressure_enabled,
                    lang.tr(
                        "Aktifkan sensitivitas tekanan pada Highlighter",
                        "Enable pressure sensitivity for Highlighter",
                    ),
                )
                .changed()
            {
                settings_changed = true;
            }

            ui.add_space(SPACE_XS);
            ui.label(
                RichText::new(lang.tr("Pratinjau Highlighter", "Highlighter preview"))
                    .size(TYPE_META)
                    .color(palette.text_secondary),
            );
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, RADIUS_SM, Color32::from_rgb(245, 247, 250));
            let hl_color = Color32::from_rgba_unmultiplied(
                255,
                225,
                50,
                crate::geometry::highlighter_opacity_to_alpha(self.settings.highlighter_opacity),
            );
            let hl_rect = Rect::from_min_max(
                rect.left_top() + Vec2::new(8.0, 4.0),
                rect.right_bottom() - Vec2::new(8.0, 4.0),
            );
            painter.rect_filled(hl_rect, hl_rect.height() * 0.5, hl_color);
            painter.text(
                rect.left_center() + Vec2::new(12.0, 0.0),
                egui::Align2::LEFT_CENTER,
                lang.tr(
                    "Contoh teks di atas stabilo",
                    "Sample text over highlighter",
                ),
                egui::FontId::proportional(TYPE_SECONDARY),
                Color32::from_rgb(24, 26, 32),
            );
        });

        if settings_changed {
            self.sync_inking_settings_to_canvas();
            self.persist_settings();
        }

        ui.add_space(SPACE_XS);
        ui.separator();
        ui.add_space(SPACE_XS);
        ui.horizontal(|ui| {
            if icons::icon_text_button(
                ui,
                &palette,
                Icon::RefreshCw,
                lang.tr("Reset ke Default", "Reset to Defaults"),
                false,
                148.0,
            )
            .clicked()
            {
                self.reset_inking_settings_to_defaults();
                self.persist_settings();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if theme::primary_action_button(
                    ui,
                    &palette,
                    lang.tr("Tutup (Esc)", "Close (Esc)"),
                    104.0,
                )
                .clicked()
                {
                    self.show_shortcut_modal = false;
                }
            });
        });
    }
}
