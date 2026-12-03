use crate::app::state::RustNotesApp;
use crate::app::types::COVER_PALETTE;
use crate::app::ui::icons::{Icon, paint_icon};
use crate::app::ui::theme::{
    RADIUS_MD, RADIUS_SM, ROW_COMPACT, SPACE_LG, SPACE_MD, SPACE_SM, SPACE_XS, TYPE_SECONDARY,
    UiPalette, modal_frame, primary_action_button, secondary_action_button, ui_medium,
};
use eframe::egui::{self, Align, Layout, Pos2, Sense, Stroke, StrokeKind, Vec2};

impl RustNotesApp {
    pub(super) fn render_new_folder_modal(&mut self, ctx: &egui::Context, palette: &UiPalette) {
        if !self.show_new_folder_modal {
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_new_folder_modal = false;
            return;
        }
        let lang = self.settings.language;
        egui::Window::new(lang.tr("Folder Baru", "New Folder"))
            .frame(modal_frame(palette))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.set_width(360.0);
                ui.label(
                    ui_medium(
                        ui.ctx(),
                        lang.tr("Nama folder", "Folder name"),
                        TYPE_SECONDARY,
                    )
                    .color(palette.text_primary),
                );
                ui.add_space(SPACE_XS);
                ui.text_edit_singleline(&mut self.new_folder_name);
                ui.add_space(SPACE_MD);
                ui.label(
                    ui_medium(
                        ui.ctx(),
                        lang.tr("Warna folder", "Folder color"),
                        TYPE_SECONDARY,
                    )
                    .color(palette.text_primary),
                );
                ui.add_space(SPACE_XS);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(SPACE_SM);
                    for c in COVER_PALETTE {
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                        let stroke = if self.new_folder_color == c {
                            Stroke::new(2.0_f32, palette.accent)
                        } else {
                            Stroke::new(1.0_f32, palette.border_strong)
                        };
                        ui.painter_at(rect)
                            .rect(rect, RADIUS_SM, c, stroke, StrokeKind::Outside);
                        if resp.clicked() {
                            self.new_folder_color = c;
                        }
                    }
                });
                ui.add_space(SPACE_LG);
                ui.separator();
                ui.add_space(SPACE_SM);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if primary_action_button(ui, palette, lang.tr("Buat", "Create"), 88.0)
                            .clicked()
                        {
                            let name = if self.new_folder_name.trim().is_empty() {
                                lang.tr("Folder Baru", "New Folder").to_string()
                            } else {
                                self.new_folder_name.trim().to_string()
                            };
                            let mut f =
                                crate::model::Folder::new(&name, self.current_folder_id.clone());
                            f.color = self.new_folder_color.into();
                            self.library.folders.push(f);
                            self.persist_library();
                            self.show_new_folder_modal = false;
                            self.new_folder_name.clear();
                        }
                        if secondary_action_button(ui, palette, lang.tr("Batal", "Cancel"), 80.0)
                            .clicked()
                        {
                            self.show_new_folder_modal = false;
                        }
                    });
                });
            });
    }

    pub(super) fn render_rename_folder_modal(&mut self, ctx: &egui::Context, palette: &UiPalette) {
        let Some(fid) = self.renaming_folder_id.clone() else {
            return;
        };
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.renaming_folder_id = None;
            return;
        }
        let lang = self.settings.language;
        egui::Window::new(lang.tr("Ubah Nama & Warna Folder", "Rename & Color Folder"))
            .frame(modal_frame(palette))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_width(360.0);
                ui.label(
                    ui_medium(
                        ui.ctx(),
                        lang.tr("Nama folder", "Folder name"),
                        TYPE_SECONDARY,
                    )
                    .color(palette.text_primary),
                );
                ui.add_space(SPACE_XS);
                ui.text_edit_singleline(&mut self.rename_folder_name);
                ui.add_space(SPACE_MD);
                ui.label(
                    ui_medium(
                        ui.ctx(),
                        lang.tr("Warna folder", "Folder color"),
                        TYPE_SECONDARY,
                    )
                    .color(palette.text_primary),
                );
                ui.add_space(SPACE_XS);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(SPACE_SM);
                    for c in COVER_PALETTE {
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                        let stroke = if self.rename_folder_color == c {
                            Stroke::new(2.0_f32, palette.accent)
                        } else {
                            Stroke::new(1.0_f32, palette.border_strong)
                        };
                        ui.painter_at(rect)
                            .rect(rect, RADIUS_SM, c, stroke, StrokeKind::Outside);
                        if resp.clicked() {
                            self.rename_folder_color = c;
                        }
                    }
                });
                ui.add_space(SPACE_LG);
                ui.separator();
                ui.add_space(SPACE_SM);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if primary_action_button(ui, palette, lang.tr("Simpan", "Save"), 88.0)
                            .clicked()
                        {
                            let trimmed = self.rename_folder_name.trim();
                            if !trimmed.is_empty()
                                && let Some(folder) =
                                    self.library.folders.iter_mut().find(|f| f.id == fid)
                            {
                                folder.name = trimmed.to_string();
                                folder.color = self.rename_folder_color.into();
                                self.persist_library();
                            }
                            self.renaming_folder_id = None;
                        }
                        if secondary_action_button(ui, palette, lang.tr("Batal", "Cancel"), 80.0)
                            .clicked()
                        {
                            self.renaming_folder_id = None;
                        }
                    });
                });
            });
    }
}

pub(super) fn folder_picker_row(
    ui: &mut egui::Ui,
    palette: &UiPalette,
    width: f32,
    label: &str,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, ROW_COMPACT), Sense::click());
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter()
                .rect_filled(rect, RADIUS_MD, palette.bg_card_hover);
        }
        paint_icon(
            ui.painter(),
            Pos2::new(rect.left() + SPACE_MD + 4.0, rect.center().y),
            15.0,
            if resp.hovered() {
                palette.accent_text
            } else {
                palette.text_secondary
            },
            Icon::Folder,
        );
        ui.painter().text(
            Pos2::new(rect.left() + SPACE_MD + 22.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(TYPE_SECONDARY),
            palette.text_primary,
        );
    }
    resp.clicked()
}
