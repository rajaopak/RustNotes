use super::primitives::draw_capsule_segment;
use crate::model::{Page, PageBackground};
use crate::storage::notebook_store::load_asset_from_notebook;
use std::path::Path;

pub(super) fn render_page_background(
    dir: &Path,
    notebook_id: &str,
    page: &Page,
    img: &mut image::RgbaImage,
    scale: f32,
    width_px: u32,
    height_px: u32,
) {
    // 2. Render latar belakang halaman (PDF / Gambar atau Pola Template Kertas)
    match page.effective_background().as_ref() {
        PageBackground::Image { asset_id } | PageBackground::Pdf { asset_id, .. } => {
            if let Ok(bytes) = load_asset_from_notebook(dir, notebook_id, asset_id)
                && let Ok(bg_img) = image::load_from_memory(&bytes)
            {
                let rotated_img = match page.rotation.rem_euclid(360) {
                    90 => bg_img.rotate90(),
                    180 => bg_img.rotate180(),
                    270 => bg_img.rotate270(),
                    _ => bg_img,
                };
                let resized = rotated_img.resize_exact(
                    width_px,
                    height_px,
                    image::imageops::FilterType::Lanczos3,
                );
                image::imageops::overlay(img, &resized, 0, 0);
            }
        }
        PageBackground::Template(tmpl) => {
            let spacing = 30.0 * scale;
            let line_col = [220, 226, 231, 255];
            let w_f = width_px as f32;
            let h_f = height_px as f32;
            match tmpl {
                crate::model::PageTemplate::Blank => {}
                crate::model::PageTemplate::Ruled => {
                    let mut y = spacing;
                    while y < h_f {
                        draw_capsule_segment(
                            img,
                            eframe::egui::Pos2::new(0.0, y),
                            eframe::egui::Pos2::new(w_f, y),
                            0.75,
                            line_col,
                        );
                        y += spacing;
                    }
                }
                crate::model::PageTemplate::RuledNarrow => {
                    let sp = 20.0 * scale;
                    let mut y = sp;
                    while y < h_f {
                        draw_capsule_segment(
                            img,
                            eframe::egui::Pos2::new(0.0, y),
                            eframe::egui::Pos2::new(w_f, y),
                            0.65,
                            line_col,
                        );
                        y += sp;
                    }
                }
                crate::model::PageTemplate::RuledWide => {
                    let sp = 40.0 * scale;
                    let mut y = sp;
                    while y < h_f {
                        draw_capsule_segment(
                            img,
                            eframe::egui::Pos2::new(0.0, y),
                            eframe::egui::Pos2::new(w_f, y),
                            0.8,
                            line_col,
                        );
                        y += sp;
                    }
                }
                crate::model::PageTemplate::Grid => {
                    let mut y = spacing;
                    while y < h_f {
                        draw_capsule_segment(
                            img,
                            eframe::egui::Pos2::new(0.0, y),
                            eframe::egui::Pos2::new(w_f, y),
                            0.75,
                            line_col,
                        );
                        y += spacing;
                    }
                    let mut x = spacing;
                    while x < w_f {
                        draw_capsule_segment(
                            img,
                            eframe::egui::Pos2::new(x, 0.0),
                            eframe::egui::Pos2::new(x, h_f),
                            0.75,
                            line_col,
                        );
                        x += spacing;
                    }
                }
                crate::model::PageTemplate::GridFine => {
                    let sp = 15.0 * scale;
                    let mut y = sp;
                    while y < h_f {
                        draw_capsule_segment(
                            img,
                            eframe::egui::Pos2::new(0.0, y),
                            eframe::egui::Pos2::new(w_f, y),
                            0.55,
                            line_col,
                        );
                        y += sp;
                    }
                    let mut x = sp;
                    while x < w_f {
                        draw_capsule_segment(
                            img,
                            eframe::egui::Pos2::new(x, 0.0),
                            eframe::egui::Pos2::new(x, h_f),
                            0.55,
                            line_col,
                        );
                        x += sp;
                    }
                }
                crate::model::PageTemplate::Dotted => {
                    let mut y = spacing;
                    while y < h_f {
                        let mut x = spacing;
                        while x < w_f {
                            let pt = eframe::egui::Pos2::new(x, y);
                            draw_capsule_segment(img, pt, pt, 1.5, [204, 211, 218, 255]);
                            x += spacing;
                        }
                        y += spacing;
                    }
                }
                crate::model::PageTemplate::DottedFine => {
                    let sp = 15.0 * scale;
                    let mut y = sp;
                    while y < h_f {
                        let mut x = sp;
                        while x < w_f {
                            let pt = eframe::egui::Pos2::new(x, y);
                            draw_capsule_segment(img, pt, pt, 1.0, [204, 211, 218, 255]);
                            x += sp;
                        }
                        y += sp;
                    }
                }
                crate::model::PageTemplate::Isometric => {
                    let dx = 30.0 * scale;
                    let dy = 30.0 * 0.8660254 * scale;
                    let dot_col = [204, 211, 218, 255];
                    let mut row = 0usize;
                    let mut y = dy;
                    while y < h_f {
                        let x_offset = if row % 2 == 1 { dx * 0.5 } else { 0.0 };
                        let mut x = x_offset + dx;
                        while x < w_f {
                            let pt = eframe::egui::Pos2::new(x, y);
                            draw_capsule_segment(img, pt, pt, 1.2, dot_col);
                            x += dx;
                        }
                        y += dy;
                        row += 1;
                    }
                }
                crate::model::PageTemplate::Cornell => {
                    let summary_y = h_f * 0.84;
                    let cue_x = w_f * 0.28;
                    let mut y = spacing * 1.5;
                    while y < summary_y {
                        draw_capsule_segment(
                            img,
                            eframe::egui::Pos2::new(0.0, y),
                            eframe::egui::Pos2::new(w_f, y),
                            0.75,
                            [230, 235, 240, 255],
                        );
                        y += spacing;
                    }
                    draw_capsule_segment(
                        img,
                        eframe::egui::Pos2::new(cue_x, h_f * 0.04),
                        eframe::egui::Pos2::new(cue_x, summary_y),
                        1.4,
                        [200, 210, 220, 255],
                    );
                    draw_capsule_segment(
                        img,
                        eframe::egui::Pos2::new(0.0, summary_y),
                        eframe::egui::Pos2::new(w_f, summary_y),
                        1.4,
                        [200, 210, 220, 255],
                    );
                }
            }
        }
    }
}
