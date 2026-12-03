use super::{FloatingToolbarStyle, floating_toolbar_bounds, format_stroke_px, safe_clamp_x};
use crate::app::icons::{self, Icon};
use crate::app::theme::{self, RADIUS_LG, TYPE_META, UiPalette};
use crate::canvas::state::CanvasState;
use crate::geometry::change_shape_kind;
use crate::model::{DrawObject, Page, ShapeKind};
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Ui, Vec2};

/// Merender Floating Toolbar untuk Bentuk (Shapes) yang dipilih
#[allow(clippy::too_many_arguments)]
pub fn render_floating_shape_toolbar(
    ui: &mut Ui,
    page: &mut Page,
    state: &mut CanvasState,
    s_nw: Pos2,
    s_ne: Pos2,
    s_se: Pos2,
    s_rot: Pos2,
    canvas_rect: Rect,
    all_locked: bool,
) {
    let bounds = floating_toolbar_bounds(ui, canvas_rect);
    let min_screen_y = s_nw.y.min(s_ne.y).min(s_rot.y);
    let center_screen_x = (s_nw.x + s_se.x) * 0.5;
    let panel_pos = Pos2::new(
        safe_clamp_x(center_screen_x, bounds, 250.0),
        (min_screen_y - 24.0).max(bounds.top() + 8.0),
    );

    let tb_style = FloatingToolbarStyle::from_ui(ui);
    let pal = if tb_style.is_dark {
        UiPalette::dark()
    } else {
        UiPalette::light()
    };
    let area_id = egui::Id::new("floating_shape_toolbar");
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
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);

                        // 1. Pilihan Bentuk (Shape Kind)
                        ui.menu_button(lang.tr("Bentuk", "Shape"), |ui| {
                            let choices = [
                                (
                                    ShapeKind::Rectangle,
                                    true,
                                    Icon::ShapeRoundedRect,
                                    lang.tr("Persegi Bulat", "Rounded Rect"),
                                ),
                                (
                                    ShapeKind::Rectangle,
                                    false,
                                    Icon::ShapeRect,
                                    lang.tr("Persegi Panjang", "Rectangle"),
                                ),
                                (
                                    ShapeKind::Ellipse,
                                    false,
                                    Icon::ShapeEllipse,
                                    lang.tr("Elips", "Ellipse"),
                                ),
                                (
                                    ShapeKind::Diamond,
                                    false,
                                    Icon::ShapeDiamond,
                                    lang.tr("Belah Ketupat", "Diamond"),
                                ),
                                (
                                    ShapeKind::Triangle,
                                    false,
                                    Icon::ShapeTriangle,
                                    lang.tr("Segitiga", "Triangle"),
                                ),
                                (
                                    ShapeKind::Parallelogram,
                                    false,
                                    Icon::ShapeParallelogram,
                                    lang.tr("Jajar Genjang", "Parallelogram"),
                                ),
                                (
                                    ShapeKind::Line,
                                    false,
                                    Icon::ShapeLine,
                                    lang.tr("Garis", "Line"),
                                ),
                            ];
                            for (kind, rounded, icon, label) in choices {
                                if icons::icon_text_button(ui, &pal, icon, label, false, 156.0)
                                    .clicked()
                                {
                                    state.push_undo(&page.id, &page.objects);
                                    for obj in &mut page.objects {
                                        if state.selected_ids.contains(&obj.id().to_string()) {
                                            let cr = if rounded {
                                                if let DrawObject::Shape { width, height, .. } = obj
                                                {
                                                    ((*width).min(*height) * 0.12).clamp(4.0, 14.0)
                                                } else {
                                                    8.0
                                                }
                                            } else {
                                                0.0
                                            };
                                            change_shape_kind(obj, kind, cr);
                                        }
                                    }
                                    state.invalidate_mesh_for_selection();
                                    state.spatial_grid.rebuild(&page.objects);
                                    ui.close_menu();
                                }
                            }
                        });

                        // Tombol Cepat "Rounded Rectangle"
                        if icons::icon_text_button(
                            ui,
                            &pal,
                            Icon::ShapeRoundedRect,
                            lang.tr("Bulat", "Rounded"),
                            false,
                            72.0,
                        )
                        .on_hover_text(
                            lang.tr("Ubah sudut menjadi membulat", "Switch to rounded rectangle"),
                        )
                        .clicked()
                        {
                            state.push_undo(&page.id, &page.objects);
                            for obj in &mut page.objects {
                                if state.selected_ids.contains(&obj.id().to_string())
                                    && let DrawObject::Shape { width, height, .. } = obj
                                {
                                    let cr = ((*width).min(*height) * 0.12).clamp(4.0, 14.0);
                                    change_shape_kind(obj, ShapeKind::Rectangle, cr);
                                }
                            }
                            state.invalidate_mesh_for_selection();
                            state.spatial_grid.rebuild(&page.objects);
                        }

                        ui.separator();

                        // 2. Warna Garis
                        for &col in &[
                            Color32::from_rgb(33, 37, 41),
                            Color32::from_rgb(0, 114, 206),
                            Color32::from_rgb(220, 53, 69),
                            Color32::from_rgb(40, 167, 69),
                            Color32::from_rgb(253, 126, 20),
                            Color32::from_rgb(111, 66, 193),
                        ] {
                            let (c_rect, resp) =
                                ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::click());
                            ui.painter().circle_filled(c_rect.center(), 7.0, col);
                            if resp.hovered() {
                                ui.painter().circle_stroke(
                                    c_rect.center(),
                                    8.0,
                                    Stroke::new(1.5_f32, pal.border_accent),
                                );
                            }
                            if resp.clicked() {
                                state.push_undo(&page.id, &page.objects);
                                for obj in &mut page.objects {
                                    if state.selected_ids.contains(&obj.id().to_string())
                                        && let DrawObject::Shape { color, .. } = obj
                                    {
                                        *color = col.into();
                                    }
                                }
                                state.invalidate_mesh_for_selection();
                            }
                        }

                        ui.separator();

                        // 3. Ketebalan Garis
                        for &w in &[1.5_f32, 2.5_f32, 4.0_f32, 6.0_f32] {
                            let label = format_stroke_px(w);
                            if ui
                                .selectable_label(false, theme::ui_mono(label, TYPE_META))
                                .clicked()
                            {
                                state.push_undo(&page.id, &page.objects);
                                for obj in &mut page.objects {
                                    if state.selected_ids.contains(&obj.id().to_string())
                                        && let DrawObject::Shape { stroke_width, .. } = obj
                                    {
                                        *stroke_width = w;
                                    }
                                }
                                state.invalidate_mesh_for_selection();
                            }
                        }

                        ui.separator();

                        // 4. Warna Isi
                        if icons::icon_text_button(
                            ui,
                            &pal,
                            Icon::FillSlash,
                            lang.tr("Isi", "Fill"),
                            false,
                            56.0,
                        )
                        .on_hover_text(lang.tr("Tanpa isi (transparan)", "No fill (transparent)"))
                        .clicked()
                        {
                            state.push_undo(&page.id, &page.objects);
                            for obj in &mut page.objects {
                                if state.selected_ids.contains(&obj.id().to_string())
                                    && let DrawObject::Shape { fill, .. } = obj
                                {
                                    *fill = None;
                                }
                            }
                            state.invalidate_mesh_for_selection();
                        }

                        for &(f_col, tooltip) in &[
                            (
                                Color32::from_rgba_unmultiplied(0, 114, 206, 45),
                                lang.tr("Biru Lembut", "Soft Blue"),
                            ),
                            (
                                Color32::from_rgba_unmultiplied(255, 220, 50, 55),
                                lang.tr("Kuning Lembut", "Soft Yellow"),
                            ),
                            (
                                Color32::from_rgba_unmultiplied(40, 167, 69, 45),
                                lang.tr("Hijau Lembut", "Soft Green"),
                            ),
                            (
                                Color32::from_rgba_unmultiplied(220, 53, 69, 45),
                                lang.tr("Merah Lembut", "Soft Red"),
                            ),
                            (
                                Color32::from_rgba_unmultiplied(240, 243, 246, 220),
                                lang.tr("Putih Kartu", "Card White"),
                            ),
                        ] {
                            let (f_rect, resp) =
                                ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::click());
                            ui.painter().rect_filled(f_rect, 2.0, f_col);
                            ui.painter().rect_stroke(
                                f_rect,
                                2.0,
                                Stroke::new(1.0_f32, pal.border_strong),
                                egui::StrokeKind::Outside,
                            );
                            let resp = resp.on_hover_text(tooltip);
                            if resp.hovered() {
                                ui.painter().rect_stroke(
                                    f_rect,
                                    2.0,
                                    Stroke::new(1.5_f32, pal.border_accent),
                                    egui::StrokeKind::Outside,
                                );
                            }
                            if resp.clicked() {
                                state.push_undo(&page.id, &page.objects);
                                for obj in &mut page.objects {
                                    if state.selected_ids.contains(&obj.id().to_string())
                                        && let DrawObject::Shape { fill, .. } = obj
                                    {
                                        *fill = Some(f_col.into());
                                    }
                                }
                                state.invalidate_mesh_for_selection();
                            }
                        }

                        ui.separator();

                        // Tombol Tambah/Edit Teks di dalam Bentuk
                        if icons::icon_text_button(
                            ui,
                            &pal,
                            Icon::Edit,
                            lang.tr("Teks", "Text"),
                            false,
                            68.0,
                        )
                        .on_hover_text(lang.tr(
                            "Tulis atau sunting teks di dalam bentuk",
                            "Write or edit text inside shape",
                        ))
                        .clicked()
                            && let Some(id) = state.selected_ids.first().cloned()
                            && let Some(obj) = page.objects.iter_mut().find(|o| o.id() == id)
                            && !obj.is_locked()
                        {
                            if let DrawObject::Shape { label, color, .. } = obj
                                && label.is_none()
                            {
                                *label = Some(Box::new(crate::model::ShapeLabel {
                                    text: String::new(),
                                    font_size: 16.0,
                                    color: color.clone(),
                                    alignment: crate::model::TextAlign::Center,
                                    vertical_alignment: crate::model::VerticalAlign::Middle,
                                }));
                            }
                            state.push_undo(&page.id, &page.objects);
                            state.editing_text_id = Some(id);
                            state.focus_text_edit = true;
                        }

                        ui.separator();

                        // 5. Kunci / Buka Kunci (Lock / Unlock)
                        if icons::icon_text_button(
                            ui,
                            &pal,
                            if all_locked { Icon::Unlock } else { Icon::Lock },
                            if all_locked {
                                lang.tr("Buka", "Unlock")
                            } else {
                                lang.tr("Kunci", "Lock")
                            },
                            all_locked,
                            72.0,
                        )
                        .on_hover_text(
                            lang.tr("Kunci atau buka kunci bentuk", "Lock or unlock shape"),
                        )
                        .clicked()
                        {
                            state.push_undo(&page.id, &page.objects);
                            let new_state = !all_locked;
                            for obj in &mut page.objects {
                                if state.selected_ids.contains(&obj.id().to_string())
                                    && let DrawObject::Shape { locked, .. } = obj
                                {
                                    *locked = new_state;
                                }
                            }
                        }
                    });
                });
        });
}
