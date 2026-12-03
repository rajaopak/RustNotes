use super::editor_navbar::paint_rainbow_circle;
use super::icons::{self, Icon};
use super::state::RustNotesApp;
use super::theme::{self, RADIUS_LG, RADIUS_MD, RADIUS_SM, SPACE_XS, TYPE_META, UiPalette};
use super::types::ViewMode;
use crate::canvas::{ActiveTool, EraserMode};
use crate::model::{
    FloatingToolBarDock, FontFamilyPreset, LaserColorMode, LassoSelectionMode, ShapeKind,
    StrokeStyle, TextAlign,
};
use eframe::egui::{
    self, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

const EDGE_MARGIN: f32 = 12.0;
const UNDO_PILL_CLEAR_X: f32 = 232.0;
const UNDO_PILL_CLEAR_Y: f32 = 56.0;
const ZOOM_PILL_COLLAPSED_X: f32 = 64.0;
const ZOOM_PILL_EXPANDED_X: f32 = 274.0;
const ZOOM_PILL_CLEAR_Y: f32 = 56.0;
const VERTICAL_BAR_INNER_WIDTH: f32 = 46.0;

/// Menghitung posisi koordinat kiri-atas (`Pos2`) Floating Quick Tool Bar pada keempat sisi kanvas
/// tanpa bertabrakan dengan panel Side Pages (`canvas_rect` sudah di luar sidebar), kapsul Undo/Page,
/// kapsul Zoom, maupun batas layar.
pub(crate) fn compute_floating_tool_bar_origin(
    dock: FloatingToolBarDock,
    canvas_rect: Rect,
    bar_size: Vec2,
    zoom_expanded: bool,
) -> Pos2 {
    let bw = bar_size
        .x
        .clamp(24.0, (canvas_rect.width() - EDGE_MARGIN * 2.0).max(24.0));
    let bh = bar_size
        .y
        .clamp(24.0, (canvas_rect.height() - EDGE_MARGIN * 2.0).max(24.0));

    match dock {
        FloatingToolBarDock::Top => {
            let safe_left = canvas_rect.left() + UNDO_PILL_CLEAR_X;
            let max_x =
                (canvas_rect.right() - bw - EDGE_MARGIN).max(canvas_rect.left() + EDGE_MARGIN);
            let ideal_x = canvas_rect.center().x - bw * 0.5;
            if safe_left <= max_x {
                Pos2::new(
                    ideal_x.clamp(safe_left, max_x),
                    canvas_rect.top() + EDGE_MARGIN,
                )
            } else {
                let fallback_y = (canvas_rect.top() + UNDO_PILL_CLEAR_Y).min(
                    (canvas_rect.bottom() - bh - EDGE_MARGIN).max(canvas_rect.top() + EDGE_MARGIN),
                );
                Pos2::new(
                    ideal_x.clamp(canvas_rect.left() + EDGE_MARGIN, max_x),
                    fallback_y,
                )
            }
        }
        FloatingToolBarDock::Bottom => {
            let zoom_clear_x = if zoom_expanded {
                ZOOM_PILL_EXPANDED_X
            } else {
                ZOOM_PILL_COLLAPSED_X
            };
            let safe_left = canvas_rect.left() + zoom_clear_x;
            let max_x =
                (canvas_rect.right() - bw - EDGE_MARGIN).max(canvas_rect.left() + EDGE_MARGIN);
            let ideal_x = canvas_rect.center().x - bw * 0.5;
            let bottom_y =
                (canvas_rect.bottom() - bh - EDGE_MARGIN).max(canvas_rect.top() + EDGE_MARGIN);
            if safe_left <= max_x {
                Pos2::new(ideal_x.clamp(safe_left, max_x), bottom_y)
            } else {
                let lifted_y = (canvas_rect.bottom() - ZOOM_PILL_CLEAR_Y - bh)
                    .max(canvas_rect.top() + EDGE_MARGIN);
                Pos2::new(
                    ideal_x.clamp(canvas_rect.left() + EDGE_MARGIN, max_x),
                    lifted_y,
                )
            }
        }
        FloatingToolBarDock::Left => {
            let x = canvas_rect.left() + EDGE_MARGIN;
            let corridor_top = canvas_rect.top() + UNDO_PILL_CLEAR_Y;
            let corridor_bot = (canvas_rect.bottom() - ZOOM_PILL_CLEAR_Y).max(corridor_top + bh);
            let ideal_y = ((corridor_top + corridor_bot) * 0.5) - bh * 0.5;
            let max_y = (corridor_bot - bh).max(corridor_top);
            let final_y = ideal_y.clamp(corridor_top, max_y).min(
                (canvas_rect.bottom() - bh - EDGE_MARGIN).max(canvas_rect.top() + EDGE_MARGIN),
            );
            Pos2::new(x, final_y)
        }
        FloatingToolBarDock::Right => {
            let x = (canvas_rect.right() - bw - EDGE_MARGIN).max(canvas_rect.left() + EDGE_MARGIN);
            let min_y = canvas_rect.top() + EDGE_MARGIN;
            let max_y = (canvas_rect.bottom() - bh - EDGE_MARGIN).max(min_y);
            let ideal_y = (canvas_rect.center().y - bh * 0.5).clamp(min_y, max_y);
            Pos2::new(x, ideal_y)
        }
    }
}

/// Menentukan sisi docking terdekat (`Top`, `Bottom`, `Left`, atau `Right`) dari posisi kursor terhadap kanvas.
pub(crate) fn nearest_dock_side(pointer: Pos2, canvas_rect: Rect) -> FloatingToolBarDock {
    let w = canvas_rect.width().max(1.0);
    let h = canvas_rect.height().max(1.0);
    let candidates = [
        (
            FloatingToolBarDock::Top,
            (pointer.y - canvas_rect.top()).max(0.0) / h,
        ),
        (
            FloatingToolBarDock::Bottom,
            (canvas_rect.bottom() - pointer.y).max(0.0) / h,
        ),
        (
            FloatingToolBarDock::Left,
            (pointer.x - canvas_rect.left()).max(0.0) / w,
        ),
        (
            FloatingToolBarDock::Right,
            (canvas_rect.right() - pointer.x).max(0.0) / w,
        ),
    ];
    candidates
        .into_iter()
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(dock, _)| dock)
        .unwrap_or(FloatingToolBarDock::Top)
}

impl RustNotesApp {
    /// Merender Floating Quick Tool Bar kontekstual per-tool pada salah satu dari 4 sisi kanvas.
    pub(crate) fn render_floating_tool_bar(
        &mut self,
        ctx: &egui::Context,
        nb_idx: usize,
        canvas_rect: Rect,
    ) {
        if !self.settings.floating_tool_bar_visible || !canvas_rect.is_positive() {
            self.floating_tool_bar_last_rect = None;
            self.dragging_floating_tool_bar = false;
            self.floating_tool_bar_drag_preview = None;
            return;
        }

        let dock = self.settings.floating_tool_bar_dock;
        let is_horiz = dock.is_horizontal();
        let fallback_size = if is_horiz {
            Vec2::new(430.0, 40.0)
        } else {
            Vec2::new(62.0, 320.0)
        };
        let estimated_size = self
            .floating_tool_bar_last_rect
            .filter(|r| {
                let rect_horiz = r.width() >= r.height();
                rect_horiz == is_horiz
            })
            .map(|r| r.size())
            .unwrap_or(fallback_size);

        let origin = compute_floating_tool_bar_origin(
            dock,
            canvas_rect,
            estimated_size,
            self.show_zoom_slider_expanded,
        );
        let base_pal = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        let pal = UiPalette::for_editor_surface(
            &base_pal,
            self.settings.editor_floating_accent_enabled,
            self.settings.editor_floating_accent_color.to_color32(),
        );
        let low_alpha = pal.is_low_alpha_surface();
        let lang = self.settings.language;

        let area_resp = egui::Area::new(egui::Id::new("rustnotes_floating_tool_bar"))
            .fixed_pos(origin)
            .order(egui::Order::Middle)
            .constrain_to(canvas_rect)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(pal.bg_elevated)
                    .stroke(Stroke::NONE)
                    .corner_radius(RADIUS_LG)
                    .shadow(base_pal.floating_shadow_scaled(pal.bg_elevated))
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::splat(SPACE_XS);
                        if !is_horiz {
                            ui.set_width(VERTICAL_BAR_INNER_WIDTH);
                            ui.set_max_width(VERTICAL_BAR_INNER_WIDTH);
                            ui.spacing_mut().interact_size = Vec2::new(32.0, 26.0);
                        }
                        let mut render_contents = |ui: &mut egui::Ui| {
                            // 1. Handle seret vektor (6-titik) untuk memindahkan posisi ke 4 sisi kanvas
                            let grip_size = if is_horiz {
                                Vec2::new(18.0, 28.0)
                            } else {
                                Vec2::new(36.0, 18.0)
                            };
                            let (grip_rect, grip_resp) =
                                ui.allocate_exact_size(grip_size, Sense::click_and_drag());
                            ui.painter().rect_filled(
                                grip_rect,
                                RADIUS_SM,
                                if grip_resp.hovered() || self.dragging_floating_tool_bar {
                                    pal.btn_neutral_hover
                                } else if low_alpha {
                                    pal.btn_neutral_bg
                                } else {
                                    Color32::TRANSPARENT
                                },
                            );
                            let grip_color =
                                if grip_resp.hovered() || self.dragging_floating_tool_bar {
                                    pal.text_primary
                                } else if low_alpha {
                                    pal.text_secondary
                                } else {
                                    pal.text_muted
                                };
                            paint_drag_grip_icon(ui.painter(), grip_rect, is_horiz, grip_color);
                            if grip_resp.hovered() {
                                ctx.set_cursor_icon(CursorIcon::Grab);
                            }
                            if grip_resp.drag_started() || grip_resp.dragged() {
                                self.dragging_floating_tool_bar = true;
                                ctx.set_cursor_icon(CursorIcon::Grabbing);
                                let ptr = ctx
                                    .input(|i| i.pointer.hover_pos().or(i.pointer.interact_pos()));
                                self.floating_tool_bar_drag_preview =
                                    ptr.map(|p| nearest_dock_side(p, canvas_rect));
                            }
                            grip_resp.on_hover_text(lang.tr(
                                "Seret ke 4 sisi kanvas (Atas, Bawah, Kiri, Kanan)",
                                "Drag to any of the 4 canvas edges",
                            ));

                            if !low_alpha {
                                ui.separator();
                            }

                            // 2. Pengaturan cepat kontekstual sesuai tool yang sedang aktif
                            self.render_floating_bar_tool_controls(ui, nb_idx, is_horiz, &pal);

                            if !low_alpha {
                                ui.separator();
                            }

                            // 3. Kontrol tata letak 4-sisi, akses setting lengkap, dan sembunyikan bar
                            self.render_floating_bar_management_controls(
                                ui, is_horiz, &pal, &base_pal,
                            );
                        };

                        if is_horiz {
                            ui.horizontal(|ui| {
                                render_contents(ui);
                            });
                        } else {
                            ui.vertical_centered(|ui| {
                                render_contents(ui);
                            });
                        }
                    });
            });

        self.floating_tool_bar_last_rect = Some(area_resp.response.rect);

        if self.dragging_floating_tool_bar {
            self.render_floating_dock_drop_zones(ctx, canvas_rect);
            let pointer_released = ctx.input(|i| !i.pointer.primary_down());
            if pointer_released {
                if let Some(target_dock) = self.floating_tool_bar_drag_preview.take()
                    && target_dock != self.settings.floating_tool_bar_dock
                {
                    self.settings.floating_tool_bar_dock = target_dock;
                    self.floating_tool_bar_last_rect = None;
                    self.persist_settings();
                }
                self.dragging_floating_tool_bar = false;
            }
        }
    }

    /// Menampilkan 4 zona target docking saat pengguna menyeret grip Floating Tool Bar.
    fn render_floating_dock_drop_zones(&self, ctx: &egui::Context, canvas_rect: Rect) {
        let lang = self.settings.language;
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        let preview = self.floating_tool_bar_drag_preview;
        egui::Area::new(egui::Id::new("rustnotes_floating_bar_drop_zones"))
            .fixed_pos(canvas_rect.min)
            .order(egui::Order::Foreground)
            .interactable(false)
            .show(ctx, |ui| {
                ui.set_min_size(canvas_rect.size());
                let painter = ui.painter();
                let zones = [
                    (
                        FloatingToolBarDock::Top,
                        Rect::from_center_size(
                            Pos2::new(canvas_rect.center().x, canvas_rect.top() + 26.0),
                            Vec2::new((canvas_rect.width() * 0.34).clamp(120.0, 260.0), 28.0),
                        ),
                    ),
                    (
                        FloatingToolBarDock::Bottom,
                        Rect::from_center_size(
                            Pos2::new(canvas_rect.center().x, canvas_rect.bottom() - 26.0),
                            Vec2::new((canvas_rect.width() * 0.34).clamp(120.0, 260.0), 28.0),
                        ),
                    ),
                    (
                        FloatingToolBarDock::Left,
                        Rect::from_center_size(
                            Pos2::new(canvas_rect.left() + 26.0, canvas_rect.center().y),
                            Vec2::new(34.0, (canvas_rect.height() * 0.36).clamp(110.0, 240.0)),
                        ),
                    ),
                    (
                        FloatingToolBarDock::Right,
                        Rect::from_center_size(
                            Pos2::new(canvas_rect.right() - 26.0, canvas_rect.center().y),
                            Vec2::new(34.0, (canvas_rect.height() * 0.36).clamp(110.0, 240.0)),
                        ),
                    ),
                ];
                for (dock, zrect) in zones {
                    let is_hot = preview == Some(dock);
                    let fill = if is_hot {
                        Color32::from_rgba_unmultiplied(
                            palette.accent.r(),
                            palette.accent.g(),
                            palette.accent.b(),
                            180,
                        )
                    } else {
                        Color32::from_rgba_unmultiplied(
                            palette.bg_elevated.r(),
                            palette.bg_elevated.g(),
                            palette.bg_elevated.b(),
                            215,
                        )
                    };
                    let stroke = Stroke::new(
                        if is_hot { 1.5_f32 } else { 1.0_f32 },
                        if is_hot {
                            palette.border_accent
                        } else {
                            palette.border_strong
                        },
                    );
                    let text_col = if is_hot {
                        palette.text_on_accent
                    } else {
                        palette.text_primary
                    };
                    painter.rect(zrect, RADIUS_MD, fill, stroke, StrokeKind::Inside);
                    painter.text(
                        zrect.center(),
                        egui::Align2::CENTER_CENTER,
                        dock.label(lang),
                        FontId::proportional(TYPE_META),
                        text_col,
                    );
                }
            });
    }

    fn render_floating_bar_management_controls(
        &mut self,
        ui: &mut egui::Ui,
        _is_horiz: bool,
        pal: &UiPalette,
        base_pal: &UiPalette,
    ) {
        let lang = self.settings.language;
        let dock_popup_id = ui.make_persistent_id("floating_bar_dock_popup");
        let dock_open = ui.memory(|m| m.is_popup_open(dock_popup_id));
        let dock_resp =
            icons::icon_button(ui, pal, Icon::PanelDock, dock_open, Vec2::splat(28.0), 14.0)
                .on_hover_text(lang.tr(
                    "Ubah posisi bilah (Atas / Bawah / Kiri / Kanan)",
                    "Change dock position (Top / Bottom / Left / Right)",
                ));
        if dock_resp.clicked() {
            ui.memory_mut(|m| m.toggle_popup(dock_popup_id));
        }
        egui::popup_below_widget(
            ui,
            dock_popup_id,
            &dock_resp,
            egui::PopupCloseBehavior::CloseOnClick,
            |ui| {
                ui.set_min_width(148.0);
                ui.spacing_mut().item_spacing.y = SPACE_XS;
                ui.label(
                    theme::ui_medium(
                        ui.ctx(),
                        lang.tr("Posisi Bilah", "Dock Position"),
                        TYPE_META,
                    )
                    .color(base_pal.text_muted),
                );
                for dock in FloatingToolBarDock::ALL {
                    let icon = match dock {
                        FloatingToolBarDock::Top => Icon::ArrowUp,
                        FloatingToolBarDock::Bottom => Icon::ChevronDown,
                        FloatingToolBarDock::Left => Icon::ArrowLeft,
                        FloatingToolBarDock::Right => Icon::ArrowRight,
                    };
                    let is_sel = self.settings.floating_tool_bar_dock == dock;
                    if icons::icon_text_button(ui, base_pal, icon, dock.label(lang), is_sel, 138.0)
                        .clicked()
                    {
                        self.settings.floating_tool_bar_dock = dock;
                        self.floating_tool_bar_last_rect = None;
                        self.persist_settings();
                        ui.close_menu();
                    }
                }
            },
        );

        if icons::icon_button(
            ui,
            pal,
            Icon::Settings,
            self.show_tool_popup,
            Vec2::splat(28.0),
            14.0,
        )
        .on_hover_text(lang.tr(
            "Buka pengaturan alat dan palet",
            "Open tool and palette settings",
        ))
        .clicked()
        {
            self.show_tool_popup = !self.show_tool_popup;
            self.show_more_menu_popup = false;
            self.show_doc_title_popup = false;
        }

        if icons::icon_button(ui, pal, Icon::Close, false, Vec2::splat(28.0), 13.0)
            .on_hover_text(lang.tr(
                "Sembunyikan bilah alat mengambang",
                "Hide floating tool bar",
            ))
            .clicked()
        {
            self.settings.floating_tool_bar_visible = false;
            self.floating_tool_bar_last_rect = None;
            self.persist_settings();
        }
    }

    fn render_floating_bar_tool_controls(
        &mut self,
        ui: &mut egui::Ui,
        nb_idx: usize,
        is_horiz: bool,
        pal: &UiPalette,
    ) {
        let lang = self.settings.language;
        match self.canvas_state.current_tool {
            ActiveTool::Pen | ActiveTool::Pencil => {
                self.render_quick_stroke_color_swatches(ui, is_horiz, pal, 6);
                ui.color_edit_button_srgba(&mut self.canvas_state.stroke_color);
                ui.separator();
                self.render_quick_width_presets(ui, is_horiz, pal);
                ui.separator();
                self.render_quick_stroke_style_buttons(ui, nb_idx, is_horiz, pal);
                ui.separator();
                let auto_btn = self.quick_icon_chip(
                    ui,
                    Icon::Shapes,
                    self.settings.auto_shape_enabled,
                    pal,
                    lang.tr(
                        "Otomatis koreksi bentuk (Hold-to-Snap)",
                        "Auto-convert shapes",
                    ),
                );
                if auto_btn.clicked() {
                    self.settings.auto_shape_enabled = !self.settings.auto_shape_enabled;
                    self.canvas_state.auto_shape_enabled = self.settings.auto_shape_enabled;
                    self.persist_settings();
                }
            }
            ActiveTool::Highlighter => {
                let hl_palette: [Color32; 5] = [
                    Color32::from_rgb(255, 224, 58),
                    Color32::from_rgb(122, 235, 118),
                    Color32::from_rgb(90, 212, 255),
                    Color32::from_rgb(255, 138, 198),
                    Color32::from_rgb(255, 168, 72),
                ];
                self.render_color_circle_list(
                    ui,
                    &hl_palette,
                    self.canvas_state.stroke_color,
                    is_horiz,
                    pal,
                    |app, c| app.canvas_state.stroke_color = c,
                );
                ui.color_edit_button_srgba(&mut self.canvas_state.stroke_color);
                ui.separator();
                self.render_quick_width_presets(ui, is_horiz, pal);
                ui.separator();
                for (op, lbl) in [
                    (0.20_f32, "20%"),
                    (0.35, "35%"),
                    (0.50, "50%"),
                    (0.65, "65%"),
                ] {
                    let is_sel = (self.settings.highlighter_opacity - op).abs() < 0.04;
                    if self
                        .quick_pill_button(ui, lbl, is_sel, is_horiz, pal)
                        .on_hover_text(lang.tr("Opasitas stabilo", "Highlighter opacity"))
                        .clicked()
                    {
                        self.settings.highlighter_opacity = op;
                        self.canvas_state.highlighter_opacity = op;
                        self.canvas_state.highlighter_cache.clear();
                        self.persist_settings();
                    }
                }
                ui.separator();
                self.render_quick_stroke_style_buttons(ui, nb_idx, is_horiz, pal);
            }
            ActiveTool::Eraser => {
                for (mode, icon, tip) in [
                    (
                        EraserMode::Partial,
                        Icon::EraserPartial,
                        lang.tr("Parsial: potong segmen garis", "Partial: erase segments"),
                    ),
                    (
                        EraserMode::WholeStroke,
                        Icon::EraserWhole,
                        lang.tr(
                            "Utuh: hapus satu objek penuh",
                            "Whole stroke: delete full object",
                        ),
                    ),
                ] {
                    let is_sel = self.canvas_state.eraser_mode == mode;
                    if self.quick_icon_chip(ui, icon, is_sel, pal, tip).clicked() {
                        self.canvas_state.eraser_mode = mode;
                    }
                }
                ui.separator();
                for w in [2.0_f32, 5.0, 10.0, 18.0] {
                    let is_sel = (self.canvas_state.stroke_width - w).abs() < 0.4;
                    if self
                        .quick_pill_button(ui, &format!("{w:.0}"), is_sel, is_horiz, pal)
                        .on_hover_text(format!(
                            "{} {w:.0} px",
                            lang.tr("Ukuran penghapus", "Eraser size")
                        ))
                        .clicked()
                    {
                        self.canvas_state.stroke_width = w;
                    }
                }
                if icons::icon_button(ui, pal, Icon::Minus, false, Vec2::splat(26.0), 12.0)
                    .clicked()
                {
                    self.canvas_state.stroke_width =
                        (self.canvas_state.stroke_width - 1.0).max(0.5);
                }
                ui.add(
                    egui::Label::new(
                        theme::ui_mono(
                            format!("{:.0} px", self.canvas_state.stroke_width),
                            TYPE_META,
                        )
                        .color(pal.text_secondary),
                    )
                    .wrap_mode(egui::TextWrapMode::Extend),
                );
                if icons::icon_button(ui, pal, Icon::Plus, false, Vec2::splat(26.0), 12.0).clicked()
                {
                    self.canvas_state.stroke_width =
                        (self.canvas_state.stroke_width + 1.0).min(28.0);
                }
            }
            ActiveTool::Shape(cur_kind) => {
                let shapes = [
                    (
                        ShapeKind::Rectangle,
                        Icon::ShapeRect,
                        lang.tr("Persegi", "Rectangle"),
                    ),
                    (
                        ShapeKind::Ellipse,
                        Icon::ShapeEllipse,
                        lang.tr("Elips", "Ellipse"),
                    ),
                    (ShapeKind::Line, Icon::ShapeLine, lang.tr("Garis", "Line")),
                    (
                        ShapeKind::Triangle,
                        Icon::ShapeTriangle,
                        lang.tr("Segitiga", "Triangle"),
                    ),
                    (
                        ShapeKind::RightTriangle,
                        Icon::ShapeRightTriangle,
                        lang.tr("Siku-siku", "Right triangle"),
                    ),
                    (
                        ShapeKind::Parallelogram,
                        Icon::ShapeParallelogram,
                        lang.tr("Jajar genjang", "Parallelogram"),
                    ),
                ];
                let mut draw_shapes = |ui: &mut egui::Ui| {
                    for (kind, icon, tip) in shapes {
                        let is_sel = cur_kind == kind;
                        if self.quick_icon_chip(ui, icon, is_sel, pal, tip).clicked() {
                            self.canvas_state.current_tool = ActiveTool::Shape(kind);
                        }
                    }
                };
                if is_horiz {
                    ui.horizontal(|ui| {
                        draw_shapes(ui);
                    });
                } else {
                    ui.vertical_centered(|ui| {
                        ui.spacing_mut().item_spacing.y = SPACE_XS;
                        draw_shapes(ui);
                    });
                }
                ui.separator();
                self.render_quick_stroke_color_swatches(ui, is_horiz, pal, 5);
                ui.separator();
                self.render_quick_width_presets(ui, is_horiz, pal);
                ui.separator();
                self.render_quick_snap_toggles(ui, pal);
            }
            ActiveTool::Connector => {
                self.render_quick_stroke_color_swatches(ui, is_horiz, pal, 5);
                ui.separator();
                self.render_quick_width_presets(ui, is_horiz, pal);
                ui.separator();
                self.render_quick_snap_toggles(ui, pal);
            }
            ActiveTool::Lasso => {
                for mode in LassoSelectionMode::ALL {
                    let (icon, tip) = match mode {
                        LassoSelectionMode::Containment => (
                            Icon::LassoContain,
                            lang.tr("Lingkup penuh", "Containment selection"),
                        ),
                        LassoSelectionMode::Intersection => (
                            Icon::LassoIntersect,
                            lang.tr("Sentuh atau iris", "Intersection selection"),
                        ),
                    };
                    let is_sel = self.canvas_state.lasso_selection_mode == mode;
                    if self.quick_icon_chip(ui, icon, is_sel, pal, tip).clicked() {
                        self.canvas_state.lasso_selection_mode = mode;
                    }
                }
                ui.separator();
                self.render_quick_snap_toggles(ui, pal);
                if !self.canvas_state.selected_ids.is_empty() {
                    ui.separator();
                    if self
                        .quick_icon_chip(ui, Icon::Copy, false, pal, lang.tr("Salin", "Copy"))
                        .clicked()
                    {
                        let page = &self.library.notebooks[nb_idx].pages[self.current_page_index];
                        self.canvas_state.copy_selected(&page.objects);
                    }
                    if self
                        .quick_icon_chip(
                            ui,
                            Icon::FilePlus,
                            false,
                            pal,
                            lang.tr("Gandakan", "Duplicate"),
                        )
                        .clicked()
                    {
                        let nb_id = self.library.notebooks[nb_idx].id.clone();
                        let page =
                            &mut self.library.notebooks[nb_idx].pages[self.current_page_index];
                        self.canvas_state.duplicate_selected(page);
                        self.canvas_state
                            .rebuild_spatial_grid(&page.id, &page.objects);
                        self.mark_dirty(&nb_id);
                    }
                    if self
                        .quick_icon_chip(ui, Icon::Trash, false, pal, lang.tr("Hapus", "Delete"))
                        .clicked()
                    {
                        let nb_id = self.library.notebooks[nb_idx].id.clone();
                        let page =
                            &mut self.library.notebooks[nb_idx].pages[self.current_page_index];
                        self.canvas_state.delete_selected(page);
                        self.canvas_state
                            .rebuild_spatial_grid(&page.id, &page.objects);
                        self.mark_dirty(&nb_id);
                    }
                }
            }
            ActiveTool::Text => {
                let text_cols: [Color32; 5] = [
                    Color32::from_rgb(35, 35, 35),
                    Color32::from_rgb(0, 114, 206),
                    Color32::from_rgb(220, 48, 56),
                    Color32::from_rgb(34, 154, 72),
                    Color32::from_rgb(130, 76, 163),
                ];
                self.render_color_circle_list(
                    ui,
                    &text_cols,
                    self.canvas_state.text_color,
                    is_horiz,
                    pal,
                    |app, c| app.canvas_state.text_color = c,
                );
                ui.separator();
                if icons::icon_button(ui, pal, Icon::Minus, false, Vec2::splat(26.0), 12.0)
                    .clicked()
                {
                    self.canvas_state.text_font_size =
                        (self.canvas_state.text_font_size - 2.0).max(8.0);
                }
                ui.add(
                    egui::Label::new(
                        theme::ui_mono(
                            format!("{:.0} pt", self.canvas_state.text_font_size),
                            TYPE_META,
                        )
                        .color(pal.text_primary),
                    )
                    .wrap_mode(egui::TextWrapMode::Extend),
                );
                if icons::icon_button(ui, pal, Icon::Plus, false, Vec2::splat(26.0), 12.0).clicked()
                {
                    self.canvas_state.text_font_size =
                        (self.canvas_state.text_font_size + 2.0).min(96.0);
                }
                ui.separator();
                if self
                    .quick_pill_button(ui, "B", self.canvas_state.text_bold, is_horiz, pal)
                    .on_hover_text(lang.tr("Tebal", "Bold"))
                    .clicked()
                {
                    self.canvas_state.text_bold = !self.canvas_state.text_bold;
                }
                if self
                    .quick_pill_button(ui, "I", self.canvas_state.text_italic, is_horiz, pal)
                    .on_hover_text(lang.tr("Miring", "Italic"))
                    .clicked()
                {
                    self.canvas_state.text_italic = !self.canvas_state.text_italic;
                }
                for (align, icon, tip) in [
                    (
                        TextAlign::Left,
                        Icon::AlignLeft,
                        lang.tr("Rata kiri", "Align left"),
                    ),
                    (
                        TextAlign::Center,
                        Icon::AlignCenter,
                        lang.tr("Rata tengah", "Align center"),
                    ),
                    (
                        TextAlign::Right,
                        Icon::AlignRight,
                        lang.tr("Rata kanan", "Align right"),
                    ),
                ] {
                    let is_sel = self.canvas_state.text_alignment == align;
                    if self.quick_icon_chip(ui, icon, is_sel, pal, tip).clicked() {
                        self.canvas_state.text_alignment = align;
                    }
                }
                let ff_lbl = match self.canvas_state.text_font_family {
                    FontFamilyPreset::SansSerif => "Sans",
                    FontFamilyPreset::Serif => "Serif",
                    FontFamilyPreset::Monospace => "Mono",
                };
                if self
                    .quick_pill_button(ui, ff_lbl, false, is_horiz, pal)
                    .on_hover_text(lang.tr("Ganti jenis huruf", "Cycle font family"))
                    .clicked()
                {
                    self.canvas_state.text_font_family = match self.canvas_state.text_font_family {
                        FontFamilyPreset::SansSerif => FontFamilyPreset::Serif,
                        FontFamilyPreset::Serif => FontFamilyPreset::Monospace,
                        FontFamilyPreset::Monospace => FontFamilyPreset::SansSerif,
                    };
                }
            }
            ActiveTool::StickyNote => {
                let sticky_bgs: [Color32; 5] = [
                    Color32::from_rgb(254, 243, 189),
                    Color32::from_rgb(255, 209, 220),
                    Color32::from_rgb(198, 232, 255),
                    Color32::from_rgb(204, 245, 214),
                    Color32::from_rgb(229, 212, 255),
                ];
                self.render_color_circle_list(
                    ui,
                    &sticky_bgs,
                    self.canvas_state.sticky_bg_color,
                    is_horiz,
                    pal,
                    |app, c| app.canvas_state.sticky_bg_color = c,
                );
                ui.separator();
                if icons::icon_button(ui, pal, Icon::Minus, false, Vec2::splat(26.0), 12.0)
                    .clicked()
                {
                    self.canvas_state.text_font_size =
                        (self.canvas_state.text_font_size - 2.0).clamp(10.0, 36.0);
                }
                ui.add(
                    egui::Label::new(
                        theme::ui_mono(
                            format!(
                                "{:.0} pt",
                                self.canvas_state.text_font_size.clamp(10.0, 36.0)
                            ),
                            TYPE_META,
                        )
                        .color(pal.text_primary),
                    )
                    .wrap_mode(egui::TextWrapMode::Extend),
                );
                if icons::icon_button(ui, pal, Icon::Plus, false, Vec2::splat(26.0), 12.0).clicked()
                {
                    self.canvas_state.text_font_size =
                        (self.canvas_state.text_font_size + 2.0).clamp(10.0, 36.0);
                }
                if self
                    .quick_pill_button(ui, "B", self.canvas_state.text_bold, is_horiz, pal)
                    .on_hover_text(lang.tr("Tebal", "Bold"))
                    .clicked()
                {
                    self.canvas_state.text_bold = !self.canvas_state.text_bold;
                }
                if self
                    .quick_pill_button(ui, "I", self.canvas_state.text_italic, is_horiz, pal)
                    .on_hover_text(lang.tr("Miring", "Italic"))
                    .clicked()
                {
                    self.canvas_state.text_italic = !self.canvas_state.text_italic;
                }
            }
            ActiveTool::Equation => {
                let eq_resp = if is_horiz {
                    icons::icon_text_button(
                        ui,
                        pal,
                        Icon::Sigma,
                        lang.tr("Editor LaTeX", "LaTeX Editor"),
                        self.canvas_state.show_equation_dialog,
                        96.0,
                    )
                } else {
                    icons::icon_button(
                        ui,
                        pal,
                        Icon::Sigma,
                        self.canvas_state.show_equation_dialog,
                        Vec2::splat(28.0),
                        14.0,
                    )
                };
                if eq_resp
                    .on_hover_text(lang.tr("Buka editor LaTeX", "Open LaTeX editor"))
                    .clicked()
                {
                    self.canvas_state.show_equation_dialog = true;
                    self.canvas_state.editing_equation_id = None;
                    self.canvas_state.equation_target_page_id = self.library.notebooks[nb_idx]
                        .pages
                        .get(self.current_page_index)
                        .map(|p| p.id.clone());
                }
                ui.separator();
                if icons::icon_button(ui, pal, Icon::Minus, false, Vec2::splat(26.0), 12.0)
                    .clicked()
                {
                    self.canvas_state.equation_font_size =
                        (self.canvas_state.equation_font_size - 2.0).max(12.0);
                }
                ui.add(
                    egui::Label::new(
                        theme::ui_mono(
                            format!("{:.0} pt", self.canvas_state.equation_font_size),
                            TYPE_META,
                        )
                        .color(pal.text_primary),
                    )
                    .wrap_mode(egui::TextWrapMode::Extend),
                );
                if icons::icon_button(ui, pal, Icon::Plus, false, Vec2::splat(26.0), 12.0).clicked()
                {
                    self.canvas_state.equation_font_size =
                        (self.canvas_state.equation_font_size + 2.0).min(64.0);
                }
                ui.separator();
                let eq_cols: [Color32; 4] = [
                    Color32::from_rgb(35, 35, 35),
                    Color32::from_rgb(0, 114, 206),
                    Color32::from_rgb(220, 48, 56),
                    Color32::from_rgb(34, 154, 72),
                ];
                self.render_color_circle_list(
                    ui,
                    &eq_cols,
                    self.canvas_state.text_color,
                    is_horiz,
                    pal,
                    |app, c| app.canvas_state.text_color = c,
                );
            }
            ActiveTool::Laser => {
                let neon_cols: [Color32; 6] = [
                    Color32::from_rgb(255, 0, 35),
                    Color32::from_rgb(0, 212, 255),
                    Color32::from_rgb(24, 232, 90),
                    Color32::from_rgb(255, 213, 0),
                    Color32::from_rgb(176, 66, 255),
                    Color32::from_rgb(255, 46, 184),
                ];
                self.render_color_circle_list(
                    ui,
                    &neon_cols,
                    if self.canvas_state.laser_color_mode == LaserColorMode::Solid {
                        self.canvas_state.laser_color
                    } else {
                        Color32::TRANSPARENT
                    },
                    is_horiz,
                    pal,
                    |app, c| {
                        app.canvas_state.laser_color = c;
                        app.canvas_state.laser_color_mode = LaserColorMode::Solid;
                        app.settings.laser_color = c.into();
                        app.settings.laser_color_mode = LaserColorMode::Solid;
                        app.persist_settings();
                    },
                );
                let (rb_rect, rb_resp) =
                    ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::click());
                let is_rb = self.canvas_state.laser_color_mode == LaserColorMode::Rainbow;
                let stroke = if is_rb {
                    Stroke::new(2.0_f32, pal.border_accent)
                } else {
                    Stroke::new(1.0_f32, pal.border_strong)
                };
                paint_rainbow_circle(&ui.painter_at(rb_rect), rb_rect.center(), 7.5, stroke);
                if rb_resp
                    .on_hover_text(lang.tr("Mode Pelangi (Rainbow)", "Rainbow Mode"))
                    .clicked()
                {
                    self.canvas_state.laser_color_mode = LaserColorMode::Rainbow;
                    self.settings.laser_color_mode = LaserColorMode::Rainbow;
                    self.persist_settings();
                }
            }
            ActiveTool::Hand => {
                let vm_icon = match self.view_mode {
                    ViewMode::ContinuousVertical => Icon::ScrollVertical,
                    ViewMode::SinglePage => Icon::SinglePage,
                };
                if self
                    .quick_icon_chip(
                        ui,
                        vm_icon,
                        self.view_mode == ViewMode::ContinuousVertical,
                        pal,
                        lang.tr(
                            "Ganti mode gulir atau halaman tunggal",
                            "Toggle scroll or single page mode",
                        ),
                    )
                    .clicked()
                {
                    let next = match self.view_mode {
                        ViewMode::SinglePage => ViewMode::ContinuousVertical,
                        ViewMode::ContinuousVertical => ViewMode::SinglePage,
                    };
                    self.set_view_mode(nb_idx, next);
                }
                if icons::icon_button(ui, pal, Icon::Minus, false, Vec2::splat(26.0), 12.0)
                    .clicked()
                {
                    let z =
                        (self.canvas_state.zoom - 0.1).max(crate::canvas::CanvasState::MIN_ZOOM);
                    self.apply_zoom_anchored(nb_idx, z, None);
                }
                if self
                    .quick_pill_button(
                        ui,
                        &format!("{}%", (self.canvas_state.zoom * 100.0).round() as i32),
                        false,
                        is_horiz,
                        pal,
                    )
                    .on_hover_text(lang.tr("Reset zoom ke 100%", "Reset zoom to 100%"))
                    .clicked()
                {
                    self.apply_zoom_anchored(nb_idx, 1.0, None);
                    self.canvas_pan_offset = Vec2::ZERO;
                }
                if icons::icon_button(ui, pal, Icon::Plus, false, Vec2::splat(26.0), 12.0).clicked()
                {
                    let z =
                        (self.canvas_state.zoom + 0.1).min(crate::canvas::CanvasState::MAX_ZOOM);
                    self.apply_zoom_anchored(nb_idx, z, None);
                }
                if self
                    .quick_icon_chip(
                        ui,
                        Icon::ZoomIn,
                        self.canvas_state.show_zoom_window,
                        pal,
                        lang.tr("Jendela pembesar tulis", "Zoom window"),
                    )
                    .clicked()
                {
                    self.canvas_state.show_zoom_window = !self.canvas_state.show_zoom_window;
                }
            }
        }
    }

    fn render_quick_stroke_color_swatches(
        &mut self,
        ui: &mut egui::Ui,
        is_horiz: bool,
        pal: &UiPalette,
        max_count: usize,
    ) {
        let swatches: Vec<Color32> = self
            .settings
            .color_swatches
            .iter()
            .take(max_count)
            .map(crate::model::ColorData::to_color32)
            .collect();
        self.render_color_circle_list(
            ui,
            &swatches,
            self.canvas_state.stroke_color,
            is_horiz,
            pal,
            |app, c| app.canvas_state.stroke_color = c,
        );
    }

    fn render_color_circle_list(
        &mut self,
        ui: &mut egui::Ui,
        colors: &[Color32],
        active_color: Color32,
        is_horiz: bool,
        pal: &UiPalette,
        mut on_select: impl FnMut(&mut Self, Color32),
    ) {
        let mut draw_row = |ui: &mut egui::Ui, slice: &[Color32]| {
            let low_alpha = pal.is_low_alpha_surface();
            for &c in slice {
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::click());
                let is_sel = active_color == c;
                let stroke = if is_sel {
                    Stroke::new(2.0_f32, pal.border_accent)
                } else {
                    Stroke::new(1.0_f32, pal.border_strong)
                };
                let p = ui.painter_at(rect);
                if low_alpha {
                    p.circle_filled(rect.center(), 9.0, pal.btn_neutral_bg);
                }
                p.circle(rect.center(), if low_alpha { 6.5 } else { 7.5 }, c, stroke);
                if resp.clicked() {
                    on_select(self, c);
                }
            }
        };
        if is_horiz {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                draw_row(ui, colors);
            });
        } else {
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                for row in colors.chunks(2) {
                    let row_w =
                        row.len() as f32 * 18.0 + (row.len().saturating_sub(1)) as f32 * 4.0;
                    ui.allocate_ui(Vec2::new(row_w, 18.0), |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            draw_row(ui, row);
                        });
                    });
                }
            });
        }
    }

    fn render_quick_width_presets(&mut self, ui: &mut egui::Ui, is_horiz: bool, pal: &UiPalette) {
        let lang = self.settings.language;
        let widths: Vec<f32> = self.settings.pen_widths.iter().copied().take(4).collect();
        let draw_widths = |ui: &mut egui::Ui| {
            for w in widths {
                let is_sel = (self.canvas_state.stroke_width - w).abs() < 0.1;
                if self
                    .quick_pill_button(ui, &format!("{w:.1}"), is_sel, is_horiz, pal)
                    .on_hover_text(format!(
                        "{} {w:.1} px",
                        lang.tr("Ketebalan garis", "Stroke width")
                    ))
                    .clicked()
                {
                    self.canvas_state.stroke_width = w;
                }
            }
            if is_horiz {
                if icons::icon_button(ui, pal, Icon::Minus, false, Vec2::splat(26.0), 12.0)
                    .clicked()
                {
                    self.canvas_state.stroke_width =
                        (self.canvas_state.stroke_width - 0.5).max(0.5);
                }
                if icons::icon_button(ui, pal, Icon::Plus, false, Vec2::splat(26.0), 12.0).clicked()
                {
                    self.canvas_state.stroke_width =
                        (self.canvas_state.stroke_width + 0.5).min(28.0);
                }
            }
        };
        if is_horiz {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                draw_widths(ui);
            });
        } else {
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                draw_widths(ui);
            });
        }
    }

    fn render_quick_stroke_style_buttons(
        &mut self,
        ui: &mut egui::Ui,
        nb_idx: usize,
        is_horiz: bool,
        pal: &UiPalette,
    ) {
        let lang = self.settings.language;
        let btn_size = if is_horiz {
            Vec2::new(28.0, 26.0)
        } else {
            Vec2::new(34.0, 26.0)
        };
        let mut draw_styles = |ui: &mut egui::Ui| {
            for style in StrokeStyle::ALL {
                let is_sel = self.canvas_state.stroke_style == style;
                let (rect, resp) = ui.allocate_exact_size(btn_size, Sense::click());
                if ui.is_rect_visible(rect) {
                    let hovered = resp.hovered();
                    let fill = if is_sel {
                        pal.accent_soft_bg
                    } else if hovered {
                        pal.btn_neutral_hover
                    } else {
                        pal.btn_neutral_bg
                    };
                    let border = Stroke::NONE;
                    let fg = if is_sel {
                        pal.accent_text
                    } else {
                        pal.text_primary
                    };
                    ui.painter()
                        .rect(rect, RADIUS_MD, fill, border, StrokeKind::Inside);
                    let p = ui.painter_at(rect);
                    let y = rect.center().y;
                    let x0 = rect.left() + 6.0;
                    let x1 = rect.right() - 6.0;
                    let st = Stroke::new(1.8_f32, fg);
                    match style {
                        StrokeStyle::Solid => {
                            p.line_segment([Pos2::new(x0, y), Pos2::new(x1, y)], st);
                        }
                        StrokeStyle::Dashed => {
                            p.line_segment([Pos2::new(x0, y), Pos2::new(x0 + 6.5, y)], st);
                            p.line_segment([Pos2::new(x1 - 6.5, y), Pos2::new(x1, y)], st);
                        }
                        StrokeStyle::DashDot => {
                            p.line_segment([Pos2::new(x0, y), Pos2::new(x0 + 6.0, y)], st);
                            p.circle_filled(Pos2::new(rect.center().x, y), 1.2, fg);
                            p.line_segment([Pos2::new(x1 - 5.0, y), Pos2::new(x1, y)], st);
                        }
                        StrokeStyle::Dotted => {
                            for dx in [-6.0, -2.0, 2.0, 6.0] {
                                p.circle_filled(Pos2::new(rect.center().x + dx, y), 1.25, fg);
                            }
                        }
                    }
                }
                if resp.on_hover_text(style.name_tr(lang)).clicked() {
                    self.canvas_state.stroke_style = style;
                    if let Some(page) = self.library.notebooks[nb_idx]
                        .pages
                        .get_mut(self.current_page_index)
                    {
                        let mut changed = false;
                        for obj in &mut page.objects {
                            if self
                                .canvas_state
                                .selected_ids
                                .contains(&obj.id().to_string())
                                && let crate::model::DrawObject::Stroke {
                                    style: stroke_st, ..
                                } = obj
                            {
                                *stroke_st = style;
                                changed = true;
                            }
                        }
                        if changed {
                            self.canvas_state.mesh_cache.clear();
                            self.canvas_state.push_undo(&page.id, &page.objects);
                        }
                    }
                }
            }
        };
        if is_horiz {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                draw_styles(ui);
            });
        } else {
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                draw_styles(ui);
            });
        }
    }

    fn render_quick_snap_toggles(&mut self, ui: &mut egui::Ui, pal: &UiPalette) {
        let lang = self.settings.language;
        if self
            .quick_icon_chip(
                ui,
                Icon::Magnet,
                self.canvas_state.smart_guides,
                pal,
                lang.tr("Garis pemandu magnetik (Smart Guides)", "Smart Guides"),
            )
            .clicked()
        {
            self.canvas_state.smart_guides = !self.canvas_state.smart_guides;
            if !self.canvas_state.smart_guides {
                self.canvas_state.active_alignment_guides.clear();
            }
        }
        if self
            .quick_icon_chip(
                ui,
                Icon::GridSnap,
                self.canvas_state.snap_to_grid,
                pal,
                lang.tr("Tempel ke kisi (Snap to Grid)", "Snap to Grid"),
            )
            .clicked()
        {
            self.canvas_state.snap_to_grid = !self.canvas_state.snap_to_grid;
        }
    }

    fn quick_pill_button(
        &self,
        ui: &mut egui::Ui,
        label: &str,
        selected: bool,
        is_horiz: bool,
        pal: &UiPalette,
    ) -> egui::Response {
        let font = FontId::monospace(TYPE_META);
        let text_galley =
            ui.painter()
                .layout_no_wrap(label.to_string(), font.clone(), pal.text_primary);
        let pill_w = if is_horiz {
            (text_galley.size().x + 14.0).max(28.0)
        } else {
            (text_galley.size().x + 10.0).clamp(38.0, VERTICAL_BAR_INNER_WIDTH)
        };
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(pill_w, 26.0), Sense::click());
        if ui.is_rect_visible(rect) {
            let hovered = resp.hovered();
            let txt_col = if selected {
                pal.accent_text
            } else if hovered {
                pal.text_primary
            } else {
                pal.btn_neutral_text
            };
            let bg = if selected {
                pal.accent_soft_bg
            } else if hovered {
                pal.btn_neutral_hover
            } else {
                pal.btn_neutral_bg
            };
            let border = Stroke::NONE;
            ui.painter()
                .rect(rect, RADIUS_MD, bg, border, StrokeKind::Inside);
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                label,
                font,
                txt_col,
            );
        }
        resp
    }

    fn quick_icon_chip(
        &self,
        ui: &mut egui::Ui,
        icon: Icon,
        active: bool,
        pal: &UiPalette,
        hover: &str,
    ) -> egui::Response {
        icons::icon_button(ui, pal, icon, active, Vec2::splat(28.0), 14.0).on_hover_text(hover)
    }
}

/// Menggambar ikon handle seret 6 titik secara vektor murni agar tidak pernah tampil kotak fallback font (`□`).
pub(crate) fn paint_drag_grip_icon(
    painter: &egui::Painter,
    rect: Rect,
    is_horiz: bool,
    color: Color32,
) {
    let center = rect.center();
    let (cols, rows): (usize, usize) = if is_horiz { (2, 3) } else { (3, 2) };
    let step = 4.2_f32;
    let radius = 1.35_f32;
    let start_x = center.x - ((cols - 1) as f32 * step) * 0.5;
    let start_y = center.y - ((rows - 1) as f32 * step) * 0.5;
    for r in 0..rows {
        for c in 0..cols {
            let pos = Pos2::new(start_x + c as f32 * step, start_y + r as f32 * step);
            painter.circle_filled(pos, radius, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::theme::SIDEBAR_EDITOR_WIDTH;
    use crate::model::{Notebook, PageTemplate};

    #[test]
    fn test_floating_tool_bar_4_sides_never_collide_with_side_pages_undo_or_zoom_pills() {
        let side_panel_rect =
            Rect::from_min_max(Pos2::ZERO, Pos2::new(SIDEBAR_EDITOR_WIDTH, 800.0));
        let cases = [
            (
                "normal",
                Rect::from_min_max(Pos2::new(0.0, 48.0), Pos2::new(1280.0, 800.0)),
                false,
            ),
            (
                "with_side_pages_and_zoom_expanded",
                Rect::from_min_max(
                    Pos2::new(SIDEBAR_EDITOR_WIDTH, 48.0),
                    Pos2::new(1280.0, 800.0),
                ),
                true,
            ),
            (
                "narrow_with_zoom_window",
                Rect::from_min_max(
                    Pos2::new(SIDEBAR_EDITOR_WIDTH, 48.0),
                    Pos2::new(720.0, 560.0),
                ),
                true,
            ),
        ];

        for (name, canvas_rect, zoom_expanded) in cases {
            let undo_pill = Rect::from_min_size(
                canvas_rect.left_top() + Vec2::new(12.0, 12.0),
                Vec2::new(208.0, 36.0),
            );
            let zoom_pill = Rect::from_min_size(
                canvas_rect.left_bottom() + Vec2::new(12.0, -48.0),
                Vec2::new(if zoom_expanded { 250.0 } else { 42.0 }, 36.0),
            );

            for dock in FloatingToolBarDock::ALL {
                let sz = if dock.is_horizontal() {
                    Vec2::new(420.0, 40.0)
                } else {
                    Vec2::new(62.0, 300.0)
                };
                let origin = compute_floating_tool_bar_origin(dock, canvas_rect, sz, zoom_expanded);
                let bar_rect = Rect::from_min_size(origin, sz);

                assert!(
                    canvas_rect.contains_rect(bar_rect),
                    "{name}/{dock:?}: bar {bar_rect:?} must stay inside canvas {canvas_rect:?}"
                );
                assert!(
                    !bar_rect.intersects(undo_pill),
                    "{name}/{dock:?}: bar {bar_rect:?} overlaps undo pill {undo_pill:?}"
                );
                assert!(
                    !bar_rect.intersects(zoom_pill),
                    "{name}/{dock:?}: bar {bar_rect:?} overlaps zoom pill {zoom_pill:?}"
                );
                if canvas_rect.left() >= SIDEBAR_EDITOR_WIDTH {
                    assert!(
                        !bar_rect.intersects(side_panel_rect),
                        "{name}/{dock:?}: bar {bar_rect:?} overlaps side pages"
                    );
                }
            }
        }
    }

    #[test]
    fn test_nearest_dock_side_detects_all_four_edges() {
        let canvas = Rect::from_min_max(
            Pos2::new(SIDEBAR_EDITOR_WIDTH, 50.0),
            Pos2::new(1280.0, 800.0),
        );
        assert_eq!(
            nearest_dock_side(Pos2::new(700.0, 75.0), canvas),
            FloatingToolBarDock::Top
        );
        assert_eq!(
            nearest_dock_side(Pos2::new(700.0, 775.0), canvas),
            FloatingToolBarDock::Bottom
        );
        assert_eq!(
            nearest_dock_side(Pos2::new(SIDEBAR_EDITOR_WIDTH + 20.0, 420.0), canvas),
            FloatingToolBarDock::Left
        );
        assert_eq!(
            nearest_dock_side(Pos2::new(1255.0, 420.0), canvas),
            FloatingToolBarDock::Right
        );
    }

    #[test]
    fn test_floating_tool_bar_renders_all_tools_toggle_and_no_popup_collision() {
        let ctx = egui::Context::default();
        let mut app = RustNotesApp::default();
        let nb = Notebook::new("Floating Bar Test", PageTemplate::Blank, Color32::WHITE);
        app.active_notebook_id = Some(nb.id.clone());
        app.library.notebooks = vec![nb];
        app.settings.floating_tool_bar_visible = true;
        app.show_thumbnail_sidebar = true;

        let all_tools = [
            ActiveTool::Pen,
            ActiveTool::Pencil,
            ActiveTool::Highlighter,
            ActiveTool::Eraser,
            ActiveTool::Shape(ShapeKind::Rectangle),
            ActiveTool::Connector,
            ActiveTool::Lasso,
            ActiveTool::Text,
            ActiveTool::StickyNote,
            ActiveTool::Equation,
            ActiveTool::Laser,
            ActiveTool::Hand,
        ];

        for dock in FloatingToolBarDock::ALL {
            app.settings.floating_tool_bar_dock = dock;
            app.floating_tool_bar_last_rect = None;
            for tool in all_tools {
                app.canvas_state.current_tool = tool;
                let _ = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(
                            Pos2::ZERO,
                            Vec2::new(1280.0, 800.0),
                        )),
                        ..Default::default()
                    },
                    |ctx| {
                        app.render_editor_view(ctx);
                    },
                );
                let rect = app
                    .floating_tool_bar_last_rect
                    .expect("floating bar rect must be recorded when visible");
                assert!(
                    rect.left() >= SIDEBAR_EDITOR_WIDTH,
                    "{dock:?}/{tool:?}: floating bar must never overlap open Side Pages (<{}px), got left={}",
                    SIDEBAR_EDITOR_WIDTH,
                    rect.left()
                );
            }
        }

        // Toggle sembunyikan bar
        app.settings.floating_tool_bar_visible = false;
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
                ..Default::default()
            },
            |ctx| {
                app.render_editor_view(ctx);
            },
        );
        assert!(app.floating_tool_bar_last_rect.is_none());

        // Nyalakan bar kembali bersamaan dengan pop-up & panel cari di kanan -> merender mulus tanpa tabrakan
        app.settings.floating_tool_bar_visible = true;
        app.settings.floating_tool_bar_dock = FloatingToolBarDock::Right;
        app.show_more_menu_popup = true;
        app.show_in_doc_search = true;
        let out = ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
                ..Default::default()
            },
            |ctx| {
                app.render_editor_view(ctx);
            },
        );
        assert!(!out.shapes.is_empty());
        assert!(app.floating_tool_bar_last_rect.is_some());
    }

    fn scan_shapes_for_grip(
        shape: &egui::Shape,
        bar_rect: Rect,
        circle_count: &mut usize,
        has_bad_glyph: &mut bool,
    ) {
        match shape {
            egui::Shape::Text(text_shape) => {
                let txt = text_shape.galley.text();
                if txt.contains('⋮') || txt.contains('⋯') {
                    *has_bad_glyph = true;
                }
            }
            egui::Shape::Circle(circle) => {
                if bar_rect.contains(circle.center) && circle.radius <= 2.0 {
                    *circle_count += 1;
                }
            }
            egui::Shape::Vec(children) => {
                for child in children {
                    scan_shapes_for_grip(child, bar_rect, circle_count, has_bad_glyph);
                }
            }
            _ => {}
        }
    }

    #[test]
    fn test_floating_tool_bar_drag_grip_uses_vector_dots_not_missing_unicode_glyphs() {
        let ctx = egui::Context::default();
        let mut app = RustNotesApp::default();
        let nb = Notebook::new("Grip Test", PageTemplate::Blank, Color32::WHITE);
        app.active_notebook_id = Some(nb.id.clone());
        app.library.notebooks = vec![nb];
        app.settings.floating_tool_bar_visible = true;

        for dock in [FloatingToolBarDock::Top, FloatingToolBarDock::Left] {
            app.settings.floating_tool_bar_dock = dock;
            app.floating_tool_bar_last_rect = None;
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
                ..Default::default()
            };
            let _ = ctx.run(raw.clone(), |ctx| {
                app.render_editor_view(ctx);
            });
            let out = ctx.run(raw, |ctx| {
                app.render_editor_view(ctx);
            });
            let bar_rect = app
                .floating_tool_bar_last_rect
                .expect("Floating bar rect must be recorded");
            let mut circle_count = 0usize;
            let mut has_bad_glyph = false;
            for clipped in &out.shapes {
                scan_shapes_for_grip(
                    &clipped.shape,
                    bar_rect,
                    &mut circle_count,
                    &mut has_bad_glyph,
                );
            }
            assert!(
                !has_bad_glyph,
                "{dock:?}: drag grip must not use unsupported Unicode glyphs (⋮ / ⋯)"
            );
            assert!(
                circle_count >= 6,
                "{dock:?}: drag grip must draw 6 vector circles inside {bar_rect:?}, got {circle_count}"
            );
        }
    }

    fn collect_vertical_bar_shapes(
        shape: &egui::Shape,
        bar_rect: Rect,
        texts: &mut Vec<(String, usize, f32)>,
        button_centers_x: &mut Vec<(Rect, f32)>,
    ) {
        match shape {
            egui::Shape::Text(text_shape) => {
                if bar_rect.contains(text_shape.pos) {
                    let txt = text_shape.galley.text().to_string();
                    let visual_center_x = text_shape.visual_bounding_rect().center().x;
                    texts.push((txt, text_shape.galley.rows.len(), visual_center_x));
                }
            }
            egui::Shape::Rect(rect_shape) => {
                let r = rect_shape.rect;
                if bar_rect.contains_rect(r)
                    && (24.0..=42.0).contains(&r.width())
                    && (20.0..=34.0).contains(&r.height())
                {
                    button_centers_x.push((r, r.center().x));
                }
            }
            egui::Shape::Vec(children) => {
                for child in children {
                    collect_vertical_bar_shapes(child, bar_rect, texts, button_centers_x);
                }
            }
            _ => {}
        }
    }

    #[test]
    fn test_floating_tool_bar_vertical_pills_single_line_and_centered() {
        let ctx = egui::Context::default();
        let mut app = RustNotesApp::default();
        let nb = Notebook::new("Vertical Layout Test", PageTemplate::Blank, Color32::WHITE);
        app.active_notebook_id = Some(nb.id.clone());
        app.library.notebooks = vec![nb];
        app.settings.floating_tool_bar_visible = true;
        app.canvas_state.current_tool = ActiveTool::Pen;

        for dock in [FloatingToolBarDock::Left, FloatingToolBarDock::Right] {
            app.settings.floating_tool_bar_dock = dock;
            app.floating_tool_bar_last_rect = None;
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 800.0))),
                ..Default::default()
            };
            let _ = ctx.run(raw.clone(), |ctx| {
                app.render_editor_view(ctx);
            });
            let out = ctx.run(raw, |ctx| {
                app.render_editor_view(ctx);
            });
            let bar_rect = app
                .floating_tool_bar_last_rect
                .expect("vertical floating bar rect must be recorded");
            let mut texts = Vec::new();
            let mut button_centers_x = Vec::new();
            for clipped in &out.shapes {
                collect_vertical_bar_shapes(
                    &clipped.shape,
                    bar_rect,
                    &mut texts,
                    &mut button_centers_x,
                );
            }

            let expected_widths: Vec<String> = app
                .settings
                .pen_widths
                .iter()
                .copied()
                .take(4)
                .map(|w| format!("{w:.1}"))
                .collect();
            for w_lbl in &expected_widths {
                let found = texts
                    .iter()
                    .find(|(t, _, _)| t == w_lbl)
                    .unwrap_or_else(|| panic!("{dock:?}: width pill {w_lbl} must render"));
                assert_eq!(
                    found.1, 1,
                    "{dock:?}: width pill {w_lbl} wrapped into {} lines instead of 1",
                    found.1
                );
                assert!(
                    (found.2 - bar_rect.center().x).abs() <= 2.5,
                    "{dock:?}: width text {w_lbl} x={} not centered in bar center {}",
                    found.2,
                    bar_rect.center().x
                );
            }

            assert!(
                button_centers_x.len() >= 10,
                "{dock:?}: expected vertical control rects, got {}",
                button_centers_x.len()
            );
            for (r, cx) in &button_centers_x {
                assert!(
                    (cx - bar_rect.center().x).abs() <= 2.0,
                    "{dock:?}: control rect {r:?} center x={cx} is off-center from bar center {}",
                    bar_rect.center().x
                );
            }
        }
    }
}
