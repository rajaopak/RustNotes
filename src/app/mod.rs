pub mod cover;
pub mod document_ops;
pub mod editor_navbar;
pub mod editor_sidebar;
pub mod editor_view;
pub mod floating_tool_bar;
pub mod icons;
pub mod library_layout;
pub mod library_modals;
pub mod library_view;
pub mod modals;
pub mod shortcuts;
pub mod state;
pub mod theme;
pub mod types;

pub use cover::*;
pub use icons::*;
pub use shortcuts::*;
pub use state::*;
pub use theme::*;
pub use types::*;

use crate::storage::LoadStatus;
use eframe::egui::{self, Align, Layout, Margin, RichText, Stroke, Vec2};
use std::time::Instant;

impl eframe::App for RustNotesApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Nonaktifkan zoom UI bawaan egui (Ctrl +/-) agar navbar & toolbar tidak berubah ukuran/rusak;
        // shortcut Ctrl +/- diarahkan ke zoom kertas/kanvas di editor_view.
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        if (ctx.zoom_factor() - 1.0).abs() > 1e-4 {
            ctx.set_zoom_factor(1.0);
        }

        // Fase 8.5 & G4.4 & Task 1: Sinkronkan status Palm Rejection, AutoShape & Pressure Sensitivity ke CanvasState
        self.canvas_state.palm_rejection_enabled = self.settings.palm_rejection;
        self.canvas_state.auto_shape_enabled = self.settings.auto_shape_enabled;
        self.canvas_state.pressure_sensitivity_enabled = self.settings.pressure_sensitivity_enabled;
        self.canvas_state.pressure_min = self.settings.pressure_min;
        self.canvas_state.pressure_multiplier = self.settings.pressure_multiplier;
        self.canvas_state.highlighter_opacity = self.settings.highlighter_opacity;
        self.canvas_state.highlighter_pressure_enabled = self.settings.highlighter_pressure_enabled;
        self.canvas_state.laser_color = self.settings.laser_color.to_color32();
        self.canvas_state.laser_color_mode = self.settings.laser_color_mode;
        if self.canvas_state.shortcuts != self.settings.shortcuts {
            self.canvas_state.shortcuts = self.settings.shortcuts.clone();
        }
        self.canvas_state.language = self.settings.language;

        // Apply RustNotes theme styling only when mode or OS theme changes
        let resolved_is_dark =
            resolve_theme_mode(ctx, self.settings.theme_mode) == crate::model::ThemeMode::Dark;
        if self.last_applied_theme != Some((self.settings.theme_mode, resolved_is_dark)) {
            setup_rustnotes_theme(ctx, self.settings.theme_mode);
            self.last_applied_theme = Some((self.settings.theme_mode, resolved_is_dark));
        }

        // Handle window close event to ensure any debounced dirty changes are flushed immediately
        if ctx.input(|i| i.viewport().close_requested()) {
            self.flush_all_dirty();
        }

        // Fase 6: Debounced per-notebook save (1.5 detik setelah modifikasi terakhir)
        if !self.dirty_notebooks.is_empty() && !self.is_read_only {
            let debounce = std::time::Duration::from_millis(1500);
            let now = Instant::now();
            let ready_to_save: Vec<String> = self
                .dirty_notebooks
                .iter()
                .filter(|id| {
                    self.last_modified
                        .get(*id)
                        .map(|t| *t <= now && now.duration_since(*t) >= debounce)
                        .unwrap_or(true)
                })
                .cloned()
                .collect();

            let mut any_saved = false;
            for nb_id in &ready_to_save {
                let nb_title = self
                    .library
                    .notebooks
                    .iter()
                    .find(|n| &n.id == nb_id)
                    .map(|n| n.title.clone());
                if let Some(title) = nb_title {
                    match self.save_notebook_entry_to_dir_with_thumb(nb_id, false) {
                        Ok(()) => {
                            self.dirty_notebooks.remove(nb_id);
                            self.last_modified.remove(nb_id);
                            any_saved = true;
                        }
                        Err(e) => {
                            eprintln!("[Storage] Debounced save failed for {nb_id}: {e}");
                            let msg = self
                                .settings
                                .language
                                .tr(
                                    &format!("Gagal menyimpan '{title}', akan dicoba ulang"),
                                    &format!("Failed to save '{title}', retrying"),
                                )
                                .to_string();
                            self.set_toast_error(msg);
                            // Backoff retry by 5 seconds
                            self.last_modified
                                .insert(nb_id.clone(), now + std::time::Duration::from_secs(5));
                        }
                    }
                } else {
                    self.dirty_notebooks.remove(nb_id);
                    self.last_modified.remove(nb_id);
                }
            }

            // Juga perbarui index jika ada yang berubah
            if any_saved {
                let storage_dir = self.storage_dir.clone();
                self.sync_library_index_to_dir(&storage_dir);
            }

            // Minta repaint tepat saat deadline debounce notebook paling awal tercapai
            if !self.dirty_notebooks.is_empty() {
                let next_wait = self
                    .dirty_notebooks
                    .iter()
                    .filter_map(|id| self.last_modified.get(id))
                    .map(|&t| {
                        if t > now {
                            t.duration_since(now) + debounce
                        } else {
                            debounce.saturating_sub(now.duration_since(t))
                        }
                    })
                    .min()
                    .unwrap_or(debounce)
                    .max(std::time::Duration::from_millis(50));
                ctx.request_repaint_after(next_wait);
            }
        }

        // Render toast / banner if active (auto-dismiss action/info/warning toasts cleanly)
        if let Some(remaining) = self.check_toast_expiry(Instant::now()) {
            ctx.request_repaint_after(remaining);
        }
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        let mut dismiss_toast = false;
        if let Some(msg) = &self.toast_message {
            let effective_kind = if self.is_read_only
                || matches!(self.load_status, LoadStatus::CorruptedQuarantined { .. })
                || matches!(self.toast_kind, ToastKind::Error)
            {
                ToastKind::Error
            } else {
                self.toast_kind
            };
            let (icon, accent_color) = match effective_kind {
                ToastKind::Success => (Icon::CheckCircle, palette.success),
                ToastKind::Warning => (Icon::Warning, palette.warning),
                ToastKind::Error => (Icon::XCircle, palette.danger),
                ToastKind::Info => (Icon::Info, palette.accent_text),
            };
            let banner_frame = egui::Frame::new()
                .fill(palette.bg_elevated)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::symmetric(SPACE_LG as i8, SPACE_XS as i8));
            egui::TopBottomPanel::bottom("status_banner")
                .frame(banner_frame)
                .exact_height(ROW_DEFAULT)
                .show(ctx, |ui| {
                    ui.horizontal_centered(|ui| {
                        let (icon_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                        paint_icon(ui.painter(), icon_rect.center(), 15.0, accent_color, icon);
                        ui.add_space(SPACE_XS);
                        let clean_msg = msg.trim_start_matches([
                            '✅', '⚠', '❌', '💾', '📋', '✂', '📄', '🗑', '🔒', '🔓', '🧲', '📁',
                            '⭐', '🔍', '\u{fe0f}', ' ',
                        ]);
                        ui.label(
                            RichText::new(clean_msg)
                                .color(palette.text_primary)
                                .size(TYPE_SECONDARY),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon_button(
                                ui,
                                &palette,
                                Icon::Close,
                                false,
                                Vec2::splat(24.0),
                                12.0,
                            )
                            .clicked()
                            {
                                dismiss_toast = true;
                            }
                        });
                    });
                });
        }
        if dismiss_toast {
            self.clear_toast();
        }

        self.canvas_state.active_notebook_id = self.active_notebook_id.clone();

        // Fase 3: Handle Drag & Drop Files
        let dropped_files = ctx.input(|i| i.raw.dropped_files.clone());
        for file in dropped_files {
            if let Some(path) = &file.path {
                let ext = path
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                if ext == "pdf" {
                    if let Some(id) = &self.active_notebook_id
                        && let Some(idx) = self.library.notebooks.iter().position(|n| &n.id == id)
                    {
                        self.import_pdf_pages_to_active(idx, path);
                    } else {
                        self.import_pdf_as_notebook(path);
                    }
                } else if ["png", "jpg", "jpeg", "webp"].contains(&ext.as_str())
                    && let Some(id) = &self.active_notebook_id
                    && let Some(idx) = self.library.notebooks.iter().position(|n| &n.id == id)
                    && let Ok(bytes) = std::fs::read(path)
                {
                    self.insert_image_to_page(idx, self.current_page_index, &bytes, &ext, None);
                    let msg = self
                        .settings
                        .language
                        .tr(
                            "Gambar disisipkan melalui Drag & Drop",
                            "Image inserted via Drag & Drop",
                        )
                        .to_string();
                    self.set_toast_success(msg);
                }
            }
        }

        if self.active_notebook_id.is_some() {
            self.render_editor_view(ctx);
        } else {
            self.render_library_view(ctx);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.flush_all_dirty();
    }
}
