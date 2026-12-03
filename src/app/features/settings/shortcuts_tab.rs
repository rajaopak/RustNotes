use crate::app::state::RustNotesApp;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{
    self, RADIUS_SM, SPACE_SM, SPACE_XS, TYPE_META, TYPE_SECONDARY, UiPalette,
};
use crate::model::{AppLanguage, ShortcutAction};
use crate::storage::app_storage_dir;
use eframe::egui::{self, Align, Layout, RichText, Sense, Stroke, Vec2};

impl RustNotesApp {
    pub(super) fn render_shortcuts_customize_tab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        palette: UiPalette,
        lang: AppLanguage,
    ) {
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
            let (ic_r, _) = ui.allocate_exact_size(Vec2::new(20.0, 20.0), Sense::hover());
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
                && icons::icon_button(ui, &palette, Icon::Close, false, Vec2::splat(26.0), 12.0)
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

        egui::ScrollArea::vertical()
            .max_height(320.0)
            .show(ui, |ui| {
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
                            theme::ui_medium(ctx, "Reset", TYPE_META).color(palette.text_secondary),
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
                            let has_conflict = binding_counts.get(&disp).copied().unwrap_or(0) > 1;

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
                                    self.rebinding_shortcut =
                                        if is_rebinding { None } else { Some(act) };
                                }

                                if has_conflict && !is_rebinding {
                                    let (warn_r, warn_resp) =
                                        ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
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
                                    self.settings.shortcuts.set(act, act.default_binding());
                                    self.persist_settings();
                                }
                            } else {
                                ui.label(
                                    RichText::new("-").size(TYPE_META).color(palette.text_muted),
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
                if theme::primary_action_button(ui, &palette, lang.tr("Simpan", "Save"), 96.0)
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
}
