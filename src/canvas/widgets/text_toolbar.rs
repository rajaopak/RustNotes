use super::{FloatingToolbarStyle, floating_toolbar_bounds, safe_clamp_x};
use crate::app::icons::{self, Icon};
use crate::app::theme::{RADIUS_LG, SPACE_XS, UiPalette};
use crate::canvas::state::CanvasState;
use crate::model::{DrawObject, Page};
use eframe::egui::{self, Color32, Pos2, Rect, Ui, Vec2};

pub fn render_floating_text_toolbar(
    ui: &mut Ui,
    page: &mut Page,
    state: &mut CanvasState,
    target_id: &str,
    screen_top_center: Pos2,
    canvas_rect: Rect,
    all_locked: bool,
) {
    let bounds = floating_toolbar_bounds(ui, canvas_rect);
    let panel_pos = Pos2::new(
        safe_clamp_x(screen_top_center.x, bounds, 200.0),
        (screen_top_center.y - 18.0).max(bounds.top() + 8.0),
    );

    let tb_style = FloatingToolbarStyle::from_ui(ui);
    let pal = if tb_style.is_dark {
        UiPalette::dark()
    } else {
        UiPalette::light()
    };
    let area_id = egui::Id::new(("floating_text_toolbar", target_id));
    egui::Area::new(area_id)
        .fixed_pos(panel_pos)
        .pivot(egui::Align2::CENTER_BOTTOM)
        .show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style())
                .fill(tb_style.bg_color)
                .stroke(tb_style.border_stroke)
                .corner_radius(RADIUS_LG)
                .shadow(tb_style.shadow)
                .inner_margin(egui::Margin::symmetric(8, 4))
                .show(ui, |ui| {
                    let visuals = ui.visuals_mut();
                    visuals.override_text_color = Some(tb_style.primary_text_color);
                    visuals.widgets.inactive.bg_fill = tb_style.inactive_btn_bg;
                    visuals.widgets.hovered.bg_fill = tb_style.hovered_btn_bg;
                    visuals.widgets.active.bg_fill = tb_style.active_btn_bg;
                    visuals.widgets.noninteractive.bg_stroke = tb_style.divider_stroke;

                    let lang = state.language;
                    if all_locked {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;
                            let (ic_r, _) =
                                ui.allocate_exact_size(Vec2::new(14.0, 14.0), egui::Sense::hover());
                            icons::paint_icon(
                                ui.painter(),
                                ic_r.center(),
                                12.0,
                                pal.danger,
                                Icon::Lock,
                            );
                            ui.label(lang.tr("Terkunci", "Locked"));
                        });
                        return;
                    }

                    // Ambil properti objek saat ini
                    let (
                        is_sticky,
                        curr_font_size,
                        curr_family,
                        curr_bold,
                        curr_italic,
                        curr_align,
                        curr_text_color,
                        curr_sticky_color,
                    ) = if let Some(obj) = page.objects.iter().find(|o| o.id() == target_id) {
                        match obj {
                            DrawObject::Text {
                                font_size,
                                font_family,
                                bold,
                                italic,
                                alignment,
                                color,
                                ..
                            } => (
                                false,
                                *font_size,
                                *font_family,
                                *bold,
                                *italic,
                                *alignment,
                                color.to_color32(),
                                state.sticky_bg_color,
                            ),
                            DrawObject::StickyNote {
                                color,
                                text_color,
                                font_size,
                                font_family,
                                bold,
                                italic,
                                alignment,
                                ..
                            } => (
                                true,
                                *font_size,
                                *font_family,
                                *bold,
                                *italic,
                                *alignment,
                                text_color.to_color32(),
                                color.to_color32(),
                            ),
                            _ => return,
                        }
                    } else {
                        return;
                    };

                    let mut mutated = false;
                    let mut push_undo_on_mutate = true;
                    let mut new_font_size = curr_font_size;
                    let mut new_family = curr_family;
                    let mut new_bold = curr_bold;
                    let mut new_italic = curr_italic;
                    let mut new_align = curr_align;
                    let mut new_text_color = curr_text_color;
                    let mut new_sticky_color = curr_sticky_color;

                    let (min_fs, max_fs) = if is_sticky {
                        (
                            crate::geometry::MIN_STICKY_FONT_SIZE,
                            crate::geometry::MAX_STICKY_FONT_SIZE,
                        )
                    } else {
                        (
                            crate::geometry::MIN_TEXT_FONT_SIZE,
                            crate::geometry::MAX_TEXT_FONT_SIZE,
                        )
                    };

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);

                        // 1. Pilihan Font Family
                        ui.menu_button(curr_family.name(), |ui| {
                            for f in crate::model::FontFamilyPreset::ALL {
                                if ui.button(f.name()).clicked() {
                                    new_family = f;
                                    mutated = true;
                                    ui.close_menu();
                                }
                            }
                        });

                        ui.separator();

                        // 2. Ukuran Font Stepper, DragValue Smooth & Presets
                        if icons::icon_button(ui, &pal, Icon::Minus, false, Vec2::splat(24.0), 12.0)
                            .clicked()
                            && curr_font_size > min_fs
                        {
                            new_font_size = (curr_font_size - 2.0).max(min_fs);
                            mutated = true;
                        }
                        let mut drag_fs = curr_font_size;
                        let dv_resp = ui
                            .add(
                                egui::DragValue::new(&mut drag_fs)
                                    .range(min_fs..=max_fs)
                                    .speed(0.35)
                                    .fixed_decimals(0)
                                    .suffix(" pt"),
                            )
                            .on_hover_text(lang.tr(
                                "Seret kiri atau kanan untuk ubah ukuran huruf",
                                "Drag left or right to adjust font size",
                            ));
                        if dv_resp.drag_started() {
                            state.push_undo(&page.id, &page.objects);
                        }
                        if dv_resp.changed() {
                            new_font_size = drag_fs.clamp(min_fs, max_fs);
                            mutated = true;
                            if dv_resp.dragged() {
                                push_undo_on_mutate = false;
                            }
                        }
                        ui.menu_button("v", |ui| {
                            for sz in [
                                10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 28.0, 32.0, 40.0, 48.0,
                                64.0, 96.0, 128.0,
                            ]
                            .into_iter()
                            .filter(|&s| s >= min_fs && s <= max_fs)
                            {
                                if ui.button(format!("{sz:.0} pt")).clicked() {
                                    new_font_size = sz;
                                    mutated = true;
                                    ui.close_menu();
                                }
                            }
                        });
                        if icons::icon_button(ui, &pal, Icon::Plus, false, Vec2::splat(24.0), 12.0)
                            .clicked()
                            && curr_font_size < max_fs
                        {
                            new_font_size = (curr_font_size + 2.0).min(max_fs);
                            mutated = true;
                        }

                        ui.separator();

                        // 3. Gaya Teks: Bold (B) & Italic (I)
                        let b_label = if curr_bold {
                            egui::RichText::new("B").strong().color(pal.text_on_accent)
                        } else {
                            egui::RichText::new("B").strong().color(pal.text_primary)
                        };
                        let b_btn = if curr_bold {
                            ui.add(egui::Button::new(b_label).fill(tb_style.active_btn_bg))
                        } else {
                            ui.button(b_label)
                        };
                        if b_btn.on_hover_text(lang.tr("Tebal", "Bold")).clicked() {
                            new_bold = !curr_bold;
                            mutated = true;
                        }

                        let i_label = if curr_italic {
                            egui::RichText::new("I").italics().color(pal.text_on_accent)
                        } else {
                            egui::RichText::new("I").italics().color(pal.text_primary)
                        };
                        let i_btn = if curr_italic {
                            ui.add(egui::Button::new(i_label).fill(tb_style.active_btn_bg))
                        } else {
                            ui.button(i_label)
                        };
                        if i_btn.on_hover_text(lang.tr("Miring", "Italic")).clicked() {
                            new_italic = !curr_italic;
                            mutated = true;
                        }

                        ui.separator();

                        // 4. Alignment: Left, Center, Right
                        let aligns = [
                            (
                                crate::model::TextAlign::Left,
                                Icon::AlignLeft,
                                lang.tr("Rata kiri", "Align left"),
                            ),
                            (
                                crate::model::TextAlign::Center,
                                Icon::AlignCenter,
                                lang.tr("Rata tengah", "Align center"),
                            ),
                            (
                                crate::model::TextAlign::Right,
                                Icon::AlignRight,
                                lang.tr("Rata kanan", "Align right"),
                            ),
                        ];
                        for (al, icon, tip) in aligns {
                            let is_curr = curr_align == al;
                            if icons::icon_button(ui, &pal, icon, is_curr, Vec2::splat(24.0), 13.0)
                                .on_hover_text(tip)
                                .clicked()
                            {
                                new_align = al;
                                mutated = true;
                            }
                        }

                        ui.separator();

                        // 5. Palet Warna Teks
                        ui.menu_button(lang.tr("Warna", "Color"), |ui| {
                            let text_colors = [
                                (Color32::from_rgb(25, 27, 32), lang.tr("Hitam", "Black")),
                                (Color32::from_rgb(100, 105, 115), lang.tr("Abu-abu", "Gray")),
                                (
                                    Color32::from_rgb(15, 82, 186),
                                    lang.tr("Biru Navy", "Navy Blue"),
                                ),
                                (
                                    Color32::from_rgb(2, 132, 199),
                                    lang.tr("Biru Muda", "Sky Blue"),
                                ),
                                (Color32::from_rgb(22, 128, 61), lang.tr("Hijau", "Green")),
                                (Color32::from_rgb(220, 38, 38), lang.tr("Merah", "Red")),
                                (Color32::from_rgb(217, 119, 6), lang.tr("Oranye", "Orange")),
                                (Color32::from_rgb(126, 34, 206), lang.tr("Ungu", "Purple")),
                            ];
                            for (c, label) in text_colors {
                                ui.horizontal(|ui| {
                                    let (rect, resp) = ui.allocate_exact_size(
                                        Vec2::splat(16.0),
                                        egui::Sense::click(),
                                    );
                                    ui.painter().rect_filled(rect, 3.0, c);
                                    if resp.clicked() || ui.button(label).clicked() {
                                        new_text_color = c;
                                        mutated = true;
                                        ui.close_menu();
                                    }
                                });
                            }
                        });

                        // 6. Warna Kertas Tempel (Bila StickyNote)
                        if is_sticky {
                            ui.separator();
                            ui.menu_button(lang.tr("Kertas", "Note"), |ui| {
                                let sticky_colors = [
                                    (
                                        Color32::from_rgb(254, 243, 189),
                                        lang.tr("Kuning Klasik", "Classic Yellow"),
                                    ),
                                    (
                                        Color32::from_rgb(252, 231, 243),
                                        lang.tr("Pink Pastel", "Pastel Pink"),
                                    ),
                                    (
                                        Color32::from_rgb(220, 252, 231),
                                        lang.tr("Hijau Mint", "Mint Green"),
                                    ),
                                    (
                                        Color32::from_rgb(224, 242, 254),
                                        lang.tr("Biru Langit", "Sky Blue"),
                                    ),
                                    (
                                        Color32::from_rgb(243, 232, 255),
                                        lang.tr("Ungu Lavender", "Lavender"),
                                    ),
                                    (
                                        Color32::from_rgb(254, 215, 170),
                                        lang.tr("Oranye Peach", "Peach Orange"),
                                    ),
                                ];
                                for (c, label) in sticky_colors {
                                    ui.horizontal(|ui| {
                                        let (rect, resp) = ui.allocate_exact_size(
                                            Vec2::splat(16.0),
                                            egui::Sense::click(),
                                        );
                                        ui.painter().rect_filled(rect, 3.0, c);
                                        if resp.clicked() || ui.button(label).clicked() {
                                            new_sticky_color = c;
                                            mutated = true;
                                            ui.close_menu();
                                        }
                                    });
                                }
                            });
                        }

                        // 7. Tombol Sunting (Aktifkan inline editor bila belum aktif)
                        if state.editing_text_id.as_deref() != Some(target_id) {
                            ui.separator();
                            if icons::icon_text_button(
                                ui,
                                &pal,
                                Icon::Edit,
                                lang.tr("Sunting", "Edit"),
                                false,
                                78.0,
                            )
                            .on_hover_text(
                                lang.tr("Buka penyunting teks langsung", "Open inline text editor"),
                            )
                            .clicked()
                            {
                                state.editing_text_id = Some(target_id.to_string());
                                state.focus_text_edit = true;
                            }
                        }
                    });

                    if mutated {
                        if push_undo_on_mutate {
                            state.push_undo(&page.id, &page.objects);
                        }
                        state.text_font_size = new_font_size;
                        state.text_font_family = new_family;
                        state.text_bold = new_bold;
                        state.text_italic = new_italic;
                        state.text_alignment = new_align;
                        state.text_color = new_text_color;
                        if is_sticky {
                            state.sticky_bg_color = new_sticky_color;
                        }

                        for obj in &mut page.objects {
                            if obj.id() == target_id {
                                match obj {
                                    DrawObject::Text {
                                        font_size,
                                        font_family,
                                        bold,
                                        italic,
                                        alignment,
                                        color,
                                        ..
                                    } => {
                                        *font_size = new_font_size;
                                        *font_family = new_family;
                                        *bold = new_bold;
                                        *italic = new_italic;
                                        *alignment = new_align;
                                        *color = new_text_color.into();
                                    }
                                    DrawObject::StickyNote {
                                        color,
                                        text_color,
                                        font_size,
                                        font_family,
                                        bold,
                                        italic,
                                        alignment,
                                        ..
                                    } => {
                                        *font_size = new_font_size;
                                        *font_family = new_family;
                                        *bold = new_bold;
                                        *italic = new_italic;
                                        *alignment = new_align;
                                        *text_color = new_text_color.into();
                                        *color = new_sticky_color.into();
                                    }
                                    _ => {}
                                }
                            }
                        }
                        state.rebuild_spatial_grid(&page.id, &page.objects);
                        ui.ctx().request_repaint();
                    }
                });
        });
}
