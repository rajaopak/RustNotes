use super::CanvasState;
use crate::model::{DrawObject, Page};
use std::collections::HashMap;
use std::sync::Arc;

impl CanvasState {
    pub fn purge_pages_undo(&mut self, page_ids: &[String]) {
        if page_ids.is_empty() {
            return;
        }
        for pid in page_ids {
            self.undo_stacks.remove(pid);
            self.redo_stacks.remove(pid);
        }
        self.undo_page_order
            .retain(|id| !page_ids.iter().any(|p| p == id));
        self.redo_page_order
            .retain(|id| !page_ids.iter().any(|p| p == id));
    }

    fn make_shared_object_snapshot(
        objects: &[DrawObject],
        prev: Option<&[Arc<DrawObject>]>,
    ) -> Vec<Arc<DrawObject>> {
        let Some(prev_slice) = prev else {
            return objects.iter().cloned().map(Arc::new).collect();
        };
        let prev_by_id: HashMap<&str, &Arc<DrawObject>> =
            prev_slice.iter().map(|a| (a.id(), a)).collect();
        objects
            .iter()
            .map(|obj| {
                if let Some(&prev_arc) = prev_by_id.get(obj.id())
                    && prev_arc.as_ref() == obj
                {
                    Arc::clone(prev_arc)
                } else {
                    Arc::new(obj.clone())
                }
            })
            .collect()
    }

    #[inline]
    fn snapshot_matches_objects(snapshot: &[Arc<DrawObject>], objects: &[DrawObject]) -> bool {
        snapshot.len() == objects.len()
            && snapshot
                .iter()
                .zip(objects.iter())
                .all(|(a, b)| a.as_ref() == b)
    }

    pub fn push_undo(&mut self, page_id: &str, objects: &[DrawObject]) {
        let stack = self.undo_stacks.entry(page_id.to_string()).or_default();
        if let Some(top) = stack.last()
            && Self::snapshot_matches_objects(top, objects)
        {
            return;
        }
        let snapshot = Self::make_shared_object_snapshot(objects, stack.last().map(Vec::as_slice));
        stack.push(snapshot);
        if stack.len() > Self::MAX_UNDO_DEPTH {
            stack.remove(0);
        }
        self.undo_page_order.push(page_id.to_string());
        if self.undo_page_order.len() > Self::MAX_UNDO_DEPTH * Self::MAX_UNDO_PAGES {
            self.undo_page_order.remove(0);
        }
        self.redo_stacks
            .entry(page_id.to_string())
            .or_default()
            .clear();
        self.redo_page_order.retain(|id| id != page_id);

        if self.undo_stacks.len() > Self::MAX_UNDO_PAGES
            && let Some(victim_id) = self
                .undo_stacks
                .keys()
                .filter(|k| k.as_str() != page_id)
                .min_by_key(|k| {
                    self.undo_page_order
                        .iter()
                        .rposition(|id| id == *k)
                        .unwrap_or(0)
                })
                .cloned()
        {
            self.purge_pages_undo(&[victim_id]);
        }
    }

    pub fn clean_redundant_top_undo(&mut self, page_id: &str, objects: &[DrawObject]) {
        if let Some(stack) = self.undo_stacks.get_mut(page_id)
            && let Some(top) = stack.last()
            && Self::snapshot_matches_objects(top, objects)
        {
            stack.pop();
            if let Some(pos) = self.undo_page_order.iter().rposition(|id| id == page_id) {
                self.undo_page_order.remove(pos);
            }
        }
    }

    pub fn last_undo_page_id(&self) -> Option<&str> {
        for id in self.undo_page_order.iter().rev() {
            if self.can_undo(id) {
                return Some(id.as_str());
            }
        }
        None
    }

    pub fn last_redo_page_id(&self) -> Option<&str> {
        for id in self.redo_page_order.iter().rev() {
            if self.can_redo(id) {
                return Some(id.as_str());
            }
        }
        None
    }

    pub fn can_undo(&self, page_id: &str) -> bool {
        self.undo_stacks.get(page_id).is_some_and(|s| !s.is_empty())
    }

    pub fn can_redo(&self, page_id: &str) -> bool {
        self.redo_stacks.get(page_id).is_some_and(|s| !s.is_empty())
    }

    pub fn undo(&mut self, page: &mut Page) {
        if let Some(stack) = self.undo_stacks.get_mut(&page.id)
            && let Some(previous) = stack.pop()
        {
            let prev_ref = stack.last().map(Vec::as_slice);
            let current_snapshot = Self::make_shared_object_snapshot(&page.objects, prev_ref);
            let redo_stack = self.redo_stacks.entry(page.id.clone()).or_default();
            redo_stack.push(current_snapshot);
            if redo_stack.len() > Self::MAX_UNDO_DEPTH {
                redo_stack.remove(0);
            }
            if let Some(pos) = self.undo_page_order.iter().rposition(|id| id == &page.id) {
                self.undo_page_order.remove(pos);
            }
            self.redo_page_order.push(page.id.clone());
            if self.redo_page_order.len() > Self::MAX_UNDO_DEPTH * 2 {
                self.redo_page_order.remove(0);
            }

            page.objects = previous.into_iter().map(Arc::unwrap_or_clone).collect();
            self.selected_ids.clear();
            self.clear_mesh_cache();
            self.highlighter_cache.clear();
            self.rebuild_spatial_grid(&page.id, &page.objects);
        }
    }

    pub fn redo(&mut self, page: &mut Page) {
        if let Some(stack) = self.redo_stacks.get_mut(&page.id)
            && let Some(next) = stack.pop()
        {
            let undo_stack = self.undo_stacks.entry(page.id.clone()).or_default();
            let current_snapshot = Self::make_shared_object_snapshot(
                &page.objects,
                undo_stack.last().map(Vec::as_slice),
            );
            undo_stack.push(current_snapshot);
            if undo_stack.len() > Self::MAX_UNDO_DEPTH {
                undo_stack.remove(0);
            }
            if let Some(pos) = self.redo_page_order.iter().rposition(|id| id == &page.id) {
                self.redo_page_order.remove(pos);
            }
            self.undo_page_order.push(page.id.clone());
            if self.undo_page_order.len() > Self::MAX_UNDO_DEPTH * 2 {
                self.undo_page_order.remove(0);
            }

            page.objects = next.into_iter().map(Arc::unwrap_or_clone).collect();
            self.selected_ids.clear();
            self.clear_mesh_cache();
            self.highlighter_cache.clear();
            self.rebuild_spatial_grid(&page.id, &page.objects);
        }
    }
}
