use super::LibraryContentActions;
use crate::app::features::library::layout::{
    can_move_folder_into, compute_folder_grid, compute_responsive_grid, folder_path_label,
    format_relative_time,
};
use crate::app::ops::COVER_THUMB_MAX_DISK_LOADS_PER_FRAME;
use crate::app::state::RustNotesApp;
use crate::app::types::{LibraryDragPayload, NavView};
use crate::app::ui::cover::{
    compute_page_preview_rect, draw_page_preview_card, fit_title_to_width, page_preview_inner_slot,
};
use crate::app::ui::icons::{Icon, paint_empty_state_illustration, paint_icon};
use crate::app::ui::theme::{
    RADIUS_LG, RADIUS_SM, SPACE_LG, SPACE_MD, SPACE_SM, SPACE_XS, TYPE_BODY, TYPE_HEADING,
    TYPE_META, TYPE_SECONDARY, UiPalette, primary_action_button, ui_medium, ui_mono,
};
use crate::model::{AppLanguage, Folder, Notebook};
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2,
};

pub(super) fn show_notebook_context_menu(
    ui: &mut egui::Ui,
    palette: UiPalette,
    lang: AppLanguage,
    orig_idx: usize,
    note: &Notebook,
    actions: &mut LibraryContentActions,
) {
    if note.trashed {
        if ui
            .button(lang.tr("Pulihkan Buku", "Restore Notebook"))
            .clicked()
        {
            actions.to_restore = Some(orig_idx);
            ui.close_menu();
        }
        if ui
            .button(
                RichText::new(lang.tr("Hapus Permanen", "Delete Permanently"))
                    .color(palette.danger),
            )
            .clicked()
        {
            actions.to_delete_perm = Some((note.id.clone(), note.title.clone()));
            ui.close_menu();
        }
    } else {
        if ui.button(lang.tr("Buka", "Open")).clicked() {
            actions.to_open = Some(note.id.clone());
            ui.close_menu();
        }
        if ui
            .button(lang.tr("Ubah Nama & Sampul", "Rename & Edit Cover"))
            .clicked()
        {
            actions.to_rename_nb = Some((
                note.id.clone(),
                note.title.clone(),
                note.cover_color.to_color32(),
            ));
            ui.close_menu();
        }
        let fav_text = if note.favorite {
            lang.tr("Hapus dari Favorit", "Remove Favorite")
        } else {
            lang.tr("Tambah ke Favorit", "Add to Favorites")
        };
        if ui.button(fav_text).clicked() {
            actions.to_toggle_fav = Some(orig_idx);
            ui.close_menu();
        }
        if ui.button(lang.tr("Duplikasi", "Duplicate")).clicked() {
            actions.to_duplicate = Some(orig_idx);
            ui.close_menu();
        }
        ui.separator();
        if ui
            .button(lang.tr("Pindah ke Folder", "Move to Folder"))
            .clicked()
        {
            actions.action_move_nb = Some(note.id.clone());
            ui.close_menu();
        }
        ui.separator();
        if ui
            .button(lang.tr("Ekspor sebagai .rnote", "Export as .rnote"))
            .clicked()
        {
            actions.to_export_zip = Some((note.id.clone(), note.title.clone()));
            ui.close_menu();
        }
        ui.separator();
        if ui
            .button(
                RichText::new(lang.tr("Pindah ke Sampah", "Move to Trash")).color(palette.danger),
            )
            .clicked()
        {
            actions.to_trash = Some(orig_idx);
            ui.close_menu();
        }
    }
}

impl RustNotesApp {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_subfolders_grid(
        &self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        palette: UiPalette,
        lang: AppLanguage,
        avail_w: f32,
        current_subfolders: &[Folder],
        pointer_released: bool,
        actions: &mut LibraryContentActions,
    ) {
        let dragging_any = self.library_drag_payload.is_some();
        if !current_subfolders.is_empty() {
            ui.label(
                ui_medium(ctx, lang.tr("Folder", "Folders"), TYPE_META).color(palette.text_muted),
            );
            ui.add_space(SPACE_SM);

            let folder_gap = SPACE_MD;
            let (f_cols, f_card_w) = compute_folder_grid(avail_w, 0.0, folder_gap);
            let f_card_h = 68.0;

            let mut folder_nb_counts: std::collections::HashMap<&str, usize> =
                std::collections::HashMap::new();
            for n in &self.library.notebooks {
                if !n.trashed
                    && let Some(fid) = n.folder_id.as_deref()
                {
                    *folder_nb_counts.entry(fid).or_insert(0) += 1;
                }
            }
            let mut folder_sub_counts: std::collections::HashMap<&str, usize> =
                std::collections::HashMap::new();
            for f in &self.library.folders {
                if let Some(pid) = f.parent_id.as_deref() {
                    *folder_sub_counts.entry(pid).or_insert(0) += 1;
                }
            }

            for row in current_subfolders.chunks(f_cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = folder_gap;
                    for folder in row {
                        let item_cnt = folder_nb_counts
                            .get(folder.id.as_str())
                            .copied()
                            .unwrap_or(0);
                        let sub_cnt = folder_sub_counts
                            .get(folder.id.as_str())
                            .copied()
                            .unwrap_or(0);

                        let (rect, resp) = ui.allocate_exact_size(
                            Vec2::new(f_card_w, f_card_h),
                            Sense::click_and_drag(),
                        );
                        let can_accept_drop = match &self.library_drag_payload {
                            Some(LibraryDragPayload::Notebooks(_)) => true,
                            Some(LibraryDragPayload::Folder(src_fid)) => {
                                src_fid != &folder.id
                                    && can_move_folder_into(
                                        &self.library.folders,
                                        src_fid,
                                        Some(&folder.id),
                                    )
                            }
                            None => false,
                        };
                        let is_drop_target = can_accept_drop && resp.hovered();

                        if resp.drag_started() {
                            actions.start_drag =
                                Some(LibraryDragPayload::Folder(folder.id.clone()));
                        }
                        if is_drop_target && pointer_released {
                            actions.drop_to_folder = Some(Some(folder.id.clone()));
                        }

                        if ui.clip_rect().expand(200.0).intersects(rect) {
                            let painter = ui.painter_at(rect);
                            let bg_col = if is_drop_target {
                                palette.bg_card_selected
                            } else if resp.hovered() {
                                palette.bg_card_hover
                            } else {
                                palette.bg_card
                            };
                            painter.rect_filled(rect, RADIUS_LG, bg_col);
                            if is_drop_target {
                                painter.rect_stroke(
                                    rect,
                                    RADIUS_LG,
                                    Stroke::new(1.5_f32, palette.accent),
                                    StrokeKind::Inside,
                                );
                            }
                            painter.rect_filled(
                                Rect::from_min_size(rect.min, Vec2::new(rect.width(), 4.0)),
                                CornerRadius {
                                    nw: 12,
                                    ne: 12,
                                    se: 0,
                                    sw: 0,
                                },
                                folder.color.to_color32(),
                            );

                            paint_icon(
                                &painter,
                                Pos2::new(rect.left() + 20.0, rect.center().y),
                                18.0,
                                palette.text_secondary,
                                Icon::Folder,
                            );

                            let name_font = FontId::proportional(TYPE_BODY);
                            let fitted_name = fit_title_to_width(
                                &painter,
                                &folder.name,
                                &name_font,
                                palette.text_primary,
                                (f_card_w - 52.0).max(40.0),
                            );
                            painter.text(
                                rect.left_top() + Vec2::new(40.0, 16.0),
                                egui::Align2::LEFT_TOP,
                                fitted_name,
                                name_font,
                                palette.text_primary,
                            );

                            let sub_label = if is_drop_target {
                                lang.tr("Lepas di sini", "Drop here").to_string()
                            } else if sub_cnt > 0 {
                                match lang {
                                    AppLanguage::Indonesian => {
                                        format!("{item_cnt} buku · {sub_cnt} folder")
                                    }
                                    AppLanguage::English => {
                                        format!("{item_cnt} notes · {sub_cnt} folders")
                                    }
                                }
                            } else {
                                match lang {
                                    AppLanguage::Indonesian => {
                                        format!("{item_cnt} buku")
                                    }
                                    AppLanguage::English => {
                                        format!("{item_cnt} items")
                                    }
                                }
                            };
                            painter.text(
                                rect.left_top() + Vec2::new(40.0, 38.0),
                                egui::Align2::LEFT_TOP,
                                sub_label,
                                FontId::proportional(TYPE_META),
                                if is_drop_target {
                                    palette.accent_text
                                } else {
                                    palette.text_muted
                                },
                            );
                        }

                        if resp.clicked() && !dragging_any {
                            actions.action_open_folder = Some(folder.id.clone());
                        }
                        resp.context_menu(|ui| {
                            if ui.button(lang.tr("Buka Folder", "Open Folder")).clicked() {
                                actions.action_open_folder = Some(folder.id.clone());
                                ui.close_menu();
                            }
                            if ui
                                .button(lang.tr("Ubah Nama & Warna", "Rename & Color"))
                                .clicked()
                            {
                                actions.action_rename_folder = Some((
                                    folder.id.clone(),
                                    folder.name.clone(),
                                    folder.color.to_color32(),
                                ));
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui
                                .button(
                                    RichText::new(lang.tr("Hapus Folder", "Delete Folder"))
                                        .color(palette.danger),
                                )
                                .clicked()
                            {
                                actions.action_delete_folder = Some(folder.id.clone());
                                ui.close_menu();
                            }
                        });
                    }
                });
                ui.add_space(SPACE_MD);
            }
            ui.add_space(SPACE_SM);
        }

        // 2. Context-aware Empty State
    }

    pub(super) fn render_library_empty_state(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        palette: UiPalette,
        lang: AppLanguage,
        no_subfolders: bool,
        query_is_empty: bool,
    ) {
        if no_subfolders {
            ui.vertical_centered(|ui| {
                                    ui.add_space(64.0);
                                    let (empty_icon, empty_title, empty_sub, show_create_cta) =
                                        if !query_is_empty {
                                            (
                                                Icon::Search,
                                                lang.tr(
                                                    "Tidak ditemukan hasil cocok",
                                                    "No matching notes found",
                                                ),
                                                lang.tr(
                                                    "Coba kata kunci lain atau bersihkan kolom pencarian",
                                                    "Try a different keyword or clear the search filter",
                                                ),
                                                false,
                                            )
                                        } else if self.current_nav_view == NavView::Trash {
                                            (
                                                Icon::Trash,
                                                lang.tr("Sampah kosong", "Trash is empty"),
                                                lang.tr(
                                                    "Buku catatan yang dihapus akan tampil di sini sebelum dihapus permanen",
                                                    "Deleted notebooks appear here before permanent removal",
                                                ),
                                                false,
                                            )
                                        } else if self.current_nav_view == NavView::Favorites {
                                            (
                                                Icon::BookmarkRibbon,
                                                lang.tr(
                                                    "Belum ada buku favorit",
                                                    "No favorite notebooks yet",
                                                ),
                                                lang.tr(
                                                    "Tandai buku penting dengan pita pembatas untuk akses cepat",
                                                    "Bookmark important notebooks with the ribbon for quick access",
                                                ),
                                                false,
                                            )
                                        } else {
                                            (
                                                Icon::BrandNotebook,
                                                lang.tr(
                                                    "Belum ada buku catatan",
                                                    "No notebooks yet",
                                                ),
                                                lang.tr(
                                                    "Buat buku catatan baru atau seret berkas PDF ke jendela ini",
                                                    "Create a new notebook or drop a PDF file into this window",
                                                ),
                                                true,
                                            )
                                        };
                                    let (ill_rect, _) =
                                        ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                                    paint_empty_state_illustration(
                                        ui.painter(),
                                        ill_rect.center(),
                                        &palette,
                                        empty_icon,
                                    );
                                    ui.add_space(SPACE_MD);
                                    ui.label(
                                        ui_medium(ctx, empty_title, TYPE_HEADING)
                                            .color(palette.text_primary),
                                    );
                                    ui.add_space(SPACE_XS);
                                    ui.label(
                                        RichText::new(empty_sub)
                                            .size(TYPE_SECONDARY)
                                            .color(palette.text_muted),
                                    );
                                    if show_create_cta {
                                        ui.add_space(SPACE_LG);
                                        if primary_action_button(
                                            ui,
                                            &palette,
                                            lang.tr("Buat Buku Catatan", "Create Notebook"),
                                            156.0,
                                        )
                                        .clicked()
                                        {
                                            self.show_new_notebook_modal = true;
                                            self.new_notebook_title.clear();
                                        }
                                    }
                                });
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_notebooks_grid(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        palette: UiPalette,
        lang: AppLanguage,
        avail_w: f32,
        notebooks_to_show: &[(usize, Option<String>)],
        now_ms: i64,
        show_folder_badge: bool,
        ctrl_held: bool,
        actions: &mut LibraryContentActions,
    ) {
        let gap_x = SPACE_LG;
        let metrics = compute_responsive_grid(avail_w, 0.0, gap_x, 132.0, 152.0, 184.0, 1.24);
        let mut disk_loads_remaining = COVER_THUMB_MAX_DISK_LOADS_PER_FRAME;
        let mut allow_backfill = true;
        let mut needs_more_backfill = false;

        for row in notebooks_to_show.chunks(metrics.cols) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap_x;
                for (orig_idx, snippet) in row {
                    let (
                        nb_id,
                        nb_title,
                        nb_trashed,
                        nb_favorite,
                        page_count,
                        first_page_dims,
                        paper_color_hint,
                    ) = {
                        let note = &self.library.notebooks[*orig_idx];
                        let dims = Self::notebook_first_page_size_from_map(
                            &self.lazy_notebook_metas,
                            note,
                        );
                        let page_count =
                            Self::notebook_page_count_from_map(&self.lazy_notebook_metas, note);
                        let paper_col = note
                            .pages
                            .first()
                            .map(|p| p.paper_color.to_color32())
                            .unwrap_or(Color32::from_rgb(252, 250, 245));
                        (
                            note.id.clone(),
                            note.title.clone(),
                            note.trashed,
                            note.favorite,
                            page_count,
                            dims,
                            paper_col,
                        )
                    };
                    let is_selected = self.library_selected_ids.contains(&nb_id);
                    let is_being_dragged = match &self.library_drag_payload {
                        Some(LibraryDragPayload::Notebooks(ids)) => ids.contains(&nb_id),
                        _ => false,
                    };

                    ui.vertical(|ui| {
                        ui.set_width(metrics.card_width);

                        let (rect, resp) = ui.allocate_exact_size(
                            Vec2::new(metrics.card_width, metrics.card_height),
                            Sense::click_and_drag(),
                        );

                        if resp.drag_started() && !nb_trashed {
                            let ids = if is_selected && !self.library_selected_ids.is_empty() {
                                self.library_selected_ids.iter().cloned().collect()
                            } else {
                                vec![nb_id.clone()]
                            };
                            actions.start_drag = Some(LibraryDragPayload::Notebooks(ids));
                        }

                        let is_card_visible = ui.clip_rect().expand(200.0).intersects(rect);
                        let thumb = if is_card_visible {
                            let t = self.get_or_load_cover_thumb(
                                ctx,
                                &nb_id,
                                &mut disk_loads_remaining,
                                &mut allow_backfill,
                            );
                            if t.is_none()
                                && !self.cover_thumb_missing.contains(&nb_id)
                                && (disk_loads_remaining == 0 || !allow_backfill)
                            {
                                needs_more_backfill = true;
                            }
                            t
                        } else {
                            None
                        };

                        let (page_w, page_h) = first_page_dims
                            .or_else(|| {
                                thumb.as_ref().map(|t| {
                                    let s = t.size_vec2();
                                    (s.x, s.y)
                                })
                            })
                            .unwrap_or((595.0, 842.0));
                        let inner_slot = page_preview_inner_slot(rect, page_count);
                        let preview_rect = compute_page_preview_rect(inner_slot, page_w, page_h);
                        let fav_rect = Rect::from_min_size(
                            Pos2::new(preview_rect.right() - 28.0, preview_rect.top() + 4.0),
                            Vec2::splat(24.0),
                        );
                        let ptr_pos = ctx.input(|i| i.pointer.hover_pos());
                        let card_hovered =
                            resp.hovered() || ptr_pos.is_some_and(|p| rect.contains(p));
                        let fav_hovered = ptr_pos.is_some_and(|p| fav_rect.contains(p));
                        let mut handled_overlay_click = false;

                        if is_card_visible {
                            let painter = ui.painter_at(rect);
                            let drawn_rect = draw_page_preview_card(
                                &painter,
                                rect,
                                page_w,
                                page_h,
                                page_count,
                                thumb.as_ref(),
                                paper_color_hint,
                                palette.is_dark,
                            );

                            let preview_rounding = CornerRadius::same(6);
                            if is_being_dragged {
                                painter.rect_filled(
                                    drawn_rect,
                                    preview_rounding,
                                    Color32::from_rgba_unmultiplied(0, 0, 0, 90),
                                );
                            }

                            if is_selected {
                                painter.rect_stroke(
                                    drawn_rect,
                                    preview_rounding,
                                    Stroke::new(2.0_f32, palette.accent),
                                    StrokeKind::Inside,
                                );
                            }

                            // Selection Checkbox Badge
                            if self.library_select_mode || is_selected {
                                let cb_rect = Rect::from_min_size(
                                    drawn_rect.left_top() + Vec2::new(6.0, 6.0),
                                    Vec2::splat(20.0),
                                );
                                painter.rect_filled(
                                    cb_rect,
                                    RADIUS_SM,
                                    if is_selected {
                                        palette.accent
                                    } else {
                                        Color32::from_rgba_unmultiplied(20, 20, 22, 180)
                                    },
                                );
                                painter.rect_stroke(
                                    cb_rect,
                                    RADIUS_SM,
                                    Stroke::new(1.0_f32, Color32::WHITE),
                                    StrokeKind::Outside,
                                );
                                if is_selected {
                                    paint_icon(
                                        &painter,
                                        cb_rect.center(),
                                        12.0,
                                        Color32::WHITE,
                                        Icon::Check,
                                    );
                                }
                            }

                            if (nb_favorite || card_hovered)
                                && !nb_trashed
                                && !self.library_select_mode
                            {
                                painter.rect_filled(
                                    fav_rect,
                                    RADIUS_SM,
                                    Color32::from_rgba_unmultiplied(20, 20, 22, 170),
                                );
                                paint_icon(
                                    &painter,
                                    fav_rect.center(),
                                    13.0,
                                    if nb_favorite {
                                        Color32::from_rgb(229, 182, 58)
                                    } else {
                                        Color32::WHITE
                                    },
                                    if nb_favorite {
                                        Icon::BookmarkRibbonFilled
                                    } else {
                                        Icon::BookmarkRibbon
                                    },
                                );
                            }
                        }
                        if card_hovered
                            && !nb_trashed
                            && !self.library_select_mode
                            && resp.clicked()
                            && fav_hovered
                        {
                            actions.to_toggle_fav = Some(*orig_idx);
                            handled_overlay_click = true;
                        }

                        if !handled_overlay_click && resp.clicked() {
                            if self.library_select_mode || ctrl_held {
                                actions.to_toggle_select = Some(nb_id.clone());
                            } else if !nb_trashed {
                                actions.to_open = Some(nb_id.clone());
                            }
                        }

                        let note = &self.library.notebooks[*orig_idx];
                        resp.context_menu(|ui| {
                            show_notebook_context_menu(ui, palette, lang, *orig_idx, note, actions);
                        });

                        ui.add_space(SPACE_SM);
                        let title_font = FontId::proportional(TYPE_BODY);
                        let card_title = fit_title_to_width(
                            ui.painter(),
                            &nb_title,
                            &title_font,
                            palette.text_primary,
                            metrics.card_width,
                        );
                        ui.label(ui_medium(ctx, card_title, TYPE_BODY).color(palette.text_primary));

                        let page_str = if page_count == 1 {
                            lang.tr("hal.", "page")
                        } else {
                            lang.tr("hal.", "pages")
                        };
                        let rel_time = format_relative_time(note.updated_at, now_ms, lang);
                        ui.label(
                            ui_mono(format!("{page_count} {page_str} · {rel_time}",), TYPE_META)
                                .color(palette.text_muted),
                        );
                        if show_folder_badge && note.folder_id.is_some() {
                            let path_txt = folder_path_label(
                                &self.library.folders,
                                note.folder_id.as_deref(),
                                lang.tr("Dokumen", "Docs"),
                            );
                            let path_font = FontId::proportional(TYPE_META);
                            let fitted_path = fit_title_to_width(
                                ui.painter(),
                                &path_txt,
                                &path_font,
                                palette.text_secondary,
                                metrics.card_width - 16.0,
                            );
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = SPACE_XS;
                                let (ic_r, _) =
                                    ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                                paint_icon(
                                    ui.painter(),
                                    ic_r.center(),
                                    11.0,
                                    palette.text_muted,
                                    Icon::Folder,
                                );
                                ui.label(
                                    RichText::new(fitted_path)
                                        .size(TYPE_META)
                                        .color(palette.text_secondary),
                                );
                            });
                        }
                        if let Some(snip) = snippet {
                            ui.label(
                                RichText::new(snip)
                                    .size(TYPE_META)
                                    .color(palette.accent_text),
                            );
                        }
                    });
                }
            });
            ui.add_space(SPACE_LG);
        }
        if needs_more_backfill {
            ctx.request_repaint();
        }
    }
}
