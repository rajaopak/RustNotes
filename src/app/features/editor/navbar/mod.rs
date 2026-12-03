mod bar;
mod more_menu;
mod popups;
#[cfg(test)]
mod tests;
mod tools_strip;
use crate::app::state::RustNotesApp;
use crate::canvas::{ActiveTool, hsv_to_rgb};
use eframe::egui::{self, Color32, Pos2, Stroke, Vec2};

pub(crate) fn paint_rainbow_circle(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    stroke: Stroke,
) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, Color32::WHITE);
    const SEGMENTS: usize = 12;
    for i in 0..=SEGMENTS {
        let frac = i as f32 / SEGMENTS as f32;
        let angle = frac * std::f32::consts::TAU;
        let (r, g, b) = hsv_to_rgb(frac * 360.0, 0.95, 1.0);
        let pos = center + Vec2::new(angle.cos(), angle.sin()) * radius;
        mesh.colored_vertex(pos, Color32::from_rgb(r, g, b));
    }
    for i in 0..SEGMENTS as u32 {
        mesh.add_triangle(0, 1 + i, 2 + i);
    }
    painter.add(mesh);
    painter.circle_stroke(center, radius, stroke);
}

impl RustNotesApp {
    /// Render navbar editor beserta pop-up bawaannya (digunakan terpadu maupun oleh test).
    /// Mengembalikan `false` jika pengguna memilih kembali ke perpustakaan.
    pub fn render_editor_navbar(&mut self, ctx: &egui::Context, nb_idx: usize) -> bool {
        if !self.render_editor_navbar_bar(ctx, nb_idx) {
            return false;
        }
        self.render_navbar_popups(ctx, nb_idx);
        true
    }

    pub(crate) fn tool_shortcut_action(tool: ActiveTool) -> crate::model::ShortcutAction {
        use crate::model::ShortcutAction;
        match tool {
            ActiveTool::Pen => ShortcutAction::ToolPen,
            ActiveTool::Pencil => ShortcutAction::ToolPencil,
            ActiveTool::Highlighter => ShortcutAction::ToolHighlighter,
            ActiveTool::Eraser => ShortcutAction::ToolEraser,
            ActiveTool::Shape(_) => ShortcutAction::ToolShape,
            ActiveTool::Connector => ShortcutAction::ToolConnector,
            ActiveTool::Lasso => ShortcutAction::ToolLasso,
            ActiveTool::Text => ShortcutAction::ToolText,
            ActiveTool::StickyNote => ShortcutAction::ToolStickyNote,
            ActiveTool::Equation => ShortcutAction::ToolEquation,
            ActiveTool::Laser => ShortcutAction::ToolLaser,
            ActiveTool::Hand => ShortcutAction::ToolHand,
        }
    }

    pub(crate) fn action_hover_text(
        &self,
        action: crate::model::ShortcutAction,
        label_id: &str,
        label_en: &str,
    ) -> String {
        let lang = self.settings.language;
        let key = self.settings.shortcuts.get(action).display_string();
        format!("{} ({key})", lang.tr(label_id, label_en))
    }

    pub(crate) fn tool_hover_text(&self, tool: ActiveTool) -> String {
        let lang = self.settings.language;
        let key = self
            .settings
            .shortcuts
            .get(Self::tool_shortcut_action(tool))
            .display_string();
        match tool {
            ActiveTool::Pen => format!(
                "{} ({key}) — {}",
                lang.tr("Pena", "Pen"),
                lang.tr(
                    "Klik lagi untuk atur ketebalan & warna",
                    "Click again for width & color",
                )
            ),
            ActiveTool::Pencil => format!(
                "{} ({key}) — {}",
                lang.tr("Pensil", "Pencil"),
                lang.tr("Goresan pensil", "Pencil stroke")
            ),
            ActiveTool::Highlighter => format!(
                "{} ({key}) — {}",
                lang.tr("Highlighter", "Highlighter"),
                lang.tr("Stabilo transparan", "Transparent highlighter")
            ),
            ActiveTool::Eraser => format!(
                "{} ({key}) — {}",
                lang.tr("Penghapus", "Eraser"),
                lang.tr(
                    "Klik lagi untuk opsi Partial / Whole Stroke",
                    "Click again for Partial / Whole Stroke",
                )
            ),
            ActiveTool::Shape(_) => format!(
                "{} ({key}) — {}",
                lang.tr("Bentuk", "Shapes"),
                lang.tr("Klik lagi untuk pilih bentuk", "Click again to pick shape")
            ),
            ActiveTool::Connector => format!(
                "{} ({key}) — {}",
                lang.tr("Konektor", "Connector"),
                lang.tr(
                    "Tarik garis penghubung antar bentuk",
                    "Connect shapes with smart lines",
                )
            ),
            ActiveTool::Lasso => format!("{} ({key})", lang.tr("Seleksi Lasso", "Lasso Selection")),
            ActiveTool::Text => format!("{} ({key})", lang.tr("Kotak Teks", "Text Box")),
            ActiveTool::StickyNote => {
                format!("{} ({key})", lang.tr("Catatan Tempel", "Sticky Note"))
            }
            ActiveTool::Equation => format!(
                "{} ({key})",
                lang.tr("Alat Rumus / LaTeX", "Equation / LaTeX Tool")
            ),
            ActiveTool::Laser => format!("{} ({key})", lang.tr("Penunjuk Laser", "Laser Pointer")),
            ActiveTool::Hand => format!(
                "{} ({key})",
                lang.tr("Mode Tangan / Geser Kanvas", "Hand / Pan Mode")
            ),
        }
    }
}
