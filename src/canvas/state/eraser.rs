use super::super::types::EraserMode;
use super::CanvasState;
use crate::geometry::{distance_to_object, hit_test_object, split_stroke_by_eraser};
use crate::model::{DrawObject, Page, StrokePoint};
use eframe::egui::Pos2;
use std::collections::HashMap;
use uuid::Uuid;

impl CanvasState {
    /// Menghitung radius penghapus dalam satuan koordinat halaman untuk skala tampilan tertentu
    /// (`state.zoom` pada kanvas utama atau `scale` pada Zoom Window).
    pub fn eraser_page_radius_for_scale(&self, scale: f32) -> f32 {
        let safe_scale = scale.max(0.05);
        match self.eraser_mode {
            EraserMode::WholeStroke => (3.8 / safe_scale).clamp(1.8, 4.5),
            EraserMode::Partial => (10.0 / safe_scale).clamp(4.0, 16.0),
        }
    }

    /// Radius penghapus aktif pada kanvas utama dalam satuan koordinat halaman.
    pub fn eraser_page_radius(&self) -> f32 {
        self.eraser_page_radius_for_scale(self.zoom)
    }

    /// Radius visual kursor penghapus dalam piksel layar untuk skala tampilan tertentu
    /// (cocok 1:1 dengan area hit-test `erase_at` / `erase_along_segment`).
    pub fn eraser_screen_radius_for_scale(&self, scale: f32) -> f32 {
        let safe_scale = scale.max(0.05);
        self.eraser_page_radius_for_scale(safe_scale) * safe_scale
    }

    /// Radius visual kursor penghapus aktif pada kanvas utama dalam piksel layar.
    pub fn eraser_screen_radius(&self) -> f32 {
        self.eraser_screen_radius_for_scale(self.zoom)
    }

    /// Fase 8.2: Menghapus atau memotong objek pada titik `page_p` sesuai `self.eraser_mode`.
    /// Mengembalikan `true` jika ada objek yang terpotong atau terhapus.
    pub fn erase_at(&mut self, page: &mut Page, page_p: Pos2, radius: f32) -> bool {
        if self.spatial_grid_page_id.as_deref() != Some(&page.id) {
            self.rebuild_spatial_grid(&page.id, &page.objects);
        }
        let candidate_indices = self.spatial_grid.query_point(page_p, radius);
        if candidate_indices.is_empty() {
            return false;
        }

        match self.eraser_mode {
            EraserMode::WholeStroke => {
                // Cegah penghapusan beruntun di titik persimpangan/sambungan yang sama akibat gerakan mikro (1-2px)
                if let Some(prev_pos) = self.last_whole_erase_pos
                    && (page_p - prev_pos).length() < 9.0
                {
                    return false;
                }

                // Gunakan toleransi presisi ketat dan pilih HANYA 1 stroke terdekat di bawah ujung penghapus
                let precision_tol = radius.min(4.5);
                let mut best_match: Option<(usize, f32)> = None;

                for &idx in &candidate_indices {
                    if idx < page.objects.len()
                        && !page.objects[idx].is_locked()
                        && let Some(dist) = distance_to_object(&page.objects[idx], page_p)
                        && dist <= precision_tol
                    {
                        match best_match {
                            None => best_match = Some((idx, dist)),
                            Some((best_idx, best_dist)) => {
                                if dist + 0.25 < best_dist
                                    || ((dist - best_dist).abs() <= 0.25 && idx > best_idx)
                                {
                                    best_match = Some((idx, dist));
                                }
                            }
                        }
                    }
                }

                if let Some((target_idx, _)) = best_match {
                    if !self.eraser_undo_pushed {
                        self.push_undo(&page.id, &page.objects);
                        self.eraser_undo_pushed = true;
                    }
                    let rem_id = page.objects[target_idx].id().to_string();
                    crate::geometry::detach_connectors_from_shapes(
                        &mut page.objects,
                        std::slice::from_ref(&rem_id),
                    );
                    self.invalidate_mesh_for_id(&rem_id);
                    self.selected_ids.retain(|id| id != &rem_id);
                    page.objects.remove(target_idx);
                    self.rebuild_spatial_grid(&page.id, &page.objects);
                    self.last_whole_erase_pos = Some(page_p);
                    return true;
                }
                false
            }
            EraserMode::Partial => {
                let mut modifications: HashMap<usize, Option<Vec<Vec<StrokePoint>>>> =
                    HashMap::new();

                for &idx in &candidate_indices {
                    if idx >= page.objects.len() {
                        continue;
                    }
                    match &page.objects[idx] {
                        DrawObject::Stroke { points, width, .. } => {
                            let eff_radius = radius + width * 0.5;
                            if let Some(segments) =
                                split_stroke_by_eraser(points, page_p, eff_radius)
                            {
                                modifications.insert(idx, Some(segments));
                            }
                        }
                        other => {
                            if !other.is_locked() && hit_test_object(other, page_p, radius) {
                                modifications.insert(idx, None);
                            }
                        }
                    }
                }

                if modifications.is_empty() {
                    return false;
                }

                if !self.eraser_undo_pushed {
                    self.push_undo(&page.id, &page.objects);
                    self.eraser_undo_pushed = true;
                }

                let mut deleted_shape_ids = Vec::new();
                let mut new_objects = Vec::with_capacity(page.objects.len() + modifications.len());
                for (idx, obj) in page.objects.drain(..).enumerate() {
                    if let Some(mod_entry) = modifications.remove(&idx) {
                        let old_id = obj.id().to_string();
                        self.invalidate_mesh_for_id(&old_id);
                        self.selected_ids.retain(|id| id != &old_id);
                        if let DrawObject::Shape { id, .. } = &obj {
                            deleted_shape_ids.push(id.clone());
                        }

                        if let (
                            Some(segments),
                            DrawObject::Stroke {
                                color,
                                width,
                                is_highlighter,
                                style,
                                ..
                            },
                        ) = (mod_entry, obj)
                        {
                            for seg in segments {
                                new_objects.push(DrawObject::Stroke {
                                    id: Uuid::new_v4().to_string(),
                                    points: seg,
                                    color: color.clone(),
                                    width,
                                    is_highlighter,
                                    style,
                                });
                            }
                        }
                    } else {
                        new_objects.push(obj);
                    }
                }

                if !deleted_shape_ids.is_empty() {
                    crate::geometry::detach_connectors_from_shapes(
                        &mut new_objects,
                        &deleted_shape_ids,
                    );
                }

                page.objects = new_objects;
                self.rebuild_spatial_grid(&page.id, &page.objects);
                true
            }
        }
    }

    /// Menghapus objek secara kontinu di sepanjang segmen pergerakan pointer (`from` -> `to`)
    /// agar pergerakan penghapus yang cepat tidak melompati goresan di antara sampel.
    pub fn erase_along_segment(
        &mut self,
        page: &mut Page,
        from: Pos2,
        to: Pos2,
        radius: f32,
    ) -> bool {
        let delta = to - from;
        let dist = delta.length();
        let step_dist = (radius * 0.5).max(1.0);
        if dist <= step_dist {
            return self.erase_at(page, to, radius);
        }
        let steps = (dist / step_dist).ceil() as usize;
        let mut any_erased = false;
        for step in 1..=steps {
            let t = step as f32 / steps as f32;
            let p = from + delta * t;
            if self.erase_at(page, p, radius) {
                any_erased = true;
            }
        }
        any_erased
    }
}
