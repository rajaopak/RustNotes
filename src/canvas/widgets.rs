use crate::app::icons::{self, Icon};
use crate::app::theme::{self, RADIUS_LG, RADIUS_MD, SPACE_SM, SPACE_XS, TYPE_META, UiPalette};
use crate::canvas::state::CanvasState;
use crate::geometry::{
    calculate_auto_fit_font_size, calculate_shape_text_bounds, change_shape_kind,
};
use crate::model::{ConnectorRoute, DrawObject, MarkerKind, Page, Point2D, ShapeKind};
use eframe::egui::{self, Color32, Key, Pos2, Rect, Stroke, Ui, Vec2};

/// Memformat ketebalan garis (mis. `1.5 px`, `2.5 px`, `4 px`, `6 px`) tanpa kehilangan presisi desimal.
pub(crate) fn format_stroke_px(width: f32) -> String {
    if (width - width.round()).abs() < 0.05 {
        format!("{:.0} px", width)
    } else {
        format!("{width:.1} px")
    }
}

/// Menjepit koordinat X secara aman ke dalam `[bounds.left() + margin, bounds.right() - margin]`
/// tanpa pernah panic apabila `bounds.width() < margin * 2.0`.
pub(crate) fn safe_clamp_x(x: f32, bounds: Rect, margin: f32) -> f32 {
    let min_x = bounds.left() + margin;
    let max_x = bounds.right() - margin;
    if min_x <= max_x {
        x.clamp(min_x, max_x)
    } else {
        bounds.center().x
    }
}

/// Mengembalikan batas viewport layar terlihat untuk penempatan floating toolbar (`egui::Area`),
/// jatuh kembali ke `canvas_rect` bila viewport tidak positif.
fn floating_toolbar_bounds(ui: &Ui, canvas_rect: Rect) -> Rect {
    let viewport = ui.clip_rect().intersect(ui.ctx().screen_rect());
    if viewport.is_positive() {
        viewport
    } else {
        canvas_rect
    }
}

/// Tema visual dinamis untuk bilah alat mengambang (Floating Toolbars: Connector, Shape, Text).
/// Menyesuaikan warna latar belakang, teks, border, dan tombol dengan `UiPalette` aktif (Dark / Light).
#[derive(Clone, Copy, Debug)]
pub struct FloatingToolbarStyle {
    pub bg_color: Color32,
    pub border_color: Color32,
    pub border_stroke: Stroke,
    pub primary_text_color: Color32,
    pub secondary_text_color: Color32,
    pub inactive_btn_bg: Color32,
    pub hovered_btn_bg: Color32,
    pub active_btn_bg: Color32,
    pub divider_color: Color32,
    pub divider_stroke: Stroke,
    pub shadow: egui::epaint::Shadow,
    pub is_dark: bool,
}

impl FloatingToolbarStyle {
    pub fn from_ui(ui: &egui::Ui) -> Self {
        let pal = UiPalette::from_visuals(ui.visuals());
        Self {
            bg_color: pal.bg_elevated,
            border_color: pal.border_subtle,
            border_stroke: Stroke::NONE,
            primary_text_color: pal.text_primary,
            secondary_text_color: pal.text_secondary,
            inactive_btn_bg: pal.btn_neutral_bg,
            hovered_btn_bg: pal.btn_neutral_hover,
            active_btn_bg: pal.accent,
            divider_color: pal.border_subtle,
            divider_stroke: Stroke::new(1.0_f32, pal.border_subtle),
            shadow: pal.floating_shadow(),
            is_dark: pal.is_dark,
        }
    }
}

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

#[allow(clippy::too_many_arguments)]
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

/// Merender Inline Text Editor langsung di atas kanvas halaman (Text, StickyNote, Shape Label)
pub fn render_inline_text_editor(
    ui: &mut Ui,
    painter: &egui::Painter,
    page: &mut Page,
    state: &mut CanvasState,
    page_to_screen: impl Fn(Pos2) -> Pos2,
) {
    if let Some(edit_id) = state.editing_text_id.clone() {
        let mut close_editor = ui.input(|i| i.key_pressed(Key::Escape));
        if let Some(obj) = page.objects.iter_mut().find(|o| o.id() == edit_id) {
            match obj {
                DrawObject::Text {
                    x,
                    y,
                    text,
                    font_size,
                    color,
                    font_family,
                    bold,
                    italic,
                    alignment,
                    ..
                } => {
                    let screen_tl = page_to_screen(Pos2::new(*x, *y));
                    let lines_cnt = text.lines().count().max(1) as f32;
                    let max_chars = text
                        .lines()
                        .map(|l| l.chars().count())
                        .max()
                        .unwrap_or(12)
                        .max(12) as f32;
                    let scaled_font = (*font_size * state.zoom).clamp(6.0, 200.0);
                    let (egui_family, _needs_faux_bold) = ui.fonts(|fonts| {
                        let registered = fonts.families();
                        font_family.resolve_egui_font_family(*bold, |fam| registered.contains(fam))
                    });
                    let (approx_w, _) = crate::geometry::text_approx_size(text, *font_size);
                    let box_w = if text.is_empty() {
                        (scaled_font * 8.0).max(160.0)
                    } else {
                        (approx_w * state.zoom + 16.0)
                            .max((max_chars * scaled_font * 0.62 + 24.0).max(120.0))
                    };
                    let box_h =
                        ((lines_cnt + 0.6) * scaled_font * 1.35 + 8.0).max(scaled_font * 1.6);
                    let edit_rect = Rect::from_min_size(screen_tl, Vec2::new(box_w, box_h));

                    let te_id = egui::Id::new(("canvas_inline_text", &edit_id));
                    let text_c = color.to_color32();
                    let halign = alignment.to_egui_align();
                    let is_italic = *italic;
                    let font_id = egui::FontId::new(
                        crate::model::quantize_canvas_font_size(scaled_font),
                        egui_family,
                    );
                    let mut layouter = |ui: &egui::Ui, buf: &str, wrap_width: f32| {
                        let mut job = egui::text::LayoutJob {
                            halign,
                            ..Default::default()
                        };
                        job.wrap.max_width = wrap_width;
                        job.append(
                            buf,
                            0.0,
                            egui::TextFormat {
                                font_id: font_id.clone(),
                                color: text_c,
                                italics: is_italic,
                                ..Default::default()
                            },
                        );
                        ui.fonts(|f| f.layout_job(job))
                    };
                    let te = egui::TextEdit::multiline(text)
                        .id(te_id)
                        .horizontal_align(halign)
                        .layouter(&mut layouter)
                        .frame(false)
                        .desired_width(box_w);
                    let prev_bg = ui.visuals().extreme_bg_color;
                    ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT;
                    let te_resp = ui.put(edit_rect, te);
                    ui.visuals_mut().extreme_bg_color = prev_bg;
                    if state.focus_text_edit {
                        te_resp.request_focus();
                        state.focus_text_edit = false;
                    } else if te_resp.lost_focus() {
                        close_editor = true;
                    }
                }
                DrawObject::StickyNote {
                    x,
                    y,
                    width,
                    height,
                    text,
                    text_color,
                    font_size,
                    font_family,
                    bold,
                    italic,
                    alignment,
                    ..
                } => {
                    let p1 = page_to_screen(Pos2::new(*x, *y)) + Vec2::new(8.0, 8.0);
                    let p2 =
                        page_to_screen(Pos2::new(*x + *width, *y + *height)) - Vec2::new(8.0, 8.0);
                    let edit_rect = Rect::from_two_pos(p1, p2);
                    let scaled_font = crate::model::quantize_canvas_font_size(
                        (*font_size * state.zoom).clamp(6.0, 100.0),
                    );
                    let (egui_family, _needs_faux_bold) = ui.fonts(|fonts| {
                        let registered = fonts.families();
                        font_family.resolve_egui_font_family(*bold, |fam| registered.contains(fam))
                    });

                    painter.rect_stroke(
                        edit_rect.expand(6.0),
                        4.0,
                        Stroke::new(2.0_f32, Color32::from_rgb(0, 114, 206)),
                        egui::StrokeKind::Outside,
                    );

                    let te_id = egui::Id::new(("canvas_inline_sticky", &edit_id));
                    let text_c = text_color.to_color32();
                    let halign = alignment.to_egui_align();
                    let is_italic = *italic;
                    let font_id = egui::FontId::new(
                        crate::model::quantize_canvas_font_size(scaled_font),
                        egui_family,
                    );
                    let mut layouter = |ui: &egui::Ui, buf: &str, wrap_width: f32| {
                        let mut job = egui::text::LayoutJob {
                            halign,
                            ..Default::default()
                        };
                        job.wrap.max_width = wrap_width;
                        job.append(
                            buf,
                            0.0,
                            egui::TextFormat {
                                font_id: font_id.clone(),
                                color: text_c,
                                italics: is_italic,
                                ..Default::default()
                            },
                        );
                        ui.fonts(|f| f.layout_job(job))
                    };
                    let te = egui::TextEdit::multiline(text)
                        .id(te_id)
                        .horizontal_align(halign)
                        .layouter(&mut layouter)
                        .hint_text(
                            state
                                .language
                                .tr("Tulis catatan tempel...", "Write sticky note..."),
                        )
                        .frame(false)
                        .desired_width(edit_rect.width());
                    let te_resp = ui.put(edit_rect, te);
                    if state.focus_text_edit {
                        te_resp.request_focus();
                        state.focus_text_edit = false;
                    } else if te_resp.lost_focus() {
                        close_editor = true;
                    }
                }
                DrawObject::Shape {
                    shape_type,
                    x,
                    y,
                    width,
                    height,
                    stroke_width,
                    corner_radius,
                    label,
                    locked,
                    ..
                } => {
                    if *locked {
                        close_editor = true;
                    } else {
                        if label.is_none() {
                            *label = Some(Box::new(crate::model::ShapeLabel {
                                text: String::new(),
                                font_size: 16.0,
                                color: crate::model::ColorData {
                                    r: 35,
                                    g: 35,
                                    b: 35,
                                    a: 255,
                                },
                                alignment: crate::model::TextAlign::Center,
                                vertical_alignment: crate::model::VerticalAlign::Middle,
                            }));
                        }
                        if let Some(lbl) = label.as_mut() {
                            let (safe_w, safe_h) = calculate_shape_text_bounds(
                                *shape_type,
                                *width,
                                *height,
                                *corner_radius,
                                *stroke_width,
                            );
                            let auto_font = calculate_auto_fit_font_size(
                                lbl.font_size,
                                &lbl.text,
                                safe_w,
                                safe_h,
                                8.0,
                            );
                            let scaled_font = (auto_font * state.zoom).clamp(10.0, 72.0);

                            let center_page = Pos2::new(*x + *width / 2.0, *y + *height / 2.0);
                            let center_screen = page_to_screen(center_page);
                            let screen_w = (safe_w * state.zoom).max(60.0);
                            let screen_h = (safe_h * state.zoom).max(28.0);
                            let edit_rect = Rect::from_center_size(
                                center_screen,
                                Vec2::new(screen_w, screen_h),
                            );

                            painter.rect_stroke(
                                edit_rect.expand(3.0),
                                4.0,
                                Stroke::new(
                                    1.2_f32,
                                    Color32::from_rgba_unmultiplied(0, 114, 206, 150),
                                ),
                                egui::StrokeKind::Outside,
                            );

                            let te_id = egui::Id::new(("canvas_inline_shape_text", &edit_id));
                            let te = egui::TextEdit::multiline(&mut lbl.text)
                                .id(te_id)
                                .font(egui::FontId::proportional(
                                    crate::model::quantize_canvas_font_size(scaled_font),
                                ))
                                .text_color(lbl.color.to_color32())
                                .hint_text(state.language.tr("Teks label...", "Label text..."))
                                .frame(false)
                                .desired_width(screen_w);
                            let prev_bg = ui.visuals().extreme_bg_color;
                            ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT;
                            let te_resp = ui.put(edit_rect, te);
                            ui.visuals_mut().extreme_bg_color = prev_bg;
                            if state.focus_text_edit {
                                te_resp.request_focus();
                                state.focus_text_edit = false;
                            } else if te_resp.lost_focus() {
                                close_editor = true;
                            }
                        }
                    }
                }
                _ => {
                    close_editor = true;
                }
            }
        }
        if close_editor {
            state.editing_text_id = None;
            page.objects
                .retain(|o| !matches!(o, DrawObject::Text { text, .. } if text.trim().is_empty()));
            for obj in &mut page.objects {
                if let DrawObject::Shape { label, .. } = obj
                    && let Some(lbl) = label
                    && lbl.text.trim().is_empty()
                {
                    *label = None;
                }
            }
            state.clean_redundant_top_undo(&page.id, &page.objects);
            state.rebuild_spatial_grid(&page.id, &page.objects);
        }
    }
}

/// Dialog modal untuk membuat dan mengedit rumus matematika LaTeX (Task 10)
pub fn render_equation_modal_dialog(ctx: &egui::Context, state: &mut CanvasState, page: &mut Page) {
    if !state.show_equation_dialog {
        return;
    }

    let pal = UiPalette::from_visuals(&ctx.style().visuals);
    let lang = state.language;
    let mut open = true;
    let title = if state.editing_equation_id.is_some() {
        lang.tr(
            "Edit LaTeX (Rumus, Tabel, Grafik, Geometri)",
            "Edit LaTeX (Formula, Table, Graph, Geometry)",
        )
    } else {
        lang.tr(
            "Sisipkan LaTeX (Rumus, Tabel, Grafik, Geometri)",
            "Insert LaTeX (Formula, Table, Graph, Geometry)",
        )
    };

    let mut insert_action = false;
    let mut close_action = false;

    let clean_buffer = state.equation_latex_buffer.trim();
    let is_empty = clean_buffer.is_empty();
    let parse_result = if is_empty {
        Ok(Vec::new())
    } else {
        crate::geometry::math::parse_latex_math(clean_buffer)
    };

    let is_valid = !is_empty && parse_result.is_ok();

    let screen_rect = ctx.screen_rect();
    let max_w = (screen_rect.width() * 0.95).max(460.0);
    let max_h = (screen_rect.height() * 0.92).max(400.0);

    egui::Window::new(title)
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(screen_rect.center())
        .default_size(Vec2::new(660.0, 620.0))
        .min_width(440.0)
        .min_height(380.0)
        .max_width(max_w)
        .max_height(max_h)
        .constrain_to(screen_rect)
        .frame(theme::modal_frame(&pal))
        .show(ctx, |ui| {
            // Pinned bottom footer agar tombol tindakan ("Sisipkan ke Halaman" / "Batal") tetap terlihat
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.add_space(SPACE_XS);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = SPACE_SM;
                    ui.add_enabled_ui(is_valid, |ui| {
                        let btn_text = if state.editing_equation_id.is_some() {
                            lang.tr("Perbarui Persamaan", "Update Equation")
                        } else {
                            lang.tr("Sisipkan ke Halaman", "Insert onto Page")
                        };
                        if theme::primary_action_button(ui, &pal, btn_text, 152.0).clicked() {
                            insert_action = true;
                        }
                    });
                    if theme::secondary_action_button(ui, &pal, lang.tr("Batal", "Cancel"), 88.0)
                        .clicked()
                    {
                        close_action = true;
                    }
                });
                ui.add_space(SPACE_XS);
                ui.separator();

                ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(SPACE_SM, SPACE_SM);

                            ui.horizontal(|ui| {
                                ui.label(lang.tr("Ukuran Font:", "Font Size:"));
                                ui.add(
                                    egui::Slider::new(&mut state.equation_font_size, 12.0..=64.0)
                                        .suffix(" pt"),
                                );
                            });

                            ui.label(
                                egui::RichText::new(lang.tr(
                                    "Simbol & Rumus Cepat:",
                                    "Quick Symbols & Formulas:",
                                ))
                                .size(TYPE_META)
                                .strong(),
                            );
                            ui.horizontal_wrapped(|ui| {
                                let snippets = [
                                    (r"\frac{a}{b}", r"\frac{a}{b}"),
                                    (r"\sqrt{x}", r"\sqrt{x}"),
                                    (r"x^{2}", r"^{2}"),
                                    (r"x_{i}", r"_{i}"),
                                    (r"\sum", r"\sum_{i=1}^{n}"),
                                    (r"\int", r"\int_{a}^{b}"),
                                    (r"\alpha", r"\alpha"),
                                    (r"\beta", r"\beta"),
                                    (r"\pi", r"\pi"),
                                    (r"\theta", r"\theta"),
                                    (r"\pm", r"\pm"),
                                    (r"\times", r"\times"),
                                    (r"\leq", r"\leq"),
                                    (r"\geq", r"\geq"),
                                    (r"\neq", r"\neq"),
                                    (r"\approx", r"\approx"),
                                    (r"\infty", r"\infty"),
                                    (r"\to", r"\to"),
                                ];
                                for (lbl, snip) in snippets {
                                    if ui.button(lbl).clicked() {
                                        state.equation_latex_buffer.push_str(snip);
                                    }
                                }
                            });

                            ui.label(
                                egui::RichText::new(lang.tr(
                                    "Templat Tabel, Grafik & Geometri:",
                                    "Table, Graph & Geometry Templates:",
                                ))
                                .size(TYPE_META)
                                .strong(),
                            );
                            ui.horizontal_wrapped(|ui| {
                                let templates: [(&str, &str); 8] = [
                                    (
                                        lang.tr("Grafik Fungsi", "Function Plot"),
                                        "\\begin{axis}[title={$f(x) = x^2$}, xlabel={$x$}, ylabel={$y$}, xmin=-3, xmax=3, grid=major, axis lines=middle]\n\\addplot[blue, domain=-3:3]{x^2};\n\\addplot[red, dashed, domain=-3:3]{2*x + 1};\n\\legend{$x^2$, $2x+1$}\n\\end{axis}",
                                    ),
                                    (
                                        lang.tr("Grafik Data", "Data Chart"),
                                        "\\begin{axis}[title={Data Pengamatan}, xlabel={Waktu}, ylabel={Nilai}, grid=major, ybar]\n\\addplot[teal] coordinates {(1, 3) (2, 7) (3, 5) (4, 9)};\n\\end{axis}",
                                    ),
                                    (
                                        lang.tr("Grafik 3D", "3D Surface"),
                                        "\\begin{tikzpicture}\n  \\begin{axis}[domain=-1:1, y domain=-1:1, xlabel={$x$}, ylabel={$y$}, zlabel={$z$}]\n    \\addplot3[surf] {x*y*exp(x+2*y-9*x^2-9*y^2)};\n  \\end{axis}\n\\end{tikzpicture}",
                                    ),
                                    (
                                        lang.tr("Geometri Segitiga", "Triangle Geometry"),
                                        "\\begin{tikzpicture}\n\\filldraw[fill=blue!20, draw=blue, thick] (0,0) node[below left]{$A$} -- (4,0) node[below right]{$B$} -- (1.5,2.5) node[above]{$C$} -- cycle;\n\\draw[red, dashed] (1.5,2.5) -- (1.5,0) node[below]{$H$};\n\\end{tikzpicture}",
                                    ),
                                    (
                                        lang.tr("Geometri Lingkaran", "Circle Geometry"),
                                        "\\begin{tikzpicture}\n\\draw[blue, thick] (0,0) circle (2);\n\\draw[red, ->, thick] (0,0) node[below left]{$O$} -- (1.41,1.41) node[midway, above left]{$r$};\n\\draw[green] (0.6,0) arc (0:45:0.6);\n\\end{tikzpicture}",
                                    ),
                                    (
                                        lang.tr("Graf Node-Edge", "Node-Edge Graph"),
                                        "\\begin{tikzpicture}\n\\node[circle, draw=blue, fill=blue!15] (A) at (0,0) {A};\n\\node[circle, draw=blue, fill=blue!15] (B) at (3,1.2) {B};\n\\node[circle, draw=blue, fill=blue!15] (C) at (3,-1.2) {C};\n\\draw[->, thick] (A) -- node[above]{2} (B);\n\\draw[->, thick] (A) -- node[below]{5} (C);\n\\draw[->, dashed, red] (B) -- node[right]{3} (C);\n\\end{tikzpicture}",
                                    ),
                                    (
                                        lang.tr("Tabel", "Table"),
                                        "\\begin{tabular}{|l|c|r|}\n\\hline\n\\textbf{Fungsi} & \\textbf{Turunan} & \\textbf{Nilai} \\\\\n\\hline\n$x^2$ & $2x$ & 4 \\\\\n$\\sin(x)$ & $\\cos(x)$ & 1 \\\\\n\\hline\n\\end{tabular}",
                                    ),
                                    (
                                        lang.tr("Matriks", "Matrix"),
                                        "A = \\begin{pmatrix}\n1 & 2 \\\\\n3 & 4\n\\end{pmatrix}",
                                    ),
                                ];
                                for (lbl, tpl) in templates {
                                    if ui.button(lbl).clicked() {
                                        state.equation_latex_buffer = tpl.to_string();
                                    }
                                }
                            });

                            ui.separator();

                            ui.label(lang.tr("Kode LaTeX:", "LaTeX Code:"));
                            let text_edit = egui::TextEdit::multiline(&mut state.equation_latex_buffer)
                                .desired_rows(6)
                                .desired_width(f32::INFINITY)
                                .font(egui::TextStyle::Monospace)
                                .hint_text(lang.tr(
                                    r"Contoh rumus, \begin{tabular}, \begin{axis}, atau \begin{tikzpicture}",
                                    r"Formula, \begin{tabular}, \begin{axis}, or \begin{tikzpicture}",
                                ));
                            ui.add(text_edit);

                            ui.separator();

                            ui.label(
                                egui::RichText::new(lang.tr("Pratinjau Visual:", "Visual Preview:"))
                                    .size(TYPE_META)
                                    .strong(),
                            );

                            match &parse_result {
                                Ok(nodes) if !is_empty => {
                                    let preview_font_size = state.equation_font_size;
                                    let layout = crate::geometry::math::MathLayout::compute(
                                        nodes,
                                        preview_font_size,
                                    );

                                    egui::Frame::group(ui.style())
                                        .fill(pal.bg_input)
                                        .stroke(Stroke::new(1.0_f32, pal.border_subtle))
                                        .corner_radius(RADIUS_MD)
                                        .inner_margin(SPACE_SM)
                                        .show(ui, |ui| {
                                            egui::ScrollArea::both()
                                                .max_height(280.0)
                                                .auto_shrink([false, true])
                                                .show(ui, |ui| {
                                                    let avail_w = ui.available_width().max(260.0);
                                                    let preview_scale = if layout.width + 16.0 > avail_w {
                                                        (avail_w / (layout.width + 16.0)).clamp(0.48, 1.0)
                                                    } else {
                                                        1.0
                                                    };
                                                    let drawn_w = layout.width * preview_scale;
                                                    let drawn_h = layout.height * preview_scale;
                                                    let box_w = (drawn_w + 24.0).max(avail_w);
                                                    let box_h = (drawn_h + 16.0).max(60.0);
                                                    let (rect, _resp) = ui.allocate_exact_size(
                                                        Vec2::new(box_w, box_h),
                                                        egui::Sense::hover(),
                                                    );
                                                    if ui.is_rect_visible(rect) {
                                                        let painter = ui.painter_at(rect);
                                                        let render_x = rect.min.x
                                                            + (rect.width() - drawn_w).max(0.0) * 0.5;
                                                        let render_y = rect.min.y
                                                            + (rect.height() - drawn_h).max(0.0) * 0.5;
                                                        layout.render(
                                                            &painter,
                                                            Pos2::new(render_x, render_y),
                                                            preview_scale,
                                                            0.0,
                                                            pal.text_primary,
                                                        );
                                                    }
                                                });
                                        });
                                }
                                Ok(_) => {
                                    ui.label(
                                        egui::RichText::new(lang.tr(
                                            "Ketik kode LaTeX atau pilih templat di atas untuk melihat pratinjau",
                                            "Enter LaTeX code or pick a template above to see a preview",
                                        ))
                                        .italics()
                                        .color(pal.text_muted),
                                    );
                                }
                                Err(err) => {
                                    ui.colored_label(
                                        pal.danger,
                                        format!(
                                            "{}: {}",
                                            lang.tr("Kesalahan sintaks", "Syntax error"),
                                            err
                                        ),
                                    );
                                    ui.label(
                                        egui::RichText::new(lang.tr(
                                            "Mendukung rumus matematika, tabel (tabular/array/pmatrix/cases), grafik 2D/3D (axis/addplot), dan TikZ.",
                                            "Supports math formulas, tables (tabular/array/pmatrix/cases), 2D/3D plots (axis/addplot), and TikZ.",
                                        ))
                                        .size(TYPE_META)
                                        .color(pal.text_muted),
                                    );
                                }
                            }
                        });
                });
            });
        });

    if !open || close_action {
        state.show_equation_dialog = false;
        state.editing_equation_id = None;
        state.equation_target_page_id = None;
        state.equation_latex_buffer.clear();
    } else if insert_action {
        let clean_latex = state.equation_latex_buffer.trim().to_string();
        if !clean_latex.is_empty() {
            state.push_undo(&page.id, &page.objects);
            if let Some(ref edit_id) = state.editing_equation_id {
                for obj in &mut page.objects {
                    if obj.id() == edit_id {
                        if let DrawObject::Equation {
                            latex, font_size, ..
                        } = obj
                        {
                            *latex = clean_latex.clone();
                            *font_size = state.equation_font_size;
                        }
                        break;
                    }
                }
                state.selected_ids = vec![edit_id.clone()];
            } else {
                let new_id = uuid::Uuid::new_v4().to_string();
                let insert_pos = state.equation_insert_pos;
                let new_obj = DrawObject::Equation {
                    id: new_id.clone(),
                    latex: clean_latex,
                    x: insert_pos.x,
                    y: insert_pos.y,
                    font_size: state.equation_font_size,
                    scale: 1.0,
                    color: state.text_color.into(),
                    rotation: 0.0,
                    locked: false,
                };
                page.objects.push(new_obj);
                state.selected_ids = vec![new_id];
            }
            // Alihkan ke alat Lasso agar objek LaTeX yang baru dibuat/disunting dapat langsung digeser dan di-resize
            state.current_tool = crate::canvas::types::ActiveTool::Lasso;
            state.rebuild_spatial_grid(&page.id, &page.objects);
        }
        state.show_equation_dialog = false;
        state.editing_equation_id = None;
        state.equation_target_page_id = None;
        state.equation_latex_buffer.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::format_stroke_px;
    use std::collections::HashSet;

    #[test]
    fn test_format_stroke_px_distinct_subinteger_widths() {
        let labels = [
            format_stroke_px(1.5),
            format_stroke_px(2.5),
            format_stroke_px(4.0),
            format_stroke_px(6.0),
        ];
        assert_eq!(labels, ["1.5 px", "2.5 px", "4 px", "6 px"]);
        let unique: HashSet<&str> = labels.iter().map(String::as_str).collect();
        assert_eq!(unique.len(), 4);
    }
}
