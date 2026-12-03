use crate::app::state::RustNotesApp;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{self, SPACE_MD, SPACE_SM, TYPE_META, TYPE_SECONDARY, UiPalette};
use eframe::egui::{self, Align, Layout, RichText, Vec2};

impl RustNotesApp {
    pub(crate) fn render_about_modal(&mut self, ctx: &egui::Context) {
        if self.show_about_modal {
            let lang = self.settings.language;
            let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
            egui::Window::new(lang.tr("Tentang RustNotes", "About RustNotes"))
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .frame(theme::modal_frame(&palette))
                .show(ctx, |ui| {
                    ui.set_width(392.0);
                    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                        self.show_about_modal = false;
                    }
                    ui.vertical_centered(|ui| {
                        ui.add_space(SPACE_SM);
                        let (badge_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(40.0), egui::Sense::hover());
                        ui.painter().rect_filled(
                            badge_rect,
                            10.0,
                            palette.accent_soft_bg,
                        );
                        icons::paint_icon(
                            ui.painter(),
                            badge_rect.center(),
                            22.0,
                            palette.accent_text,
                            Icon::BrandNotebook,
                        );
                        ui.add_space(SPACE_SM);
                        ui.label(
                            theme::ui_medium(ctx, "RustNotes", 20.0).color(palette.text_primary),
                        );
                        ui.label(
                            theme::ui_mono(
                                format!(
                                    "{} {}",
                                    lang.tr("Versi", "Version"),
                                    env!("CARGO_PKG_VERSION")
                                ),
                                TYPE_META,
                            )
                            .color(palette.text_muted),
                        );
                        ui.add_space(SPACE_SM);
                        ui.label(
                            RichText::new(lang.tr(
                                "Aplikasi buku catatan digital dan anotasi PDF native desktop berbasis Rust.",
                                "Native Rust desktop digital notebook and PDF annotation workspace.",
                            ))
                            .size(TYPE_SECONDARY)
                            .color(palette.text_secondary),
                        );
                    });
                    ui.add_space(SPACE_MD);
                    ui.separator();
                    ui.add_space(SPACE_SM);

                    egui::Grid::new("about_grid")
                        .spacing([16.0, 8.0])
                        .show(ui, |ui| {
                            ui.label(
                                theme::ui_medium(
                                    ctx,
                                    lang.tr("Format Berkas:", "File Format:"),
                                    TYPE_META,
                                )
                                .color(palette.text_secondary),
                            );
                            ui.label(
                                theme::ui_mono(".rnote (Zip + JSON + Assets)", TYPE_META)
                                    .color(palette.text_primary),
                            );
                            ui.end_row();

                            ui.label(
                                theme::ui_medium(
                                    ctx,
                                    lang.tr("Mesin Gambar:", "Inking Engine:"),
                                    TYPE_META,
                                )
                                .color(palette.text_secondary),
                            );
                            ui.label(
                                RichText::new("Bézier Ribbon Mesh + Spatial Grid Index")
                                    .size(TYPE_META)
                                    .color(palette.text_primary),
                            );
                            ui.end_row();

                            ui.label(
                                theme::ui_medium(
                                    ctx,
                                    lang.tr("Penyimpanan:", "Storage:"),
                                    TYPE_META,
                                )
                                .color(palette.text_secondary),
                            );
                            ui.label(
                                theme::ui_mono("%LOCALAPPDATA%\\RustNotes", TYPE_META)
                                    .color(palette.text_primary),
                            );
                            ui.end_row();

                            ui.label(
                                theme::ui_medium(ctx, "Platform:", TYPE_META)
                                    .color(palette.text_secondary),
                            );
                            ui.label(
                                RichText::new("Windows 10 / 11 (x86_64 Native)")
                                    .size(TYPE_META)
                                    .color(palette.text_primary),
                            );
                            ui.end_row();

                            ui.label(
                                theme::ui_medium(
                                    ctx,
                                    lang.tr("Lisensi:", "License:"),
                                    TYPE_META,
                                )
                                .color(palette.text_secondary),
                            );
                            ui.label(
                                RichText::new("MIT + PDFium BSD-3")
                                    .size(TYPE_META)
                                    .color(palette.text_primary),
                            );
                            ui.end_row();
                        });

                    ui.add_space(SPACE_MD);
                    ui.separator();
                    ui.add_space(SPACE_SM);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if theme::primary_action_button(
                            ui,
                            &palette,
                            lang.tr("Tutup", "Close"),
                            84.0,
                        )
                        .clicked()
                        {
                            self.show_about_modal = false;
                        }
                    });
                });
        }
    }
}
