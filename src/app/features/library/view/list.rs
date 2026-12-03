use super::LibraryContentActions;
use super::grid::show_notebook_context_menu;
use crate::app::features::library::layout::{folder_path_label, format_relative_time};
use crate::app::state::RustNotesApp;
use crate::app::types::LibraryDragPayload;
use crate::app::ui::cover::fit_title_to_width;
use crate::app::ui::icons::{Icon, paint_icon};
use crate::app::ui::theme::{
    RADIUS_MD, RADIUS_SM, SPACE_LG, SPACE_SM, TYPE_BODY, TYPE_META, UiPalette,
};
use crate::model::AppLanguage;
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

impl RustNotesApp {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_notebooks_list(
        &self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        palette: UiPalette,
        lang: AppLanguage,
        avail_w: f32,
        notebooks_to_show: &[(usize, Option<String>)],
        now_ms: i64,
        _show_folder_badge: bool,
        ctrl_held: bool,
        actions: &mut LibraryContentActions,
    ) {
        let row_w = avail_w;
        let show_meta_cols = row_w >= 540.0;
        for (orig_idx, snippet) in notebooks_to_show {
            let note = &self.library.notebooks[*orig_idx];
            let nb_id = note.id.clone();
            let is_selected = self.library_selected_ids.contains(&nb_id);
            let row_h = if snippet.is_some() { 60.0 } else { 48.0 };

            let (rect, resp) =
                ui.allocate_exact_size(Vec2::new(row_w, row_h), Sense::click_and_drag());
            if resp.drag_started() && !note.trashed {
                let ids = if is_selected && !self.library_selected_ids.is_empty() {
                    self.library_selected_ids.iter().cloned().collect()
                } else {
                    vec![nb_id.clone()]
                };
                actions.start_drag = Some(LibraryDragPayload::Notebooks(ids));
            }

            let fav_rect = Rect::from_center_size(
                rect.right_center() - Vec2::new(22.0, 0.0),
                Vec2::splat(24.0),
            );
            let ptr_pos = ctx.input(|i| i.pointer.hover_pos());
            let fav_hovered = ptr_pos.is_some_and(|p| fav_rect.contains(p));

            if ui.clip_rect().expand(200.0).intersects(rect) {
                let painter = ui.painter_at(rect);
                let row_bg = if is_selected {
                    palette.bg_card_selected
                } else if resp.hovered() {
                    palette.bg_card_hover
                } else {
                    palette.bg_card
                };
                painter.rect_filled(rect, RADIUS_MD, row_bg);
                if is_selected {
                    painter.rect_stroke(
                        rect,
                        RADIUS_MD,
                        Stroke::new(1.5_f32, palette.border_accent),
                        StrokeKind::Inside,
                    );
                }
                // Cover color strip at left edge
                painter.rect_filled(
                    Rect::from_min_size(rect.min, Vec2::new(6.0, row_h)),
                    CornerRadius {
                        nw: 8,
                        ne: 0,
                        se: 0,
                        sw: 8,
                    },
                    note.cover_color.to_color32(),
                );

                let mut left_x = rect.left() + SPACE_LG;
                if self.library_select_mode || is_selected {
                    let cb = Rect::from_center_size(
                        Pos2::new(left_x + 8.0, rect.center().y),
                        Vec2::splat(16.0),
                    );
                    painter.rect_filled(
                        cb,
                        RADIUS_SM,
                        if is_selected {
                            palette.accent
                        } else {
                            palette.btn_neutral_bg
                        },
                    );
                    painter.rect_stroke(
                        cb,
                        RADIUS_SM,
                        Stroke::new(1.0_f32, palette.border_strong),
                        StrokeKind::Outside,
                    );
                    if is_selected {
                        paint_icon(&painter, cb.center(), 11.0, Color32::WHITE, Icon::Check);
                    }
                    left_x += 24.0;
                }

                let max_title_w = if show_meta_cols {
                    (row_w - 288.0).max(120.0)
                } else {
                    (row_w - 96.0).max(80.0)
                };
                let title_font = FontId::proportional(TYPE_BODY);
                let fitted_title = fit_title_to_width(
                    &painter,
                    &note.title,
                    &title_font,
                    palette.text_primary,
                    max_title_w,
                );
                if let Some(snip) = snippet {
                    painter.text(
                        Pos2::new(left_x, rect.top() + 12.0),
                        egui::Align2::LEFT_TOP,
                        fitted_title,
                        title_font,
                        palette.text_primary,
                    );
                    painter.text(
                        Pos2::new(left_x, rect.top() + 34.0),
                        egui::Align2::LEFT_TOP,
                        snip,
                        FontId::proportional(TYPE_META),
                        palette.accent_text,
                    );
                } else {
                    painter.text(
                        Pos2::new(left_x, rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        fitted_title,
                        title_font,
                        palette.text_primary,
                    );
                }

                paint_icon(
                    &painter,
                    fav_rect.center(),
                    15.0,
                    if note.favorite {
                        palette.ribbon
                    } else if fav_hovered {
                        palette.text_primary
                    } else {
                        palette.text_muted
                    },
                    if note.favorite {
                        Icon::BookmarkRibbonFilled
                    } else {
                        Icon::BookmarkRibbon
                    },
                );

                if show_meta_cols {
                    let page_count =
                        Self::notebook_page_count_from_map(&self.lazy_notebook_metas, note);
                    let page_str = if page_count == 1 {
                        lang.tr("hal.", "page")
                    } else {
                        lang.tr("hal.", "pages")
                    };
                    let rel = format_relative_time(note.updated_at, now_ms, lang);
                    let folder_txt = if note.folder_id.is_some() {
                        format!(
                            "{} · ",
                            folder_path_label(
                                &self.library.folders,
                                note.folder_id.as_deref(),
                                lang.tr("Dokumen", "Docs"),
                            )
                        )
                    } else {
                        String::new()
                    };
                    painter.text(
                        rect.right_center() - Vec2::new(48.0, 0.0),
                        egui::Align2::RIGHT_CENTER,
                        format!("{folder_txt}{page_count} {page_str} · {rel}",),
                        FontId::monospace(TYPE_META),
                        palette.text_muted,
                    );
                }
            }

            if resp.clicked() {
                if fav_hovered && !note.trashed {
                    actions.to_toggle_fav = Some(*orig_idx);
                } else if self.library_select_mode || ctrl_held {
                    actions.to_toggle_select = Some(nb_id.clone());
                } else if !note.trashed {
                    actions.to_open = Some(nb_id.clone());
                }
            }

            resp.context_menu(|ui| {
                show_notebook_context_menu(ui, palette, lang, *orig_idx, note, actions);
            });
            ui.add_space(SPACE_SM);
        }
    }
}
