use super::types::{
    AddPagePosition, COVER_PALETTE, LibraryDragPayload, LibraryFilter, LibrarySortBy,
    LibraryViewStyle, NavView, ShortcutModalTab, SidebarTab, ToastKind, ViewMode,
    get_windows_clipboard_sequence,
};
use crate::canvas::{CanvasState, TextureCacheEntry};
use crate::model::{
    AppSettings, CustomTemplate, Library, Page, PageOrientation, PageTemplate, PaperSizePreset,
};
use crate::storage::{
    LoadStatus, app_storage_dir, load_custom_templates, load_library_from_dir,
    load_library_index_from_dir, load_settings_from_dir, save_library_index_to_dir,
};
use eframe::egui::{Color32, Rect, Vec2};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub(crate) type DocPageSnapshot = (Vec<Arc<Page>>, usize);

pub struct RustNotesApp {
    pub(crate) library: Library,
    pub(crate) open_notebook_ids: Vec<String>,
    pub(crate) active_notebook_id: Option<String>,
    pub(crate) current_page_index: usize,
    pub(crate) canvas_state: CanvasState,
    pub(crate) load_status: LoadStatus,
    pub(crate) is_read_only: bool,
    pub(crate) toast_message: Option<String>,
    pub(crate) toast_kind: ToastKind,
    pub(crate) toast_expires_at: Option<Instant>,
    pub(crate) unloaded_notebook_metas: Vec<crate::model::NotebookMeta>,
    pub(crate) storage_dir: std::path::PathBuf,
    pub(crate) lazy_notebook_metas: HashMap<String, crate::model::NotebookMeta>,
    pub(crate) cover_thumb_cache: HashMap<String, TextureCacheEntry>,
    pub(crate) cover_thumb_bytes: usize,
    pub(crate) cover_thumb_tick: u64,
    pub(crate) cover_thumb_missing: HashSet<String>,

    // Library UI state
    pub(crate) current_nav_view: NavView,
    pub(crate) search_query: String,
    pub(crate) library_sidebar_collapsed: bool,
    pub(crate) library_sort_by: LibrarySortBy,
    pub(crate) library_view_style: LibraryViewStyle,
    pub(crate) library_filter: LibraryFilter,
    pub(crate) library_select_mode: bool,
    pub(crate) library_selected_ids: BTreeSet<String>,
    pub(crate) library_drag_payload: Option<LibraryDragPayload>,
    pub(crate) renaming_notebook_id: Option<String>,
    pub(crate) rename_notebook_title: String,
    pub(crate) rename_notebook_cover: Color32,
    pub(crate) renaming_folder_id: Option<String>,
    pub(crate) rename_folder_name: String,
    pub(crate) rename_folder_color: Color32,
    pub(crate) bulk_moving_notebook_ids: Vec<String>,
    pub(crate) confirm_bulk_delete_ids: Vec<String>,
    pub(crate) show_new_notebook_modal: bool,
    pub(crate) new_notebook_title: String,
    pub(crate) new_notebook_template: PageTemplate,
    pub(crate) new_notebook_cover: Color32,
    #[allow(dead_code)]
    pub(crate) new_notebook_paper_color: Color32,
    pub(crate) new_notebook_preset: PaperSizePreset,
    pub(crate) new_notebook_orientation: PageOrientation,
    pub(crate) new_notebook_use_custom_size: bool,
    pub(crate) new_notebook_custom_width: f32,
    pub(crate) new_notebook_custom_height: f32,

    // Fase 2: Page Management & View Mode
    pub(crate) view_mode: ViewMode,
    pub(crate) show_thumbnail_sidebar: bool,
    pub(crate) show_page_resize_modal: bool,
    pub(crate) resize_target_page_index: usize,
    pub(crate) resize_target_preset: PaperSizePreset,
    pub(crate) resize_target_orientation: PageOrientation,
    pub(crate) resize_use_custom_size: bool,
    pub(crate) resize_custom_width: f32,
    pub(crate) resize_custom_height: f32,
    pub(crate) resize_target_template: PageTemplate,
    pub(crate) resize_apply_all_pages: bool,
    pub(crate) doc_undo_stacks: HashMap<String, Vec<DocPageSnapshot>>,
    pub(crate) doc_redo_stacks: HashMap<String, Vec<DocPageSnapshot>>,

    // GoodNotes-style Pop-ups & Viewport Camera State
    pub(crate) show_more_menu_popup: bool,
    pub(crate) show_tool_popup: bool,
    pub(crate) show_doc_title_popup: bool,
    pub(crate) show_zoom_slider_expanded: bool,
    pub(crate) dragging_floating_tool_bar: bool,
    pub(crate) floating_tool_bar_drag_preview: Option<crate::model::FloatingToolBarDock>,
    pub(crate) floating_tool_bar_last_rect: Option<Rect>,
    pub(crate) canvas_scroll_offset: Vec2,
    pub(crate) pending_scroll_offset: Option<Vec2>,
    pub(crate) canvas_pan_offset: Vec2,
    pub(crate) last_canvas_viewport_rect: Rect,
    pub(crate) editor_navbar_height: f32,

    // Fase 6: Dirty flag + debounced per-notebook save
    pub(crate) dirty_notebooks: HashSet<String>,
    pub(crate) last_modified: HashMap<String, Instant>,

    // Fase 4: Shortcut cheat sheet modal & custom shortcut settings
    pub(crate) show_shortcut_modal: bool,
    pub(crate) shortcut_modal_tab: ShortcutModalTab,
    pub(crate) rebinding_shortcut: Option<crate::model::ShortcutAction>,
    pub(crate) shortcut_search_query: String,

    // Fase 5: Nested Folders, Outline/Bookmarks, Search, Custom Templates
    pub(crate) current_folder_id: Option<String>,
    pub(crate) show_new_folder_modal: bool,
    pub(crate) new_folder_name: String,
    pub(crate) new_folder_color: Color32,
    pub(crate) moving_notebook_id: Option<String>,

    pub(crate) sidebar_tab: SidebarTab,
    pub(crate) show_add_outline_modal: bool,
    pub(crate) new_outline_title: String,

    pub(crate) show_in_doc_search: bool,
    pub(crate) doc_search_query: String,
    pub(crate) doc_search_current_match: usize,

    pub(crate) custom_templates: Vec<CustomTemplate>,
    pub(crate) show_save_template_modal: bool,
    pub(crate) new_template_name: String,

    // Fase 7: About dialog modal
    pub(crate) show_about_modal: bool,
    pub(crate) confirm_delete_notebook: Option<(String, String)>,
    pub(crate) confirm_empty_trash: bool,

    // Fase 8.3, 8.4, 8.5, 8.7, 8.8: User settings
    pub(crate) settings: AppSettings,
    pub(crate) last_applied_theme: Option<(crate::model::ThemeMode, bool)>,

    // Fase 8.6: Handwriting OCR inspector modal
    pub(crate) show_ocr_modal: bool,

    // Add Page Modal
    pub(crate) show_add_page_modal: bool,
    pub(crate) add_page_template: PageTemplate,
    pub(crate) add_page_preset: PaperSizePreset,
    pub(crate) add_page_orientation: PageOrientation,
    pub(crate) add_page_target_pos: AddPagePosition,
    pub(crate) add_page_use_custom_size: bool,
    pub(crate) add_page_custom_width: f32,
    pub(crate) add_page_custom_height: f32,
    pub(crate) add_page_paper_color: Color32,

    // Memori template terakhir kali digunakan / dibuat
    pub(crate) last_created_template: PageTemplate,
    pub(crate) last_created_preset: PaperSizePreset,
    pub(crate) last_created_orientation: PageOrientation,
    pub(crate) last_created_use_custom: bool,
    pub(crate) last_created_width: f32,
    pub(crate) last_created_height: f32,
    pub(crate) last_created_paper_color: Color32,

    // Thumbnail Multi-Select & Drag-Drop Reorder
    pub(crate) thumb_selected_pages: BTreeSet<usize>,
    pub(crate) thumb_select_mode: bool,
    pub(crate) dragged_thumb_page: Option<usize>,

    // Windows Clipboard Sequence & Timestamp Tracking
    pub(crate) win_clipboard_seq: u32,
    pub(crate) win_clipboard_timestamp: Instant,
    pub(crate) last_v_key_down: bool,
    pub(crate) app_clipboard_win_seq: u32,
}

impl Default for RustNotesApp {
    fn default() -> Self {
        Self::load_from_dir(&app_storage_dir())
    }
}

impl RustNotesApp {
    pub(crate) fn load_from_dir(storage_dir: &std::path::Path) -> Self {
        let index_res = load_library_index_from_dir(storage_dir);

        let mut library = Library::default();
        let unloaded_notebook_metas: Vec<crate::model::NotebookMeta> = Vec::new();
        let mut lazy_notebook_metas: HashMap<String, crate::model::NotebookMeta> = HashMap::new();
        for meta in &index_res.index.notebooks {
            library
                .notebooks
                .push(crate::model::Notebook::from_meta_stub(meta));
            lazy_notebook_metas.insert(meta.id.clone(), meta.clone());
        }
        library.folders = index_res.index.folders;

        let mut actual_load_status = match index_res.status {
            crate::storage::LoadIndexStatus::RecoveredFromPrevious => {
                LoadStatus::RecoveredFromPrevious
            }
            _ => LoadStatus::LoadedDirect,
        };

        let (is_read_only, toast, toast_kind) = match index_res.status {
            crate::storage::LoadIndexStatus::MigratedFromLegacy => (
                false,
                Some("Data berhasil dimigrasikan ke format per-notebook".to_string()),
                ToastKind::Success,
            ),
            crate::storage::LoadIndexStatus::RecoveredFromPrevious => (
                false,
                Some("Indeks pustaka dipulihkan dari cadangan".to_string()),
                ToastKind::Warning,
            ),
            _ => {
                let legacy_res = {
                    if library.notebooks.is_empty()
                        && index_res.status == crate::storage::LoadIndexStatus::FreshIndex
                    {
                        Some(load_library_from_dir(storage_dir))
                    } else {
                        None
                    }
                };
                if let Some(lr) = legacy_res {
                    actual_load_status = lr.status.clone();
                    match &lr.status {
                        LoadStatus::RecoveredFromPrevious => {
                            library = lr.library;
                            (
                                false,
                                Some("Data dipulihkan dari cadangan otomatis".to_string()),
                                ToastKind::Warning,
                            )
                        }
                        LoadStatus::CorruptedQuarantined { path } => {
                            library = lr.library;
                            (
                                false,
                                Some(format!(
                                    "Berkas pustaka rusak dikarantina ke {}",
                                    path.display()
                                )),
                                ToastKind::Error,
                            )
                        }
                        LoadStatus::NewerVersionReadOnly { version } => {
                            library = lr.library;
                            (
                                true,
                                Some(format!(
                                    "Mode Baca-Saja: berkas versi {} lebih baru dari aplikasi (v{})",
                                    version,
                                    crate::model::CURRENT_SCHEMA_VERSION
                                )),
                                ToastKind::Warning,
                            )
                        }
                        _ => (false, None, ToastKind::Info),
                    }
                } else {
                    (false, None, ToastKind::Info)
                }
            }
        };

        // Jangan menimpa library_index.json saat startup jika mode baca-saja atau lazy-loaded dari indeks yang ada.
        if !is_read_only && !library.notebooks.is_empty() && lazy_notebook_metas.is_empty() {
            let mut init_index = crate::model::LibraryIndex::default();
            for nb in &library.notebooks {
                init_index
                    .notebooks
                    .push(crate::model::NotebookMeta::from_notebook(nb));
            }
            init_index.folders = library.folders.clone();
            let _ = save_library_index_to_dir(storage_dir, &init_index);
        }

        let toast_expires_at = toast
            .as_ref()
            .and_then(|_| Self::toast_auto_dismiss_duration(toast_kind, is_read_only))
            .map(|d| Instant::now() + d);

        Self {
            library,
            open_notebook_ids: Vec::new(),
            active_notebook_id: None,
            current_page_index: 0,
            canvas_state: CanvasState::default(),
            load_status: actual_load_status,
            is_read_only,
            toast_message: toast,
            toast_kind,
            toast_expires_at,
            unloaded_notebook_metas,
            storage_dir: storage_dir.to_path_buf(),
            lazy_notebook_metas,
            cover_thumb_cache: HashMap::new(),
            cover_thumb_bytes: 0,
            cover_thumb_tick: 0,
            cover_thumb_missing: HashSet::new(),
            current_nav_view: NavView::Documents,
            search_query: String::new(),
            library_sidebar_collapsed: false,
            library_sort_by: LibrarySortBy::LastModified,
            library_view_style: LibraryViewStyle::Grid,
            library_filter: LibraryFilter::All,
            library_select_mode: false,
            library_selected_ids: BTreeSet::new(),
            library_drag_payload: None,
            renaming_notebook_id: None,
            rename_notebook_title: String::new(),
            rename_notebook_cover: COVER_PALETTE[0],
            renaming_folder_id: None,
            rename_folder_name: String::new(),
            rename_folder_color: COVER_PALETTE[1],
            bulk_moving_notebook_ids: Vec::new(),
            confirm_bulk_delete_ids: Vec::new(),
            show_new_notebook_modal: false,
            new_notebook_title: String::new(),
            new_notebook_template: PageTemplate::Ruled,
            new_notebook_cover: COVER_PALETTE[0],
            new_notebook_paper_color: Color32::from_rgb(255, 254, 250),
            new_notebook_preset: PaperSizePreset::A4,
            new_notebook_orientation: PageOrientation::Portrait,
            new_notebook_use_custom_size: false,
            new_notebook_custom_width: 595.0,
            new_notebook_custom_height: 842.0,
            view_mode: ViewMode::SinglePage,
            show_thumbnail_sidebar: false,
            show_page_resize_modal: false,
            resize_target_page_index: 0,
            resize_target_preset: PaperSizePreset::A4,
            resize_target_orientation: PageOrientation::Portrait,
            resize_use_custom_size: false,
            resize_custom_width: 595.0,
            resize_custom_height: 842.0,
            resize_target_template: PageTemplate::Ruled,
            resize_apply_all_pages: false,
            doc_undo_stacks: HashMap::new(),
            doc_redo_stacks: HashMap::new(),
            show_more_menu_popup: false,
            show_tool_popup: false,
            show_doc_title_popup: false,
            show_zoom_slider_expanded: false,
            dragging_floating_tool_bar: false,
            floating_tool_bar_drag_preview: None,
            floating_tool_bar_last_rect: None,
            canvas_scroll_offset: Vec2::ZERO,
            pending_scroll_offset: None,
            canvas_pan_offset: Vec2::ZERO,
            last_canvas_viewport_rect: Rect::NOTHING,
            editor_navbar_height: 56.0,
            dirty_notebooks: HashSet::new(),
            last_modified: HashMap::new(),
            show_shortcut_modal: false,
            shortcut_modal_tab: ShortcutModalTab::default(),
            rebinding_shortcut: None,
            shortcut_search_query: String::new(),
            current_folder_id: None,
            show_new_folder_modal: false,
            new_folder_name: String::new(),
            new_folder_color: COVER_PALETTE[1],
            moving_notebook_id: None,
            sidebar_tab: SidebarTab::Thumbnails,
            show_add_outline_modal: false,
            new_outline_title: String::new(),
            show_in_doc_search: false,
            doc_search_query: String::new(),
            doc_search_current_match: 0,
            custom_templates: load_custom_templates(storage_dir),
            show_save_template_modal: false,
            new_template_name: String::new(),
            show_about_modal: false,
            confirm_delete_notebook: None,
            confirm_empty_trash: false,
            settings: load_settings_from_dir(storage_dir),
            last_applied_theme: None,
            show_ocr_modal: false,
            show_add_page_modal: false,
            add_page_template: PageTemplate::Ruled,
            add_page_preset: PaperSizePreset::A4,
            add_page_orientation: PageOrientation::Portrait,
            add_page_target_pos: AddPagePosition::AfterCurrent,
            add_page_use_custom_size: false,
            add_page_custom_width: 595.0,
            add_page_custom_height: 842.0,
            add_page_paper_color: Color32::from_rgb(255, 254, 250),
            last_created_template: PageTemplate::Ruled,
            last_created_preset: PaperSizePreset::A4,
            last_created_orientation: PageOrientation::Portrait,
            last_created_use_custom: false,
            last_created_width: 595.0,
            last_created_height: 842.0,
            last_created_paper_color: Color32::from_rgb(255, 254, 250),
            thumb_selected_pages: BTreeSet::new(),
            thumb_select_mode: false,
            dragged_thumb_page: None,
            win_clipboard_seq: get_windows_clipboard_sequence(),
            win_clipboard_timestamp: Instant::now(),
            last_v_key_down: false,
            app_clipboard_win_seq: 0,
        }
    }

    pub(crate) fn editor_navbar_inset(&self) -> f32 {
        self.editor_navbar_height.clamp(48.0, 128.0)
    }

    pub(crate) const TOAST_ACTION_DURATION: Duration = Duration::from_secs(4);
    pub(crate) const TOAST_WARNING_DURATION: Duration = Duration::from_secs(6);

    pub(crate) fn toast_auto_dismiss_duration(
        kind: ToastKind,
        is_read_only: bool,
    ) -> Option<Duration> {
        if is_read_only {
            return None;
        }
        match kind {
            ToastKind::Info | ToastKind::Success => Some(Self::TOAST_ACTION_DURATION),
            ToastKind::Warning => Some(Self::TOAST_WARNING_DURATION),
            ToastKind::Error => None,
        }
    }

    pub fn set_toast(&mut self, kind: ToastKind, msg: impl Into<String>) {
        self.toast_kind = kind;
        self.toast_message = Some(msg.into());
        self.toast_expires_at =
            Self::toast_auto_dismiss_duration(kind, self.is_read_only).map(|d| Instant::now() + d);
    }

    pub fn set_toast_info(&mut self, msg: impl Into<String>) {
        self.set_toast(ToastKind::Info, msg);
    }

    pub fn set_toast_success(&mut self, msg: impl Into<String>) {
        self.set_toast(ToastKind::Success, msg);
    }

    pub fn set_toast_warning(&mut self, msg: impl Into<String>) {
        self.set_toast(ToastKind::Warning, msg);
    }

    pub fn set_toast_error(&mut self, msg: impl Into<String>) {
        self.set_toast(ToastKind::Error, msg);
    }

    pub fn clear_toast(&mut self) {
        self.toast_message = None;
        self.toast_kind = ToastKind::Info;
        self.toast_expires_at = None;
    }

    pub(crate) fn check_toast_expiry(&mut self, now: Instant) -> Option<Duration> {
        let deadline = self.toast_expires_at?;
        if now >= deadline {
            self.clear_toast();
            None
        } else {
            Some(deadline.saturating_duration_since(now))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_set_toast_error_sets_kind_without_emoji_glyph() {
        let mut app = RustNotesApp::default();
        app.set_toast_error("Save failed");
        assert_eq!(app.toast_kind, ToastKind::Error);
        assert_eq!(app.toast_message.as_deref(), Some("Save failed"));
        assert!(!app.toast_message.as_deref().unwrap().contains('⚠'));
    }

    #[test]
    fn test_action_toast_auto_dismisses_after_duration() {
        let mut app = RustNotesApp::default();

        app.set_toast_success("Keyboard shortcut settings saved");
        let deadline = app
            .toast_expires_at
            .expect("Success toast must schedule auto-dismiss");
        let remaining = app.check_toast_expiry(deadline - Duration::from_millis(500));
        assert!(remaining.is_some());
        assert_eq!(
            app.toast_message.as_deref(),
            Some("Keyboard shortcut settings saved")
        );

        assert!(app.check_toast_expiry(deadline).is_none());
        assert!(app.toast_message.is_none());
        assert!(app.toast_expires_at.is_none());

        app.set_toast_info("Page rotated");
        let info_deadline = app
            .toast_expires_at
            .expect("Info toast must schedule auto-dismiss");
        assert!(
            app.check_toast_expiry(info_deadline + Duration::from_secs(1))
                .is_none()
        );
        assert!(app.toast_message.is_none());
    }

    #[test]
    fn test_warning_toast_auto_dismisses_and_error_or_readonly_persist() {
        let mut app = RustNotesApp::default();

        app.set_toast_warning("Minor notice");
        let warn_deadline = app
            .toast_expires_at
            .expect("Warning toast must schedule auto-dismiss");
        assert!(
            app.check_toast_expiry(warn_deadline - Duration::from_secs(1))
                .is_some()
        );
        assert!(app.toast_message.is_some());
        assert!(app.check_toast_expiry(warn_deadline).is_none());
        assert!(app.toast_message.is_none());

        app.set_toast_error("Failed to save");
        assert!(app.toast_expires_at.is_none());
        assert!(
            app.check_toast_expiry(Instant::now() + Duration::from_secs(60))
                .is_none()
        );
        assert_eq!(app.toast_message.as_deref(), Some("Failed to save"));

        app.is_read_only = true;
        app.set_toast_success("Read-only mode active");
        assert!(app.toast_expires_at.is_none());
        assert!(app.toast_message.is_some());
    }
}
