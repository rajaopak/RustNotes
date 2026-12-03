use crate::app::state::RustNotesApp;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{
    self, RADIUS_SM, SPACE_SM, SPACE_XS, TYPE_META, TYPE_SECONDARY, UiPalette,
};
use crate::model::{AppLanguage, ShapeKind};
use crate::storage::{app_storage_dir, export_notebook_to_pdf};
use eframe::egui::{
    self, Align, Color32, FontId, Layout, Pos2, Rect, ScrollArea, Sense, Stroke, StrokeKind, Vec2,
};

impl RustNotesApp {
    pub(super) fn render_sidebar_thumbnails_tab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        nb_idx: usize,
        notebook_id: &str,
        palette: UiPalette,
        lang: AppLanguage,
    ) {
        let page_count = self.library.notebooks[nb_idx].pages.len();
        ui.horizontal(|ui| {
            ui.set_height(28.0);
            ui.spacing_mut().item_spacing.x = SPACE_XS;
            if self.thumb_select_mode {
                ui.label(
                    theme::ui_medium(
                        ctx,
                        format!(
                            "{} {}",
                            self.thumb_selected_pages.len(),
                            lang.tr("dipilih", "selected")
                        ),
                        TYPE_SECONDARY,
                    )
                    .color(palette.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icons::icon_button(ui, &palette, Icon::Close, false, Vec2::splat(28.0), 13.0)
                        .on_hover_text(lang.tr("Batal mode seleksi", "Exit selection mode"))
                        .clicked()
                    {
                        self.thumb_select_mode = false;
                        self.thumb_selected_pages.clear();
                    }
                    if icons::icon_text_button(
                        ui,
                        &palette,
                        Icon::Check,
                        lang.tr("Semua", "All"),
                        false,
                        72.0,
                    )
                    .on_hover_text(lang.tr("Pilih semua halaman", "Select all pages"))
                    .clicked()
                    {
                        for i in 0..page_count {
                            self.thumb_selected_pages.insert(i);
                        }
                    }
                });
            } else {
                ui.label(
                    theme::ui_medium(ctx, lang.tr("Pratinjau", "Thumbnails"), TYPE_SECONDARY)
                        .color(palette.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icons::icon_button(
                        ui,
                        &palette,
                        Icon::FilePlus,
                        false,
                        Vec2::splat(28.0),
                        14.0,
                    )
                    .on_hover_text(lang.tr("Tambah halaman baru", "Add new page"))
                    .clicked()
                    {
                        self.open_add_page_modal(nb_idx);
                    }
                    if icons::icon_button(
                        ui,
                        &palette,
                        Icon::CheckSquare,
                        false,
                        Vec2::splat(28.0),
                        14.0,
                    )
                    .on_hover_text(lang.tr(
                        "Pilih beberapa halaman untuk aksi massal",
                        "Select multiple pages for bulk actions",
                    ))
                    .clicked()
                    {
                        self.thumb_select_mode = true;
                        self.thumb_selected_pages.clear();
                        self.thumb_selected_pages.insert(self.current_page_index);
                    }
                });
            }
        });

        // Bulk Actions Toolbar jika dalam mode multi-select
        if self.thumb_select_mode && !self.thumb_selected_pages.is_empty() {
            ui.add_space(SPACE_XS);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(SPACE_XS);
                // 1. Bulk Delete (hanya jika sisa minimal 1 halaman)
                if self.thumb_selected_pages.len() < page_count
                    && icons::icon_text_button(
                        ui,
                        &palette,
                        Icon::Trash,
                        lang.tr("Hapus", "Delete"),
                        false,
                        96.0,
                    )
                    .on_hover_text(lang.tr("Hapus halaman terpilih", "Delete selected pages"))
                    .clicked()
                {
                    self.push_doc_undo(nb_idx);
                    let to_delete: Vec<usize> =
                        self.thumb_selected_pages.iter().copied().rev().collect();
                    for idx in to_delete {
                        self.library.notebooks[nb_idx].pages.remove(idx);
                    }
                    self.thumb_selected_pages.clear();
                    self.thumb_select_mode = false;
                    self.current_page_index = self
                        .current_page_index
                        .min(self.library.notebooks[nb_idx].pages.len().saturating_sub(1));
                    self.mark_dirty(notebook_id);
                    self.set_toast_info(
                        lang.tr("Halaman terpilih dihapus", "Selected pages deleted"),
                    );
                }

                // 2. Bulk Duplicate
                if icons::icon_text_button(
                    ui,
                    &palette,
                    Icon::Copy,
                    lang.tr("Salin", "Copy"),
                    false,
                    92.0,
                )
                .on_hover_text(lang.tr("Gandakan halaman terpilih", "Duplicate selected pages"))
                .clicked()
                {
                    self.push_doc_undo(nb_idx);
                    let to_dup: Vec<usize> = self.thumb_selected_pages.iter().copied().collect();
                    for (offset, idx) in to_dup.into_iter().enumerate() {
                        let page_to_copy =
                            self.library.notebooks[nb_idx].pages[idx + offset].clone();
                        self.library.notebooks[nb_idx]
                            .pages
                            .insert(idx + offset + 1, page_to_copy);
                    }
                    self.thumb_selected_pages.clear();
                    self.thumb_select_mode = false;
                    self.mark_dirty(notebook_id);
                    self.set_toast_success(
                        lang.tr("Halaman terpilih digandakan", "Selected pages duplicated"),
                    );
                }

                // 3. Bulk Rotate 90 CW
                if icons::icon_text_button(
                    ui,
                    &palette,
                    Icon::RotateCw,
                    lang.tr("Putar", "Rotate"),
                    false,
                    92.0,
                )
                .on_hover_text(lang.tr(
                    "Putar halaman terpilih 90° searah jarum jam",
                    "Rotate selected pages 90° clockwise",
                ))
                .clicked()
                {
                    self.push_doc_undo(nb_idx);
                    for &idx in &self.thumb_selected_pages {
                        self.library.notebooks[nb_idx].rotate_page(idx, 90);
                    }
                    self.canvas_state.mesh_cache.clear();
                    if let Some(p) = self.library.notebooks[nb_idx]
                        .pages
                        .get(self.current_page_index)
                    {
                        self.canvas_state.spatial_grid.rebuild(&p.objects);
                    }
                    self.mark_dirty(notebook_id);
                    self.set_toast_info(
                        lang.tr("Halaman terpilih diputar 90°", "Selected pages rotated 90°"),
                    );
                }

                // 4. Bulk Export to PDF
                if icons::icon_text_button(
                    ui,
                    &palette,
                    Icon::Upload,
                    lang.tr("Ekspor", "Export"),
                    false,
                    96.0,
                )
                .on_hover_text(lang.tr(
                    "Ekspor halaman terpilih ke PDF",
                    "Export selected pages to PDF",
                ))
                .clicked()
                {
                    let default_name = format!(
                        "{}_selected.pdf",
                        self.library.notebooks[nb_idx]
                            .title
                            .replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "_")
                    );
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name(&default_name)
                        .add_filter("PDF Document", &["pdf"])
                        .save_file()
                    {
                        let storage_dir = app_storage_dir();
                        let mut temp_nb = self.library.notebooks[nb_idx].clone();
                        temp_nb.pages = self
                            .thumb_selected_pages
                            .iter()
                            .filter_map(|&i| self.library.notebooks[nb_idx].pages.get(i).cloned())
                            .collect();
                        match export_notebook_to_pdf(&storage_dir, &temp_nb, &path) {
                            Ok(()) => {
                                self.set_toast_success(lang.tr(
                                    "Halaman terpilih diekspor ke PDF",
                                    "Selected pages exported to PDF",
                                ));
                            }
                            Err(e) => {
                                self.set_toast_error(format!(
                                    "{}: {e}",
                                    lang.tr("Gagal mengekspor PDF", "PDF export failed")
                                ));
                            }
                        }
                    }
                }
            });
        }
        ui.add_space(SPACE_XS);
        ui.separator();

        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_viewport(ui, |ui, viewport| {
                let mut action_select = None;
                let mut action_duplicate = None;
                let mut action_delete = None;
                let mut action_move_up = None;
                let mut action_move_down = None;
                let mut action_insert_before = None;
                let mut action_insert_after = None;
                let mut action_change_size = None;
                let mut action_rotate_cw = None;
                let mut action_rotate_ccw = None;
                let mut action_rotate_180 = None;
                let mut action_move_drag = None;
                let page_count = self.library.notebooks[nb_idx].pages.len();
                self.canvas_state.active_notebook_id = Some(notebook_id.to_string());

                let pointer_released = ui.input(|i| i.pointer.any_released());
                let mut thumb_load_budget = 2usize;

                let thumb_w = 110.0;
                let label_h = 18.0;
                let row_gap = SPACE_SM + 4.0;
                let avail_w = ui.available_width().max(thumb_w + 8.0);
                let mut thumb_ranges = Vec::with_capacity(page_count);
                let mut thumb_heights = Vec::with_capacity(page_count);
                let mut y = 0.0f32;
                for p_ref in &self.library.notebooks[nb_idx].pages {
                    let ratio = p_ref.height / p_ref.width.max(1.0);
                    let thumb_h = (thumb_w * ratio).clamp(60.0, 160.0);
                    let item_h = thumb_h + 4.0 + label_h + row_gap;
                    thumb_ranges.push((y, y + item_h));
                    thumb_heights.push(thumb_h);
                    y += item_h;
                }
                let (_, content_rect) = ui.allocate_space(Vec2::new(avail_w, y.max(1.0)));
                let vis_range = crate::app::features::editor::view::visible_page_range(
                    &thumb_ranges,
                    viewport.min.y - 180.0,
                    viewport.max.y + 180.0,
                );

                for p_i in vis_range {
                    let (row_top, _) = thumb_ranges[p_i];
                    let thumb_h = thumb_heights[p_i];
                    let is_active = p_i == self.current_page_index;
                    let left_x = (content_rect.center().x - thumb_w * 0.5).max(content_rect.left());
                    let rect = Rect::from_min_size(
                        Pos2::new(left_x, content_rect.top() + row_top),
                        Vec2::new(thumb_w, thumb_h),
                    );

                    ui.push_id(p_i, |ui| {
                        let resp = ui.allocate_rect(rect, Sense::click_and_drag());
                        let is_thumb_visible = true;

                        if is_thumb_visible {
                            // Pre-cache PDF/Image background & Image object textures only for visible thumbnails
                            let mut needed_assets: Vec<String> = Vec::new();
                            {
                                let p_ref = &self.library.notebooks[nb_idx].pages[p_i];
                                if let crate::model::PageBackground::Image { asset_id }
                                | crate::model::PageBackground::Pdf { asset_id, .. } =
                                    p_ref.effective_background().as_ref()
                                {
                                    needed_assets.push(asset_id.clone());
                                }
                                for obj in &p_ref.objects {
                                    if let crate::model::DrawObject::Image { asset_id, .. } = obj {
                                        needed_assets.push(asset_id.clone());
                                    }
                                }
                            }
                            for asset_id in needed_assets {
                                self.canvas_state.get_or_load_sidebar_thumb_throttled(
                                    ui.ctx(),
                                    &self.library.notebooks[nb_idx].id,
                                    &asset_id,
                                    &mut thumb_load_budget,
                                );
                            }
                        }

                        let p = &self.library.notebooks[nb_idx].pages[p_i];
                        let painter = ui.painter_at(rect);

                        // Deteksi Drag-and-Drop Reorder Halaman
                        if resp.drag_started() && !self.thumb_select_mode {
                            self.dragged_thumb_page = Some(p_i);
                        }

                        // Visual Drop Indicator Line saat halaman sedang di-drag
                        if let Some(from_i) = self.dragged_thumb_page {
                            if is_thumb_visible && from_i != p_i && resp.hovered() {
                                let hover_y = ui
                                    .input(|i| i.pointer.hover_pos())
                                    .map_or(rect.center().y, |p| p.y);
                                let is_top = hover_y < rect.center().y;
                                let line_y = if is_top { rect.top() } else { rect.bottom() };
                                let indicator_stroke = Stroke::new(2.5_f32, palette.accent);
                                painter.line_segment(
                                    [
                                        Pos2::new(rect.left(), line_y),
                                        Pos2::new(rect.right(), line_y),
                                    ],
                                    indicator_stroke,
                                );
                                painter.circle_filled(
                                    Pos2::new(rect.left() + 2.0, line_y),
                                    4.0,
                                    palette.accent,
                                );
                                painter.circle_filled(
                                    Pos2::new(rect.right() - 2.0, line_y),
                                    4.0,
                                    palette.accent,
                                );
                            }

                            if pointer_released && resp.hovered() && from_i != p_i {
                                let hover_y = ui
                                    .input(|i| i.pointer.hover_pos())
                                    .map_or(rect.center().y, |p| p.y);
                                let target_pos = if hover_y < rect.center().y {
                                    p_i
                                } else {
                                    (p_i + 1).min(page_count.saturating_sub(1))
                                };
                                action_move_drag = Some((from_i, target_pos));
                            }
                        }

                        if is_thumb_visible {
                            // 1. Draw miniature paper base color
                            painter.rect_filled(rect, 3.0, p.paper_color.to_color32());

                            // 2. Draw PDF / Image background or miniature paper template
                            let scale = thumb_w / p.width.max(1.0);
                            let origin = rect.min;
                            match p.effective_background().as_ref() {
                                crate::model::PageBackground::Image { asset_id }
                                | crate::model::PageBackground::Pdf { asset_id, .. } => {
                                    if let Some(tex) = self.canvas_state.get_sidebar_thumb(
                                        &self.library.notebooks[nb_idx].id,
                                        asset_id,
                                    ) {
                                        crate::canvas::draw_rotated_background_image(
                                            &painter,
                                            tex.id(),
                                            rect,
                                            p.rotation,
                                        );
                                    }
                                }
                                crate::model::PageBackground::Template(tmpl) => {
                                    crate::canvas::draw_paper_pattern(&painter, rect, *tmpl, scale);
                                }
                            }

                            // 3. Miniature objects preview (Batched translucent highlighter pass + content objects)
                            let push_decimated_stroke =
                                |mesh: &mut egui::Mesh,
                                 pts: &[crate::model::StrokePoint],
                                 half_w: f32,
                                 col: Color32| {
                                    let mut prev =
                                        origin + Vec2::new(pts[0].x * scale, pts[0].y * scale);
                                    let last_idx = pts.len() - 1;
                                    for (idx, pt) in pts.iter().enumerate().skip(1) {
                                        let cur = origin + Vec2::new(pt.x * scale, pt.y * scale);
                                        if idx == last_idx || cur.distance_sq(prev) >= 2.25 {
                                            crate::canvas::primitives::push_segment_quad_to_mesh(
                                                mesh, prev, cur, half_w, col,
                                            );
                                            prev = cur;
                                        }
                                    }
                                };
                            let hl_alpha = (self.canvas_state.highlighter_opacity * 110.0)
                                .clamp(24.0, 140.0)
                                as u8;
                            let mut hl_mesh = egui::Mesh::default();
                            for obj in &p.objects {
                                if let crate::model::DrawObject::Stroke {
                                    points,
                                    color,
                                    width,
                                    is_highlighter: true,
                                    ..
                                } = obj
                                    && points.len() > 1
                                {
                                    let c = color.to_color32();
                                    let hl_col = Color32::from_rgba_unmultiplied(
                                        c.r(),
                                        c.g(),
                                        c.b(),
                                        hl_alpha,
                                    );
                                    push_decimated_stroke(
                                        &mut hl_mesh,
                                        points,
                                        (width * scale * 0.5).max(0.75),
                                        hl_col,
                                    );
                                }
                            }
                            if !hl_mesh.is_empty() {
                                painter.add(hl_mesh);
                            }

                            let mut ink_mesh = egui::Mesh::default();
                            for obj in &p.objects {
                                match obj {
                                    crate::model::DrawObject::Stroke {
                                        is_highlighter: true,
                                        ..
                                    } => continue,
                                    crate::model::DrawObject::Stroke {
                                        points,
                                        color,
                                        width,
                                        is_highlighter: false,
                                        ..
                                    } => {
                                        if points.len() > 1 {
                                            push_decimated_stroke(
                                                &mut ink_mesh,
                                                points,
                                                (width * scale * 0.5).max(0.4),
                                                color.to_color32(),
                                            );
                                        }
                                    }
                                    crate::model::DrawObject::Shape {
                                        shape_type,
                                        x,
                                        y,
                                        width,
                                        height,
                                        color,
                                        stroke_width,
                                        ..
                                    } => {
                                        let stroke = Stroke::new(
                                            (stroke_width * scale).max(0.9),
                                            color.to_color32(),
                                        );
                                        match shape_type {
                                            ShapeKind::Ellipse => {
                                                let p1 = origin + Vec2::new(x * scale, y * scale);
                                                let p2 = origin
                                                    + Vec2::new(
                                                        (x + width) * scale,
                                                        (y + height) * scale,
                                                    );
                                                let r = Rect::from_two_pos(p1, p2);
                                                let rad =
                                                    (r.width().min(r.height()) * 0.5).max(1.0);
                                                painter.circle_stroke(r.center(), rad, stroke);
                                            }
                                            ShapeKind::Line => {
                                                let p1 = origin + Vec2::new(x * scale, y * scale);
                                                let p2 = origin
                                                    + Vec2::new(
                                                        (x + width) * scale,
                                                        (y + height) * scale,
                                                    );
                                                painter.line_segment([p1, p2], stroke);
                                            }
                                            _ => {
                                                let verts = crate::geometry::shape_vertices(
                                                    *shape_type,
                                                    *x,
                                                    *y,
                                                    *width,
                                                    *height,
                                                );
                                                for i in 0..verts.len() {
                                                    let a = origin
                                                        + Vec2::new(
                                                            verts[i].x * scale,
                                                            verts[i].y * scale,
                                                        );
                                                    let b = origin
                                                        + Vec2::new(
                                                            verts[(i + 1) % verts.len()].x * scale,
                                                            verts[(i + 1) % verts.len()].y * scale,
                                                        );
                                                    painter.line_segment([a, b], stroke);
                                                }
                                            }
                                        }
                                    }
                                    crate::model::DrawObject::Image {
                                        asset_id,
                                        x,
                                        y,
                                        width,
                                        height,
                                        rotation,
                                        ..
                                    } => {
                                        let center = origin
                                            + Vec2::new(
                                                (*x + *width / 2.0) * scale,
                                                (*y + *height / 2.0) * scale,
                                            );
                                        let half_w = (*width * scale) / 2.0;
                                        let half_h = (*height * scale) / 2.0;
                                        let r = Rect::from_center_size(
                                            center,
                                            Vec2::new(half_w * 2.0, half_h * 2.0),
                                        );
                                        if let Some(tex) = self.canvas_state.get_sidebar_thumb(
                                            &self.library.notebooks[nb_idx].id,
                                            asset_id,
                                        ) {
                                            let rot_deg = (rotation.to_degrees().round() as i32)
                                                .rem_euclid(360);
                                            crate::canvas::draw_rotated_background_image(
                                                &painter,
                                                tex.id(),
                                                r,
                                                rot_deg,
                                            );
                                        }
                                    }
                                    crate::model::DrawObject::StickyNote {
                                        x,
                                        y,
                                        width,
                                        height,
                                        color,
                                        ..
                                    } => {
                                        let p1 = origin + Vec2::new(x * scale, y * scale);
                                        let p2 = origin
                                            + Vec2::new((x + width) * scale, (y + height) * scale);
                                        let r = Rect::from_two_pos(p1, p2);
                                        painter.rect_filled(r, 1.5, color.to_color32());
                                    }
                                    crate::model::DrawObject::Text {
                                        x,
                                        y,
                                        text,
                                        color,
                                        rotation,
                                        ..
                                    } => {
                                        let pos = origin + Vec2::new(x * scale, y * scale);
                                        let preview_text = if text.chars().count() > 8 {
                                            format!("{}…", text.chars().take(7).collect::<String>())
                                        } else {
                                            text.clone()
                                        };
                                        let galley = painter.layout_no_wrap(
                                            preview_text,
                                            FontId::proportional(8.0),
                                            color.to_color32(),
                                        );
                                        let mut text_shape = egui::epaint::TextShape::new(
                                            pos,
                                            galley,
                                            color.to_color32(),
                                        );
                                        text_shape.angle = *rotation;
                                        painter.add(text_shape);
                                    }
                                    crate::model::DrawObject::Connector { .. } => {}
                                    crate::model::DrawObject::Equation { x, y, color, .. } => {
                                        let pos = origin + Vec2::new(x * scale, y * scale);
                                        painter.text(
                                            pos,
                                            egui::Align2::LEFT_TOP,
                                            "∑",
                                            FontId::proportional(8.0),
                                            color.to_color32(),
                                        );
                                    }
                                }
                            }
                            if !ink_mesh.is_empty() {
                                painter.add(ink_mesh);
                            }

                            // Bookmark badge if page is bookmarked (RustNotes ochre ribbon)
                            if p.bookmarked {
                                let rx = rect.right() - 16.0;
                                let ry = rect.top();
                                let rw = 10.0_f32;
                                let rh = 15.0_f32;
                                painter.add(egui::Shape::convex_polygon(
                                    vec![
                                        Pos2::new(rx, ry),
                                        Pos2::new(rx + rw, ry),
                                        Pos2::new(rx + rw, ry + rh),
                                        Pos2::new(rx + rw * 0.5, ry + rh - 4.0),
                                        Pos2::new(rx, ry + rh),
                                    ],
                                    palette.ribbon,
                                    Stroke::NONE,
                                ));
                            }

                            // Checkbox badge jika dalam mode multi-select
                            if self.thumb_select_mode {
                                let is_selected = self.thumb_selected_pages.contains(&p_i);
                                let badge_rect = Rect::from_min_size(
                                    rect.left_top() + Vec2::new(4.0, 4.0),
                                    Vec2::new(16.0, 16.0),
                                );
                                let badge_bg = if is_selected {
                                    palette.accent
                                } else {
                                    Color32::from_rgba_unmultiplied(
                                        palette.bg_elevated.r(),
                                        palette.bg_elevated.g(),
                                        palette.bg_elevated.b(),
                                        210,
                                    )
                                };
                                painter.rect_filled(badge_rect, RADIUS_SM, badge_bg);
                                painter.rect_stroke(
                                    badge_rect,
                                    RADIUS_SM,
                                    Stroke::new(1.0_f32, palette.border_strong),
                                    StrokeKind::Outside,
                                );
                                if is_selected {
                                    icons::paint_icon(
                                        &painter,
                                        badge_rect.center(),
                                        11.0,
                                        palette.text_on_accent,
                                        Icon::Check,
                                    );
                                }
                            }

                            // Border highlight hanya untuk halaman aktif atau terpilih
                            let is_thumb_selected = self.thumb_selected_pages.contains(&p_i);
                            if is_thumb_selected || is_active {
                                let border_color = if is_thumb_selected {
                                    palette.border_accent
                                } else {
                                    palette.accent
                                };
                                painter.rect_stroke(
                                    rect,
                                    RADIUS_SM,
                                    Stroke::new(2.0_f32, border_color),
                                    StrokeKind::Outside,
                                );
                            }
                        }

                        if resp.clicked() {
                            if self.thumb_select_mode {
                                if self.thumb_selected_pages.contains(&p_i) {
                                    self.thumb_selected_pages.remove(&p_i);
                                } else {
                                    self.thumb_selected_pages.insert(p_i);
                                }
                            } else if ctx.input(|i| {
                                i.modifiers.command || i.modifiers.ctrl || i.modifiers.shift
                            }) {
                                self.thumb_select_mode = true;
                                self.thumb_selected_pages.clear();
                                self.thumb_selected_pages.insert(self.current_page_index);
                                self.thumb_selected_pages.insert(p_i);
                            } else {
                                action_select = Some(p_i);
                            }
                        }

                        resp.context_menu(|ui| {
                            ui.set_min_width(196.0);
                            ui.spacing_mut().item_spacing.y = SPACE_XS;
                            if icons::icon_text_button(
                                ui,
                                &palette,
                                Icon::Copy,
                                lang.tr("Duplikasi Halaman", "Duplicate Page"),
                                false,
                                188.0,
                            )
                            .clicked()
                            {
                                action_duplicate = Some(p_i);
                                ui.close_menu();
                            }
                            if page_count > 1
                                && icons::icon_text_button(
                                    ui,
                                    &palette,
                                    Icon::Trash,
                                    lang.tr("Hapus Halaman", "Delete Page"),
                                    false,
                                    188.0,
                                )
                                .clicked()
                            {
                                action_delete = Some(p_i);
                                ui.close_menu();
                            }
                            ui.separator();
                            if icons::icon_text_button(
                                ui,
                                &palette,
                                Icon::RotateCw,
                                lang.tr("Putar 90° CW", "Rotate 90° CW"),
                                false,
                                188.0,
                            )
                            .clicked()
                            {
                                action_rotate_cw = Some(p_i);
                                ui.close_menu();
                            }
                            if icons::icon_text_button(
                                ui,
                                &palette,
                                Icon::RotateCcw,
                                lang.tr("Putar 90° CCW", "Rotate 90° CCW"),
                                false,
                                188.0,
                            )
                            .clicked()
                            {
                                action_rotate_ccw = Some(p_i);
                                ui.close_menu();
                            }
                            if icons::icon_text_button(
                                ui,
                                &palette,
                                Icon::Rotate180,
                                lang.tr("Putar 180°", "Rotate 180°"),
                                false,
                                188.0,
                            )
                            .clicked()
                            {
                                action_rotate_180 = Some(p_i);
                                ui.close_menu();
                            }
                            ui.separator();
                            if p_i > 0
                                && icons::icon_text_button(
                                    ui,
                                    &palette,
                                    Icon::ArrowUp,
                                    lang.tr("Geser ke Atas", "Move Up"),
                                    false,
                                    188.0,
                                )
                                .clicked()
                            {
                                action_move_up = Some(p_i);
                                ui.close_menu();
                            }
                            if p_i + 1 < page_count
                                && icons::icon_text_button(
                                    ui,
                                    &palette,
                                    Icon::ChevronDown,
                                    lang.tr("Geser ke Bawah", "Move Down"),
                                    false,
                                    188.0,
                                )
                                .clicked()
                            {
                                action_move_down = Some(p_i);
                                ui.close_menu();
                            }
                            ui.separator();
                            if icons::icon_text_button(
                                ui,
                                &palette,
                                Icon::FilePlus,
                                lang.tr("Sisipkan Sebelumnya", "Insert Page Before"),
                                false,
                                188.0,
                            )
                            .clicked()
                            {
                                action_insert_before = Some(p_i);
                                ui.close_menu();
                            }
                            if icons::icon_text_button(
                                ui,
                                &palette,
                                Icon::FilePlus,
                                lang.tr("Sisipkan Sesudahnya", "Insert Page After"),
                                false,
                                188.0,
                            )
                            .clicked()
                            {
                                action_insert_after = Some(p_i);
                                ui.close_menu();
                            }
                            ui.separator();
                            if icons::icon_text_button(
                                ui,
                                &palette,
                                Icon::Sliders,
                                lang.tr("Ubah Ukuran...", "Change Size..."),
                                false,
                                188.0,
                            )
                            .clicked()
                            {
                                action_change_size = Some(p_i);
                                ui.close_menu();
                            }
                        });

                        let label_rect = Rect::from_min_size(
                            Pos2::new(content_rect.left(), rect.bottom() + 4.0),
                            Vec2::new(avail_w, label_h),
                        );
                        ui.put(
                            label_rect,
                            egui::Label::new(
                                theme::ui_mono(format!("{}", p_i + 1), TYPE_META).color(
                                    if is_active {
                                        palette.accent_text
                                    } else {
                                        palette.text_muted
                                    },
                                ),
                            )
                            .selectable(false),
                        );
                    });
                }

                // Execute deferred context menu actions
                if let Some((from_i, to_i)) = action_move_drag
                    && from_i != to_i
                {
                    self.push_doc_undo(nb_idx);
                    self.library.notebooks[nb_idx].move_page(from_i, to_i);
                    self.navigate_to_page(nb_idx, to_i);
                    self.mark_dirty(notebook_id);
                    self.set_toast_info(format!(
                        "{} {}",
                        lang.tr("Halaman dipindahkan ke posisi", "Page moved to position"),
                        to_i + 1
                    ));
                }
                if pointer_released {
                    self.dragged_thumb_page = None;
                }
                if let Some(idx) = action_rotate_cw {
                    self.push_doc_undo(nb_idx);
                    self.library.notebooks[nb_idx].rotate_page(idx, 90);
                    self.canvas_state.mesh_cache.clear();
                    if let Some(p) = self.library.notebooks[nb_idx]
                        .pages
                        .get(self.current_page_index)
                    {
                        self.canvas_state.spatial_grid.rebuild(&p.objects);
                    }
                    self.mark_dirty(notebook_id);
                    self.set_toast_info(format!(
                        "{} {} {}",
                        lang.tr("Halaman", "Page"),
                        idx + 1,
                        lang.tr("diputar 90° CW", "rotated 90° CW")
                    ));
                }
                if let Some(idx) = action_rotate_ccw {
                    self.push_doc_undo(nb_idx);
                    self.library.notebooks[nb_idx].rotate_page(idx, -90);
                    self.canvas_state.mesh_cache.clear();
                    if let Some(p) = self.library.notebooks[nb_idx]
                        .pages
                        .get(self.current_page_index)
                    {
                        self.canvas_state.spatial_grid.rebuild(&p.objects);
                    }
                    self.mark_dirty(notebook_id);
                    self.set_toast_info(format!(
                        "{} {} {}",
                        lang.tr("Halaman", "Page"),
                        idx + 1,
                        lang.tr("diputar 90° CCW", "rotated 90° CCW")
                    ));
                }
                if let Some(idx) = action_rotate_180 {
                    self.push_doc_undo(nb_idx);
                    self.library.notebooks[nb_idx].rotate_page(idx, 180);
                    self.canvas_state.mesh_cache.clear();
                    if let Some(p) = self.library.notebooks[nb_idx]
                        .pages
                        .get(self.current_page_index)
                    {
                        self.canvas_state.spatial_grid.rebuild(&p.objects);
                    }
                    self.mark_dirty(notebook_id);
                    self.set_toast_info(format!(
                        "{} {} {}",
                        lang.tr("Halaman", "Page"),
                        idx + 1,
                        lang.tr("diputar 180°", "rotated 180°")
                    ));
                }
                if let Some(idx) = action_select {
                    self.navigate_to_page(nb_idx, idx);
                }
                if let Some(idx) = action_duplicate {
                    self.push_doc_undo(nb_idx);
                    if let Some(new_idx) = self.library.notebooks[nb_idx].duplicate_page(idx) {
                        self.navigate_to_page(nb_idx, new_idx);
                        self.mark_dirty(notebook_id);
                    }
                }
                if let Some(idx) = action_delete {
                    self.push_doc_undo(nb_idx);
                    if let Ok(new_idx) = self.library.notebooks[nb_idx].delete_page(idx) {
                        self.navigate_to_page(nb_idx, new_idx);
                        self.mark_dirty(notebook_id);
                    }
                }
                if let Some(idx) = action_move_up {
                    self.push_doc_undo(nb_idx);
                    if self.library.notebooks[nb_idx].move_page(idx, idx - 1) {
                        self.navigate_to_page(nb_idx, idx - 1);
                        self.mark_dirty(notebook_id);
                    }
                }
                if let Some(idx) = action_move_down {
                    self.push_doc_undo(nb_idx);
                    if self.library.notebooks[nb_idx].move_page(idx, idx + 1) {
                        self.navigate_to_page(nb_idx, idx + 1);
                        self.mark_dirty(notebook_id);
                    }
                }
                if let Some(idx) = action_insert_before {
                    let (w, h, tmpl) = {
                        let p = &self.library.notebooks[nb_idx].pages[idx];
                        (p.width, p.height, p.template)
                    };
                    self.push_doc_undo(nb_idx);
                    self.library.notebooks[nb_idx].insert_page(idx, tmpl, w, h);
                    self.navigate_to_page(nb_idx, idx);
                    self.mark_dirty(notebook_id);
                }
                if let Some(idx) = action_insert_after {
                    let (w, h, tmpl) = {
                        let p = &self.library.notebooks[nb_idx].pages[idx];
                        (p.width, p.height, p.template)
                    };
                    self.push_doc_undo(nb_idx);
                    self.library.notebooks[nb_idx].insert_page(idx + 1, tmpl, w, h);
                    self.navigate_to_page(nb_idx, idx + 1);
                    self.mark_dirty(notebook_id);
                }
                if let Some(idx) = action_change_size {
                    self.navigate_to_page(nb_idx, idx);
                    self.open_page_resize_modal(nb_idx, idx);
                }
            });
    }
}
