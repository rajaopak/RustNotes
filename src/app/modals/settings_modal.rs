use super::super::icons::{self, Icon};
use super::super::state::RustNotesApp;
use super::super::theme::{
    self, RADIUS_LG, RADIUS_MD, RADIUS_SM, ROW_COMPACT, SPACE_MD, SPACE_SM, SPACE_XS, TYPE_META,
    TYPE_SECONDARY, UiPalette,
};
use super::super::types::{NAVBAR_ACCENT_PRESETS, ShortcutModalTab};
use crate::model::{AppLanguage, ShortcutAction, ThemeMode, default_editor_navbar_accent_color};
use crate::storage::{app_storage_dir, save_settings_to_dir};
use eframe::egui::{
    self, Align, Color32, Layout, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2,
};

impl RustNotesApp {
    pub fn render_shortcut_modal(&mut self, ctx: &egui::Context) {
        if !self.show_shortcut_modal {
            return;
        }

        let lang = self.settings.language;
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);

        // Penangkapan Rebinding Tombol; Esc membatalkan rebinding tanpa menutup modal.
        let mut consumed_escape = false;
        if let Some(target_action) = self.rebinding_shortcut {
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.rebinding_shortcut = None;
                consumed_escape = true;
            } else if let Some(new_binding) =
                crate::app::capture_rebinding_key(&ctx.input(|i| i.clone()))
            {
                self.settings.shortcuts.set(target_action, new_binding);
                self.rebinding_shortcut = None;
                if self.persist_settings() {
                    self.set_toast_success(
                        lang.tr("Pintasan keyboard diperbarui", "Keyboard shortcut updated"),
                    );
                }
            }
        }
        if !consumed_escape && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_shortcut_modal = false;
            return;
        }

        egui::Window::new(lang.tr(
            "Pengaturan & Panduan Pintasan Keyboard",
            "Keyboard Shortcuts & Settings",
        ))
        .collapsible(false)
        .resizable(false)
        .auto_sized()
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .frame(theme::modal_frame(&palette))
        .show(ctx, |ui| {
            ui.set_width(588.0);
            ui.spacing_mut().item_spacing.y = SPACE_SM;

            // Tab Switcher
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = SPACE_XS;
                if icons::icon_text_button(
                    ui,
                    &palette,
                    Icon::Keyboard,
                    lang.tr("Pintasan", "Shortcuts"),
                    self.shortcut_modal_tab == ShortcutModalTab::Customize,
                    136.0,
                )
                .clicked()
                {
                    self.shortcut_modal_tab = ShortcutModalTab::Customize;
                }
                if icons::icon_text_button(
                    ui,
                    &palette,
                    Icon::Info,
                    lang.tr("Panduan Kanvas", "Canvas Guide"),
                    self.shortcut_modal_tab == ShortcutModalTab::CheatSheet,
                    146.0,
                )
                .clicked()
                {
                    self.shortcut_modal_tab = ShortcutModalTab::CheatSheet;
                }
                if icons::icon_text_button(
                    ui,
                    &palette,
                    Icon::Pen,
                    lang.tr("Pena & Stylus", "Pen & Stylus"),
                    self.shortcut_modal_tab == ShortcutModalTab::Inking,
                    142.0,
                )
                .clicked()
                {
                    self.shortcut_modal_tab = ShortcutModalTab::Inking;
                }
                if icons::icon_text_button(
                    ui,
                    &palette,
                    Icon::Palette,
                    lang.tr("Tampilan", "Appearance"),
                    self.shortcut_modal_tab == ShortcutModalTab::Appearance,
                    136.0,
                )
                .clicked()
                {
                    self.shortcut_modal_tab = ShortcutModalTab::Appearance;
                }
            });
            ui.separator();

            match self.shortcut_modal_tab {
                ShortcutModalTab::Customize => {
                    ui.label(
                        RichText::new(lang.tr(
                            "Klik pada tombol pintasan untuk merekam kombinasi tombol baru",
                            "Click any shortcut keycap to record a new key combination",
                        ))
                        .size(TYPE_META)
                        .color(palette.text_muted),
                    );

                    // Filter Pencarian
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = SPACE_XS;
                        let (ic_r, _) =
                            ui.allocate_exact_size(Vec2::new(20.0, 20.0), Sense::hover());
                        icons::paint_icon(
                            ui.painter(),
                            ic_r.center(),
                            14.0,
                            palette.text_muted,
                            Icon::Search,
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.shortcut_search_query)
                                .desired_width(240.0)
                                .hint_text(lang.tr("Cari aksi atau tombol...", "Filter actions or keys...")),
                        );
                        if !self.shortcut_search_query.is_empty()
                            && icons::icon_button(
                                ui,
                                &palette,
                                Icon::Close,
                                false,
                                Vec2::splat(26.0),
                                12.0,
                            )
                            .clicked()
                        {
                            self.shortcut_search_query.clear();
                        }
                    });

                    // Deteksi Konflik Pintasan
                    let mut binding_counts: std::collections::HashMap<String, usize> =
                        std::collections::HashMap::new();
                    for &act in &ShortcutAction::ALL {
                        let str_b = self.settings.shortcuts.get(act).display_string();
                        *binding_counts.entry(str_b).or_insert(0) += 1;
                    }

                    let search = self.shortcut_search_query.trim().to_lowercase();
                    let filtered_actions: Vec<ShortcutAction> = ShortcutAction::ALL
                        .iter()
                        .copied()
                        .filter(|&act| {
                            if search.is_empty() {
                                return true;
                            }
                            let lbl = act.label(lang).to_lowercase();
                            let b_str = self
                                .settings
                                .shortcuts
                                .get(act)
                                .display_string()
                                .to_lowercase();
                            lbl.contains(&search) || b_str.contains(&search)
                        })
                        .collect();

                    egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                        egui::Grid::new("custom_shortcuts_table")
                            .striped(true)
                            .spacing([16.0, 6.0])
                            .min_col_width(120.0)
                            .show(ui, |ui| {
                                ui.label(
                                    theme::ui_medium(
                                        ctx,
                                        lang.tr("Fungsi / Aksi", "Function / Action"),
                                        TYPE_META,
                                    )
                                    .color(palette.text_secondary),
                                );
                                ui.label(
                                    theme::ui_medium(
                                        ctx,
                                        lang.tr("Kombinasi Tombol", "Key Combination"),
                                        TYPE_META,
                                    )
                                    .color(palette.text_secondary),
                                );
                                ui.label(
                                    theme::ui_medium(ctx, "Reset", TYPE_META)
                                        .color(palette.text_secondary),
                                );
                                ui.end_row();

                                for act in filtered_actions {
                                    ui.label(
                                        RichText::new(act.label(lang))
                                            .size(TYPE_SECONDARY)
                                            .color(palette.text_primary),
                                    );

                                    let current_binding = self.settings.shortcuts.get(act);
                                    let disp = current_binding.display_string();
                                    let is_rebinding = self.rebinding_shortcut == Some(act);
                                    let has_conflict =
                                        binding_counts.get(&disp).copied().unwrap_or(0) > 1;

                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = SPACE_XS;
                                        let resp = if is_rebinding {
                                            let btn = egui::Button::new(
                                                RichText::new(lang.tr(
                                                    "Tekan tombol... (Esc batal)",
                                                    "Press key... (Esc cancels)",
                                                ))
                                                .size(TYPE_META)
                                                .color(palette.accent_text),
                                            )
                                            .fill(palette.accent_soft_bg)
                                            .stroke(Stroke::NONE)
                                            .corner_radius(RADIUS_SM);
                                            ui.add(btn)
                                        } else if has_conflict {
                                            let btn = egui::Button::new(
                                                theme::ui_mono(&disp, TYPE_META)
                                                    .color(palette.text_on_accent),
                                            )
                                            .fill(palette.danger_soft_bg)
                                            .stroke(Stroke::NONE)
                                            .corner_radius(RADIUS_SM);
                                            ui.add(btn)
                                        } else {
                                            theme::paint_keycap_button(ui, &palette, &disp)
                                        };

                                        if resp
                                            .on_hover_text(lang.tr(
                                                "Klik untuk merekam tombol baru",
                                                "Click to record new key",
                                            ))
                                            .clicked()
                                        {
                                            self.rebinding_shortcut = if is_rebinding {
                                                None
                                            } else {
                                                Some(act)
                                            };
                                        }

                                        if has_conflict && !is_rebinding {
                                            let (warn_r, warn_resp) = ui.allocate_exact_size(
                                                Vec2::splat(18.0),
                                                Sense::hover(),
                                            );
                                            icons::paint_icon(
                                                ui.painter(),
                                                warn_r.center(),
                                                13.0,
                                                palette.warning,
                                                Icon::Warning,
                                            );
                                            warn_resp.on_hover_text(lang.tr(
                                                "Kombinasi tombol ini dipakai oleh lebih dari satu fungsi",
                                                "This key combination is used by multiple actions",
                                            ));
                                        }
                                    });

                                    // Tombol Reset Individu
                                    let is_default = current_binding == act.default_binding();
                                    if !is_default {
                                        if icons::icon_button(
                                            ui,
                                            &palette,
                                            Icon::RefreshCw,
                                            false,
                                            Vec2::splat(26.0),
                                            12.0,
                                        )
                                        .on_hover_text(lang.tr(
                                            "Kembalikan aksi ini ke bawaan",
                                            "Reset this action to default",
                                        ))
                                        .clicked()
                                        {
                                            self.settings
                                                .shortcuts
                                                .set(act, act.default_binding());
                                            self.persist_settings();
                                        }
                                    } else {
                                        ui.label(
                                            RichText::new("-")
                                                .size(TYPE_META)
                                                .color(palette.text_muted),
                                        );
                                    }

                                    ui.end_row();
                                }
                            });
                    });

                    ui.add_space(SPACE_XS);
                    ui.separator();
                    ui.add_space(SPACE_XS);

                    ui.horizontal(|ui| {
                        if icons::icon_text_button(
                            ui,
                            &palette,
                            Icon::RefreshCw,
                            lang.tr("Reset Semua", "Reset All"),
                            false,
                            118.0,
                        )
                        .clicked()
                        {
                            self.reset_all_shortcuts_to_dir(&app_storage_dir());
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_SM;
                            if theme::primary_action_button(
                                ui,
                                &palette,
                                lang.tr("Simpan", "Save"),
                                96.0,
                            )
                            .clicked()
                            {
                                self.save_shortcut_settings_to_dir(&app_storage_dir());
                            }
                            if theme::secondary_action_button(
                                ui,
                                &palette,
                                lang.tr("Tutup (Esc)", "Close (Esc)"),
                                104.0,
                            )
                            .clicked()
                            {
                                self.rebinding_shortcut = None;
                                self.show_shortcut_modal = false;
                            }
                        });
                    });
                }

                ShortcutModalTab::CheatSheet => {
                    ui.label(
                        theme::ui_medium(
                            ctx,
                            lang.tr(
                                "Panduan Gestur Mouse, Navigasi & Kanvas",
                                "Guide to Mouse Gestures, Navigation & Canvas",
                            ),
                            TYPE_SECONDARY,
                        )
                        .color(palette.text_primary),
                    );

                    egui::ScrollArea::vertical().max_height(340.0).show(ui, |ui| {
                        egui::Grid::new("shortcut_table")
                            .striped(true)
                            .spacing([24.0, 8.0])
                            .show(ui, |ui| {
                                ui.label(
                                    theme::ui_medium(
                                        ctx,
                                        lang.tr("Pintasan / Gestur", "Shortcut / Gesture"),
                                        TYPE_META,
                                    )
                                    .color(palette.text_secondary),
                                );
                                ui.label(
                                    theme::ui_medium(
                                        ctx,
                                        lang.tr("Fungsi", "Function"),
                                        TYPE_META,
                                    )
                                    .color(palette.text_secondary),
                                );
                                ui.end_row();

                                let rows = [
                                    (
                                        "Ctrl + Scroll / Pinch",
                                        lang.tr(
                                            "Zoom sesuai posisi kursor mouse",
                                            "Zoom centered at cursor position",
                                        ),
                                    ),
                                    (
                                        "Arrow Keys",
                                        lang.tr(
                                            "Geser kanvas ke 4 arah (Shift: cepat)",
                                            "Pan canvas in 4 directions (Shift: fast)",
                                        ),
                                    ),
                                    (
                                        "Shift + Drag Handle",
                                        lang.tr(
                                            "Skala proporsional (kunci rasio aspek)",
                                            "Proportional scaling (lock aspect ratio)",
                                        ),
                                    ),
                                    (
                                        lang.tr("Seret Handle Atas", "Drag Top Handle"),
                                        lang.tr(
                                            "Rotasi bebas objek terpilih (snap 15°)",
                                            "Free rotation of selected objects (15° snap)",
                                        ),
                                    ),
                                    (
                                        lang.tr("Klik Kanan", "Right-Click"),
                                        lang.tr(
                                            "Menu konteks (balik H/V, urutan, kunci)",
                                            "Context menu (flip H/V, order, lock)",
                                        ),
                                    ),
                                    (
                                        "PageUp / PageDown",
                                        lang.tr(
                                            "Navigasi halaman sebelumnya / berikutnya",
                                            "Navigate previous / next page",
                                        ),
                                    ),
                                    (
                                        "Ctrl + Home / End",
                                        lang.tr(
                                            "Lompat ke halaman pertama / terakhir",
                                            "Jump to first / last page",
                                        ),
                                    ),
                                    (
                                        "Esc",
                                        lang.tr(
                                            "Tutup jendela pop-up atau batalkan seleksi",
                                            "Close pop-ups or deselect objects",
                                        ),
                                    ),
                                ];
                                for (keys, desc) in rows {
                                    theme::paint_keycap(ui, &palette, keys);
                                    ui.label(
                                        RichText::new(desc)
                                            .size(TYPE_SECONDARY)
                                            .color(palette.text_primary),
                                    );
                                    ui.end_row();
                                }
                            });
                    });

                    ui.add_space(SPACE_XS);
                    ui.separator();
                    ui.add_space(SPACE_XS);
                    ui.horizontal(|ui| {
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
                ShortcutModalTab::Inking => {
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
                                        egui::Slider::new(
                                            &mut self.settings.pressure_min,
                                            0.05..=0.8,
                                        )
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
                                        egui::Slider::new(
                                            &mut self.settings.pressure_multiplier,
                                            0.5..=3.0,
                                        )
                                        .step_by(0.1),
                                    )
                                    .changed()
                                {
                                    settings_changed = true;
                                }
                            });

                            ui.add_space(SPACE_XS);
                            ui.label(
                                RichText::new(lang.tr(
                                    "Pratinjau respons tekanan",
                                    "Pressure response preview",
                                ))
                                .size(TYPE_META)
                                .color(palette.text_secondary),
                            );
                            let (rect, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), 16.0),
                                Sense::hover(),
                            );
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
                            theme::ui_medium(ctx, "Palm Rejection", TYPE_SECONDARY)
                                .color(palette.text_primary),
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
                            self.settings.palm_rejection =
                                self.canvas_state.palm_rejection_enabled;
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
                            RichText::new(lang.tr(
                                "Pratinjau Highlighter",
                                "Highlighter preview",
                            ))
                            .size(TYPE_META)
                            .color(palette.text_secondary),
                        );
                        let (rect, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 24.0),
                            Sense::hover(),
                        );
                        let painter = ui.painter_at(rect);
                        painter.rect_filled(rect, RADIUS_SM, Color32::from_rgb(245, 247, 250));
                        let hl_color = Color32::from_rgba_unmultiplied(
                            255,
                            225,
                            50,
                            crate::geometry::highlighter_opacity_to_alpha(
                                self.settings.highlighter_opacity,
                            ),
                        );
                        let hl_rect = Rect::from_min_max(
                            rect.left_top() + Vec2::new(8.0, 4.0),
                            rect.right_bottom() - Vec2::new(8.0, 4.0),
                        );
                        painter.rect_filled(hl_rect, hl_rect.height() * 0.5, hl_color);
                        painter.text(
                            rect.left_center() + Vec2::new(12.0, 0.0),
                            egui::Align2::LEFT_CENTER,
                            lang.tr("Contoh teks di atas stabilo", "Sample text over highlighter"),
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
                ShortcutModalTab::Appearance => {
                    ui.label(
                        RichText::new(lang.tr(
                            "Atur tema aplikasi, bahasa, warna aksen navbar, serta warna aksen 4 kontrol mengambang editor",
                            "Configure app theme, language, editor navbar accent, and unified accent for the 4 floating editor controls",
                        ))
                        .size(TYPE_META)
                        .color(palette.text_muted),
                    );
                    ui.add_space(SPACE_XS);

                    let mut appearance_changed = false;

                    egui::ScrollArea::vertical()
                        .id_salt("appearance_settings_scroll")
                        .max_height(460.0)
                        .show(ui, |ui| {
                            ui.group(|ui| {
                                ui.label(
                                    theme::ui_medium(
                                        ctx,
                                        lang.tr("Tema & Bahasa", "Theme & Language"),
                                        TYPE_SECONDARY,
                                    )
                                    .color(palette.text_primary),
                                );
                                ui.add_space(SPACE_XS);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = SPACE_XS;
                                    ui.label(
                                        RichText::new(lang.tr("Tema:", "Theme:"))
                                            .size(TYPE_SECONDARY)
                                            .color(palette.text_secondary),
                                    );
                                    for (mode, icon) in [
                                        (ThemeMode::Dark, Icon::Moon),
                                        (ThemeMode::Light, Icon::Sun),
                                        (ThemeMode::System, Icon::Monitor),
                                    ] {
                                        let is_sel = self.settings.theme_mode == mode;
                                        if icons::icon_text_button(
                                            ui,
                                            &palette,
                                            icon,
                                            mode.label_tr(lang),
                                            is_sel,
                                            96.0,
                                        )
                                        .clicked()
                                        {
                                            self.settings.theme_mode = mode;
                                            appearance_changed = true;
                                        }
                                    }
                                });
                                ui.add_space(SPACE_XS);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = SPACE_XS;
                                    ui.label(
                                        RichText::new(lang.tr("Bahasa:", "Language:"))
                                            .size(TYPE_SECONDARY)
                                            .color(palette.text_secondary),
                                    );
                                    for target_lang in
                                        [AppLanguage::Indonesian, AppLanguage::English]
                                    {
                                        let is_sel = self.settings.language == target_lang;
                                        let label = match target_lang {
                                            AppLanguage::Indonesian => "Indonesia",
                                            AppLanguage::English => "English",
                                        };
                                        if icons::icon_text_button(
                                            ui,
                                            &palette,
                                            Icon::Globe,
                                            label,
                                            is_sel,
                                            110.0,
                                        )
                                        .clicked()
                                        {
                                            self.settings.language = target_lang;
                                            appearance_changed = true;
                                        }
                                    }
                                });
                            });

                            ui.add_space(SPACE_XS);

                            // 1. Aksen Navbar Editor
                            ui.group(|ui| {
                                ui.label(
                                    theme::ui_medium(
                                        ctx,
                                        lang.tr("Aksen Navbar Editor", "Editor Navbar Accent"),
                                        TYPE_SECONDARY,
                                    )
                                    .color(palette.text_primary),
                                );
                                ui.add_space(SPACE_XS);

                                if ui
                                    .checkbox(
                                        &mut self.settings.editor_navbar_accent_enabled,
                                        lang.tr(
                                            "Gunakan warna aksen khusus pada navbar editor",
                                            "Use custom accent color on editor navbar",
                                        ),
                                    )
                                    .changed()
                                {
                                    appearance_changed = true;
                                }
                                ui.label(
                                    RichText::new(lang.tr(
                                        "Jika dimatikan, navbar editor mengikuti tema Dark/Light aktif. Setel Alpha (A) = 0 untuk membuat bilah transparan.",
                                        "When off, the editor navbar follows the active Dark/Light theme. Set Alpha (A) = 0 for a transparent bar.",
                                    ))
                                    .size(TYPE_META)
                                    .color(palette.text_muted),
                                );

                                if self.settings.editor_navbar_accent_enabled {
                                    ui.add_space(SPACE_SM);
                                    if render_surface_accent_controls(
                                        ui,
                                        &palette,
                                        lang,
                                        &mut self.settings.editor_navbar_accent_color,
                                        None,
                                    ) {
                                        appearance_changed = true;
                                    }
                                }

                                ui.add_space(SPACE_SM);
                                ui.label(
                                    RichText::new(lang.tr(
                                        "Pratinjau Navbar Editor (Meja / Kertas)",
                                        "Editor Navbar Preview (Desk / Paper)",
                                    ))
                                    .size(TYPE_META)
                                    .color(palette.text_muted),
                                );
                                let preview_pal = UiPalette::for_editor_surface(
                                    &palette,
                                    self.settings.editor_navbar_accent_enabled,
                                    self.settings.editor_navbar_accent_color.to_color32(),
                                );
                                let (prev_rect, _) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), 44.0),
                                    Sense::hover(),
                                );
                                let p = ui.painter_at(prev_rect);
                                paint_split_desk_paper_backdrop(&p, prev_rect, RADIUS_LG, &palette);
                                p.rect(
                                    prev_rect,
                                    RADIUS_LG,
                                    preview_pal.bg_elevated,
                                    Stroke::NONE,
                                    StrokeKind::Inside,
                                );
                                let cy = prev_rect.center().y;
                                let back_rect = Rect::from_center_size(
                                    Pos2::new(prev_rect.left() + 24.0, cy),
                                    Vec2::splat(ROW_COMPACT - 4.0),
                                );
                                p.rect(
                                    back_rect,
                                    RADIUS_MD,
                                    preview_pal.btn_neutral_bg,
                                    Stroke::NONE,
                                    StrokeKind::Inside,
                                );
                                icons::paint_icon(
                                    &p,
                                    back_rect.center(),
                                    14.0,
                                    preview_pal.text_secondary,
                                    Icon::ArrowLeft,
                                );
                                let title_pos = Pos2::new(back_rect.right() + SPACE_MD, cy);
                                if preview_pal.is_low_alpha_surface() {
                                    let title_chip = Rect::from_min_size(
                                        Pos2::new(back_rect.right() + SPACE_XS, cy - 13.0),
                                        Vec2::new(84.0, 26.0),
                                    );
                                    p.rect(
                                        title_chip,
                                        RADIUS_MD,
                                        preview_pal.btn_neutral_bg,
                                        Stroke::NONE,
                                        StrokeKind::Inside,
                                    );
                                }
                                p.text(
                                    title_pos,
                                    egui::Align2::LEFT_CENTER,
                                    "RustNotes",
                                    egui::FontId::new(
                                        TYPE_SECONDARY,
                                        theme::ui_medium_family(ctx),
                                    ),
                                    preview_pal.text_primary,
                                );
                                let pen_rect = Rect::from_center_size(
                                    Pos2::new(prev_rect.center().x - 16.0, cy),
                                    Vec2::splat(ROW_COMPACT - 4.0),
                                );
                                p.rect(
                                    pen_rect,
                                    RADIUS_MD,
                                    preview_pal.accent_soft_bg,
                                    Stroke::NONE,
                                    StrokeKind::Inside,
                                );
                                icons::paint_icon(
                                    &p,
                                    pen_rect.center(),
                                    14.0,
                                    preview_pal.accent_text,
                                    Icon::Pen,
                                );
                                let hl_rect = Rect::from_center_size(
                                    Pos2::new(prev_rect.center().x + 18.0, cy),
                                    Vec2::splat(ROW_COMPACT - 4.0),
                                );
                                p.rect(
                                    hl_rect,
                                    RADIUS_MD,
                                    preview_pal.btn_neutral_bg,
                                    Stroke::NONE,
                                    StrokeKind::Inside,
                                );
                                icons::paint_icon(
                                    &p,
                                    hl_rect.center(),
                                    14.0,
                                    preview_pal.text_secondary,
                                    Icon::Highlighter,
                                );
                                let bm_rect = Rect::from_center_size(
                                    Pos2::new(prev_rect.right() - 24.0, cy),
                                    Vec2::splat(ROW_COMPACT - 4.0),
                                );
                                p.rect(
                                    bm_rect,
                                    RADIUS_MD,
                                    preview_pal.ribbon_soft_bg,
                                    Stroke::NONE,
                                    StrokeKind::Inside,
                                );
                                icons::paint_icon(
                                    &p,
                                    bm_rect.center(),
                                    14.0,
                                    preview_pal.ribbon,
                                    Icon::BookmarkRibbonFilled,
                                );
                            });

                            ui.add_space(SPACE_XS);

                            // 2. Aksen Terpadu 4 Kontrol Mengambang Editor (Quick Tool Bar, Undo/Redo, Halaman, Zoom)
                            ui.group(|ui| {
                                ui.label(
                                    theme::ui_medium(
                                        ctx,
                                        lang.tr(
                                            "Aksen 4 Kontrol Mengambang Editor",
                                            "Editor Floating Controls Accent",
                                        ),
                                        TYPE_SECONDARY,
                                    )
                                    .color(palette.text_primary),
                                );
                                ui.add_space(SPACE_XS);

                                if ui
                                    .checkbox(
                                        &mut self.settings.editor_floating_accent_enabled,
                                        lang.tr(
                                            "Gunakan warna aksen untuk Quick Tool Bar, Undo/Redo, Navigasi Halaman & Zoom",
                                            "Use custom accent for Quick Tool Bar, Undo/Redo, Page Navigation & Zoom",
                                        ),
                                    )
                                    .changed()
                                {
                                    appearance_changed = true;
                                }
                                ui.label(
                                    RichText::new(lang.tr(
                                        "Mengatur warna dan transparansi keempat kapsul mengambang di kanvas sekaligus (termasuk Alpha = 0 / invisible).",
                                        "Controls color and transparency of all 4 floating canvas pills together (including Alpha = 0 / invisible).",
                                    ))
                                    .size(TYPE_META)
                                    .color(palette.text_muted),
                                );

                                if self.settings.editor_floating_accent_enabled {
                                    ui.add_space(SPACE_SM);
                                    let navbar_match = if self.settings.editor_navbar_accent_enabled {
                                        Some(self.settings.editor_navbar_accent_color.to_color32())
                                    } else {
                                        Some(palette.bg_elevated)
                                    };
                                    if render_surface_accent_controls(
                                        ui,
                                        &palette,
                                        lang,
                                        &mut self.settings.editor_floating_accent_color,
                                        navbar_match,
                                    ) {
                                        appearance_changed = true;
                                    }
                                }

                                ui.add_space(SPACE_SM);
                                ui.label(
                                    RichText::new(lang.tr(
                                        "Pratinjau Kontrol Mengambang (Meja / Kertas)",
                                        "Floating Controls Preview (Desk / Paper)",
                                    ))
                                    .size(TYPE_META)
                                    .color(palette.text_muted),
                                );
                                let float_pal = UiPalette::for_editor_surface(
                                    &palette,
                                    self.settings.editor_floating_accent_enabled,
                                    self.settings.editor_floating_accent_color.to_color32(),
                                );
                                let (fprev_rect, _) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), 44.0),
                                    Sense::hover(),
                                );
                                let fp = ui.painter_at(fprev_rect);
                                paint_split_desk_paper_backdrop(&fp, fprev_rect, RADIUS_LG, &palette);
                                let fcy = fprev_rect.center().y;

                                // Kapsul kiri: Undo / Redo + Page Stepper
                                let undo_pill = Rect::from_center_size(
                                    Pos2::new(fprev_rect.left() + 62.0, fcy),
                                    Vec2::new(100.0, 28.0),
                                );
                                fp.rect(
                                    undo_pill,
                                    RADIUS_MD,
                                    float_pal.bg_elevated,
                                    Stroke::NONE,
                                    StrokeKind::Inside,
                                );
                                let u_chip = Rect::from_center_size(
                                    Pos2::new(undo_pill.left() + 18.0, fcy),
                                    Vec2::splat(22.0),
                                );
                                fp.rect(
                                    u_chip,
                                    RADIUS_SM,
                                    float_pal.btn_neutral_bg,
                                    Stroke::NONE,
                                    StrokeKind::Inside,
                                );
                                icons::paint_icon(
                                    &fp,
                                    u_chip.center(),
                                    12.0,
                                    float_pal.text_primary,
                                    Icon::Undo,
                                );
                                let pg_chip = Rect::from_center_size(
                                    Pos2::new(undo_pill.right() - 32.0, fcy),
                                    Vec2::new(50.0, 22.0),
                                );
                                fp.rect(
                                    pg_chip,
                                    RADIUS_SM,
                                    float_pal.btn_neutral_bg,
                                    Stroke::NONE,
                                    StrokeKind::Inside,
                                );
                                fp.text(
                                    pg_chip.center(),
                                    egui::Align2::CENTER_CENTER,
                                    "1/1",
                                    egui::FontId::monospace(TYPE_META),
                                    float_pal.text_primary,
                                );

                                // Kapsul tengah: Quick Tool Bar
                                let qbar_pill = Rect::from_center_size(
                                    Pos2::new(fprev_rect.center().x + 28.0, fcy),
                                    Vec2::new(108.0, 28.0),
                                );
                                fp.rect(
                                    qbar_pill,
                                    RADIUS_MD,
                                    float_pal.bg_elevated,
                                    Stroke::NONE,
                                    StrokeKind::Inside,
                                );
                                let px_chip = Rect::from_center_size(
                                    Pos2::new(qbar_pill.left() + 30.0, fcy),
                                    Vec2::new(38.0, 22.0),
                                );
                                fp.rect(
                                    px_chip,
                                    RADIUS_SM,
                                    float_pal.accent_soft_bg,
                                    Stroke::NONE,
                                    StrokeKind::Inside,
                                );
                                fp.text(
                                    px_chip.center(),
                                    egui::Align2::CENTER_CENTER,
                                    "3.0",
                                    egui::FontId::monospace(TYPE_META),
                                    float_pal.accent_text,
                                );

                                // Kapsul kanan: Zoom
                                let zoom_pill = Rect::from_center_size(
                                    Pos2::new(fprev_rect.right() - 44.0, fcy),
                                    Vec2::new(64.0, 28.0),
                                );
                                fp.rect(
                                    zoom_pill,
                                    RADIUS_MD,
                                    float_pal.bg_elevated,
                                    Stroke::NONE,
                                    StrokeKind::Inside,
                                );
                                let z_chip = Rect::from_center_size(
                                    zoom_pill.center(),
                                    Vec2::new(52.0, 22.0),
                                );
                                fp.rect(
                                    z_chip,
                                    RADIUS_SM,
                                    float_pal.btn_neutral_bg,
                                    Stroke::NONE,
                                    StrokeKind::Inside,
                                );
                                icons::paint_icon(
                                    &fp,
                                    Pos2::new(z_chip.left() + 12.0, fcy),
                                    12.0,
                                    float_pal.text_primary,
                                    Icon::ZoomIn,
                                );
                                fp.text(
                                    Pos2::new(z_chip.right() - 16.0, fcy),
                                    egui::Align2::CENTER_CENTER,
                                    "100%",
                                    egui::FontId::monospace(10.0),
                                    float_pal.text_primary,
                                );
                            });
                        });

                    if appearance_changed {
                        self.persist_settings();
                    }

                    ui.add_space(SPACE_XS);
                    ui.separator();
                    ui.add_space(SPACE_XS);
                    ui.horizontal(|ui| {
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
        });
    }

    pub(crate) fn persist_settings(&mut self) -> bool {
        self.persist_settings_to_dir(&app_storage_dir())
    }

    pub(crate) fn persist_settings_to_dir(&mut self, base_dir: &std::path::Path) -> bool {
        let lang = self.settings.language;
        match save_settings_to_dir(base_dir, &self.settings) {
            Ok(()) => true,
            Err(err) => {
                self.set_toast_error(format!(
                    "{}: {err}",
                    lang.tr("Gagal menyimpan pengaturan", "Failed to save settings",)
                ));
                false
            }
        }
    }

    pub(crate) fn save_shortcut_settings_to_dir(&mut self, base_dir: &std::path::Path) -> bool {
        let lang = self.settings.language;
        if self.persist_settings_to_dir(base_dir) {
            self.rebinding_shortcut = None;
            self.show_shortcut_modal = false;
            self.set_toast_success(lang.tr(
                "Pengaturan pintasan keyboard disimpan",
                "Keyboard shortcut settings saved",
            ));
            true
        } else {
            false
        }
    }

    pub(crate) fn reset_all_shortcuts_to_dir(&mut self, base_dir: &std::path::Path) -> bool {
        let lang = self.settings.language;
        self.settings.shortcuts.reset_all();
        self.rebinding_shortcut = None;
        if self.persist_settings_to_dir(base_dir) {
            self.set_toast_info(lang.tr(
                "Seluruh pintasan dikembalikan ke bawaan",
                "All shortcuts restored to defaults",
            ));
            true
        } else {
            false
        }
    }

    pub(crate) fn sync_inking_settings_to_canvas(&mut self) {
        self.canvas_state.pressure_sensitivity_enabled = self.settings.pressure_sensitivity_enabled;
        self.canvas_state.pressure_min = self.settings.pressure_min;
        self.canvas_state.pressure_multiplier = self.settings.pressure_multiplier;
        self.canvas_state.palm_rejection_enabled = self.settings.palm_rejection;
        self.canvas_state.highlighter_opacity = self.settings.highlighter_opacity;
        self.canvas_state.highlighter_pressure_enabled = self.settings.highlighter_pressure_enabled;
        self.canvas_state.mesh_cache.clear();
        self.canvas_state.highlighter_cache.clear();
    }

    pub(crate) fn reset_inking_settings_to_defaults(&mut self) {
        let defaults = crate::model::AppSettings::default();
        self.settings.pressure_sensitivity_enabled = defaults.pressure_sensitivity_enabled;
        self.settings.pressure_min = defaults.pressure_min;
        self.settings.pressure_multiplier = defaults.pressure_multiplier;
        self.settings.palm_rejection = defaults.palm_rejection;
        self.settings.highlighter_opacity = defaults.highlighter_opacity;
        self.settings.highlighter_pressure_enabled = defaults.highlighter_pressure_enabled;
        self.sync_inking_settings_to_canvas();
    }
}

/// Kontrol warna aksen bersama untuk Navbar Editor dan 4 Kontrol Mengambang Editor.
fn render_surface_accent_controls(
    ui: &mut egui::Ui,
    palette: &UiPalette,
    lang: AppLanguage,
    accent_color: &mut crate::model::ColorData,
    match_navbar: Option<Color32>,
) -> bool {
    let mut changed = false;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = SPACE_XS;
        ui.label(
            RichText::new(lang.tr("Preset:", "Presets:"))
                .size(TYPE_SECONDARY)
                .color(palette.text_secondary),
        );
        let cur_col = accent_color.to_color32();
        for (name_id, name_en, swatch) in NAVBAR_ACCENT_PRESETS {
            let is_sel = cur_col == swatch;
            let (r, resp) = ui.allocate_exact_size(Vec2::new(26.0, 26.0), Sense::click());
            let border = if is_sel {
                Stroke::new(2.0_f32, palette.border_accent)
            } else if resp.hovered() {
                Stroke::new(1.5_f32, palette.border_strong)
            } else {
                Stroke::new(1.0_f32, palette.border_subtle)
            };
            ui.painter()
                .rect(r, RADIUS_SM, swatch, border, StrokeKind::Outside);
            if is_sel {
                icons::paint_icon(ui.painter(), r.center(), 13.0, Color32::WHITE, Icon::Check);
            }
            if resp.on_hover_text(lang.tr(name_id, name_en)).clicked() {
                *accent_color = swatch.into();
                changed = true;
            }
        }
    });

    ui.add_space(SPACE_XS);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = SPACE_SM;
        ui.label(
            RichText::new(lang.tr("Warna Kustom:", "Custom Color:"))
                .size(TYPE_SECONDARY)
                .color(palette.text_secondary),
        );
        let mut edit_col = accent_color.to_color32();
        if ui.color_edit_button_srgba(&mut edit_col).changed() {
            *accent_color = edit_col.into();
            changed = true;
        }
        let col32 = accent_color.to_color32();
        let hex_label = if col32.is_additive() {
            format!("#{:02X}{:02X}{:02X} (Add)", col32.r(), col32.g(), col32.b())
        } else if col32.a() == 255 {
            format!("#{:02X}{:02X}{:02X}", col32.r(), col32.g(), col32.b())
        } else {
            let [r, g, b, a] = col32.to_srgba_unmultiplied();
            format!("#{r:02X}{g:02X}{b:02X}{a:02X}")
        };
        ui.label(theme::ui_mono(hex_label, TYPE_META).color(palette.text_muted));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icons::icon_text_button(
                ui,
                palette,
                Icon::RefreshCw,
                lang.tr("Navy Bawaan", "Reset to Navy"),
                false,
                120.0,
            )
            .clicked()
            {
                *accent_color = default_editor_navbar_accent_color();
                changed = true;
            }
            if let Some(nav_col) = match_navbar
                && icons::icon_text_button(
                    ui,
                    palette,
                    Icon::Copy,
                    lang.tr("Samakan Navbar", "Match Navbar"),
                    false,
                    132.0,
                )
                .on_hover_text(lang.tr(
                    "Salin warna & transparansi navbar saat ini",
                    "Copy current navbar accent color & transparency",
                ))
                .clicked()
            {
                *accent_color = nav_col.into();
                changed = true;
            }
        });
    });

    changed
}

/// Menggambar latar terbelah (kiri: meja kanvas, kanan: kertas catatan putih/krem) di balik pratinjau
/// agar keterbacaan ikon pada `A = 0` di atas kertas putih langsung terlihat.
fn paint_split_desk_paper_backdrop(
    painter: &egui::Painter,
    rect: Rect,
    rounding: f32,
    palette: &UiPalette,
) {
    painter.rect_filled(rect, rounding, palette.bg_canvas_desk);
    let paper_rect = Rect::from_min_max(
        Pos2::new(rect.center().x - 24.0, rect.top() + 3.0),
        Pos2::new(rect.right() - 6.0, rect.bottom() - 3.0),
    );
    painter.rect_filled(paper_rect, RADIUS_SM, Color32::from_rgb(255, 254, 250));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::types::ToastKind;
    use crate::model::{AppLanguage, AppSettings, ColorData, KeyBinding, ThemeMode};
    use crate::storage::load_settings_from_dir;

    #[test]
    fn test_reset_inking_settings_resets_all_fields_to_default_and_clears_mesh_cache() {
        let mut app = RustNotesApp::default();
        let defaults = AppSettings::default();

        // Ubah seluruh pengaturan inking menjauh dari default
        app.settings.pressure_sensitivity_enabled = !defaults.pressure_sensitivity_enabled;
        app.settings.pressure_min = 0.45;
        app.settings.pressure_multiplier = 1.85;
        app.settings.palm_rejection = !defaults.palm_rejection;
        app.settings.highlighter_opacity = 0.65;
        app.settings.highlighter_pressure_enabled = !defaults.highlighter_pressure_enabled;
        app.canvas_state.pressure_sensitivity_enabled = app.settings.pressure_sensitivity_enabled;
        app.canvas_state.pressure_min = 0.45;
        app.canvas_state.pressure_multiplier = 1.85;
        app.canvas_state.palm_rejection_enabled = app.settings.palm_rejection;
        app.canvas_state.highlighter_opacity = 0.65;
        app.canvas_state.highlighter_pressure_enabled = app.settings.highlighter_pressure_enabled;
        app.canvas_state
            .mesh_cache
            .insert(("stroke-1".to_string(), 100), egui::Mesh::default());

        // Ubah pengaturan non-inking untuk memastikan nilainya tetap terjaga
        app.settings.theme_mode = ThemeMode::Light;
        app.settings.pen_widths = vec![1.5, 9.0];
        app.settings.color_swatches = vec![ColorData::from(Color32::from_rgb(12, 34, 56))];
        app.settings.zoom_window_scale = 3.0;
        app.settings.language = AppLanguage::English;
        app.settings.auto_shape_enabled = false;
        app.settings.editor_navbar_accent_enabled = false;
        let custom_navbar_color = ColorData::from(Color32::from_rgb(31, 74, 62));
        app.settings.editor_navbar_accent_color = custom_navbar_color.clone();
        let custom_binding = KeyBinding {
            key: "K".to_string(),
            ctrl: true,
            alt: false,
            shift: true,
        };
        app.settings
            .shortcuts
            .set(ShortcutAction::ToolPen, custom_binding.clone());
        let expected_pen_widths = app.settings.pen_widths.clone();
        let expected_swatches = app.settings.color_swatches.clone();

        app.reset_inking_settings_to_defaults();

        assert_eq!(
            app.settings.pressure_sensitivity_enabled,
            defaults.pressure_sensitivity_enabled
        );
        assert_eq!(app.settings.pressure_min, defaults.pressure_min);
        assert_eq!(
            app.settings.pressure_multiplier,
            defaults.pressure_multiplier
        );
        assert_eq!(app.settings.palm_rejection, defaults.palm_rejection);
        assert_eq!(
            app.settings.highlighter_opacity,
            defaults.highlighter_opacity
        );
        assert_eq!(
            app.settings.highlighter_pressure_enabled,
            defaults.highlighter_pressure_enabled
        );

        assert_eq!(
            app.canvas_state.pressure_sensitivity_enabled,
            defaults.pressure_sensitivity_enabled
        );
        assert_eq!(app.canvas_state.pressure_min, defaults.pressure_min);
        assert_eq!(
            app.canvas_state.pressure_multiplier,
            defaults.pressure_multiplier
        );
        assert_eq!(
            app.canvas_state.palm_rejection_enabled,
            defaults.palm_rejection
        );
        assert_eq!(
            app.canvas_state.highlighter_opacity,
            defaults.highlighter_opacity
        );
        assert_eq!(
            app.canvas_state.highlighter_pressure_enabled,
            defaults.highlighter_pressure_enabled
        );
        assert!(app.canvas_state.mesh_cache.is_empty());

        // Non-inking settings harus tetap dipertahankan
        assert_eq!(app.settings.theme_mode, ThemeMode::Light);
        assert_eq!(app.settings.pen_widths, expected_pen_widths);
        assert_eq!(app.settings.color_swatches, expected_swatches);
        assert_eq!(app.settings.zoom_window_scale, 3.0);
        assert_eq!(app.settings.language, AppLanguage::English);
        assert!(!app.settings.auto_shape_enabled);
        assert!(!app.settings.editor_navbar_accent_enabled);
        assert_eq!(app.settings.editor_navbar_accent_color, custom_navbar_color);
        assert_eq!(
            app.settings.shortcuts.get(ShortcutAction::ToolPen),
            custom_binding
        );
    }

    #[test]
    fn test_reset_inking_settings_persists_defaults_cleanly_to_dir() {
        let dir = tempfile::tempdir().expect("temp dir");
        let defaults = AppSettings::default();
        let mut app = RustNotesApp::default();

        app.settings.pressure_min = 0.4;
        app.settings.palm_rejection = false;
        app.settings.highlighter_opacity = 0.6;
        app.settings.highlighter_pressure_enabled = true;
        app.settings.theme_mode = ThemeMode::Light;

        app.reset_inking_settings_to_defaults();
        save_settings_to_dir(dir.path(), &app.settings).expect("save reset settings");

        let reloaded = load_settings_from_dir(dir.path());
        assert_eq!(reloaded.pressure_min, defaults.pressure_min);
        assert_eq!(reloaded.pressure_multiplier, defaults.pressure_multiplier);
        assert_eq!(reloaded.palm_rejection, defaults.palm_rejection);
        assert_eq!(reloaded.highlighter_opacity, defaults.highlighter_opacity);
        assert_eq!(
            reloaded.highlighter_pressure_enabled,
            defaults.highlighter_pressure_enabled
        );
        assert_eq!(reloaded.theme_mode, ThemeMode::Light);
    }

    #[test]
    fn test_persist_settings_success_and_failure_preserves_prior_file_and_reports_toast() {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut app = RustNotesApp::default();
        app.settings.theme_mode = ThemeMode::Light;
        assert!(app.persist_settings_to_dir(dir.path()));
        assert!(app.toast_message.is_none());

        let reloaded = load_settings_from_dir(dir.path());
        assert_eq!(reloaded.theme_mode, ThemeMode::Light);

        // Gunakan file biasa sebagai base_dir agar save gagal di semua platform/izin
        let blocker_file = dir.path().join("not_a_directory");
        std::fs::write(&blocker_file, b"occupied").expect("create regular file blocker");
        app.settings.theme_mode = ThemeMode::Dark;
        assert!(!app.persist_settings_to_dir(&blocker_file));

        assert!(app.toast_message.is_some());
        assert_eq!(app.toast_kind, ToastKind::Error);

        // File settings.json lama pada dir yang valid harus tetap utuh
        assert_eq!(
            load_settings_from_dir(dir.path()).theme_mode,
            ThemeMode::Light
        );
    }

    #[test]
    fn test_shortcut_save_and_reset_all_failure_preserve_modal_and_suppress_success_toast() {
        let dir = tempfile::tempdir().expect("temp dir");
        let blocker_file = dir.path().join("not_a_directory");
        std::fs::write(&blocker_file, b"occupied").expect("create regular file blocker");

        let custom_binding = KeyBinding {
            key: "J".to_string(),
            ctrl: true,
            alt: false,
            shift: false,
        };
        let mut app = RustNotesApp {
            show_shortcut_modal: true,
            rebinding_shortcut: Some(ShortcutAction::ToolPen),
            ..Default::default()
        };
        app.settings
            .shortcuts
            .set(ShortcutAction::ToolPen, custom_binding);

        // Kegagalan simpan tidak boleh menutup modal atau menampilkan toast sukses palsu
        assert!(!app.save_shortcut_settings_to_dir(&blocker_file));
        assert!(app.show_shortcut_modal);
        assert!(app.toast_message.is_some());
        assert_eq!(app.toast_kind, ToastKind::Error);

        // Kegagalan reset-all tidak boleh menampilkan toast sukses palsu
        app.toast_message = None;
        assert!(!app.reset_all_shortcuts_to_dir(&blocker_file));
        assert!(app.rebinding_shortcut.is_none());
        assert!(app.toast_message.is_some());
        assert_eq!(app.toast_kind, ToastKind::Error);

        // Penyimpanan ke direktori yang valid harus berhasil, menutup modal, dan memberi toast sukses
        assert!(app.save_shortcut_settings_to_dir(dir.path()));
        assert!(!app.show_shortcut_modal);
        assert!(app.toast_message.is_some());
        assert_eq!(app.toast_kind, ToastKind::Success);
    }

    #[test]
    fn test_shortcut_modal_escape_closes_when_idle_or_cancels_rebind() {
        let esc_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1024.0, 768.0),
            )),
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: Some(egui::Key::Escape),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };

        // 1. Saat sedang merekam pintasan baru, Esc hanya membatalkan capture dan modal tetap terbuka
        let ctx_rebind = egui::Context::default();
        let mut app_rebind = RustNotesApp {
            show_shortcut_modal: true,
            rebinding_shortcut: Some(ShortcutAction::ToolPen),
            ..Default::default()
        };
        let _ = ctx_rebind.run(esc_input.clone(), |ctx| {
            app_rebind.render_shortcut_modal(ctx);
        });
        assert!(app_rebind.rebinding_shortcut.is_none());
        assert!(app_rebind.show_shortcut_modal);

        // 2. Saat tidak sedang rebind, Esc menutup modal pengaturan
        let ctx_idle = egui::Context::default();
        let mut app_idle = RustNotesApp {
            show_shortcut_modal: true,
            rebinding_shortcut: None,
            ..Default::default()
        };
        let _ = ctx_idle.run(esc_input, |ctx| {
            app_idle.render_shortcut_modal(ctx);
        });
        assert!(!app_idle.show_shortcut_modal);
    }

    #[test]
    fn test_appearance_tab_renders_and_persists_navbar_accent_settings() {
        let dir = tempfile::tempdir().expect("temp dir");
        let forest_green = ColorData {
            r: 31,
            g: 74,
            b: 62,
            a: 255,
        };
        let mut app = RustNotesApp {
            show_shortcut_modal: true,
            shortcut_modal_tab: ShortcutModalTab::Appearance,
            ..Default::default()
        };
        app.settings.editor_navbar_accent_enabled = true;
        app.settings.editor_navbar_accent_color = forest_green.clone();

        for (theme_mode, lang) in [
            (ThemeMode::Dark, AppLanguage::Indonesian),
            (ThemeMode::Light, AppLanguage::English),
        ] {
            app.settings.theme_mode = theme_mode;
            app.settings.language = lang;
            let ctx = egui::Context::default();
            let out = ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1024.0, 768.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    app.render_shortcut_modal(ctx);
                },
            );
            assert!(
                !out.shapes.is_empty(),
                "Appearance tab should render cleanly in {theme_mode:?}/{lang:?}"
            );
        }

        assert!(app.persist_settings_to_dir(dir.path()));
        let reloaded = load_settings_from_dir(dir.path());
        assert!(reloaded.editor_navbar_accent_enabled);
        assert_eq!(reloaded.editor_navbar_accent_color, forest_green);

        app.settings.editor_navbar_accent_enabled = false;
        assert!(app.persist_settings_to_dir(dir.path()));
        let reloaded_off = load_settings_from_dir(dir.path());
        assert!(!reloaded_off.editor_navbar_accent_enabled);
        assert_eq!(reloaded_off.editor_navbar_accent_color, forest_green);

        // Warna transparan/translucent (A != 255) dan Additive (a == 0 dengan RGB > 0) tersimpan utuh
        // baik untuk navbar editor maupun aksen terpadu 4 kontrol mengambang.
        for special in [
            Color32::from_rgba_unmultiplied(34, 62, 98, 120),
            Color32::TRANSPARENT,
            Color32::from_rgba_premultiplied(40, 80, 140, 0),
        ] {
            app.settings.editor_navbar_accent_enabled = true;
            app.settings.editor_navbar_accent_color = special.into();
            app.settings.editor_floating_accent_enabled = true;
            app.settings.editor_floating_accent_color = special.into();
            assert!(app.persist_settings_to_dir(dir.path()));
            let reloaded_special = load_settings_from_dir(dir.path());
            assert_eq!(
                reloaded_special.editor_navbar_accent_color.to_color32(),
                special
            );
            assert!(reloaded_special.editor_floating_accent_enabled);
            assert_eq!(
                reloaded_special.editor_floating_accent_color.to_color32(),
                special
            );
        }
    }

    fn find_text_rect_in_shapes(shape: &egui::Shape, needle: &str) -> Option<Rect> {
        match shape {
            egui::Shape::Text(t) if t.galley.text() == needle => Some(t.visual_bounding_rect()),
            egui::Shape::Vec(children) => children
                .iter()
                .find_map(|c| find_text_rect_in_shapes(c, needle)),
            _ => None,
        }
    }

    fn find_largest_rounded_rect_in_shapes(shape: &egui::Shape) -> Option<Rect> {
        match shape {
            egui::Shape::Rect(r) if r.rect.width() >= 450.0 => Some(r.rect),
            egui::Shape::Vec(children) => children
                .iter()
                .filter_map(find_largest_rounded_rect_in_shapes)
                .max_by(|a, b| a.area().total_cmp(&b.area())),
            _ => None,
        }
    }

    #[test]
    fn test_shortcut_keycap_click_starts_rebinding() {
        let ctx = egui::Context::default();
        let mut app = RustNotesApp {
            show_shortcut_modal: true,
            shortcut_modal_tab: ShortcutModalTab::Customize,
            ..Default::default()
        };
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1024.0, 768.0));
        let mut out = Default::default();
        for _ in 0..2 {
            out = ctx.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ctx| {
                    app.render_shortcut_modal(ctx);
                },
            );
        }
        let pen_key = app
            .settings
            .shortcuts
            .get(ShortcutAction::ToolPen)
            .display_string();
        let keycap_pos = out
            .shapes
            .iter()
            .find_map(|c| find_text_rect_in_shapes(&c.shape, &pen_key))
            .expect("ToolPen keycap must render")
            .center();

        for pressed in [true, false] {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events: vec![
                        egui::Event::PointerMoved(keycap_pos),
                        egui::Event::PointerButton {
                            pos: keycap_pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                    ..Default::default()
                },
                |ctx| {
                    app.render_shortcut_modal(ctx);
                },
            );
        }
        assert_eq!(app.rebinding_shortcut, Some(ShortcutAction::ToolPen));
    }

    #[test]
    fn test_canvas_guide_tab_shrinks_without_excess_bottom_padding() {
        let ctx = egui::Context::default();
        let mut app = RustNotesApp {
            show_shortcut_modal: true,
            shortcut_modal_tab: ShortcutModalTab::Appearance,
            ..Default::default()
        };
        app.settings.language = AppLanguage::English;
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1024.0, 768.0));

        // Frame 1-2: render tab Appearance yang lebih tinggi
        let mut appearance_out = Default::default();
        for _ in 0..2 {
            appearance_out = ctx.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ctx| {
                    app.render_shortcut_modal(ctx);
                },
            );
        }
        let appearance_rect = appearance_out
            .shapes
            .iter()
            .filter_map(|c| find_largest_rounded_rect_in_shapes(&c.shape))
            .max_by(|a, b| a.area().total_cmp(&b.area()))
            .expect("Appearance modal rect");

        // Beralih ke Canvas Guide -> modal harus menyusut dan footer rapat
        app.shortcut_modal_tab = ShortcutModalTab::CheatSheet;
        let mut guide_out = Default::default();
        for _ in 0..2 {
            guide_out = ctx.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ctx| {
                    app.render_shortcut_modal(ctx);
                },
            );
        }
        let guide_rect = guide_out
            .shapes
            .iter()
            .filter_map(|c| find_largest_rounded_rect_in_shapes(&c.shape))
            .max_by(|a, b| a.area().total_cmp(&b.area()))
            .expect("Canvas Guide modal rect");
        let close_rect = guide_out
            .shapes
            .iter()
            .find_map(|c| find_text_rect_in_shapes(&c.shape, "Close (Esc)"))
            .expect("Close (Esc) button label in Canvas Guide");

        assert!(
            guide_rect.height() < appearance_rect.height(),
            "Canvas Guide height ({}) should shrink below tall Appearance height ({})",
            guide_rect.height(),
            appearance_rect.height()
        );
        let bottom_gap = guide_rect.bottom() - close_rect.bottom();
        assert!(
            bottom_gap <= 44.0,
            "Canvas Guide bottom gap too large: {bottom_gap} px (modal={guide_rect:?}, close={close_rect:?})"
        );
    }
}
