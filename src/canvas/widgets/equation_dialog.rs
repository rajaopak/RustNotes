use crate::app::theme::{self, RADIUS_MD, SPACE_SM, SPACE_XS, TYPE_META, UiPalette};
use crate::canvas::state::CanvasState;
use crate::model::{DrawObject, Page};
use eframe::egui::{self, Pos2, Stroke, Vec2};

/// Dialog modal untuk membuat dan mengedit rumus matematika LaTeX (Task 10)
pub fn render_equation_modal_dialog(ctx: &egui::Context, state: &mut CanvasState, page: &mut Page) {
    if !state.show_equation_dialog {
        return;
    }

    let pal = UiPalette::from_visuals(&ctx.style().visuals);
    let lang = state.language;
    let mut open = true;
    let title = if state.editing_equation_id.is_some() {
        lang.tr(
            "Edit LaTeX (Rumus, Tabel, Grafik, Geometri)",
            "Edit LaTeX (Formula, Table, Graph, Geometry)",
        )
    } else {
        lang.tr(
            "Sisipkan LaTeX (Rumus, Tabel, Grafik, Geometri)",
            "Insert LaTeX (Formula, Table, Graph, Geometry)",
        )
    };

    let mut insert_action = false;
    let mut close_action = false;

    let clean_buffer = state.equation_latex_buffer.trim();
    let is_empty = clean_buffer.is_empty();
    let parse_result = if is_empty {
        Ok(Vec::new())
    } else {
        crate::geometry::math::parse_latex_math(clean_buffer)
    };

    let is_valid = !is_empty && parse_result.is_ok();

    let screen_rect = ctx.screen_rect();
    let max_w = (screen_rect.width() * 0.95).max(460.0);
    let max_h = (screen_rect.height() * 0.92).max(400.0);

    egui::Window::new(title)
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(screen_rect.center())
        .default_size(Vec2::new(660.0, 620.0))
        .min_width(440.0)
        .min_height(380.0)
        .max_width(max_w)
        .max_height(max_h)
        .constrain_to(screen_rect)
        .frame(theme::modal_frame(&pal))
        .show(ctx, |ui| {
            // Pinned bottom footer agar tombol tindakan ("Sisipkan ke Halaman" / "Batal") tetap terlihat
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.add_space(SPACE_XS);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = SPACE_SM;
                    ui.add_enabled_ui(is_valid, |ui| {
                        let btn_text = if state.editing_equation_id.is_some() {
                            lang.tr("Perbarui Persamaan", "Update Equation")
                        } else {
                            lang.tr("Sisipkan ke Halaman", "Insert onto Page")
                        };
                        if theme::primary_action_button(ui, &pal, btn_text, 152.0).clicked() {
                            insert_action = true;
                        }
                    });
                    if theme::secondary_action_button(ui, &pal, lang.tr("Batal", "Cancel"), 88.0)
                        .clicked()
                    {
                        close_action = true;
                    }
                });
                ui.add_space(SPACE_XS);
                ui.separator();

                ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(SPACE_SM, SPACE_SM);

                            ui.horizontal(|ui| {
                                ui.label(lang.tr("Ukuran Font:", "Font Size:"));
                                ui.add(
                                    egui::Slider::new(&mut state.equation_font_size, 12.0..=64.0)
                                        .suffix(" pt"),
                                );
                            });

                            ui.label(
                                egui::RichText::new(lang.tr(
                                    "Simbol & Rumus Cepat:",
                                    "Quick Symbols & Formulas:",
                                ))
                                .size(TYPE_META)
                                .strong(),
                            );
                            ui.horizontal_wrapped(|ui| {
                                let snippets = [
                                    (r"\frac{a}{b}", r"\frac{a}{b}"),
                                    (r"\sqrt{x}", r"\sqrt{x}"),
                                    (r"x^{2}", r"^{2}"),
                                    (r"x_{i}", r"_{i}"),
                                    (r"\sum", r"\sum_{i=1}^{n}"),
                                    (r"\int", r"\int_{a}^{b}"),
                                    (r"\alpha", r"\alpha"),
                                    (r"\beta", r"\beta"),
                                    (r"\pi", r"\pi"),
                                    (r"\theta", r"\theta"),
                                    (r"\pm", r"\pm"),
                                    (r"\times", r"\times"),
                                    (r"\leq", r"\leq"),
                                    (r"\geq", r"\geq"),
                                    (r"\neq", r"\neq"),
                                    (r"\approx", r"\approx"),
                                    (r"\infty", r"\infty"),
                                    (r"\to", r"\to"),
                                ];
                                for (lbl, snip) in snippets {
                                    if ui.button(lbl).clicked() {
                                        state.equation_latex_buffer.push_str(snip);
                                    }
                                }
                            });

                            ui.label(
                                egui::RichText::new(lang.tr(
                                    "Templat Tabel, Grafik & Geometri:",
                                    "Table, Graph & Geometry Templates:",
                                ))
                                .size(TYPE_META)
                                .strong(),
                            );
                            ui.horizontal_wrapped(|ui| {
                                let templates: [(&str, &str); 8] = [
                                    (
                                        lang.tr("Grafik Fungsi", "Function Plot"),
                                        "\\begin{axis}[title={$f(x) = x^2$}, xlabel={$x$}, ylabel={$y$}, xmin=-3, xmax=3, grid=major, axis lines=middle]\n\\addplot[blue, domain=-3:3]{x^2};\n\\addplot[red, dashed, domain=-3:3]{2*x + 1};\n\\legend{$x^2$, $2x+1$}\n\\end{axis}",
                                    ),
                                    (
                                        lang.tr("Grafik Data", "Data Chart"),
                                        "\\begin{axis}[title={Data Pengamatan}, xlabel={Waktu}, ylabel={Nilai}, grid=major, ybar]\n\\addplot[teal] coordinates {(1, 3) (2, 7) (3, 5) (4, 9)};\n\\end{axis}",
                                    ),
                                    (
                                        lang.tr("Grafik 3D", "3D Surface"),
                                        "\\begin{tikzpicture}\n  \\begin{axis}[domain=-1:1, y domain=-1:1, xlabel={$x$}, ylabel={$y$}, zlabel={$z$}]\n    \\addplot3[surf] {x*y*exp(x+2*y-9*x^2-9*y^2)};\n  \\end{axis}\n\\end{tikzpicture}",
                                    ),
                                    (
                                        lang.tr("Geometri Segitiga", "Triangle Geometry"),
                                        "\\begin{tikzpicture}\n\\filldraw[fill=blue!20, draw=blue, thick] (0,0) node[below left]{$A$} -- (4,0) node[below right]{$B$} -- (1.5,2.5) node[above]{$C$} -- cycle;\n\\draw[red, dashed] (1.5,2.5) -- (1.5,0) node[below]{$H$};\n\\end{tikzpicture}",
                                    ),
                                    (
                                        lang.tr("Geometri Lingkaran", "Circle Geometry"),
                                        "\\begin{tikzpicture}\n\\draw[blue, thick] (0,0) circle (2);\n\\draw[red, ->, thick] (0,0) node[below left]{$O$} -- (1.41,1.41) node[midway, above left]{$r$};\n\\draw[green] (0.6,0) arc (0:45:0.6);\n\\end{tikzpicture}",
                                    ),
                                    (
                                        lang.tr("Graf Node-Edge", "Node-Edge Graph"),
                                        "\\begin{tikzpicture}\n\\node[circle, draw=blue, fill=blue!15] (A) at (0,0) {A};\n\\node[circle, draw=blue, fill=blue!15] (B) at (3,1.2) {B};\n\\node[circle, draw=blue, fill=blue!15] (C) at (3,-1.2) {C};\n\\draw[->, thick] (A) -- node[above]{2} (B);\n\\draw[->, thick] (A) -- node[below]{5} (C);\n\\draw[->, dashed, red] (B) -- node[right]{3} (C);\n\\end{tikzpicture}",
                                    ),
                                    (
                                        lang.tr("Tabel", "Table"),
                                        "\\begin{tabular}{|l|c|r|}\n\\hline\n\\textbf{Fungsi} & \\textbf{Turunan} & \\textbf{Nilai} \\\\\n\\hline\n$x^2$ & $2x$ & 4 \\\\\n$\\sin(x)$ & $\\cos(x)$ & 1 \\\\\n\\hline\n\\end{tabular}",
                                    ),
                                    (
                                        lang.tr("Matriks", "Matrix"),
                                        "A = \\begin{pmatrix}\n1 & 2 \\\\\n3 & 4\n\\end{pmatrix}",
                                    ),
                                ];
                                for (lbl, tpl) in templates {
                                    if ui.button(lbl).clicked() {
                                        state.equation_latex_buffer = tpl.to_string();
                                    }
                                }
                            });

                            ui.separator();

                            ui.label(lang.tr("Kode LaTeX:", "LaTeX Code:"));
                            let text_edit = egui::TextEdit::multiline(&mut state.equation_latex_buffer)
                                .desired_rows(6)
                                .desired_width(f32::INFINITY)
                                .font(egui::TextStyle::Monospace)
                                .hint_text(lang.tr(
                                    r"Contoh rumus, \begin{tabular}, \begin{axis}, atau \begin{tikzpicture}",
                                    r"Formula, \begin{tabular}, \begin{axis}, or \begin{tikzpicture}",
                                ));
                            ui.add(text_edit);

                            ui.separator();

                            ui.label(
                                egui::RichText::new(lang.tr("Pratinjau Visual:", "Visual Preview:"))
                                    .size(TYPE_META)
                                    .strong(),
                            );

                            match &parse_result {
                                Ok(nodes) if !is_empty => {
                                    let preview_font_size = state.equation_font_size;
                                    let layout = crate::geometry::math::MathLayout::compute(
                                        nodes,
                                        preview_font_size,
                                    );

                                    egui::Frame::group(ui.style())
                                        .fill(pal.bg_input)
                                        .stroke(Stroke::new(1.0_f32, pal.border_subtle))
                                        .corner_radius(RADIUS_MD)
                                        .inner_margin(SPACE_SM)
                                        .show(ui, |ui| {
                                            egui::ScrollArea::both()
                                                .max_height(280.0)
                                                .auto_shrink([false, true])
                                                .show(ui, |ui| {
                                                    let avail_w = ui.available_width().max(260.0);
                                                    let preview_scale = if layout.width + 16.0 > avail_w {
                                                        (avail_w / (layout.width + 16.0)).clamp(0.48, 1.0)
                                                    } else {
                                                        1.0
                                                    };
                                                    let drawn_w = layout.width * preview_scale;
                                                    let drawn_h = layout.height * preview_scale;
                                                    let box_w = (drawn_w + 24.0).max(avail_w);
                                                    let box_h = (drawn_h + 16.0).max(60.0);
                                                    let (rect, _resp) = ui.allocate_exact_size(
                                                        Vec2::new(box_w, box_h),
                                                        egui::Sense::hover(),
                                                    );
                                                    if ui.is_rect_visible(rect) {
                                                        let painter = ui.painter_at(rect);
                                                        let render_x = rect.min.x
                                                            + (rect.width() - drawn_w).max(0.0) * 0.5;
                                                        let render_y = rect.min.y
                                                            + (rect.height() - drawn_h).max(0.0) * 0.5;
                                                        layout.render(
                                                            &painter,
                                                            Pos2::new(render_x, render_y),
                                                            preview_scale,
                                                            0.0,
                                                            pal.text_primary,
                                                        );
                                                    }
                                                });
                                        });
                                }
                                Ok(_) => {
                                    ui.label(
                                        egui::RichText::new(lang.tr(
                                            "Ketik kode LaTeX atau pilih templat di atas untuk melihat pratinjau",
                                            "Enter LaTeX code or pick a template above to see a preview",
                                        ))
                                        .italics()
                                        .color(pal.text_muted),
                                    );
                                }
                                Err(err) => {
                                    ui.colored_label(
                                        pal.danger,
                                        format!(
                                            "{}: {}",
                                            lang.tr("Kesalahan sintaks", "Syntax error"),
                                            err
                                        ),
                                    );
                                    ui.label(
                                        egui::RichText::new(lang.tr(
                                            "Mendukung rumus matematika, tabel (tabular/array/pmatrix/cases), grafik 2D/3D (axis/addplot), dan TikZ.",
                                            "Supports math formulas, tables (tabular/array/pmatrix/cases), 2D/3D plots (axis/addplot), and TikZ.",
                                        ))
                                        .size(TYPE_META)
                                        .color(pal.text_muted),
                                    );
                                }
                            }
                        });
                });
            });
        });

    if !open || close_action {
        state.show_equation_dialog = false;
        state.editing_equation_id = None;
        state.equation_target_page_id = None;
        state.equation_latex_buffer.clear();
    } else if insert_action {
        let clean_latex = state.equation_latex_buffer.trim().to_string();
        if !clean_latex.is_empty() {
            state.push_undo(&page.id, &page.objects);
            if let Some(ref edit_id) = state.editing_equation_id {
                for obj in &mut page.objects {
                    if obj.id() == edit_id {
                        if let DrawObject::Equation {
                            latex, font_size, ..
                        } = obj
                        {
                            *latex = clean_latex.clone();
                            *font_size = state.equation_font_size;
                        }
                        break;
                    }
                }
                state.selected_ids = vec![edit_id.clone()];
            } else {
                let new_id = uuid::Uuid::new_v4().to_string();
                let insert_pos = state.equation_insert_pos;
                let new_obj = DrawObject::Equation {
                    id: new_id.clone(),
                    latex: clean_latex,
                    x: insert_pos.x,
                    y: insert_pos.y,
                    font_size: state.equation_font_size,
                    scale: 1.0,
                    color: state.text_color.into(),
                    rotation: 0.0,
                    locked: false,
                };
                page.objects.push(new_obj);
                state.selected_ids = vec![new_id];
            }
            // Alihkan ke alat Lasso agar objek LaTeX yang baru dibuat/disunting dapat langsung digeser dan di-resize
            state.current_tool = crate::canvas::types::ActiveTool::Lasso;
            state.rebuild_spatial_grid(&page.id, &page.objects);
        }
        state.show_equation_dialog = false;
        state.editing_equation_id = None;
        state.equation_target_page_id = None;
        state.equation_latex_buffer.clear();
    }
}
