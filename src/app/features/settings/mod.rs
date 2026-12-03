mod appearance_tab;
mod guide_tab;
mod inking_tab;
mod persistence;
mod shortcuts_tab;
#[cfg(test)]
mod tests;
use crate::app::state::RustNotesApp;
use crate::app::types::ShortcutModalTab;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{self, SPACE_SM, SPACE_XS, UiPalette};
use eframe::egui::{self};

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
                    self.render_shortcuts_customize_tab(ui, ctx, palette, lang);
                }
                ShortcutModalTab::CheatSheet => {
                    self.render_canvas_guide_tab(ui, ctx, palette, lang);
                }
                ShortcutModalTab::Inking => {
                    self.render_inking_settings_tab(ui, ctx, palette, lang);
                }
                ShortcutModalTab::Appearance => {
                    self.render_appearance_settings_tab(ui, ctx, palette, lang);
                }
            }
        });
    }
}
