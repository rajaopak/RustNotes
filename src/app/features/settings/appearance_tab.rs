use crate::app::state::RustNotesApp;
use crate::app::types::NAVBAR_ACCENT_PRESETS;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{
    self, RADIUS_LG, RADIUS_MD, RADIUS_SM, ROW_COMPACT, SPACE_MD, SPACE_SM, SPACE_XS, TYPE_META,
    TYPE_SECONDARY, UiPalette,
};
use crate::model::{AppLanguage, ThemeMode, default_editor_navbar_accent_color};
use eframe::egui::{
    self, Align, Color32, Layout, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2,
};

impl RustNotesApp {
    pub(super) fn render_appearance_settings_tab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        palette: UiPalette,
        lang: AppLanguage,
    ) {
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
