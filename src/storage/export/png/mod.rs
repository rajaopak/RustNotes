mod background;
mod content;
mod equation_raster;
mod primitives;

use crate::model::Page;
use background::render_page_background;
use content::render_page_objects_to_image;
use std::path::Path;

pub(crate) const EXPORT_RENDER_SCALE: f32 = 2.0;

pub fn render_page_to_rgba_image(
    dir: &Path,
    notebook_id: &str,
    page: &Page,
) -> Result<image::RgbaImage, String> {
    let fonts = eframe::egui::text::Fonts::new(
        EXPORT_RENDER_SCALE,
        4096,
        crate::model::build_app_font_definitions(),
    );
    render_page_to_rgba_image_with_fonts(dir, notebook_id, page, &fonts)
}

pub(crate) fn render_page_to_rgba_image_with_fonts(
    dir: &Path,
    notebook_id: &str,
    page: &Page,
    fonts: &eframe::egui::text::Fonts,
) -> Result<image::RgbaImage, String> {
    render_page_to_rgba_image_at_scale(dir, notebook_id, page, fonts, EXPORT_RENDER_SCALE)
}

/// Merender thumbnail halaman pertama beresolusi ringkas (`max_side_px`) sambil mempertahankan rasio kertas asli.
pub fn render_page_thumbnail_rgba(
    dir: &Path,
    notebook_id: &str,
    page: &Page,
    max_side_px: u32,
) -> Result<image::RgbaImage, String> {
    let page_w = page.width.max(1.0);
    let page_h = page.height.max(1.0);
    let longest_pt = page_w.max(page_h);
    let target_render_side = (max_side_px.saturating_mul(2).max(220) as f32).min(480.0);
    let render_scale = (target_render_side / longest_pt).clamp(0.25, 1.0);
    let fonts = eframe::egui::text::Fonts::new(
        render_scale,
        1024,
        crate::model::build_app_font_definitions(),
    );
    let full = render_page_to_rgba_image_at_scale(dir, notebook_id, page, &fonts, render_scale)?;

    let max_side = max_side_px.max(1);
    let (w, h) = (full.width().max(1), full.height().max(1));
    let longest_px = w.max(h);
    if longest_px <= max_side {
        return Ok(full);
    }

    let downscale = max_side as f32 / longest_px as f32;
    let w_thumb = ((w as f32) * downscale).round().max(1.0) as u32;
    let h_thumb = ((h as f32) * downscale).round().max(1.0) as u32;
    Ok(image::imageops::resize(
        &full,
        w_thumb,
        h_thumb,
        image::imageops::FilterType::Triangle,
    ))
}

pub(crate) fn render_page_to_rgba_image_at_scale(
    dir: &Path,
    notebook_id: &str,
    page: &Page,
    fonts: &eframe::egui::text::Fonts,
    scale: f32,
) -> Result<image::RgbaImage, String> {
    let width_px = (page.width * scale).round().max(1.0) as u32;
    let height_px = (page.height * scale).round().max(1.0) as u32;

    let mut img = image::RgbaImage::new(width_px, height_px);

    // 1. Isi warna kertas dasar
    let bg_color = image::Rgba([
        page.paper_color.r,
        page.paper_color.g,
        page.paper_color.b,
        255,
    ]);
    for pixel in img.pixels_mut() {
        *pixel = bg_color;
    }

    render_page_background(dir, notebook_id, page, &mut img, scale, width_px, height_px);
    render_page_objects_to_image(
        dir,
        notebook_id,
        page,
        fonts,
        &mut img,
        scale,
        width_px,
        height_px,
    );

    Ok(img)
}

pub fn export_page_to_png(
    dir: &Path,
    notebook_id: &str,
    page: &Page,
    output_path: &Path,
) -> Result<(), String> {
    let img = render_page_to_rgba_image(dir, notebook_id, page)?;
    img.save(output_path)
        .map_err(|e| format!("Gagal menyimpan berkas PNG: {e}"))
}
