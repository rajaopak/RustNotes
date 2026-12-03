use crate::app::state::RustNotesApp;
use crate::storage::{app_storage_dir, save_settings_to_dir};

impl RustNotesApp {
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
