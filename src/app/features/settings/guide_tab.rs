use crate::app::state::RustNotesApp;
use crate::app::ui::theme::{self, SPACE_XS, TYPE_META, TYPE_SECONDARY, UiPalette};
use crate::model::AppLanguage;
use eframe::egui::{self, Align, Layout, RichText};

impl RustNotesApp {
    pub(super) fn render_canvas_guide_tab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        palette: UiPalette,
        lang: AppLanguage,
    ) {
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

        egui::ScrollArea::vertical()
            .max_height(340.0)
            .show(ui, |ui| {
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
                            theme::ui_medium(ctx, lang.tr("Fungsi", "Function"), TYPE_META)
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
}
