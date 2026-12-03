use super::super::primitives::{
    draw_non_stroke_object, draw_paper_pattern, draw_rotated_background_image,
    transform_page_mesh_to_screen,
};
use super::super::state::CanvasState;
use crate::geometry::{
    object_bounds, object_bounds_with_context, smooth_stroke_points, tessellate_stroke_styled_aa,
};
use crate::model::{DrawObject, Page};
use eframe::egui::{self, Pos2, Rect};

/// Merender latar belakang kertas/aset, mencadangkan slot underlay highlighter, dan merender objek lapisan konten.
#[allow(clippy::too_many_arguments)]
pub(super) fn render_page_background_and_objects(
    painter: &egui::Painter,
    rect: Rect,
    screen_clip_rect: Rect,
    origin: Pos2,
    ppp: f32,
    page: &Page,
    state: &mut CanvasState,
    page_to_screen: impl Fn(Pos2) -> Pos2 + Copy,
) -> egui::layers::ShapeIdx {
    // 1. Draw Paper Background and Patterns
    painter.rect_filled(rect, 4.0, page.paper_color.to_color32());

    match page.effective_background().as_ref() {
        crate::model::PageBackground::Template(template) => {
            draw_paper_pattern(painter, rect, *template, state.zoom);
        }
        crate::model::PageBackground::Image { asset_id }
        | crate::model::PageBackground::Pdf { asset_id, .. } => {
            let tex_opt = state.get_texture(asset_id).or_else(|| {
                state
                    .active_notebook_id
                    .as_deref()
                    .and_then(|nb_id| state.get_sidebar_thumb(nb_id, asset_id))
            });
            if let Some(tex) = tex_opt {
                draw_rotated_background_image(painter, tex.id(), rect, page.rotation);
            }
        }
    }

    // 2. Reserve Pass 1 slot for composited highlighters (Underlay Layer), then draw Pass 2 Content Layer:
    // Pass 1 sits beneath ink handwriting, text, and diagrams so black ink is never dimmed.
    let hl_shape_idx = painter.add(egui::Shape::Noop);

    for obj in &page.objects {
        match obj {
            DrawObject::Stroke {
                is_highlighter: true,
                ..
            } => continue,
            DrawObject::Stroke {
                id,
                points,
                color,
                width,
                is_highlighter: false,
                style,
            } => {
                let obj_b = object_bounds(obj);
                let screen_b =
                    Rect::from_min_max(page_to_screen(obj_b.min), page_to_screen(obj_b.max));
                if !screen_clip_rect.intersects(screen_b) {
                    continue;
                }

                // Simpan mesh di dalam cache menggunakan koordinat lokal kertas (`|p| p`, skala 1.0)
                // beserta AA feathering per bucket zoom kasar (1/2/4/8) agar pergantian zoom halus
                // tidak menggandakan ratusan mesh duplikat di RAM.
                let eff_zoom = state.zoom * ppp;
                let aa_bucket: u32 = if eff_zoom < 0.75 {
                    1
                } else if eff_zoom < 1.5 {
                    2
                } else if eff_zoom < 3.0 {
                    4
                } else {
                    8
                };
                let style_rev: u32 = ((state.smoothing_steps as u32) << 16) | aa_bucket;
                let key = (id.clone(), style_rev);
                if !state.mesh_cache.contains_key(&key) {
                    let aa_screen_px = (1.15 / ppp).clamp(0.6, 1.25);
                    let aa_page = aa_screen_px / state.zoom.max(0.05);
                    let smoothed = smooth_stroke_points(points, state.smoothing_steps);
                    let mesh = tessellate_stroke_styled_aa(
                        &smoothed,
                        *width,
                        color.to_color32(),
                        false,
                        *style,
                        aa_page,
                        |p| p,
                    );
                    state.insert_mesh_cached(key.clone(), mesh);
                }
                if let Some(page_mesh) = state.mesh_cache.get(&key) {
                    let screen_mesh = transform_page_mesh_to_screen(page_mesh, origin, state.zoom);
                    painter.add(screen_mesh);
                }
            }
            _ => {
                let obj_b = object_bounds_with_context(obj, &page.objects);
                let screen_b =
                    Rect::from_min_max(page_to_screen(obj_b.min), page_to_screen(obj_b.max));
                if !screen_clip_rect.intersects(screen_b) {
                    continue;
                }

                // Jangan gambar teks statis jika objek sedang disunting secara inline oleh TextEdit
                if state.editing_text_id.as_deref() == Some(obj.id())
                    && matches!(obj, DrawObject::Text { .. })
                {
                    continue;
                }
                draw_non_stroke_object(
                    painter,
                    obj,
                    &page.objects,
                    page_to_screen,
                    state.zoom,
                    |id| state.get_texture(id).map(|t| t.id()),
                );
            }
        }
    }

    hl_shape_idx
}
