use crate::canvas::state::CanvasState;
use crate::geometry::{calculate_auto_fit_font_size, calculate_shape_text_bounds};
use crate::model::{DrawObject, Page};
use eframe::egui::{self, Color32, Key, Pos2, Rect, Stroke, Ui, Vec2};

/// Merender Inline Text Editor langsung di atas kanvas halaman (Text, StickyNote, Shape Label)
pub fn render_inline_text_editor(
    ui: &mut Ui,
    painter: &egui::Painter,
    page: &mut Page,
    state: &mut CanvasState,
    page_to_screen: impl Fn(Pos2) -> Pos2,
) {
    if let Some(edit_id) = state.editing_text_id.clone() {
        let mut close_editor = ui.input(|i| i.key_pressed(Key::Escape));
        if let Some(obj) = page.objects.iter_mut().find(|o| o.id() == edit_id) {
            match obj {
                DrawObject::Text {
                    x,
                    y,
                    text,
                    font_size,
                    color,
                    font_family,
                    bold,
                    italic,
                    alignment,
                    ..
                } => {
                    let screen_tl = page_to_screen(Pos2::new(*x, *y));
                    let lines_cnt = text.lines().count().max(1) as f32;
                    let max_chars = text
                        .lines()
                        .map(|l| l.chars().count())
                        .max()
                        .unwrap_or(12)
                        .max(12) as f32;
                    let scaled_font = (*font_size * state.zoom).clamp(6.0, 200.0);
                    let (egui_family, _needs_faux_bold) = ui.fonts(|fonts| {
                        let registered = fonts.families();
                        font_family.resolve_egui_font_family(*bold, |fam| registered.contains(fam))
                    });
                    let (approx_w, _) = crate::geometry::text_approx_size(text, *font_size);
                    let box_w = if text.is_empty() {
                        (scaled_font * 8.0).max(160.0)
                    } else {
                        (approx_w * state.zoom + 16.0)
                            .max((max_chars * scaled_font * 0.62 + 24.0).max(120.0))
                    };
                    let box_h =
                        ((lines_cnt + 0.6) * scaled_font * 1.35 + 8.0).max(scaled_font * 1.6);
                    let edit_rect = Rect::from_min_size(screen_tl, Vec2::new(box_w, box_h));

                    let te_id = egui::Id::new(("canvas_inline_text", &edit_id));
                    let text_c = color.to_color32();
                    let halign = alignment.to_egui_align();
                    let is_italic = *italic;
                    let font_id = egui::FontId::new(
                        crate::model::quantize_canvas_font_size(scaled_font),
                        egui_family,
                    );
                    let mut layouter = |ui: &egui::Ui, buf: &str, wrap_width: f32| {
                        let mut job = egui::text::LayoutJob {
                            halign,
                            ..Default::default()
                        };
                        job.wrap.max_width = wrap_width;
                        job.append(
                            buf,
                            0.0,
                            egui::TextFormat {
                                font_id: font_id.clone(),
                                color: text_c,
                                italics: is_italic,
                                ..Default::default()
                            },
                        );
                        ui.fonts(|f| f.layout_job(job))
                    };
                    let te = egui::TextEdit::multiline(text)
                        .id(te_id)
                        .horizontal_align(halign)
                        .layouter(&mut layouter)
                        .frame(false)
                        .desired_width(box_w);
                    let prev_bg = ui.visuals().extreme_bg_color;
                    ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT;
                    let te_resp = ui.put(edit_rect, te);
                    ui.visuals_mut().extreme_bg_color = prev_bg;
                    if state.focus_text_edit {
                        te_resp.request_focus();
                        state.focus_text_edit = false;
                    } else if te_resp.lost_focus() {
                        close_editor = true;
                    }
                }
                DrawObject::StickyNote {
                    x,
                    y,
                    width,
                    height,
                    text,
                    text_color,
                    font_size,
                    font_family,
                    bold,
                    italic,
                    alignment,
                    ..
                } => {
                    let p1 = page_to_screen(Pos2::new(*x, *y)) + Vec2::new(8.0, 8.0);
                    let p2 =
                        page_to_screen(Pos2::new(*x + *width, *y + *height)) - Vec2::new(8.0, 8.0);
                    let edit_rect = Rect::from_two_pos(p1, p2);
                    let scaled_font = crate::model::quantize_canvas_font_size(
                        (*font_size * state.zoom).clamp(6.0, 100.0),
                    );
                    let (egui_family, _needs_faux_bold) = ui.fonts(|fonts| {
                        let registered = fonts.families();
                        font_family.resolve_egui_font_family(*bold, |fam| registered.contains(fam))
                    });

                    painter.rect_stroke(
                        edit_rect.expand(6.0),
                        4.0,
                        Stroke::new(2.0_f32, Color32::from_rgb(0, 114, 206)),
                        egui::StrokeKind::Outside,
                    );

                    let te_id = egui::Id::new(("canvas_inline_sticky", &edit_id));
                    let text_c = text_color.to_color32();
                    let halign = alignment.to_egui_align();
                    let is_italic = *italic;
                    let font_id = egui::FontId::new(
                        crate::model::quantize_canvas_font_size(scaled_font),
                        egui_family,
                    );
                    let mut layouter = |ui: &egui::Ui, buf: &str, wrap_width: f32| {
                        let mut job = egui::text::LayoutJob {
                            halign,
                            ..Default::default()
                        };
                        job.wrap.max_width = wrap_width;
                        job.append(
                            buf,
                            0.0,
                            egui::TextFormat {
                                font_id: font_id.clone(),
                                color: text_c,
                                italics: is_italic,
                                ..Default::default()
                            },
                        );
                        ui.fonts(|f| f.layout_job(job))
                    };
                    let te = egui::TextEdit::multiline(text)
                        .id(te_id)
                        .horizontal_align(halign)
                        .layouter(&mut layouter)
                        .hint_text(
                            state
                                .language
                                .tr("Tulis catatan tempel...", "Write sticky note..."),
                        )
                        .frame(false)
                        .desired_width(edit_rect.width());
                    let te_resp = ui.put(edit_rect, te);
                    if state.focus_text_edit {
                        te_resp.request_focus();
                        state.focus_text_edit = false;
                    } else if te_resp.lost_focus() {
                        close_editor = true;
                    }
                }
                DrawObject::Shape {
                    shape_type,
                    x,
                    y,
                    width,
                    height,
                    stroke_width,
                    corner_radius,
                    label,
                    locked,
                    ..
                } => {
                    if *locked {
                        close_editor = true;
                    } else {
                        if label.is_none() {
                            *label = Some(Box::new(crate::model::ShapeLabel {
                                text: String::new(),
                                font_size: 16.0,
                                color: crate::model::ColorData {
                                    r: 35,
                                    g: 35,
                                    b: 35,
                                    a: 255,
                                },
                                alignment: crate::model::TextAlign::Center,
                                vertical_alignment: crate::model::VerticalAlign::Middle,
                            }));
                        }
                        if let Some(lbl) = label.as_mut() {
                            let (safe_w, safe_h) = calculate_shape_text_bounds(
                                *shape_type,
                                *width,
                                *height,
                                *corner_radius,
                                *stroke_width,
                            );
                            let auto_font = calculate_auto_fit_font_size(
                                lbl.font_size,
                                &lbl.text,
                                safe_w,
                                safe_h,
                                8.0,
                            );
                            let scaled_font = (auto_font * state.zoom).clamp(10.0, 72.0);

                            let center_page = Pos2::new(*x + *width / 2.0, *y + *height / 2.0);
                            let center_screen = page_to_screen(center_page);
                            let screen_w = (safe_w * state.zoom).max(60.0);
                            let screen_h = (safe_h * state.zoom).max(28.0);
                            let edit_rect = Rect::from_center_size(
                                center_screen,
                                Vec2::new(screen_w, screen_h),
                            );

                            painter.rect_stroke(
                                edit_rect.expand(3.0),
                                4.0,
                                Stroke::new(
                                    1.2_f32,
                                    Color32::from_rgba_unmultiplied(0, 114, 206, 150),
                                ),
                                egui::StrokeKind::Outside,
                            );

                            let te_id = egui::Id::new(("canvas_inline_shape_text", &edit_id));
                            let te = egui::TextEdit::multiline(&mut lbl.text)
                                .id(te_id)
                                .font(egui::FontId::proportional(
                                    crate::model::quantize_canvas_font_size(scaled_font),
                                ))
                                .text_color(lbl.color.to_color32())
                                .hint_text(state.language.tr("Teks label...", "Label text..."))
                                .frame(false)
                                .desired_width(screen_w);
                            let prev_bg = ui.visuals().extreme_bg_color;
                            ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT;
                            let te_resp = ui.put(edit_rect, te);
                            ui.visuals_mut().extreme_bg_color = prev_bg;
                            if state.focus_text_edit {
                                te_resp.request_focus();
                                state.focus_text_edit = false;
                            } else if te_resp.lost_focus() {
                                close_editor = true;
                            }
                        }
                    }
                }
                _ => {
                    close_editor = true;
                }
            }
        }
        if close_editor {
            state.editing_text_id = None;
            page.objects
                .retain(|o| !matches!(o, DrawObject::Text { text, .. } if text.trim().is_empty()));
            for obj in &mut page.objects {
                if let DrawObject::Shape { label, .. } = obj
                    && let Some(lbl) = label
                    && lbl.text.trim().is_empty()
                {
                    *label = None;
                }
            }
            state.clean_redundant_top_undo(&page.id, &page.objects);
            state.rebuild_spatial_grid(&page.id, &page.objects);
        }
    }
}
