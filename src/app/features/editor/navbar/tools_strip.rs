use super::paint_rainbow_circle;
use crate::app::state::RustNotesApp;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{self, RADIUS_MD, ROW_COMPACT, SPACE_XS, TYPE_META, UiPalette};
use crate::canvas::{ActiveTool, rainbow_laser_color, tessellate_laser_neon_beam};
use crate::model::{LaserColorMode, ShapeKind};
use eframe::egui::{
    self, Button, Color32, FontId, Pos2, RichText, Sense, Stroke, StrokeKind, Vec2,
};

impl RustNotesApp {
    pub(super) fn render_editor_tools_strip(
        &mut self,
        ui: &mut egui::Ui,
        nb_idx: usize,
        navbar_palette: &UiPalette,
    ) {
        let lang = self.settings.language;
        let palette = *navbar_palette;
        let active_shape_kind = match self.canvas_state.current_tool {
            ActiveTool::Shape(k) => k,
            _ => ShapeKind::Rectangle,
        };
        let tools = [
            (ActiveTool::Pen, Icon::Pen),
            (ActiveTool::Pencil, Icon::Pencil),
            (ActiveTool::Highlighter, Icon::Highlighter),
            (ActiveTool::Eraser, Icon::Eraser),
            (ActiveTool::Shape(active_shape_kind), Icon::Shapes),
            (ActiveTool::Connector, Icon::Connector),
            (ActiveTool::Lasso, Icon::Lasso),
            (ActiveTool::Text, Icon::TypeText),
            (ActiveTool::StickyNote, Icon::StickyNote),
            (ActiveTool::Equation, Icon::Sigma),
            (ActiveTool::Laser, Icon::Laser),
            (ActiveTool::Hand, Icon::Hand),
        ];

        for (tool_var, icon) in tools {
            let is_sel = match (self.canvas_state.current_tool, tool_var) {
                (ActiveTool::Shape(_), ActiveTool::Shape(_)) => true,
                (a, b) => a == b,
            };
            let resp = icons::icon_button(ui, &palette, icon, is_sel, Vec2::splat(30.0), 15.0)
                .on_hover_ui(|ui| {
                    ui.label(self.tool_hover_text(tool_var));
                });

            if resp.clicked() {
                if tool_var == ActiveTool::Equation {
                    self.canvas_state.current_tool = ActiveTool::Equation;
                    self.canvas_state.show_equation_dialog = true;
                    self.canvas_state.editing_equation_id = None;
                    self.canvas_state.equation_latex_buffer.clear();
                    self.canvas_state.equation_target_page_id = self.library.notebooks[nb_idx]
                        .pages
                        .get(self.current_page_index)
                        .map(|p| p.id.clone());
                    self.show_tool_popup = false;
                } else if is_sel {
                    self.show_tool_popup = !self.show_tool_popup;
                    self.show_more_menu_popup = false;
                    self.show_doc_title_popup = false;
                } else {
                    self.canvas_state.current_tool = tool_var;
                }
            }
        }

        // Insert Image
        if icons::icon_button(ui, &palette, Icon::Image, false, Vec2::splat(30.0), 15.0)
            .on_hover_text(lang.tr("Sisipkan Gambar ke Halaman", "Insert Image to Page"))
            .clicked()
            && let Some(path) = rfd::FileDialog::new()
                .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
                .pick_file()
            && let Ok(bytes) = std::fs::read(&path)
        {
            let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("png");
            if self.insert_image_to_page(nb_idx, self.current_page_index, &bytes, ext, None) {
                self.set_toast_success(
                    lang.tr("Gambar disisipkan ke halaman", "Image inserted onto page"),
                );
            }
        }

        // Active Stroke & Color Pop-up Pill (`● 3.0 px ▾`)
        let (sw_rect, sw_resp) =
            ui.allocate_exact_size(Vec2::new(84.0, ROW_COMPACT), Sense::click());
        let open = self.show_tool_popup;
        let hovered = sw_resp.hovered();
        let pill_bg = if open {
            palette.accent_soft_bg
        } else if hovered {
            palette.btn_neutral_hover
        } else {
            palette.btn_neutral_bg
        };
        let pill_stroke = Stroke::NONE;
        let pill_fg = if open {
            palette.accent_text
        } else {
            palette.text_primary
        };
        ui.painter()
            .rect(sw_rect, RADIUS_MD, pill_bg, pill_stroke, StrokeKind::Inside);
        let dot_center = Pos2::new(sw_rect.left() + 13.0, sw_rect.center().y);
        if self.canvas_state.current_tool == ActiveTool::Laser {
            if self.canvas_state.laser_color_mode == LaserColorMode::Rainbow {
                paint_rainbow_circle(
                    ui.painter(),
                    dot_center,
                    6.5,
                    Stroke::new(1.0_f32, palette.border_strong),
                );
            } else {
                ui.painter().circle(
                    dot_center,
                    6.5,
                    self.canvas_state.laser_color,
                    Stroke::new(1.0_f32, palette.border_strong),
                );
            }
            let pill_label = if self.canvas_state.laser_color_mode == LaserColorMode::Rainbow {
                "RGB"
            } else {
                "Laser"
            };
            ui.painter().text(
                Pos2::new(sw_rect.left() + 24.0, sw_rect.center().y),
                egui::Align2::LEFT_CENTER,
                pill_label,
                FontId::monospace(TYPE_META),
                pill_fg,
            );
        } else {
            ui.painter().circle(
                dot_center,
                6.5,
                self.canvas_state.stroke_color,
                Stroke::new(1.0_f32, palette.border_strong),
            );
            ui.painter().text(
                Pos2::new(sw_rect.left() + 24.0, sw_rect.center().y),
                egui::Align2::LEFT_CENTER,
                format!("{:.1} px", self.canvas_state.stroke_width),
                FontId::monospace(TYPE_META),
                pill_fg,
            );
        }
        icons::paint_icon(
            ui.painter(),
            Pos2::new(sw_rect.right() - 10.0, sw_rect.center().y),
            11.0,
            palette.text_muted,
            Icon::ChevronDown,
        );
        if sw_resp
            .on_hover_text(lang.tr(
                "Pengaturan ketebalan pena, warna & opsi alat",
                "Stroke width, color palette & tool options",
            ))
            .clicked()
        {
            self.show_tool_popup = !self.show_tool_popup;
            self.show_more_menu_popup = false;
            self.show_doc_title_popup = false;
        }
    }

    /// Merender pengaturan khusus Penunjuk Laser (mode Solid/Rainbow, pratinjau langsung, preset & picker warna).
    pub(super) fn render_laser_tool_settings(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        palette: &UiPalette,
    ) {
        let lang = self.settings.language;
        ui.label(
            theme::ui_medium(
                ctx,
                lang.tr("Warna Penunjuk Laser", "Laser Pointer Color"),
                TYPE_META,
            )
            .color(palette.text_secondary),
        );

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = SPACE_XS;
            let modes = [
                (LaserColorMode::Solid, lang.tr("Solid", "Solid")),
                (LaserColorMode::Rainbow, lang.tr("Pelangi", "Rainbow")),
            ];
            for (mode, label) in modes {
                let is_sel = self.canvas_state.laser_color_mode == mode;
                let btn = Button::new(RichText::new(label).size(TYPE_META).color(if is_sel {
                    palette.accent_text
                } else {
                    palette.btn_neutral_text
                }))
                .fill(if is_sel {
                    palette.accent_soft_bg
                } else {
                    palette.btn_neutral_bg
                })
                .stroke(Stroke::NONE)
                .corner_radius(RADIUS_MD)
                .min_size(Vec2::new(82.0, 28.0));
                if ui.add(btn).clicked() {
                    self.settings.laser_color_mode = mode;
                    self.canvas_state.laser_color_mode = mode;
                    self.persist_settings();
                }
            }
        });

        // Pratinjau efek neon laser langsung pada latar gelap kontras tinggi agar berkas laser terbaca jelas
        let (preview_rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::hover());
        let p = ui.painter_at(preview_rect);
        let stage_bg = if palette.is_dark {
            palette.bg_input
        } else {
            Color32::from_rgb(28, 32, 42)
        };
        p.rect_filled(preview_rect, RADIUS_MD, stage_bg);
        p.rect_stroke(
            preview_rect,
            RADIUS_MD,
            Stroke::new(1.0_f32, palette.border_subtle),
            StrokeKind::Inside,
        );
        let pad_x = 18.0;
        let x0 = preview_rect.left() + pad_x;
        let x1 = (preview_rect.right() - pad_x).max(x0 + 20.0);
        let cy = preview_rect.center().y;
        let preview_pts: Vec<Pos2> = (0..=16)
            .map(|i| {
                let t = i as f32 / 16.0;
                let x = x0 + (x1 - x0) * t;
                let y = cy + (t * std::f32::consts::TAU).sin() * 5.0;
                Pos2::new(x, y)
            })
            .collect();
        let time_secs = ctx.input(|i| i.time) as f32;
        let preview_mesh = match self.canvas_state.laser_color_mode {
            LaserColorMode::Solid => {
                let c = self.canvas_state.laser_color;
                let rgb = (c.r(), c.g(), c.b());
                tessellate_laser_neon_beam(&preview_pts, 0.72, 1.0, |_| rgb)
            }
            LaserColorMode::Rainbow => {
                ctx.request_repaint_after(std::time::Duration::from_millis(50));
                tessellate_laser_neon_beam(&preview_pts, 0.72, 1.0, |arc| {
                    let c = rainbow_laser_color(arc, time_secs, 255);
                    (c.r(), c.g(), c.b())
                })
            }
        };
        p.add(preview_mesh);

        ui.add_space(SPACE_XS);
        let neon_presets: [(Color32, &str); 8] = [
            (Color32::from_rgb(255, 0, 35), "Neon Red"),
            (Color32::from_rgb(0, 212, 255), "Electric Cyan"),
            (Color32::from_rgb(24, 232, 90), "Neon Green"),
            (Color32::from_rgb(255, 213, 0), "Solar Yellow"),
            (Color32::from_rgb(176, 66, 255), "Neon Purple"),
            (Color32::from_rgb(255, 46, 184), "Hot Pink"),
            (Color32::from_rgb(255, 106, 0), "Vivid Orange"),
            (Color32::from_rgb(41, 121, 255), "Royal Blue"),
        ];

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = SPACE_XS;
            for (preset_col, preset_name) in neon_presets {
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::click());
                let is_sel = self.canvas_state.laser_color_mode == LaserColorMode::Solid
                    && self.canvas_state.laser_color == preset_col;
                let stroke = if is_sel {
                    Stroke::new(2.0_f32, palette.border_accent)
                } else {
                    Stroke::new(1.0_f32, palette.border_strong)
                };
                ui.painter_at(rect)
                    .rect(rect, 11.0, preset_col, stroke, StrokeKind::Outside);
                if resp.on_hover_text(preset_name).clicked() {
                    self.canvas_state.laser_color = preset_col;
                    self.canvas_state.laser_color_mode = LaserColorMode::Solid;
                    self.settings.laser_color = preset_col.into();
                    self.settings.laser_color_mode = LaserColorMode::Solid;
                    self.persist_settings();
                }
            }

            // Swatch cepat untuk mode Rainbow
            let (rb_rect, rb_resp) = ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::click());
            let is_rb = self.canvas_state.laser_color_mode == LaserColorMode::Rainbow;
            let rb_stroke = if is_rb {
                Stroke::new(2.0_f32, palette.border_accent)
            } else {
                Stroke::new(1.0_f32, palette.border_strong)
            };
            paint_rainbow_circle(&ui.painter_at(rb_rect), rb_rect.center(), 9.5, rb_stroke);
            if rb_resp
                .on_hover_text(lang.tr("Mode Pelangi (Rainbow)", "Rainbow Spectrum Mode"))
                .clicked()
            {
                self.canvas_state.laser_color_mode = LaserColorMode::Rainbow;
                self.settings.laser_color_mode = LaserColorMode::Rainbow;
                self.persist_settings();
            }

            let mut custom_laser = self.canvas_state.laser_color;
            if ui
                .color_edit_button_srgba(&mut custom_laser)
                .on_hover_text(lang.tr("Pilih warna laser kustom", "Pick custom laser color"))
                .changed()
            {
                self.canvas_state.laser_color = custom_laser;
                self.canvas_state.laser_color_mode = LaserColorMode::Solid;
                self.settings.laser_color = custom_laser.into();
                self.settings.laser_color_mode = LaserColorMode::Solid;
                self.persist_settings();
            }
        });
    }
}
