use crate::app::state::RustNotesApp;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{
    self, RADIUS_MD, ROW_COMPACT, SPACE_XS, TYPE_META, TYPE_SECONDARY, UiPalette,
};
use crate::model::{AppLanguage, Page};
use eframe::egui::{self, Color32, FontId, Pos2, RichText, ScrollArea, Sense, Vec2};

impl RustNotesApp {
    pub(super) fn render_sidebar_bookmarks_tab(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        nb_idx: usize,
        notebook_id: &str,
        palette: UiPalette,
        lang: AppLanguage,
    ) {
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
                                        self.mark_dirty(notebook_id);
                                    }
                                });
    }
}
