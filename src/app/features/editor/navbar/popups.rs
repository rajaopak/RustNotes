use crate::app::state::RustNotesApp;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{self, RADIUS_MD, SPACE_MD, SPACE_SM, SPACE_XS, TYPE_META, UiPalette};
use crate::canvas::{ActiveTool, EraserMode};
use crate::model::ShapeKind;
use eframe::egui::{self, Align, Button, Layout, RichText, Sense, Stroke, StrokeKind, Vec2};

impl RustNotesApp {
    /// Render pop-up navbar (`Info Dokumen`, `Pengaturan Alat & Palet`, `More Menu`) pada lapisan atas
    /// setelah kanvas dan Floating Quick Tool Bar agar tidak pernah tertutup floating bar.
    pub(crate) fn render_navbar_popups(&mut self, ctx: &egui::Context, nb_idx: usize) {
        let Some(nb) = self.library.notebooks.get(nb_idx) else {
            return;
        };
        let notebook_id = nb.id.clone();
        self.render_doc_title_popup(ctx, nb_idx, &notebook_id);
        self.render_tool_popup(ctx, nb_idx, &notebook_id);
        self.render_more_menu_popup(ctx, nb_idx, &notebook_id);
    }

    fn render_doc_title_popup(&mut self, ctx: &egui::Context, nb_idx: usize, notebook_id: &str) {
        let lang = self.settings.language;
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        if self.show_doc_title_popup {
            egui::Window::new(lang.tr("Info & Judul Dokumen", "Document Title & Info"))
                .id(egui::Id::new("goodnotes_doc_title_popup"))
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .anchor(
                    egui::Align2::LEFT_TOP,
                    [44.0, self.editor_navbar_inset() + 4.0],
                )
                .frame(theme::floating_card_frame(&palette))
                .show(ctx, |ui| {
                    ui.set_width(300.0);
                    ui.label(
                        theme::ui_medium(
                            ctx,
                            lang.tr("Judul Catatan", "Notebook Title"),
                            TYPE_META,
                        )
                        .color(palette.text_muted),
                    );
                    ui.add_space(SPACE_XS);
                    if ui
                        .text_edit_singleline(&mut self.library.notebooks[nb_idx].title)
                        .changed()
                    {
                        self.mark_dirty(notebook_id);
                    }
                    ui.add_space(SPACE_SM);
                    let page_cnt = self.library.notebooks[nb_idx].pages.len();
                    let cur_p = &self.library.notebooks[nb_idx].pages[self.current_page_index];
                    ui.label(
                        RichText::new(format!(
                            "{}: {} {} {} ({:.0} × {:.0} pt, {})",
                            lang.tr("Halaman aktif", "Active page"),
                            self.current_page_index + 1,
                            lang.tr("dari", "of"),
                            page_cnt,
                            cur_p.width,
                            cur_p.height,
                            cur_p.template.name_tr(lang)
                        ))
                        .size(TYPE_META)
                        .color(palette.text_secondary),
                    );
                    ui.add_space(SPACE_MD);
                    ui.separator();
                    ui.add_space(SPACE_SM);
                    ui.horizontal(|ui| {
                        if icons::icon_text_button(
                            ui,
                            &palette,
                            Icon::Sliders,
                            lang.tr("Ukuran Kertas...", "Paper Size..."),
                            false,
                            148.0,
                        )
                        .clicked()
                        {
                            self.show_doc_title_popup = false;
                            self.open_page_resize_modal(nb_idx, self.current_page_index);
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if theme::secondary_action_button(
                                ui,
                                &palette,
                                lang.tr("Tutup", "Close"),
                                72.0,
                            )
                            .clicked()
                            {
                                self.show_doc_title_popup = false;
                            }
                        });
                    });
                });
        }
    }

    fn render_tool_popup(&mut self, ctx: &egui::Context, nb_idx: usize, notebook_id: &str) {
        let lang = self.settings.language;
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        if self.show_tool_popup {
            let top_y = if self.settings.floating_tool_bar_visible
                && self.settings.floating_tool_bar_dock == crate::model::FloatingToolBarDock::Top
            {
                self.editor_navbar_inset() + 48.0
            } else {
                self.editor_navbar_inset() + 4.0
            };
            egui::Window::new(lang.tr("Pengaturan Alat & Palet", "Tool & Palette Settings"))
                .id(egui::Id::new("goodnotes_tool_popup"))
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_TOP, [0.0, top_y])
                .frame(theme::floating_card_frame(&palette))
                .show(ctx, |ui| {
                    ui.set_width(368.0);
                    ui.spacing_mut().item_spacing.y = SPACE_SM;

                    if self.canvas_state.current_tool == ActiveTool::Laser {
                        self.render_laser_tool_settings(ui, ctx, &palette);
                        ui.separator();
                    }

                    // Ketebalan Goresan (Stroke Width Presets + Slider)
                    ui.label(
                        theme::ui_medium(
                            ctx,
                            lang.tr("Ketebalan Goresan", "Stroke Width"),
                            TYPE_META,
                        )
                        .color(palette.text_secondary),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = SPACE_XS;
                        let mut remove_width_idx = None;
                        let widths = self.settings.pen_widths.clone();
                        for (idx, &w) in widths.iter().enumerate() {
                            let is_sel = (self.canvas_state.stroke_width - w).abs() < 0.1;
                            let btn = Button::new(
                                theme::ui_mono(format!("{w:.1} px"), TYPE_META).color(if is_sel {
                                    palette.accent_text
                                } else {
                                    palette.btn_neutral_text
                                }),
                            )
                            .fill(if is_sel {
                                palette.accent_soft_bg
                            } else {
                                palette.btn_neutral_bg
                            })
                            .stroke(Stroke::NONE)
                            .corner_radius(RADIUS_MD)
                            .min_size(Vec2::new(56.0, 28.0));
                            let resp = ui.add(btn);
                            if resp.clicked() {
                                self.canvas_state.stroke_width = w;
                            }
                            if resp.secondary_clicked() && self.settings.pen_widths.len() > 1 {
                                remove_width_idx = Some(idx);
                            }
                            resp.on_hover_text(lang.tr(
                                "Klik kiri: pilih ketebalan | Klik kanan: hapus preset",
                                "Left-click: pick width | Right-click: remove preset",
                            ));
                        }
                        if let Some(rem) = remove_width_idx {
                            self.settings.pen_widths.remove(rem);
                            self.persist_settings();
                        }
                        if icons::icon_button(
                            ui,
                            &palette,
                            Icon::Plus,
                            false,
                            Vec2::splat(28.0),
                            13.0,
                        )
                        .on_hover_text(lang.tr(
                            "Tambah preset ketebalan (+2.0 px)",
                            "Add width preset (+2.0 px)",
                        ))
                        .clicked()
                        {
                            let next_w = (self.settings.pen_widths.last().copied().unwrap_or(2.0)
                                + 2.0)
                                .min(24.0);
                            if !self
                                .settings
                                .pen_widths
                                .iter()
                                .any(|&x| (x - next_w).abs() < 0.1)
                            {
                                self.settings.pen_widths.push(next_w);
                                self.persist_settings();
                            }
                        }
                    });
                    ui.add(
                        egui::Slider::new(&mut self.canvas_state.stroke_width, 0.5..=28.0)
                            .text("px"),
                    );

                    ui.separator();

                    // Gaya Garis (Stroke Style: Solid, Dashed, DashDot, Dotted)
                    ui.label(
                        theme::ui_medium(ctx, lang.tr("Gaya Garis", "Stroke Style"), TYPE_META)
                            .color(palette.text_secondary),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = SPACE_XS;
                        for style in crate::model::StrokeStyle::ALL {
                            let is_sel = self.canvas_state.stroke_style == style;
                            let btn = Button::new(
                                RichText::new(style.name_tr(lang)).size(TYPE_META).color(
                                    if is_sel {
                                        palette.accent_text
                                    } else {
                                        palette.btn_neutral_text
                                    },
                                ),
                            )
                            .fill(if is_sel {
                                palette.accent_soft_bg
                            } else {
                                palette.btn_neutral_bg
                            })
                            .stroke(Stroke::NONE)
                            .corner_radius(RADIUS_MD)
                            .min_size(Vec2::new(68.0, 28.0));
                            if ui.add(btn).clicked() {
                                self.canvas_state.stroke_style = style;
                                if let Some(nb_id) = &self.active_notebook_id
                                    && let Some(nb) =
                                        self.library.notebooks.iter_mut().find(|n| &n.id == nb_id)
                                    && let Some(page) = nb.pages.get_mut(self.current_page_index)
                                {
                                    let mut changed = false;
                                    for obj in &mut page.objects {
                                        if self
                                            .canvas_state
                                            .selected_ids
                                            .contains(&obj.id().to_string())
                                            && let crate::model::DrawObject::Stroke {
                                                style: stroke_st,
                                                ..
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
                    });

                    ui.separator();

                    // Palet Warna (Color Swatches + Color Picker)
                    ui.label(
                        theme::ui_medium(ctx, lang.tr("Palet Warna", "Color Swatches"), TYPE_META)
                            .color(palette.text_secondary),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = SPACE_XS;
                        let mut remove_swatch_idx = None;
                        let swatches = self.settings.color_swatches.clone();
                        for (idx, c_data) in swatches.iter().enumerate() {
                            let c = c_data.to_color32();
                            let (rect, resp) =
                                ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::click());
                            let stroke = if self.canvas_state.stroke_color == c {
                                Stroke::new(2.0_f32, palette.border_accent)
                            } else {
                                Stroke::new(1.0_f32, palette.border_strong)
                            };
                            ui.painter_at(rect)
                                .rect(rect, 11.0, c, stroke, StrokeKind::Outside);
                            if resp.clicked() {
                                self.canvas_state.stroke_color = c;
                            }
                            if resp.secondary_clicked() && self.settings.color_swatches.len() > 1 {
                                remove_swatch_idx = Some(idx);
                            }
                            resp.on_hover_text(lang.tr(
                                "Klik kiri: pilih warna | Klik kanan: hapus swatch",
                                "Left-click: pick color | Right-click: remove swatch",
                            ));
                        }
                        if let Some(rem) = remove_swatch_idx {
                            self.settings.color_swatches.remove(rem);
                            self.persist_settings();
                        }
                        ui.color_edit_button_srgba(&mut self.canvas_state.stroke_color);
                        if icons::icon_text_button(
                            ui,
                            &palette,
                            Icon::Plus,
                            lang.tr("Simpan", "Save"),
                            false,
                            72.0,
                        )
                        .on_hover_text(lang.tr(
                            "Simpan warna aktif ke palet swatch",
                            "Save active color to swatch palette",
                        ))
                        .clicked()
                        {
                            let new_sw: crate::model::ColorData =
                                self.canvas_state.stroke_color.into();
                            if !self.settings.color_swatches.contains(&new_sw) {
                                self.settings.color_swatches.push(new_sw);
                                self.persist_settings();
                            }
                        }
                    });

                    // Opsi Spesifik Bentuk Geometri (Shapes)
                    if matches!(self.canvas_state.current_tool, ActiveTool::Shape(_)) {
                        ui.separator();
                        ui.label(
                            theme::ui_medium(ctx, lang.tr("Jenis Bentuk", "Shape Type"), TYPE_META)
                                .color(palette.text_secondary),
                        );
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;
                            let scalene_preset = ShapeKind::ScaleneTriangle {
                                u0: 0.22,
                                v0: 0.0,
                                u1: 1.0,
                                v1: 0.72,
                                u2: 0.0,
                                v2: 1.0,
                            };
                            let shapes = [
                                (
                                    ShapeKind::Rectangle,
                                    Icon::ShapeRect,
                                    lang.tr("Persegi", "Rectangle"),
                                ),
                                (
                                    ShapeKind::Parallelogram,
                                    Icon::ShapeParallelogram,
                                    lang.tr("Jajar Genjang", "Parallelogram"),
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
                                    lang.tr("Sama Kaki", "Isosceles"),
                                ),
                                (
                                    ShapeKind::RightTriangle,
                                    Icon::ShapeRightTriangle,
                                    lang.tr("Siku-Siku", "Right Triangle"),
                                ),
                                (
                                    scalene_preset,
                                    Icon::ShapeTriangle,
                                    lang.tr("Sembarang", "Scalene"),
                                ),
                            ];
                            for (kind, icon, name) in shapes {
                                let is_sel = match (self.canvas_state.current_tool, kind) {
                                    (
                                        ActiveTool::Shape(ShapeKind::ScaleneTriangle { .. }),
                                        ShapeKind::ScaleneTriangle { .. },
                                    ) => true,
                                    (ActiveTool::Shape(cur), k) => cur == k,
                                    _ => false,
                                };
                                if icons::icon_text_button(ui, &palette, icon, name, is_sel, 96.0)
                                    .clicked()
                                {
                                    self.canvas_state.current_tool = ActiveTool::Shape(kind);
                                }
                            }
                        });

                        ui.add_space(SPACE_XS);
                        ui.label(
                            theme::ui_medium(
                                ctx,
                                lang.tr("Templat Diagram Awal", "Starter Diagram Templates"),
                                TYPE_META,
                            )
                            .color(palette.text_secondary),
                        );
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;
                            for kind in crate::geometry::DiagramStarterKind::ALL {
                                let btn = Button::new(
                                    RichText::new(kind.title_tr(lang))
                                        .size(TYPE_META)
                                        .color(palette.btn_neutral_text),
                                )
                                .fill(palette.btn_neutral_bg)
                                .stroke(Stroke::NONE)
                                .corner_radius(RADIUS_MD)
                                .min_size(Vec2::new(100.0, 28.0));
                                if ui
                                    .add(btn)
                                    .on_hover_text(kind.description_tr(lang))
                                    .clicked()
                                {
                                    let cur_p = &self.library.notebooks[nb_idx].pages
                                        [self.current_page_index];
                                    let new_objs = crate::geometry::generate_diagram_starter(
                                        kind,
                                        cur_p.width,
                                        cur_p.height,
                                    );
                                    let added_count = new_objs.len();
                                    self.canvas_state.push_undo(&cur_p.id, &cur_p.objects);
                                    let new_ids =
                                        new_objs.iter().map(|o| o.id().to_string()).collect();
                                    self.library.notebooks[nb_idx].pages[self.current_page_index]
                                        .objects
                                        .extend(new_objs);
                                    self.canvas_state.selected_ids = new_ids;
                                    self.canvas_state.current_tool = ActiveTool::Lasso;
                                    self.canvas_state.mesh_cache.clear();
                                    self.canvas_state.spatial_grid.rebuild(
                                        &self.library.notebooks[nb_idx].pages
                                            [self.current_page_index]
                                            .objects,
                                    );
                                    self.mark_dirty(notebook_id);
                                    self.set_toast_success(format!(
                                        "{} {} ({} {})",
                                        lang.tr("Templat disisipkan:", "Inserted template:"),
                                        kind.title_tr(lang),
                                        added_count,
                                        lang.tr("objek", "objects")
                                    ));
                                    self.show_tool_popup = false;
                                }
                            }
                        });
                    }

                    // Opsi Spesifik Penghapus (Eraser Mode)
                    if self.canvas_state.current_tool == ActiveTool::Eraser {
                        ui.separator();
                        ui.label(
                            theme::ui_medium(
                                ctx,
                                lang.tr("Mode Penghapus", "Eraser Mode"),
                                TYPE_META,
                            )
                            .color(palette.text_secondary),
                        );
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;
                            let modes = [
                                (
                                    EraserMode::Partial,
                                    Icon::EraserPartial,
                                    lang.tr("Parsial", "Partial Stroke"),
                                ),
                                (
                                    EraserMode::WholeStroke,
                                    Icon::EraserWhole,
                                    lang.tr("Utuh", "Whole Stroke"),
                                ),
                            ];
                            for (mode, icon, label) in modes {
                                let is_sel = self.canvas_state.eraser_mode == mode;
                                if icons::icon_text_button(ui, &palette, icon, label, is_sel, 110.0)
                                    .clicked()
                                {
                                    self.canvas_state.eraser_mode = mode;
                                }
                            }
                        });
                    }

                    // Opsi Spesifik Lasso
                    if self.canvas_state.current_tool == ActiveTool::Lasso {
                        ui.separator();
                        ui.label(
                            theme::ui_medium(
                                ctx,
                                lang.tr("Mode Seleksi Lasso", "Lasso Selection Mode"),
                                TYPE_META,
                            )
                            .color(palette.text_secondary),
                        );
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = SPACE_XS;
                            for mode in crate::model::LassoSelectionMode::ALL {
                                let is_sel = self.canvas_state.lasso_selection_mode == mode;
                                let icon = match mode {
                                    crate::model::LassoSelectionMode::Containment => {
                                        Icon::LassoContain
                                    }
                                    crate::model::LassoSelectionMode::Intersection => {
                                        Icon::LassoIntersect
                                    }
                                };
                                if icons::icon_text_button(
                                    ui,
                                    &palette,
                                    icon,
                                    mode.label_tr(lang),
                                    is_sel,
                                    110.0,
                                )
                                .clicked()
                                {
                                    self.canvas_state.lasso_selection_mode = mode;
                                }
                            }
                        });
                    }

                    // Otomatis Koreksi Bentuk (Hold-to-Snap)
                    ui.separator();
                    if ui
                        .checkbox(
                            &mut self.settings.auto_shape_enabled,
                            lang.tr(
                                "Otomatis koreksi bentuk (Hold-to-Snap)",
                                "Auto-convert shapes (Hold-to-Snap)",
                            ),
                        )
                        .changed()
                    {
                        self.canvas_state.auto_shape_enabled = self.settings.auto_shape_enabled;
                        self.persist_settings();
                    }

                    // Snapping Options (Smart Guides & Snap to Grid)
                    if ui
                        .checkbox(
                            &mut self.canvas_state.smart_guides,
                            lang.tr("Garis pemandu magnetik", "Smart alignment guides"),
                        )
                        .changed()
                        && !self.canvas_state.smart_guides
                    {
                        self.canvas_state.active_alignment_guides.clear();
                    }
                    ui.checkbox(
                        &mut self.canvas_state.snap_to_grid,
                        lang.tr("Tempel ke kisi kertas", "Snap to grid"),
                    );

                    ui.separator();
                    ui.horizontal(|ui| {
                        if icons::icon_text_button(
                            ui,
                            &palette,
                            Icon::Keyboard,
                            lang.tr("Pintasan Keyboard...", "Keyboard Shortcuts..."),
                            false,
                            164.0,
                        )
                        .clicked()
                        {
                            self.show_tool_popup = false;
                            self.show_shortcut_modal = true;
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if theme::primary_action_button(
                                ui,
                                &palette,
                                lang.tr("Selesai", "Done"),
                                76.0,
                            )
                            .clicked()
                            {
                                self.show_tool_popup = false;
                            }
                        });
                    });
                });
        }
    }
}
