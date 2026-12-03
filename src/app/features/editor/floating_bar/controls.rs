use crate::app::features::editor::navbar::paint_rainbow_circle;
use crate::app::state::RustNotesApp;
use crate::app::types::ViewMode;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{self, SPACE_XS, TYPE_META, UiPalette};
use crate::canvas::{ActiveTool, EraserMode};
use crate::model::{FontFamilyPreset, LaserColorMode, LassoSelectionMode, ShapeKind, TextAlign};
use eframe::egui::{self, Color32, Sense, Stroke, Vec2};

impl RustNotesApp {
    pub(super) fn render_floating_bar_tool_controls(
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
}
