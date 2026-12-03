use crate::app::state::RustNotesApp;
use crate::model::Page;
use std::collections::HashMap;
use std::sync::Arc;

impl RustNotesApp {
    fn make_shared_page_snapshot(pages: &[Page], prev: Option<&[Arc<Page>]>) -> Vec<Arc<Page>> {
        let Some(prev_slice) = prev else {
            return pages.iter().cloned().map(Arc::new).collect();
        };
        let prev_by_id: HashMap<&str, &Arc<Page>> =
            prev_slice.iter().map(|a| (a.id.as_str(), a)).collect();
        pages
            .iter()
            .map(|pg| {
                if let Some(&prev_arc) = prev_by_id.get(pg.id.as_str())
                    && prev_arc.as_ref() == pg
                {
                    Arc::clone(prev_arc)
                } else {
                    Arc::new(pg.clone())
                }
            })
            .collect()
    }
    pub(crate) fn push_doc_undo(&mut self, nb_idx: usize) {
        if let Some(nb) = self.library.notebooks.get(nb_idx) {
            let nb_id = nb.id.clone();
            let cur_idx = self.current_page_index;
            let stack = self.doc_undo_stacks.entry(nb_id.clone()).or_default();
            let prev_ref = stack.last().map(|(pages, _)| pages.as_slice());
            let pages = Self::make_shared_page_snapshot(&nb.pages, prev_ref);
            if stack.len() >= Self::MAX_DOC_UNDO_DEPTH {
                stack.remove(0);
            }
            stack.push((pages, cur_idx));
            self.doc_redo_stacks.remove(&nb_id);
        }
    }

    pub(crate) fn undo_document(&mut self, nb_id: &str) -> bool {
        if let Some(stack) = self.doc_undo_stacks.get_mut(nb_id)
            && let Some((prev_pages, prev_idx)) = stack.pop()
            && let Some(nb) = self.library.notebooks.iter_mut().find(|n| n.id == nb_id)
        {
            let prev_ref = stack.last().map(|(pages, _)| pages.as_slice());
            let current_pages = Self::make_shared_page_snapshot(&nb.pages, prev_ref);
            let current_idx = self.current_page_index;
            let redo_stack = self.doc_redo_stacks.entry(nb_id.to_string()).or_default();
            if redo_stack.len() >= Self::MAX_DOC_UNDO_DEPTH {
                redo_stack.remove(0);
            }
            redo_stack.push((current_pages, current_idx));

            nb.pages = prev_pages.into_iter().map(Arc::unwrap_or_clone).collect();
            self.current_page_index = prev_idx.min(nb.pages.len().saturating_sub(1));
            let nb_id_owned = nb_id.to_string();
            self.mark_dirty(&nb_id_owned);
            return true;
        }
        false
    }

    pub(crate) fn redo_document(&mut self, nb_id: &str) -> bool {
        if let Some(stack) = self.doc_redo_stacks.get_mut(nb_id)
            && let Some((next_pages, next_idx)) = stack.pop()
            && let Some(nb) = self.library.notebooks.iter_mut().find(|n| n.id == nb_id)
        {
            let undo_stack = self.doc_undo_stacks.entry(nb_id.to_string()).or_default();
            let current_pages = Self::make_shared_page_snapshot(
                &nb.pages,
                undo_stack.last().map(|(pages, _)| pages.as_slice()),
            );
            let current_idx = self.current_page_index;
            if undo_stack.len() >= Self::MAX_DOC_UNDO_DEPTH {
                undo_stack.remove(0);
            }
            undo_stack.push((current_pages, current_idx));

            nb.pages = next_pages.into_iter().map(Arc::unwrap_or_clone).collect();
            self.current_page_index = next_idx.min(nb.pages.len().saturating_sub(1));
            let nb_id_owned = nb_id.to_string();
            self.mark_dirty(&nb_id_owned);
            return true;
        }
        false
    }

    pub(crate) fn perform_undo(&mut self, nb_idx: usize) {
        if self.canvas_state.editing_text_id.is_some() {
            return;
        }
        let notebook = &self.library.notebooks[nb_idx];
        let notebook_id = notebook.id.clone();

        // 1. Cek apakah ada stroke/canvas undo yang terakhir dilakukan
        let target_page_id = if let Some(last_id) = self.canvas_state.last_undo_page_id() {
            Some(last_id.to_string())
        } else {
            let cur_id = notebook
                .pages
                .get(self.current_page_index)
                .map(|p| p.id.clone());
            if cur_id
                .as_ref()
                .is_some_and(|id| self.canvas_state.can_undo(id))
            {
                cur_id
            } else {
                None
            }
        };

        if let Some(page_id) = target_page_id
            && let Some(p_idx) = notebook.pages.iter().position(|p| p.id == page_id)
        {
            self.current_page_index = p_idx;
            let page = &mut self.library.notebooks[nb_idx].pages[p_idx];
            self.canvas_state.undo(page);
            self.mark_dirty(&notebook_id);
            return;
        }

        // 2. Jika tidak ada stroke undo di halaman mana pun, cek doc-level undo
        if self.undo_document(&notebook_id) {
            self.mark_dirty(&notebook_id);
        }
    }

    pub(crate) fn perform_redo(&mut self, nb_idx: usize) {
        if self.canvas_state.editing_text_id.is_some() {
            return;
        }
        let notebook = &self.library.notebooks[nb_idx];
        let notebook_id = notebook.id.clone();

        // 1. Cek apakah ada stroke/canvas redo yang terakhir dilakukan
        let target_page_id = if let Some(last_id) = self.canvas_state.last_redo_page_id() {
            Some(last_id.to_string())
        } else {
            let cur_id = notebook
                .pages
                .get(self.current_page_index)
                .map(|p| p.id.clone());
            if cur_id
                .as_ref()
                .is_some_and(|id| self.canvas_state.can_redo(id))
            {
                cur_id
            } else {
                None
            }
        };

        if let Some(page_id) = target_page_id
            && let Some(p_idx) = notebook.pages.iter().position(|p| p.id == page_id)
        {
            self.current_page_index = p_idx;
            let page = &mut self.library.notebooks[nb_idx].pages[p_idx];
            self.canvas_state.redo(page);
            self.mark_dirty(&notebook_id);
            return;
        }

        // 2. Jika tidak ada stroke redo, cek doc-level redo
        if self.redo_document(&notebook_id) {
            self.mark_dirty(&notebook_id);
        }
    }

    // Fase 3: Helper menyisipkan gambar ke halaman tertentu (atau halaman aktif)
}
