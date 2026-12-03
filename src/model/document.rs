use super::color::ColorData;
use super::objects::{ConnectorEnd, DrawObject};
use super::page::{Page, PageBackground, PageOrientation, PageTemplate, PaperSizePreset};
use eframe::egui::Color32;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OutlineItem {
    pub id: String,
    pub title: String,
    pub page_index: usize,
}

pub const CURRENT_NOTEBOOK_SCHEMA_VERSION: u32 = 2;

fn default_notebook_schema_version() -> u32 {
    1
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Notebook {
    #[serde(default = "default_notebook_schema_version")]
    pub schema_version: u32,
    pub id: String,
    pub title: String,
    pub cover_color: ColorData,
    pub pages: Vec<Page>,
    pub folder_id: Option<String>,
    #[serde(default)]
    pub outline: Vec<OutlineItem>,
    #[serde(default)]
    pub trashed: bool,
    #[serde(default)]
    pub favorite: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Notebook {
    pub fn new(title: &str, template: PageTemplate, cover_color: Color32) -> Self {
        Self::new_with_size(title, template, cover_color, 800.0, 1100.0)
    }

    pub fn new_with_size(
        title: &str,
        template: PageTemplate,
        cover_color: Color32,
        page_width: f32,
        page_height: f32,
    ) -> Self {
        let now = chrono::Utc::now().timestamp_millis();
        Self {
            schema_version: CURRENT_NOTEBOOK_SCHEMA_VERSION,
            id: Uuid::new_v4().to_string(),
            title: title.to_string(),
            cover_color: cover_color.into(),
            pages: vec![Page::with_size(template, page_width, page_height)],
            folder_id: None,
            outline: Vec::new(),
            trashed: false,
            favorite: false,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn new_with_preset(
        title: &str,
        template: PageTemplate,
        cover_color: Color32,
        preset: PaperSizePreset,
        orientation: PageOrientation,
    ) -> Self {
        let (w, h) = preset.dimensions(orientation);
        Self::new_with_size(title, template, cover_color, w, h)
    }

    /// Membangun stub ringan dari metadata indeks tanpa memuat daftar halaman ke memori.
    pub fn from_meta_stub(meta: &NotebookMeta) -> Self {
        Self {
            schema_version: CURRENT_NOTEBOOK_SCHEMA_VERSION,
            id: meta.id.clone(),
            title: meta.title.clone(),
            cover_color: meta.cover_color.clone(),
            pages: Vec::new(),
            folder_id: meta.folder_id.clone(),
            outline: Vec::new(),
            trashed: meta.trashed,
            favorite: meta.favorite,
            created_at: meta.created_at,
            updated_at: meta.updated_at,
        }
    }

    pub fn duplicate_page(&mut self, page_idx: usize) -> Option<usize> {
        if page_idx >= self.pages.len() {
            return None;
        }
        let mut cloned = self.pages[page_idx].clone();
        cloned.id = Uuid::new_v4().to_string();
        let mut shape_id_map = std::collections::HashMap::new();
        for obj in &mut cloned.objects {
            match obj {
                DrawObject::Stroke { id, .. }
                | DrawObject::Text { id, .. }
                | DrawObject::StickyNote { id, .. }
                | DrawObject::Image { id, .. }
                | DrawObject::Connector { id, .. }
                | DrawObject::Equation { id, .. } => {
                    *id = Uuid::new_v4().to_string();
                }
                DrawObject::Shape { id, .. } => {
                    let old_id = id.clone();
                    let new_id = Uuid::new_v4().to_string();
                    *id = new_id.clone();
                    shape_id_map.insert(old_id, new_id);
                }
            }
        }
        // Remap attached shape IDs on connectors inside the duplicated page
        for obj in &mut cloned.objects {
            if let DrawObject::Connector { start, end, .. } = obj {
                if let ConnectorEnd::Attached { shape_id, .. } = start
                    && let Some(new_shape_id) = shape_id_map.get(shape_id)
                {
                    *shape_id = new_shape_id.clone();
                }
                if let ConnectorEnd::Attached { shape_id, .. } = end
                    && let Some(new_shape_id) = shape_id_map.get(shape_id)
                {
                    *shape_id = new_shape_id.clone();
                }
            }
        }
        let new_idx = page_idx + 1;
        self.pages.insert(new_idx, cloned);
        self.updated_at = chrono::Utc::now().timestamp_millis();
        Some(new_idx)
    }

    pub fn delete_page(&mut self, page_idx: usize) -> Result<usize, &'static str> {
        if self.pages.len() <= 1 {
            return Err("Cannot delete the only page in the notebook");
        }
        if page_idx >= self.pages.len() {
            return Err("Page index out of bounds");
        }
        self.pages.remove(page_idx);
        self.updated_at = chrono::Utc::now().timestamp_millis();
        let new_idx = page_idx.min(self.pages.len() - 1);
        Ok(new_idx)
    }

    pub fn insert_page(
        &mut self,
        insert_idx: usize,
        template: PageTemplate,
        width: f32,
        height: f32,
    ) -> usize {
        self.insert_page_with_color(
            insert_idx,
            template,
            width,
            height,
            Color32::from_rgb(255, 254, 250),
        )
    }

    pub fn insert_page_with_color(
        &mut self,
        insert_idx: usize,
        template: PageTemplate,
        width: f32,
        height: f32,
        paper_color: Color32,
    ) -> usize {
        let clamped_idx = insert_idx.min(self.pages.len());
        let mut new_page = Page::with_size(template, width, height);
        new_page.paper_color = paper_color.into();
        self.pages.insert(clamped_idx, new_page);
        self.updated_at = chrono::Utc::now().timestamp_millis();
        clamped_idx
    }

    pub fn move_page(&mut self, from_idx: usize, to_idx: usize) -> bool {
        if from_idx >= self.pages.len() || to_idx >= self.pages.len() || from_idx == to_idx {
            return false;
        }
        let page = self.pages.remove(from_idx);
        self.pages.insert(to_idx, page);
        self.updated_at = chrono::Utc::now().timestamp_millis();
        true
    }

    pub fn resize_page(&mut self, page_idx: usize, new_width: f32, new_height: f32) -> bool {
        if let Some(page) = self.pages.get_mut(page_idx) {
            page.width = new_width;
            page.height = new_height;
            self.updated_at = chrono::Utc::now().timestamp_millis();
            true
        } else {
            false
        }
    }

    pub fn rotate_page(&mut self, page_idx: usize, degrees: i32) -> bool {
        if let Some(page) = self.pages.get_mut(page_idx) {
            crate::geometry::rotate_page_content(page, degrees);
            self.updated_at = chrono::Utc::now().timestamp_millis();
            true
        } else {
            false
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub color: ColorData,
    pub parent_id: Option<String>,
    pub created_at: i64,
}

impl Folder {
    pub fn new(name: &str, parent_id: Option<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            name: name.to_string(),
            color: Color32::from_rgb(136, 179, 213).into(),
            parent_id,
            created_at: chrono::Utc::now().timestamp_millis(),
        }
    }
}

pub const CURRENT_SCHEMA_VERSION: u32 = 3;

/// Indeks relasi runtime (tidak diserialisasi):
/// Peta shape_id -> daftar connector_id yang menempel pada bentuk tersebut.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConnectorRelationIndex {
    pub shape_to_connectors: std::collections::HashMap<String, Vec<String>>,
}

impl ConnectorRelationIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn rebuild_from_objects(&mut self, objects: &[DrawObject]) {
        self.shape_to_connectors.clear();
        for obj in objects {
            if let DrawObject::Connector { id, start, end, .. } = obj {
                if let ConnectorEnd::Attached { shape_id, .. } = start {
                    let list = self
                        .shape_to_connectors
                        .entry(shape_id.clone())
                        .or_default();
                    if !list.contains(id) {
                        list.push(id.clone());
                    }
                }
                if let ConnectorEnd::Attached { shape_id, .. } = end {
                    let list = self
                        .shape_to_connectors
                        .entry(shape_id.clone())
                        .or_default();
                    if !list.contains(id) {
                        list.push(id.clone());
                    }
                }
            }
        }
    }

    pub fn connectors_for_shape(&self, shape_id: &str) -> &[String] {
        self.shape_to_connectors
            .get(shape_id)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }
}

fn default_schema_version() -> u32 {
    1
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NotebookMeta {
    pub id: String,
    pub title: String,
    pub cover_color: ColorData,
    pub page_count: usize,
    #[serde(default)]
    pub has_pdf_pages: bool,
    #[serde(default)]
    pub first_page_width: f32,
    #[serde(default)]
    pub first_page_height: f32,
    pub folder_id: Option<String>,
    pub trashed: bool,
    pub favorite: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

impl NotebookMeta {
    pub fn from_notebook(nb: &Notebook) -> Self {
        let has_pdf_pages = nb
            .pages
            .iter()
            .any(|p| matches!(p.background, Some(PageBackground::Pdf { .. })));
        let (first_page_width, first_page_height) = nb
            .pages
            .first()
            .map(|p| (p.width, p.height))
            .unwrap_or((0.0, 0.0));
        Self {
            id: nb.id.clone(),
            title: nb.title.clone(),
            cover_color: nb.cover_color.clone(),
            page_count: nb.pages.len(),
            has_pdf_pages,
            first_page_width,
            first_page_height,
            folder_id: nb.folder_id.clone(),
            trashed: nb.trashed,
            favorite: nb.favorite,
            created_at: nb.created_at,
            updated_at: nb.updated_at,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LibraryIndex {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    pub notebooks: Vec<NotebookMeta>,
    pub folders: Vec<Folder>,
}

impl Default for LibraryIndex {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            notebooks: Vec::new(),
            folders: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Library {
    #[serde(default = "default_schema_version", alias = "version")]
    pub schema_version: u32,
    pub notebooks: Vec<Notebook>,
    pub folders: Vec<Folder>,
}

impl Default for Library {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            notebooks: Vec::new(),
            folders: Vec::new(),
        }
    }
}
