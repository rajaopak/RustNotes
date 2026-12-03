use crate::app::state::RustNotesApp;
use crate::model::{Notebook, PageOrientation, PageTemplate, PaperSizePreset};
use crate::storage::{
    app_storage_dir, load_notebook_from_dir, save_library_index_to_dir, save_notebook_to_dir,
};
use eframe::egui::Color32;

#[test]
fn test_mark_notebook_dirty() {
    let mut app = RustNotesApp::default();
    let test_id = "test-nb-dirty-1";
    assert!(!app.dirty_notebooks.contains(test_id));
    app.mark_dirty(test_id);
    assert!(app.dirty_notebooks.contains(test_id));
    assert!(app.last_modified.contains_key(test_id));
}

#[test]
fn test_force_save_read_only_preserves_dirty() {
    let mut app = RustNotesApp::default();
    let test_id = "test-nb-ro";
    app.is_read_only = true;
    app.dirty_notebooks.insert(test_id.to_string());
    let saved = app.force_save_notebook(test_id);
    assert!(!saved);
    assert!(app.dirty_notebooks.contains(test_id));
}

#[test]
fn test_flush_all_dirty() {
    let mut app = RustNotesApp::default();
    let nb = Notebook::new("Test NB", PageTemplate::Blank, Color32::WHITE);
    let id = nb.id.clone();
    app.library.notebooks.push(nb);
    app.mark_dirty(&id);
    assert!(app.dirty_notebooks.contains(&id));

    app.flush_all_dirty();
    // Saving succeeds against the isolated per-test storage root, so dirty is cleared
    assert!(!app.dirty_notebooks.contains(&id));

    // Regression: the saved test notebook must land in the isolated test storage,
    // never in the user's real library used by the release application.
    let nb_json = app_storage_dir()
        .join("notebooks")
        .join(&id)
        .join("notebook.json");
    assert!(nb_json.exists());
    assert!(nb_json.starts_with(std::env::temp_dir()));
}

#[test]
fn test_open_add_page_modal_inherits_slide16x9_and_template() {
    let mut app = RustNotesApp::default();
    let (slide_w, slide_h) = PaperSizePreset::Slide16x9.dimensions(PageOrientation::Landscape);
    let mut nb = Notebook::new_with_size(
        "Slide Notebook",
        PageTemplate::Isometric,
        Color32::DARK_BLUE,
        slide_w,
        slide_h,
    );
    let custom_color = Color32::from_rgb(240, 245, 235);
    nb.pages[0].paper_color = custom_color.into();

    let id = nb.id.clone();
    app.library.notebooks.push(nb);
    app.active_notebook_id = Some(id);
    app.current_page_index = 0;

    app.open_add_page_modal(0);

    assert!(app.show_add_page_modal);
    assert_eq!(app.add_page_template, PageTemplate::Isometric);
    assert_eq!(app.add_page_preset, PaperSizePreset::Slide16x9);
    assert_eq!(app.add_page_orientation, PageOrientation::Landscape);
    assert!(!app.add_page_use_custom_size);
    assert_eq!(app.add_page_paper_color, custom_color);
}

#[test]
fn test_open_add_page_modal_inherits_custom_dimensions() {
    let mut app = RustNotesApp::default();
    let mut nb = Notebook::new_with_size(
        "Custom Size NB",
        PageTemplate::RuledNarrow,
        Color32::DARK_GREEN,
        723.0,
        945.0,
    );
    let custom_color = Color32::from_rgb(45, 45, 48);
    nb.pages[0].paper_color = custom_color.into();

    let id = nb.id.clone();
    app.library.notebooks.push(nb);
    app.active_notebook_id = Some(id);
    app.current_page_index = 0;

    app.open_add_page_modal(0);

    assert!(app.show_add_page_modal);
    assert_eq!(app.add_page_template, PageTemplate::RuledNarrow);
    assert!(app.add_page_use_custom_size);
    assert_eq!(app.add_page_custom_width, 723.0);
    assert_eq!(app.add_page_custom_height, 945.0);
    assert_eq!(app.add_page_paper_color, custom_color);
}

#[test]
fn test_open_add_page_modal_fallback_last_created() {
    let mut app = RustNotesApp::default();
    let mut nb = Notebook::new("Empty NB", PageTemplate::Blank, Color32::BLACK);
    nb.pages.clear();
    let id = nb.id.clone();
    app.library.notebooks.push(nb);
    app.active_notebook_id = Some(id);
    app.last_created_template = PageTemplate::GridFine;
    app.last_created_preset = PaperSizePreset::Standard4x3;
    app.last_created_orientation = PageOrientation::Landscape;
    app.last_created_use_custom = false;
    app.last_created_paper_color = Color32::from_rgb(26, 26, 28);

    app.open_add_page_modal(0);

    assert!(app.show_add_page_modal);
    assert_eq!(app.add_page_template, PageTemplate::GridFine);
    assert_eq!(app.add_page_preset, PaperSizePreset::Standard4x3);
    assert_eq!(app.add_page_orientation, PageOrientation::Landscape);
    assert_eq!(app.add_page_paper_color, Color32::from_rgb(26, 26, 28));
}

#[test]
fn test_failed_notebook_load_preserves_library_index_metadata() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();

    let mut nb_ok = Notebook::new("Healthy NB", PageTemplate::Blank, Color32::WHITE);
    nb_ok.folder_id = Some("folder-a".to_string());
    let nb_ok_id = nb_ok.id.clone();
    save_notebook_to_dir(dir, &nb_ok).unwrap();

    let mut nb_fail = Notebook::new("Broken NB", PageTemplate::Ruled, Color32::DARK_BLUE);
    nb_fail.folder_id = Some("folder-b".to_string());
    let nb_fail_id = nb_fail.id.clone();
    // Tulis JSON korup ke notebook.json tanpa backup agar load_notebook_from_dir gagal
    let fail_dir = dir.join("notebooks").join(&nb_fail_id);
    std::fs::create_dir_all(&fail_dir).unwrap();
    std::fs::write(fail_dir.join("notebook.json"), "{corrupt_json").unwrap();

    let mut index = crate::model::LibraryIndex::default();
    index
        .notebooks
        .push(crate::model::NotebookMeta::from_notebook(&nb_ok));
    index
        .notebooks
        .push(crate::model::NotebookMeta::from_notebook(&nb_fail));
    save_library_index_to_dir(dir, &index).unwrap();

    let mut app = RustNotesApp::load_from_dir(dir);
    assert_eq!(app.library.notebooks.len(), 2);
    assert!(!app.is_notebook_loaded(&nb_ok_id));
    assert!(!app.is_notebook_loaded(&nb_fail_id));

    assert!(app.ensure_notebook_loaded(&nb_ok_id));
    assert!(app.is_notebook_loaded(&nb_ok_id));
    assert!(!app.ensure_notebook_loaded(&nb_fail_id));
    assert_eq!(app.library.notebooks.len(), 1);
    assert_eq!(app.library.notebooks[0].id, nb_ok_id);
    assert_eq!(app.unloaded_notebook_metas.len(), 1);
    assert_eq!(app.unloaded_notebook_metas[0].id, nb_fail_id);
    assert_eq!(
        app.unloaded_notebook_metas[0].folder_id.as_deref(),
        Some("folder-b")
    );

    // Simulasikan save/sync index di tengah sesi: metadata notebook yang gagal dimuat harus tetap ada!
    app.sync_library_index_to_dir(dir);
    let reloaded_index = crate::storage::load_library_index_from_dir(dir);
    assert_eq!(reloaded_index.index.notebooks.len(), 2);
    let preserved = reloaded_index
        .index
        .notebooks
        .iter()
        .find(|m| m.id == nb_fail_id)
        .expect("failed notebook metadata must be preserved in library_index.json");
    assert_eq!(preserved.folder_id.as_deref(), Some("folder-b"));
}

#[test]
fn test_lazy_notebook_load_unload_and_metadata_save_preserves_pages() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();

    let mut nb = Notebook::new("Big Study Notes", PageTemplate::Ruled, Color32::DARK_BLUE);
    nb.insert_page(1, PageTemplate::Grid, 595.0, 842.0);
    let nb_id = nb.id.clone();
    save_notebook_to_dir(dir, &nb).unwrap();

    let mut index = crate::model::LibraryIndex::default();
    index
        .notebooks
        .push(crate::model::NotebookMeta::from_notebook(&nb));
    save_library_index_to_dir(dir, &index).unwrap();

    // 1. Startup harus lazy (pages kosong di memori) namun page_count tetap 2
    let mut app = RustNotesApp::load_from_dir(dir);
    assert!(!app.is_notebook_loaded(&nb_id));
    assert_eq!(app.library.notebooks[0].pages.len(), 0);
    assert_eq!(app.notebook_page_count(&app.library.notebooks[0]), 2);

    // 2. Edit metadata & force_save saat masih unloaded TIDAK boleh menimpa halaman di disk
    app.library.notebooks[0].title = "Renamed Study Notes".to_string();
    app.library.notebooks[0].favorite = true;
    app.mark_dirty(&nb_id);
    assert!(app.force_save_notebook(&nb_id));
    assert!(!app.is_notebook_loaded(&nb_id));

    let on_disk = load_notebook_from_dir(dir, &nb_id).unwrap();
    assert_eq!(on_disk.title, "Renamed Study Notes");
    assert!(on_disk.favorite);
    assert_eq!(on_disk.pages.len(), 2);

    // 3. ensure_notebook_loaded memuat halaman, unload_notebook melepas halaman + undo kembali
    assert!(app.ensure_notebook_loaded(&nb_id));
    assert!(app.is_notebook_loaded(&nb_id));
    assert_eq!(app.library.notebooks[0].pages.len(), 2);

    app.push_doc_undo(0);
    assert_eq!(app.doc_undo_stacks.get(&nb_id).unwrap().len(), 1);
    app.unload_notebook(&nb_id);
    assert!(!app.is_notebook_loaded(&nb_id));
    assert!(app.library.notebooks[0].pages.is_empty());
    assert!(!app.doc_undo_stacks.contains_key(&nb_id));
}

#[test]
fn test_doc_and_canvas_undo_caps_enforced() {
    let mut app = RustNotesApp::default();
    let nb = Notebook::new("Undo Cap NB", PageTemplate::Blank, Color32::WHITE);
    let nb_id = nb.id.clone();
    app.library.notebooks.push(nb);

    for _ in 0..(RustNotesApp::MAX_DOC_UNDO_DEPTH + 10) {
        app.push_doc_undo(0);
    }
    assert_eq!(
        app.doc_undo_stacks.get(&nb_id).unwrap().len(),
        RustNotesApp::MAX_DOC_UNDO_DEPTH
    );

    let mut state = crate::canvas::CanvasState::default();
    let mut pages = Vec::new();
    for i in 0..(crate::canvas::CanvasState::MAX_UNDO_PAGES + 2) {
        let mut p = crate::model::Page::new(PageTemplate::Blank);
        p.id = format!("p-{i}");
        p.objects.push(crate::model::DrawObject::Text {
            id: format!("t-{i}"),
            x: 10.0,
            y: 10.0,
            text: "x".into(),
            font_size: 12.0,
            color: crate::model::ColorData {
                r: 0,
                g: 0,
                b: 0,
                a: 255,
            },
            rotation: 0.0,
            font_family: crate::model::FontFamilyPreset::SansSerif,
            bold: false,
            italic: false,
            alignment: crate::model::TextAlign::Left,
        });
        state.push_undo(&p.id, &p.objects);
        pages.push(p);
    }
    assert!(state.undo_stacks.len() <= crate::canvas::CanvasState::MAX_UNDO_PAGES);
}

#[test]
fn test_load_status_reflects_corrupt_and_newer_version_legacy_library() {
    // 1. Corrupt library.json -> CorruptedQuarantined
    let temp_corrupt = tempfile::tempdir().unwrap();
    let dir_corrupt = temp_corrupt.path();
    std::fs::write(dir_corrupt.join("library.json"), "{not-valid-json").unwrap();
    // Pastikan library_index.json belum ada sehingga fallback ke load_library_from_dir?
    // Catatan: load_library_index_from_dir memanggil load_library_from_dir saat migrasi legacy;
    // di sini kita uji langsung load_from_dir ketika FreshIndex + legacy library.json dengan versi lebih baru.
    let temp_future = tempfile::tempdir().unwrap();
    let dir_future = temp_future.path();
    let future_lib = serde_json::json!({
        "schema_version": crate::model::CURRENT_SCHEMA_VERSION + 5,
        "notebooks": [],
        "folders": []
    });
    std::fs::write(dir_future.join("library.json"), future_lib.to_string()).unwrap();
    // Buat library_index.json kosong agar tidak dianggap migrasi, atau uji load_library_from_dir
    let lr = crate::storage::load_library_from_dir(dir_future);
    assert!(matches!(
        lr.status,
        crate::storage::LoadStatus::NewerVersionReadOnly { .. }
    ));

    // Uji langsung RustNotesApp::load_from_dir ketika index dipulihkan dari previous
    let mut idx = crate::model::LibraryIndex::default();
    let nb = Notebook::new("Idx NB", PageTemplate::Blank, Color32::WHITE);
    save_notebook_to_dir(dir_corrupt, &nb).unwrap();
    idx.notebooks
        .push(crate::model::NotebookMeta::from_notebook(&nb));
    std::fs::write(
        dir_corrupt.join("library_index.previous.json"),
        serde_json::to_string_pretty(&idx).unwrap(),
    )
    .unwrap();
    let app = RustNotesApp::load_from_dir(dir_corrupt);
    assert_eq!(
        app.load_status,
        crate::storage::LoadStatus::RecoveredFromPrevious
    );
}

#[test]
fn test_import_library_backup_validates_migrates_and_guards_errors() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();

    let mut app = RustNotesApp::load_from_dir(dir);
    let original_nb = Notebook::new("Existing NB", PageTemplate::Blank, Color32::WHITE);
    let original_id = original_nb.id.clone();
    app.library.notebooks.push(original_nb);
    app.open_notebook_ids.push(original_id.clone());
    app.active_notebook_id = Some(original_id.clone());

    // 1. JSON korup tidak boleh mengubah library yang ada
    let bad_file = dir.join("bad_backup.json");
    std::fs::write(&bad_file, "{bad_json").unwrap();
    assert!(app.import_library_backup_to_dir(&bad_file, dir).is_err());
    assert_eq!(app.library.notebooks.len(), 1);
    assert_eq!(app.library.notebooks[0].id, original_id);

    // 2. Schema versi masa depan harus ditolak tanpa mengubah library
    let future_file = dir.join("future_backup.json");
    let future_json = serde_json::json!({
        "schema_version": crate::model::CURRENT_SCHEMA_VERSION + 9,
        "notebooks": [],
        "folders": []
    });
    std::fs::write(&future_file, future_json.to_string()).unwrap();
    assert!(app.import_library_backup_to_dir(&future_file, dir).is_err());
    assert_eq!(app.library.notebooks.len(), 1);
    assert_eq!(app.library.notebooks[0].id, original_id);

    // 3. Mode read-only harus menolak import
    let valid_v1_file = dir.join("valid_v1_backup.json");
    let v1_json = serde_json::json!({
        "version": 1,
        "notebooks": [
            {
                "id": "nb-imported-v1",
                "title": "Imported v1 Notebook",
                "cover_color": { "r": 20, "g": 40, "b": 80, "a": 255 },
                "pages": [],
                "created_at": 1700000000,
                "updated_at": 1700000000
            }
        ],
        "folders": []
    });
    std::fs::write(&valid_v1_file, v1_json.to_string()).unwrap();

    app.is_read_only = true;
    assert!(
        app.import_library_backup_to_dir(&valid_v1_file, dir)
            .is_err()
    );
    assert_eq!(app.library.notebooks[0].id, original_id);

    // 4. Import valid v1 dalam mode normal harus migrasi, simpan ke disk, dan reset state sesi
    app.is_read_only = false;
    app.import_library_backup_to_dir(&valid_v1_file, dir)
        .expect("valid v1 backup import must succeed");
    assert_eq!(
        app.library.schema_version,
        crate::model::CURRENT_SCHEMA_VERSION
    );
    assert_eq!(app.library.notebooks.len(), 1);
    assert_eq!(app.library.notebooks[0].id, "nb-imported-v1");
    assert!(app.open_notebook_ids.is_empty());
    assert!(app.active_notebook_id.is_none());
    assert!(
        dir.join("notebooks")
            .join("nb-imported-v1")
            .join("notebook.json")
            .exists(),
        "imported notebook must be persisted to disk"
    );
}

#[test]
fn test_permanent_delete_and_empty_trash() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();

    let mut app = RustNotesApp::load_from_dir(dir);
    let mut nb_trash = Notebook::new("Trashed NB", PageTemplate::Blank, Color32::WHITE);
    nb_trash.trashed = true;
    let trash_id = nb_trash.id.clone();
    save_notebook_to_dir(dir, &nb_trash).unwrap();

    let nb_keep = Notebook::new("Active NB", PageTemplate::Blank, Color32::WHITE);
    let keep_id = nb_keep.id.clone();
    save_notebook_to_dir(dir, &nb_keep).unwrap();

    app.library.notebooks.push(nb_trash);
    app.library.notebooks.push(nb_keep);
    app.sync_library_index_to_dir(dir);

    // Notebook yang tidak di-trash tidak boleh dihapus permanen
    assert!(
        app.permanently_delete_notebook_from_dir(&keep_id, dir)
            .is_err()
    );
    assert!(dir.join("notebooks").join(&keep_id).exists());

    // Kosongkan sampah harus menghapus nb_trash di memori & disk, mempertahankan nb_keep
    let count = app.empty_trash_from_dir(dir).expect("empty trash");
    assert_eq!(count, 1);
    assert!(!dir.join("notebooks").join(&trash_id).exists());
    assert!(dir.join("notebooks").join(&keep_id).exists());
    assert_eq!(app.library.notebooks.len(), 1);
    assert_eq!(app.library.notebooks[0].id, keep_id);
}
