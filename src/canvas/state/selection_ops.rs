use super::CanvasState;
use crate::geometry::combined_bounds_with_context;
use crate::model::{DrawObject, Page};
use eframe::egui::{Pos2, Rect, Vec2};
use std::time::Instant;
use uuid::Uuid;

impl CanvasState {
    pub fn copy_selected(&mut self, objects: &[DrawObject]) {
        self.object_clipboard = objects
            .iter()
            .filter(|o| self.selected_ids.contains(&o.id().to_string()))
            .cloned()
            .collect();
        if !self.object_clipboard.is_empty() {
            self.app_clipboard_timestamp = Some(Instant::now());
        }
    }

    pub fn cut_selected(&mut self, page: &mut Page) {
        self.copy_selected(&page.objects);
        self.delete_selected(page);
    }

    pub fn delete_selected(&mut self, page: &mut Page) {
        if self.selected_ids.is_empty() {
            return;
        }
        let ids_to_delete: Vec<String> = page
            .objects
            .iter()
            .filter(|o| self.selected_ids.contains(&o.id().to_string()) && !o.is_locked())
            .map(|o| o.id().to_string())
            .collect();
        if ids_to_delete.is_empty() {
            return;
        }
        self.push_undo(&page.id, &page.objects);
        // Lepaskan connector yang terikat pada bentuk yang akan dihapus (Asumsi A5 / Task 7.5)
        crate::geometry::detach_connectors_from_shapes(&mut page.objects, &ids_to_delete);
        for id in &ids_to_delete {
            self.invalidate_mesh_for_id(id);
        }
        page.objects
            .retain(|o| !ids_to_delete.contains(&o.id().to_string()));
        self.selected_ids.retain(|id| !ids_to_delete.contains(id));
        self.rebuild_spatial_grid(&page.id, &page.objects);
    }

    pub fn duplicate_selected(&mut self, page: &mut Page) {
        if self.selected_ids.is_empty() {
            return;
        }
        self.push_undo(&page.id, &page.objects);
        let mut new_ids = Vec::new();
        let mut duplicated = Vec::new();
        let mut id_map = std::collections::HashMap::new();

        for obj in &page.objects {
            if self.selected_ids.contains(&obj.id().to_string()) {
                let mut clone = obj.clone();
                let old_id = obj.id().to_string();
                let new_id = Uuid::new_v4().to_string();
                id_map.insert(old_id, new_id.clone());
                crate::geometry::translate_object(&mut clone, 20.0, 20.0);
                match &mut clone {
                    DrawObject::Stroke { id, .. }
                    | DrawObject::Shape { id, .. }
                    | DrawObject::Text { id, .. }
                    | DrawObject::StickyNote { id, .. }
                    | DrawObject::Image { id, .. }
                    | DrawObject::Connector { id, .. }
                    | DrawObject::Equation { id, .. } => *id = new_id.clone(),
                }
                new_ids.push(new_id);
                duplicated.push(clone);
            }
        }

        // Remap connector endpoints (Task 7.5)
        crate::geometry::remap_connector_endpoints_on_copy(&mut duplicated, &id_map, &page.objects);

        page.objects.extend(duplicated);
        self.selected_ids = new_ids;
        self.rebuild_spatial_grid(&page.id, &page.objects);
    }

    pub fn paste_clipboard(&mut self, page: &mut Page, target_pos: Option<Pos2>) {
        if self.object_clipboard.is_empty() {
            return;
        }
        self.push_undo(&page.id, &page.objects);
        let mut new_ids = Vec::new();
        let mut pasted = self.object_clipboard.clone();
        let mut id_map = std::collections::HashMap::new();

        let offset = if let Some(target) = target_pos {
            let pasted_refs: Vec<&DrawObject> = pasted.iter().collect();
            let b = combined_bounds_with_context(&pasted_refs, &pasted).unwrap_or(Rect::NOTHING);
            target - b.center()
        } else {
            Vec2::new(20.0, 20.0)
        };

        for obj in &mut pasted {
            let old_id = obj.id().to_string();
            let new_id = Uuid::new_v4().to_string();
            id_map.insert(old_id, new_id.clone());
            crate::geometry::translate_object(obj, offset.x, offset.y);
            match obj {
                DrawObject::Stroke { id, .. }
                | DrawObject::Shape { id, .. }
                | DrawObject::Text { id, .. }
                | DrawObject::StickyNote { id, .. }
                | DrawObject::Image { id, .. }
                | DrawObject::Connector { id, .. }
                | DrawObject::Equation { id, .. } => *id = new_id.clone(),
            }
            new_ids.push(new_id);
        }

        // Remap connector endpoints (Task 7.5)
        crate::geometry::remap_connector_endpoints_on_copy(
            &mut pasted,
            &id_map,
            &self.object_clipboard,
        );

        page.objects.extend(pasted);
        self.selected_ids = new_ids;
        self.rebuild_spatial_grid(&page.id, &page.objects);
    }

    pub fn is_selected_locked(&self, page: &Page) -> bool {
        if self.selected_ids.is_empty() {
            return false;
        }
        page.objects
            .iter()
            .any(|o| self.selected_ids.contains(&o.id().to_string()) && o.is_locked())
    }

    pub fn toggle_lock_selected(&mut self, page: &mut Page) -> bool {
        if self.selected_ids.is_empty() {
            return false;
        }
        let lockable_count = page
            .objects
            .iter()
            .filter(|o| {
                self.selected_ids.contains(&o.id().to_string())
                    && matches!(o, DrawObject::Shape { .. } | DrawObject::Connector { .. })
            })
            .count();
        if lockable_count == 0 {
            return false;
        }

        let all_locked = page.objects.iter().all(|o| {
            if self.selected_ids.contains(&o.id().to_string())
                && matches!(o, DrawObject::Shape { .. } | DrawObject::Connector { .. })
            {
                o.is_locked()
            } else {
                true
            }
        });

        self.push_undo(&page.id, &page.objects);
        let new_locked = !all_locked;
        for obj in &mut page.objects {
            if self.selected_ids.contains(&obj.id().to_string()) {
                obj.set_locked(new_locked);
            }
        }
        true
    }

    pub fn flip_selected_horizontal(&mut self, page: &mut Page) {
        let selected: Vec<&DrawObject> = page
            .objects
            .iter()
            .filter(|o| self.selected_ids.contains(&o.id().to_string()) && !o.is_locked())
            .collect();
        if let Some(b) = combined_bounds_with_context(&selected, &page.objects) {
            self.push_undo(&page.id, &page.objects);
            let center_x = b.center().x;
            for obj in &mut page.objects {
                if self.selected_ids.contains(&obj.id().to_string()) && !obj.is_locked() {
                    crate::geometry::flip_object_horizontal(obj, center_x);
                    let id = obj.id().to_string();
                    self.invalidate_mesh_for_id(&id);
                }
            }
            self.rebuild_spatial_grid(&page.id, &page.objects);
        }
    }

    pub fn flip_selected_vertical(&mut self, page: &mut Page) {
        let selected: Vec<&DrawObject> = page
            .objects
            .iter()
            .filter(|o| self.selected_ids.contains(&o.id().to_string()) && !o.is_locked())
            .collect();
        if let Some(b) = combined_bounds_with_context(&selected, &page.objects) {
            self.push_undo(&page.id, &page.objects);
            let center_y = b.center().y;
            for obj in &mut page.objects {
                if self.selected_ids.contains(&obj.id().to_string()) && !obj.is_locked() {
                    crate::geometry::flip_object_vertical(obj, center_y);
                    let id = obj.id().to_string();
                    self.invalidate_mesh_for_id(&id);
                }
            }
            self.rebuild_spatial_grid(&page.id, &page.objects);
        }
    }

    pub fn bring_selected_to_front(&mut self, page: &mut Page) {
        if self.selected_ids.is_empty() {
            return;
        }
        self.push_undo(&page.id, &page.objects);
        let mut selected = Vec::new();
        let mut unselected = Vec::new();
        for obj in page.objects.drain(..) {
            if self.selected_ids.contains(&obj.id().to_string()) {
                selected.push(obj);
            } else {
                unselected.push(obj);
            }
        }
        unselected.extend(selected);
        page.objects = unselected;
        self.rebuild_spatial_grid(&page.id, &page.objects);
    }

    pub fn send_selected_to_back(&mut self, page: &mut Page) {
        if self.selected_ids.is_empty() {
            return;
        }
        self.push_undo(&page.id, &page.objects);
        let mut selected = Vec::new();
        let mut unselected = Vec::new();
        for obj in page.objects.drain(..) {
            if self.selected_ids.contains(&obj.id().to_string()) {
                selected.push(obj);
            } else {
                unselected.push(obj);
            }
        }
        selected.extend(unselected);
        page.objects = selected;
        self.rebuild_spatial_grid(&page.id, &page.objects);
    }
}
