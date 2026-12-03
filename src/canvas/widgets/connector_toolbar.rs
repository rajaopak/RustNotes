use super::{FloatingToolbarStyle, floating_toolbar_bounds, format_stroke_px, safe_clamp_x};
use crate::app::icons::{self, Icon};
use crate::app::theme::{self, RADIUS_LG, TYPE_META, UiPalette};
use crate::canvas::state::CanvasState;
use crate::model::{ConnectorRoute, DrawObject, MarkerKind, Page, Point2D};
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Ui, Vec2};

/// Merender Floating Toolbar untuk Connector Terpilih (Task 7.6)
pub fn render_floating_connector_toolbar(
    ui: &mut Ui,
    page: &mut Page,
    state: &mut CanvasState,
    conn_id: &str,
    poly: &[Point2D],
    canvas_rect: Rect,
    page_to_screen: impl Fn(Pos2) -> Pos2,
) {
    if poly.is_empty() {
        return;
    }
    let bounds = floating_toolbar_bounds(ui, canvas_rect);
    let s_mid = page_to_screen(poly[poly.len() / 2].to_pos2());
    let panel_pos = Pos2::new(
        safe_clamp_x(s_mid.x, bounds, 250.0),
        (s_mid.y - 28.0).max(bounds.top() + 8.0),
    );

    let tb_style = FloatingToolbarStyle::from_ui(ui);
    let pal = if tb_style.is_dark {
        UiPalette::dark()
    } else {
        UiPalette::light()
    };
    let area_id = egui::Id::new("floating_connector_toolbar");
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

                        // 1. Jenis Rute Jalur
                        ui.menu_button(lang.tr("Rute", "Route"), |ui| {
                            if icons::icon_text_button(
                                ui,
                                &pal,
                                Icon::RouteStraight,
                                lang.tr("Garis Lurus", "Straight"),
                                false,
                                156.0,
                            )
                            .clicked()
                            {
                                state.push_undo(&page.id, &page.objects);
                                for obj in &mut page.objects {
                                    if obj.id() == conn_id
                                        && let DrawObject::Connector {
                                            route,
                                            control_points,
                                            ..
                                        } = obj
                                    {
                                        *route = ConnectorRoute::Straight;
                                        control_points.clear();
                                    }
                                }
                                ui.close_menu();
                            }
                            if icons::icon_text_button(
                                ui,
                                &pal,
                                Icon::RouteOrthogonal,
                                lang.tr("Siku (Orthogonal)", "Orthogonal"),
                                false,
                                156.0,
                            )
                            .clicked()
                            {
                                state.push_undo(&page.id, &page.objects);
                                for obj in &mut page.objects {
                                    if obj.id() == conn_id
                                        && let DrawObject::Connector {
                                            route,
                                            control_points,
                                            ..
                                        } = obj
                                    {
                                        *route = ConnectorRoute::Orthogonal;
                                        control_points.clear();
                                    }
                                }
                                ui.close_menu();
                            }
                            if icons::icon_text_button(
                                ui,
                                &pal,
                                Icon::RouteCurved,
                                lang.tr("Lengkung (Curved)", "Curved"),
                                false,
                                156.0,
                            )
                            .clicked()
                            {
                                state.push_undo(&page.id, &page.objects);
                                for obj in &mut page.objects {
                                    if obj.id() == conn_id
                                        && let DrawObject::Connector {
                                            route,
                                            control_points,
                                            ..
                                        } = obj
                                    {
                                        *route = ConnectorRoute::Curved;
                                        control_points.clear();
                                    }
                                }
                                ui.close_menu();
                            }
                        });

                        ui.separator();

                        // 2. Marker Ujung Panah
                        ui.menu_button(lang.tr("Ujung", "Ends"), |ui| {
                            if icons::icon_text_button(
                                ui,
                                &pal,
                                Icon::ShapeLine,
                                lang.tr("Tanpa Panah", "No Arrows"),
                                false,
                                164.0,
                            )
                            .clicked()
                            {
                                state.push_undo(&page.id, &page.objects);
                                for obj in &mut page.objects {
                                    if obj.id() == conn_id
                                        && let DrawObject::Connector { style, .. } = obj
                                    {
                                        style.start_marker = MarkerKind::None;
                                        style.end_marker = MarkerKind::None;
                                    }
                                }
                                ui.close_menu();
                            }
                            if icons::icon_text_button(
                                ui,
                                &pal,
                                Icon::ArrowEnd,
                                lang.tr("Panah di Akhir", "End Arrow"),
                                false,
                                164.0,
                            )
                            .clicked()
                            {
                                state.push_undo(&page.id, &page.objects);
                                for obj in &mut page.objects {
                                    if obj.id() == conn_id
                                        && let DrawObject::Connector { style, .. } = obj
                                    {
                                        style.start_marker = MarkerKind::None;
                                        style.end_marker = MarkerKind::Arrow;
                                    }
                                }
                                ui.close_menu();
                            }
                            if icons::icon_text_button(
                                ui,
                                &pal,
                                Icon::ArrowBoth,
                                lang.tr("Panah Kedua Ujung", "Both Ends Arrows"),
                                false,
                                164.0,
                            )
                            .clicked()
                            {
                                state.push_undo(&page.id, &page.objects);
                                for obj in &mut page.objects {
                                    if obj.id() == conn_id
                                        && let DrawObject::Connector { style, .. } = obj
                                    {
                                        style.start_marker = MarkerKind::Arrow;
                                        style.end_marker = MarkerKind::Arrow;
                                    }
                                }
                                ui.close_menu();
                            }
                        });

                        ui.separator();

                        // 3. Warna Garis
                        let cur_col: Option<Color32> = page.objects.iter().find_map(|o| {
                            if o.id() == conn_id
                                && let DrawObject::Connector { style, .. } = o
                            {
                                Some(style.stroke_color.to_color32())
                            } else {
                                None
                            }
                        });

                        for &col in &[
                            Color32::from_rgb(33, 37, 41),
                            Color32::from_rgb(0, 114, 206),
                            Color32::from_rgb(220, 53, 69),
                            Color32::from_rgb(40, 167, 69),
                            Color32::from_rgb(253, 126, 20),
                            Color32::from_rgb(111, 66, 193),
                        ] {
                            let is_selected = cur_col == Some(col);
                            let (c_rect, resp) =
                                ui.allocate_exact_size(Vec2::splat(18.0), egui::Sense::click());
                            ui.painter().circle_filled(c_rect.center(), 7.0, col);
                            if tb_style.is_dark && col == Color32::from_rgb(33, 37, 41) {
                                ui.painter().circle_stroke(
                                    c_rect.center(),
                                    7.0,
                                    Stroke::new(1.0_f32, pal.border_strong),
                                );
                            }
                            if is_selected {
                                ui.painter().circle_stroke(
                                    c_rect.center(),
                                    9.0,
                                    Stroke::new(1.5_f32, tb_style.active_btn_bg),
                                );
                            } else if resp.hovered() {
                                ui.painter().circle_stroke(
                                    c_rect.center(),
                                    8.5,
                                    Stroke::new(1.2_f32, tb_style.secondary_text_color),
                                );
                            }
                            if resp.clicked() {
                                state.push_undo(&page.id, &page.objects);
                                for obj in &mut page.objects {
                                    if obj.id() == conn_id
                                        && let DrawObject::Connector { style, .. } = obj
                                    {
                                        style.stroke_color = col.into();
                                    }
                                }
                            }
                        }

                        ui.separator();

                        // 4. Ketebalan Garis
                        let cur_w = page
                            .objects
                            .iter()
                            .find_map(|o| {
                                if o.id() == conn_id
                                    && let DrawObject::Connector { style, .. } = o
                                {
                                    Some(style.stroke_width)
                                } else {
                                    None
                                }
                            })
                            .unwrap_or(2.5);

                        for &w in &[1.5_f32, 2.5_f32, 4.0_f32, 6.0_f32] {
                            let is_active = (cur_w - w).abs() < 0.2;
                            let label = format_stroke_px(w);
                            if ui
                                .selectable_label(is_active, theme::ui_mono(label, TYPE_META))
                                .clicked()
                            {
                                state.push_undo(&page.id, &page.objects);
                                for obj in &mut page.objects {
                                    if obj.id() == conn_id
                                        && let DrawObject::Connector { style, .. } = obj
                                    {
                                        style.stroke_width = w;
                                    }
                                }
                            }
                        }

                        ui.separator();

                        // 5. Kunci / Buka Kunci
                        let is_locked = page.objects.iter().any(|o| {
                            o.id() == conn_id
                                && matches!(o, DrawObject::Connector { locked: true, .. })
                        });
                        if icons::icon_text_button(
                            ui,
                            &pal,
                            if is_locked { Icon::Unlock } else { Icon::Lock },
                            if is_locked {
                                lang.tr("Buka", "Unlock")
                            } else {
                                lang.tr("Kunci", "Lock")
                            },
                            is_locked,
                            72.0,
                        )
                        .on_hover_text(lang.tr(
                            "Kunci atau buka kunci konektor",
                            "Lock or unlock connector",
                        ))
                        .clicked()
                        {
                            state.push_undo(&page.id, &page.objects);
                            for obj in &mut page.objects {
                                if obj.id() == conn_id
                                    && let DrawObject::Connector { locked, .. } = obj
                                {
                                    *locked = !is_locked;
                                }
                            }
                        }

                        // Reset Jalur Otomatis bila memiliki titik kontrol manual
                        let has_cps = page.objects.iter().any(|o| {
                            o.id() == conn_id
                                && matches!(o, DrawObject::Connector { control_points, .. } if !control_points.is_empty())
                        });
                        if has_cps {
                            ui.separator();
                            if icons::icon_text_button(
                                ui,
                                &pal,
                                Icon::RefreshCw,
                                lang.tr("Rute Otomatis", "Auto Route"),
                                false,
                                108.0,
                            )
                            .on_hover_text(lang.tr(
                                "Hapus titik kontrol manual dan kembalikan ke rute otomatis",
                                "Clear manual control points and restore automatic routing",
                            ))
                            .clicked()
                            {
                                state.push_undo(&page.id, &page.objects);
                                for obj in &mut page.objects {
                                    if obj.id() == conn_id
                                        && let DrawObject::Connector { control_points, .. } = obj
                                    {
                                        control_points.clear();
                                    }
                                }
                            }
                        }
                    });
                });
        });
}
