mod bookmarks;
mod outline;
mod thumbnails;
use crate::app::state::RustNotesApp;
use crate::app::types::SidebarTab;
use crate::app::ui::icons::{self, Icon};
use crate::app::ui::theme::{RADIUS_MD, SIDEBAR_EDITOR_WIDTH, SPACE_SM, SPACE_XS, UiPalette};
use eframe::egui::{self, Color32, FontId, Pos2, Sense, Stroke, StrokeKind, Vec2};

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
                                ui.painter().rect(
                                    rect,
                                    RADIUS_MD,
                                    fill,
                                    border,
                                    StrokeKind::Inside,
                                );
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
                        SidebarTab::Thumbnails => self.render_sidebar_thumbnails_tab(
                            ui,
                            ctx,
                            nb_idx,
                            &notebook_id,
                            palette,
                            lang,
                        ),
                        SidebarTab::Bookmarks => self.render_sidebar_bookmarks_tab(
                            ui,
                            ctx,
                            nb_idx,
                            &notebook_id,
                            palette,
                            lang,
                        ),
                        SidebarTab::Outline => self.render_sidebar_outline_tab(
                            ui,
                            ctx,
                            nb_idx,
                            &notebook_id,
                            palette,
                            lang,
                        ),
                    }
                });
        }
    }
}
