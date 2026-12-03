use super::icons::{self, Icon};
use super::state::RustNotesApp;
use super::theme::{
    self, RADIUS_MD, RADIUS_SM, ROW_COMPACT, SIDEBAR_EDITOR_WIDTH, SPACE_SM, SPACE_XS, TYPE_META,
    TYPE_SECONDARY, UiPalette,
};
use super::types::SidebarTab;
use crate::model::{Page, PageTemplate, ShapeKind};
use crate::storage::{app_storage_dir, export_notebook_to_pdf};
use eframe::egui::{
    self, Align, Color32, FontId, Layout, Pos2, Rect, RichText, ScrollArea, Sense, Stroke,
    StrokeKind, Vec2,
};

impl RustNotesApp {
    /// Render sidebar kiri editor (Thumbnail galeri halaman, drag-drop reordering, bookmarks, PDF outline).
    pub fn render_editor_sidebar(&mut self, ctx: &egui::Context, nb_idx: usize) {
        let notebook_id = self.library.notebooks[nb_idx].id.clone();
        let lang = self.settings.language;
        let palette = UiPalette::from_ctx(ctx, self.settings.theme_mode);
        if self.show_thumbnail_sidebar {
            egui::SidePanel::left("editor_thumbnail_sidebar")
                .exact_width(SIDEBAR_EDITOR_WIDTH)
                .resizable(false)
                .frame(
                    egui::Frame::NONE
                        .fill(palette.bg_sidebar)
                        .stroke(Stroke::NONE)
                        .inner_margin(egui::Margin::symmetric(SPACE_SM as i8, SPACE_SM as i8)),
                )
                .show(ctx, |ui| {
                    ui.add_space((self.editor_navbar_inset() - SPACE_SM).max(0.0));
                    // Sidebar Tab Selector (Pages, Bookmarks, Outline)
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = SPACE_XS;
                        let tabs = [
                            (
                                SidebarTab::Thumbnails,
                                Icon::Grid,
                                lang.tr("Halaman", "Pages"),
                            ),
                            (
                                SidebarTab::Bookmarks,
                                Icon::BookmarkRibbon,
                                lang.tr("Penanda", "Marks"),
                            ),
                            (
                                SidebarTab::Outline,
                                Icon::Outline,
                                lang.tr("Daftar Isi", "Outline"),
                            ),
                        ];
                        let tab_w = ((ui.available_width() - SPACE_XS * 2.0) / 3.0).max(58.0);
                        for (tab, icon, label) in tabs {
                            let is_sel = self.sidebar_tab == tab;
                            let (rect, resp) =
                                ui.allocate_exact_size(Vec2::new(tab_w, 28.0), Sense::click());
                            if ui.is_rect_visible(rect) {
                                let hovered = resp.hovered();
                                let fill = if is_sel {
                                    palette.accent_soft_bg
                                } else if hovered {
                                    palette.btn_neutral_hover
                                } else {
                                    Color32::TRANSPARENT
                                };
                                let border = Stroke::NONE;
                                let fg = if is_sel {
                                    palette.accent_text
                                } else if hovered {
                                    palette.text_primary
                                } else {
                                    palette.text_secondary
                                };
                                let icon_col = if !is_sel && tab == SidebarTab::Bookmarks {
                                    palette.ribbon
                                } else {
                                    fg
                                };
                                ui.painter()
                                    .rect(rect, RADIUS_MD, fill, border, StrokeKind::Inside);
                                icons::paint_icon(
                                    ui.painter(),
                                    Pos2::new(rect.left() + 12.0, rect.center().y),
                                    12.0,
                                    icon_col,
                                    icon,
                                );
                                ui.painter().text(
                                    Pos2::new(rect.left() + 23.0, rect.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    label,
                                    FontId::proportional(11.0),
                                    fg,
                                );
                            }
                            if resp.clicked() {
                                self.sidebar_tab = tab;
                            }
                        }
                    });
                    ui.add_space(SPACE_XS);
                    ui.separator();
                    ui.add_space(SPACE_XS);

                    match self.sidebar_tab {
                        SidebarTab::Thumbnails => {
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
                                        if icons::icon_button(
                                            ui,
                                            &palette,
                                            Icon::Close,
                                            false,
                                            Vec2::splat(28.0),
                                            13.0,
                                        )
                                        .on_hover_text(lang.tr(
                                            "Batal mode seleksi",
                                            "Exit selection mode",
                                        ))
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
                                        .on_hover_text(lang.tr(
                                            "Pilih semua halaman",
                                            "Select all pages",
                                        ))
                                        .clicked()
                                        {
                                            for i in 0..page_count {
                                                self.thumb_selected_pages.insert(i);
                                            }
                                        }
                                    });
                                } else {
                                    ui.label(
                                        theme::ui_medium(
                                            ctx,
                                            lang.tr("Pratinjau", "Thumbnails"),
                                            TYPE_SECONDARY,
                                        )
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
                                        .on_hover_text(lang.tr(
                                            "Tambah halaman baru",
                                            "Add new page",
                                        ))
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
                                        .on_hover_text(lang.tr(
                                            "Hapus halaman terpilih",
                                            "Delete selected pages",
                                        ))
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
                                        self.mark_dirty(&notebook_id);
                                        self.set_toast_info(lang.tr(
                                            "Halaman terpilih dihapus",
                                            "Selected pages deleted",
                                        ));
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
                                    .on_hover_text(lang.tr(
                                        "Gandakan halaman terpilih",
                                        "Duplicate selected pages",
                                    ))
                                    .clicked()
                                    {
                                        self.push_doc_undo(nb_idx);
                                        let to_dup: Vec<usize> =
                                            self.thumb_selected_pages.iter().copied().collect();
                                        for (offset, idx) in to_dup.into_iter().enumerate() {
                                            let page_to_copy = self.library.notebooks[nb_idx].pages[idx + offset].clone();
                                            self.library.notebooks[nb_idx]
                                                .pages
                                                .insert(idx + offset + 1, page_to_copy);
                                        }
                                        self.thumb_selected_pages.clear();
                                        self.thumb_select_mode = false;
                                        self.mark_dirty(&notebook_id);
                                        self.set_toast_success(lang.tr(
                                            "Halaman terpilih digandakan",
                                            "Selected pages duplicated",
                                        ));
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
                                        if let Some(p) = self.library.notebooks[nb_idx].pages.get(self.current_page_index) {
                                            self.canvas_state.spatial_grid.rebuild(&p.objects);
                                        }
                                        self.mark_dirty(&notebook_id);
                                        self.set_toast_info(lang.tr(
                                            "Halaman terpilih diputar 90°",
                                            "Selected pages rotated 90°",
                                        ));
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
                                            self.library.notebooks[nb_idx].title.replace(
                                                ['/', '\\', ':', '*', '?', '"', '<', '>', '|'],
                                                "_"
                                            )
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
                                                .filter_map(|&i| {
                                                    self.library.notebooks[nb_idx].pages.get(i).cloned()
                                                })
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
                                                        lang.tr(
                                                            "Gagal mengekspor PDF",
                                                            "PDF export failed"
                                                        )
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
                                .show(ui, |ui| {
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
                                    self.canvas_state.active_notebook_id = Some(notebook_id.clone());

                                    let pointer_released = ui.input(|i| i.pointer.any_released());
                                    let mut thumb_load_budget = 2usize;

                                    for p_i in 0..page_count {
                                        let thumb_w = 110.0;
                                        let (page_w, page_h) = {
                                            let p_ref = &self.library.notebooks[nb_idx].pages[p_i];
                                            (p_ref.width, p_ref.height)
                                        };
                                        let ratio = page_h / page_w.max(1.0);
                                        let thumb_h = (thumb_w * ratio).clamp(60.0, 160.0);
                                        let is_active = p_i == self.current_page_index;

                                        ui.vertical_centered(|ui| {
                                            let (rect, resp) = ui.allocate_exact_size(
                                                Vec2::new(thumb_w, thumb_h),
                                                Sense::click_and_drag(),
                                            );
                                            let is_thumb_visible =
                                                ui.clip_rect().expand(180.0).intersects(rect);

                                            if is_thumb_visible {
                                                // Pre-cache PDF/Image background & Image object textures only for visible thumbnails
                                                let mut needed_assets: Vec<String> = Vec::new();
                                                {
                                                    let p_ref =
                                                        &self.library.notebooks[nb_idx].pages[p_i];
                                                    if let crate::model::PageBackground::Image {
                                                        asset_id,
                                                    }
                                                    | crate::model::PageBackground::Pdf {
                                                        asset_id,
                                                        ..
                                                    } = p_ref.effective_background().as_ref()
                                                    {
                                                        needed_assets.push(asset_id.clone());
                                                    }
                                                    for obj in &p_ref.objects {
                                                        if let crate::model::DrawObject::Image {
                                                            asset_id,
                                                            ..
                                                        } = obj
                                                        {
                                                            needed_assets.push(asset_id.clone());
                                                        }
                                                    }
                                                }
                                                for asset_id in needed_assets {
                                                    self.canvas_state
                                                        .get_or_load_sidebar_thumb_throttled(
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
                                                if is_thumb_visible
                                                    && from_i != p_i
                                                    && resp.hovered()
                                                {
                                                    let hover_y = ui
                                                        .input(|i| i.pointer.hover_pos())
                                                        .map_or(rect.center().y, |p| p.y);
                                                    let is_top = hover_y < rect.center().y;
                                                    let line_y = if is_top {
                                                        rect.top()
                                                    } else {
                                                        rect.bottom()
                                                    };
                                                    let indicator_stroke =
                                                        Stroke::new(2.5_f32, palette.accent);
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

                                                if pointer_released
                                                    && resp.hovered()
                                                    && from_i != p_i
                                                {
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
                                                painter.rect_filled(
                                                    rect,
                                                    3.0,
                                                    p.paper_color.to_color32(),
                                                );

                                                // 2. Draw PDF / Image background or miniature paper template
                                                let scale = thumb_w / p.width.max(1.0);
                                                let origin = rect.min;
                                                match p.effective_background().as_ref() {
                                                    crate::model::PageBackground::Image {
                                                        asset_id,
                                                    }
                                                    | crate::model::PageBackground::Pdf {
                                                        asset_id,
                                                        ..
                                                    } => {
                                                        if let Some(tex) = self
                                                            .canvas_state
                                                            .get_sidebar_thumb(
                                                                &self.library.notebooks[nb_idx].id,
                                                                asset_id,
                                                            )
                                                        {
                                                            crate::canvas::draw_rotated_background_image(
                                                                &painter,
                                                                tex.id(),
                                                                rect,
                                                                p.rotation,
                                                            );
                                                        }
                                                    }
                                                    crate::model::PageBackground::Template(
                                                        tmpl,
                                                    ) => {
                                                        let tmpl = *tmpl;
                                                        let spacing = (30.0 * scale).max(4.0);
                                                        let line_col =
                                                            Color32::from_rgb(220, 226, 231);
                                                        match tmpl {
                                                            PageTemplate::Blank => {}
                                                            PageTemplate::Ruled
                                                            | PageTemplate::RuledNarrow
                                                            | PageTemplate::RuledWide
                                                            | PageTemplate::Cornell => {
                                                                let mut y = rect.top() + spacing;
                                                                while y < rect.bottom() {
                                                                    painter.line_segment(
                                                                        [
                                                                            Pos2::new(
                                                                                rect.left(),
                                                                                y,
                                                                            ),
                                                                            Pos2::new(
                                                                                rect.right(),
                                                                                y,
                                                                            ),
                                                                        ],
                                                                        Stroke::new(
                                                                            0.5_f32, line_col,
                                                                        ),
                                                                    );
                                                                    y += spacing;
                                                                }
                                                            }
                                                            PageTemplate::Grid
                                                            | PageTemplate::GridFine => {
                                                                let mut y = rect.top() + spacing;
                                                                while y < rect.bottom() {
                                                                    painter.line_segment(
                                                                        [
                                                                            Pos2::new(
                                                                                rect.left(),
                                                                                y,
                                                                            ),
                                                                            Pos2::new(
                                                                                rect.right(),
                                                                                y,
                                                                            ),
                                                                        ],
                                                                        Stroke::new(
                                                                            0.5_f32, line_col,
                                                                        ),
                                                                    );
                                                                    y += spacing;
                                                                }
                                                                let mut x = rect.left() + spacing;
                                                                while x < rect.right() {
                                                                    painter.line_segment(
                                                                        [
                                                                            Pos2::new(
                                                                                x,
                                                                                rect.top(),
                                                                            ),
                                                                            Pos2::new(
                                                                                x,
                                                                                rect.bottom(),
                                                                            ),
                                                                        ],
                                                                        Stroke::new(
                                                                            0.5_f32, line_col,
                                                                        ),
                                                                    );
                                                                    x += spacing;
                                                                }
                                                            }
                                                            PageTemplate::Dotted
                                                            | PageTemplate::DottedFine
                                                            | PageTemplate::Isometric => {
                                                                let mut y = rect.top() + spacing;
                                                                while y < rect.bottom() {
                                                                    let mut x =
                                                                        rect.left() + spacing;
                                                                    while x < rect.right() {
                                                                        painter.circle_filled(
                                                                            Pos2::new(x, y),
                                                                            0.6,
                                                                            line_col,
                                                                        );
                                                                        x += spacing;
                                                                    }
                                                                    y += spacing;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }

                                                // 3. Miniature objects preview (Lightweight translucent highlighter pass + content objects)
                                                let hl_alpha = (self.canvas_state.highlighter_opacity * 110.0)
                                                    .clamp(24.0, 140.0) as u8;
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
                                                        let hl_stroke = Stroke::new(
                                                            (width * scale).max(1.5),
                                                            hl_col,
                                                        );
                                                        for w in points.windows(2) {
                                                            let p1 = origin
                                                                + Vec2::new(
                                                                    w[0].x * scale,
                                                                    w[0].y * scale,
                                                                );
                                                            let p2 = origin
                                                                + Vec2::new(
                                                                    w[1].x * scale,
                                                                    w[1].y * scale,
                                                                );
                                                            painter.line_segment(
                                                                [p1, p2],
                                                                hl_stroke,
                                                            );
                                                        }
                                                    }
                                                }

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
                                                                let stroke = Stroke::new(
                                                                    (width * scale).max(0.8),
                                                                    color.to_color32(),
                                                                );
                                                                for w in points.windows(2) {
                                                                    let p1 = origin
                                                                        + Vec2::new(
                                                                            w[0].x * scale,
                                                                            w[0].y * scale,
                                                                        );
                                                                    let p2 = origin
                                                                        + Vec2::new(
                                                                            w[1].x * scale,
                                                                            w[1].y * scale,
                                                                        );
                                                                    painter.line_segment(
                                                                        [p1, p2],
                                                                        stroke,
                                                                    );
                                                                }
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
                                                                    let p1 = origin
                                                                        + Vec2::new(
                                                                            x * scale,
                                                                            y * scale,
                                                                        );
                                                                    let p2 = origin
                                                                        + Vec2::new(
                                                                            (x + width) * scale,
                                                                            (y + height) * scale,
                                                                        );
                                                                    let r =
                                                                        Rect::from_two_pos(p1, p2);
                                                                    let rad =
                                                                        (r.width().min(r.height())
                                                                            * 0.5)
                                                                            .max(1.0);
                                                                    painter.circle_stroke(
                                                                        r.center(),
                                                                        rad,
                                                                        stroke,
                                                                    );
                                                                }
                                                                ShapeKind::Line => {
                                                                    let p1 = origin
                                                                        + Vec2::new(
                                                                            x * scale,
                                                                            y * scale,
                                                                        );
                                                                    let p2 = origin
                                                                        + Vec2::new(
                                                                            (x + width) * scale,
                                                                            (y + height) * scale,
                                                                        );
                                                                    painter.line_segment(
                                                                        [p1, p2],
                                                                        stroke,
                                                                    );
                                                                }
                                                                _ => {
                                                                    let verts =
                                                                        crate::geometry::shape_vertices(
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
                                                                                verts[(i + 1)
                                                                                    % verts.len()]
                                                                                .x
                                                                                    * scale,
                                                                                verts[(i + 1)
                                                                                    % verts.len()]
                                                                                .y
                                                                                    * scale,
                                                                            );
                                                                        painter.line_segment(
                                                                            [a, b],
                                                                            stroke,
                                                                        );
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
                                                                Vec2::new(
                                                                    half_w * 2.0,
                                                                    half_h * 2.0,
                                                                ),
                                                            );
                                                            if let Some(tex) = self
                                                                .canvas_state
                                                                .get_sidebar_thumb(
                                                                    &self.library.notebooks[nb_idx]
                                                                        .id,
                                                                    asset_id,
                                                                )
                                                            {
                                                                let rot_deg = (rotation
                                                                    .to_degrees()
                                                                    .round()
                                                                    as i32)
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
                                                            let p1 = origin
                                                                + Vec2::new(x * scale, y * scale);
                                                            let p2 = origin
                                                                + Vec2::new(
                                                                    (x + width) * scale,
                                                                    (y + height) * scale,
                                                                );
                                                            let r = Rect::from_two_pos(p1, p2);
                                                            painter.rect_filled(
                                                                r,
                                                                1.5,
                                                                color.to_color32(),
                                                            );
                                                        }
                                                        crate::model::DrawObject::Text {
                                                            x,
                                                            y,
                                                            text,
                                                            color,
                                                            rotation,
                                                            ..
                                                        } => {
                                                            let pos = origin
                                                                + Vec2::new(x * scale, y * scale);
                                                            let preview_text =
                                                                if text.chars().count() > 8 {
                                                                    format!(
                                                                        "{}…",
                                                                        text.chars()
                                                                            .take(7)
                                                                            .collect::<String>()
                                                                    )
                                                                } else {
                                                                    text.clone()
                                                                };
                                                            let galley = painter.layout_no_wrap(
                                                                preview_text,
                                                                FontId::proportional(8.0),
                                                                color.to_color32(),
                                                            );
                                                            let mut text_shape =
                                                                egui::epaint::TextShape::new(
                                                                    pos,
                                                                    galley,
                                                                    color.to_color32(),
                                                                );
                                                            text_shape.angle = *rotation;
                                                            painter.add(text_shape);
                                                        }
                                                        crate::model::DrawObject::Connector {
                                                            ..
                                                        } => {}
                                                        crate::model::DrawObject::Equation {
                                                            x,
                                                            y,
                                                            color,
                                                            ..
                                                        } => {
                                                            let pos = origin
                                                                + Vec2::new(x * scale, y * scale);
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
                                                            Pos2::new(
                                                                rx + rw * 0.5,
                                                                ry + rh - 4.0,
                                                            ),
                                                            Pos2::new(rx, ry + rh),
                                                        ],
                                                        palette.ribbon,
                                                        Stroke::NONE,
                                                    ));
                                                }

                                                // Checkbox badge jika dalam mode multi-select
                                                if self.thumb_select_mode {
                                                    let is_selected =
                                                        self.thumb_selected_pages.contains(&p_i);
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
                                                    painter.rect_filled(
                                                        badge_rect, RADIUS_SM, badge_bg,
                                                    );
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
                                                let is_thumb_selected =
                                                    self.thumb_selected_pages.contains(&p_i);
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

                                            ui.label(
                                                theme::ui_mono(format!("{}", p_i + 1), TYPE_META)
                                                    .color(if is_active {
                                                        palette.accent_text
                                                    } else {
                                                        palette.text_muted
                                                    }),
                                            );
                                            ui.add_space(SPACE_SM);
                                        });
                                    }

                                    // Execute deferred context menu actions
                                    if let Some((from_i, to_i)) = action_move_drag
                                        && from_i != to_i
                                    {
                                        self.push_doc_undo(nb_idx);
                                        self.library.notebooks[nb_idx].move_page(from_i, to_i);
                                        self.navigate_to_page(nb_idx, to_i);
                                        self.mark_dirty(&notebook_id);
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
                                        if let Some(p) = self.library.notebooks[nb_idx].pages.get(self.current_page_index) {
                                            self.canvas_state.spatial_grid.rebuild(&p.objects);
                                        }
                                        self.mark_dirty(&notebook_id);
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
                                        if let Some(p) = self.library.notebooks[nb_idx].pages.get(self.current_page_index) {
                                            self.canvas_state.spatial_grid.rebuild(&p.objects);
                                        }
                                        self.mark_dirty(&notebook_id);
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
                                        if let Some(p) = self.library.notebooks[nb_idx].pages.get(self.current_page_index) {
                                            self.canvas_state.spatial_grid.rebuild(&p.objects);
                                        }
                                        self.mark_dirty(&notebook_id);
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
                                        if let Some(new_idx) =
                                            self.library.notebooks[nb_idx].duplicate_page(idx)
                                        {
                                            self.navigate_to_page(nb_idx, new_idx);
                                            self.mark_dirty(&notebook_id);
                                        }
                                    }
                                    if let Some(idx) = action_delete {
                                        self.push_doc_undo(nb_idx);
                                        if let Ok(new_idx) = self.library.notebooks[nb_idx].delete_page(idx)
                                        {
                                            self.navigate_to_page(nb_idx, new_idx);
                                            self.mark_dirty(&notebook_id);
                                        }
                                    }
                                    if let Some(idx) = action_move_up {
                                        self.push_doc_undo(nb_idx);
                                        if self.library.notebooks[nb_idx].move_page(idx, idx - 1) {
                                            self.navigate_to_page(nb_idx, idx - 1);
                                            self.mark_dirty(&notebook_id);
                                        }
                                    }
                                    if let Some(idx) = action_move_down {
                                        self.push_doc_undo(nb_idx);
                                        if self.library.notebooks[nb_idx].move_page(idx, idx + 1) {
                                            self.navigate_to_page(nb_idx, idx + 1);
                                            self.mark_dirty(&notebook_id);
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
                                        self.mark_dirty(&notebook_id);
                                    }
                                    if let Some(idx) = action_insert_after {
                                        let (w, h, tmpl) = {
                                            let p = &self.library.notebooks[nb_idx].pages[idx];
                                            (p.width, p.height, p.template)
                                        };
                                        self.push_doc_undo(nb_idx);
                                        self.library.notebooks[nb_idx].insert_page(idx + 1, tmpl, w, h);
                                        self.navigate_to_page(nb_idx, idx + 1);
                                        self.mark_dirty(&notebook_id);
                                    }
                                    if let Some(idx) = action_change_size {
                                        self.navigate_to_page(nb_idx, idx);
                                        self.open_page_resize_modal(nb_idx, idx);
                                    }
                                });
                        }
                        SidebarTab::Bookmarks => {
                            ui.label(
                                theme::ui_medium(
                                    ctx,
                                    lang.tr("Halaman Berpenanda", "Bookmarked Pages"),
                                    TYPE_SECONDARY,
                                )
                                .color(palette.text_primary),
                            );
                            ui.add_space(SPACE_XS);
                            ui.separator();
                            ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    let mut unbookmark_idx = None;
                                    let mut jump_idx = None;
                                    let pages = &self.library.notebooks[nb_idx].pages;
                                    let bookmarked_list: Vec<(usize, &Page)> = pages
                                        .iter()
                                        .enumerate()
                                        .filter(|(_, p)| p.bookmarked)
                                        .collect();

                                    if bookmarked_list.is_empty() {
                                        ui.add_space(20.0);
                                        ui.label(
                                            RichText::new(lang.tr(
                                                "Belum ada penanda halaman.\nKlik pita penanda di bilah atas untuk menandai halaman.",
                                                "No bookmarks yet.\nClick the bookmark ribbon in the top bar to mark a page.",
                                            ))
                                            .size(TYPE_META)
                                            .color(palette.text_muted),
                                        );
                                    } else {
                                        for (p_i, p) in bookmarked_list {
                                            let is_cur = p_i == self.current_page_index;
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = SPACE_XS;
                                                let row_w = (ui.available_width() - 30.0).max(120.0);
                                                let (row_rect, row_resp) = ui.allocate_exact_size(
                                                    Vec2::new(row_w, ROW_COMPACT),
                                                    Sense::click(),
                                                );
                                                if ui.is_rect_visible(row_rect) {
                                                    let fill = if is_cur {
                                                        palette.accent_soft_bg
                                                    } else if row_resp.hovered() {
                                                        palette.bg_card_hover
                                                    } else {
                                                        Color32::TRANSPARENT
                                                    };
                                                    ui.painter().rect_filled(
                                                        row_rect,
                                                        RADIUS_MD,
                                                        fill,
                                                    );
                                                    icons::paint_icon(
                                                        ui.painter(),
                                                        Pos2::new(
                                                            row_rect.left() + 12.0,
                                                            row_rect.center().y,
                                                        ),
                                                        13.0,
                                                        palette.ribbon,
                                                        Icon::BookmarkRibbonFilled,
                                                    );
                                                    ui.painter().text(
                                                        Pos2::new(
                                                            row_rect.left() + 28.0,
                                                            row_rect.center().y,
                                                        ),
                                                        egui::Align2::LEFT_CENTER,
                                                        format!(
                                                            "{} {}",
                                                            lang.tr("Halaman", "Page"),
                                                            p_i + 1
                                                        ),
                                                        FontId::proportional(TYPE_SECONDARY),
                                                        if is_cur {
                                                            palette.accent_text
                                                        } else {
                                                            palette.text_primary
                                                        },
                                                    );
                                                }
                                                if row_resp.clicked() {
                                                    jump_idx = Some(p_i);
                                                }
                                                if icons::icon_button(
                                                    ui,
                                                    &palette,
                                                    Icon::Close,
                                                    false,
                                                    Vec2::splat(26.0),
                                                    12.0,
                                                )
                                                .on_hover_text(lang.tr(
                                                    "Hapus penanda",
                                                    "Remove bookmark",
                                                ))
                                                .clicked()
                                                {
                                                    unbookmark_idx = Some(p_i);
                                                }
                                            });
                                            let first_text = p.objects.iter().find_map(|o| {
                                                if let crate::model::DrawObject::Text { text, .. } = o {
                                                    Some(text.as_str())
                                                } else if let crate::model::DrawObject::StickyNote { text, .. } = o {
                                                    Some(text.as_str())
                                                } else if let crate::model::DrawObject::Shape { label: Some(lbl), .. } = o {
                                                    Some(lbl.text.as_str())
                                                } else {
                                                    None
                                                }
                                            });
                                            if let Some(txt) = first_text {
                                                let preview: String = txt.chars().take(24).collect();
                                                ui.label(
                                                    RichText::new(format!("  \"{preview}…\""))
                                                        .size(TYPE_META)
                                                        .color(palette.text_muted),
                                                );
                                            }
                                            ui.add_space(SPACE_XS);
                                        }
                                    }

                                    if let Some(j) = jump_idx {
                                        self.navigate_to_page(nb_idx, j);
                                    }
                                    if let Some(u) = unbookmark_idx {
                                        self.library.notebooks[nb_idx].pages[u].bookmarked = false;
                                        self.mark_dirty(&notebook_id);
                                    }
                                });
                        }
                        SidebarTab::Outline => {
                            ui.horizontal(|ui| {
                                ui.set_height(28.0);
                                ui.label(
                                    theme::ui_medium(
                                        ctx,
                                        lang.tr("Daftar Isi", "Outline"),
                                        TYPE_SECONDARY,
                                    )
                                    .color(palette.text_primary),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if icons::icon_text_button(
                                        ui,
                                        &palette,
                                        Icon::Plus,
                                        lang.tr("Tambah", "Add"),
                                        false,
                                        76.0,
                                    )
                                    .clicked()
                                    {
                                        self.new_outline_title = format!(
                                            "{} {}",
                                            lang.tr("Halaman", "Page"),
                                            self.current_page_index + 1
                                        );
                                        self.show_add_outline_modal = true;
                                    }
                                });
                            });
                            ui.add_space(SPACE_XS);
                            ui.separator();
                            ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    let mut delete_outline_idx = None;
                                    let mut jump_page = None;
                                    let outline = &self.library.notebooks[nb_idx].outline;

                                    if outline.is_empty() {
                                        ui.add_space(20.0);
                                        ui.label(
                                            RichText::new(lang.tr(
                                                "Belum ada daftar isi.\nKlik Tambah untuk menandai topik di halaman ini.",
                                                "No outline entries yet.\nClick Add to mark a section on this page.",
                                            ))
                                            .size(TYPE_META)
                                            .color(palette.text_muted),
                                        );
                                    } else {
                                        for (idx, item) in outline.iter().enumerate() {
                                            let is_cur = item.page_index == self.current_page_index;
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = SPACE_XS;
                                                let row_w = (ui.available_width() - 30.0).max(120.0);
                                                let (row_rect, row_resp) = ui.allocate_exact_size(
                                                    Vec2::new(row_w, ROW_COMPACT),
                                                    Sense::click(),
                                                );
                                                if ui.is_rect_visible(row_rect) {
                                                    let fill = if is_cur {
                                                        palette.accent_soft_bg
                                                    } else if row_resp.hovered() {
                                                        palette.bg_card_hover
                                                    } else {
                                                        Color32::TRANSPARENT
                                                    };
                                                    ui.painter().rect_filled(
                                                        row_rect,
                                                        RADIUS_MD,
                                                        fill,
                                                    );
                                                    ui.painter().text(
                                                        Pos2::new(
                                                            row_rect.left() + 8.0,
                                                            row_rect.center().y,
                                                        ),
                                                        egui::Align2::LEFT_CENTER,
                                                        &item.title,
                                                        FontId::proportional(TYPE_SECONDARY),
                                                        if is_cur {
                                                            palette.accent_text
                                                        } else {
                                                            palette.text_primary
                                                        },
                                                    );
                                                    ui.painter().text(
                                                        Pos2::new(
                                                            row_rect.right() - 8.0,
                                                            row_rect.center().y,
                                                        ),
                                                        egui::Align2::RIGHT_CENTER,
                                                        format!(
                                                            "{} {}",
                                                            lang.tr("Hal.", "p."),
                                                            item.page_index + 1
                                                        ),
                                                        FontId::monospace(TYPE_META),
                                                        palette.text_muted,
                                                    );
                                                }
                                                if row_resp.clicked() {
                                                    jump_page = Some(item.page_index);
                                                }
                                                if icons::icon_button(
                                                    ui,
                                                    &palette,
                                                    Icon::Close,
                                                    false,
                                                    Vec2::splat(26.0),
                                                    12.0,
                                                )
                                                .on_hover_text(lang.tr(
                                                    "Hapus dari daftar isi",
                                                    "Remove from outline",
                                                ))
                                                .clicked()
                                                {
                                                    delete_outline_idx = Some(idx);
                                                }
                                            });
                                            ui.add_space(SPACE_XS);
                                        }
                                    }

                                    if let Some(p) = jump_page
                                        && p < self.library.notebooks[nb_idx].pages.len()
                                    {
                                        self.navigate_to_page(nb_idx, p);
                                    }
                                    if let Some(d) = delete_outline_idx {
                                        self.library.notebooks[nb_idx].outline.remove(d);
                                        self.mark_dirty(&notebook_id);
                                    }
                                });
                        }
                    }
                });
        }
    }
}
