use crate::app::state::RustNotesApp;
use crate::app::ui::theme::{RADIUS_MD, TYPE_META, UiPalette};
use crate::model::FloatingToolBarDock;
use eframe::egui::{self, Color32, FontId, Pos2, Rect, Stroke, StrokeKind, Vec2};

const EDGE_MARGIN: f32 = 12.0;
const UNDO_PILL_CLEAR_X: f32 = 232.0;
const UNDO_PILL_CLEAR_Y: f32 = 56.0;
const ZOOM_PILL_COLLAPSED_X: f32 = 64.0;
const ZOOM_PILL_EXPANDED_X: f32 = 274.0;
const ZOOM_PILL_CLEAR_Y: f32 = 56.0;
pub(super) const VERTICAL_BAR_INNER_WIDTH: f32 = 46.0;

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
    /// Menampilkan 4 zona target docking saat pengguna menyeret grip Floating Tool Bar.
    pub(super) fn render_floating_dock_drop_zones(&self, ctx: &egui::Context, canvas_rect: Rect) {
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
