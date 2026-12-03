use crate::model::{
    CURRENT_NOTEBOOK_SCHEMA_VERSION, CURRENT_SCHEMA_VERSION, ColorData, CustomTemplate, DrawObject,
    Library, LibraryIndex, Notebook, NotebookMeta, PageBackground, PageTemplate, ThemeMode,
};
use crate::storage::*;
use eframe::egui::Color32;
use std::fs;

#[test]
fn test_migrate_v1_to_v2() {
    let raw = serde_json::json!({
        "version": 1,
        "notebooks": [],
        "folders": []
    });

    let lib = migrate(raw).expect("migrate v1");
    assert_eq!(lib.schema_version, CURRENT_SCHEMA_VERSION);
}

#[test]
fn test_migrate_v1_and_v2_with_legacy_shapes_to_v3() {
    let legacy_json = serde_json::json!({
        "schema_version": 2,
        "notebooks": [
            {
                "id": "nb-legacy-1",
                "title": "Legacy Notebook",
                "cover_color": { "r": 25, "g": 40, "b": 70, "a": 255 },
                "created_at": 1700000000,
                "updated_at": 1700000000,
                "pages": [
                    {
                        "id": "page-1",
                        "width": 800.0,
                        "height": 1100.0,
                        "template": "Blank",
                        "paper_color": { "r": 255, "g": 255, "b": 255, "a": 255 },
                        "bookmarked": false,
                        "objects": [
                            {
                                "type": "Shape",
                                "id": "legacy-shape-1",
                                "shape_type": "Rectangle",
                                "x": 50.0,
                                "y": 60.0,
                                "width": 120.0,
                                "height": 90.0,
                                "color": { "r": 0, "g": 0, "b": 0, "a": 255 },
                                "stroke_width": 2.0,
                                "fill": null
                            }
                        ]
                    }
                ]
            }
        ],
        "folders": []
    });

    let lib = migrate(legacy_json).expect("migrate legacy shape to v3");
    assert_eq!(lib.schema_version, 3);
    assert_eq!(lib.notebooks.len(), 1);
    let page = &lib.notebooks[0].pages[0];
    assert_eq!(page.objects.len(), 1);

    match &page.objects[0] {
        DrawObject::Shape {
            id,
            rotation,
            corner_radius,
            label,
            locked,
            curve_points,
            ..
        } => {
            assert_eq!(id, "legacy-shape-1");
            assert_eq!(*rotation, 0.0);
            assert_eq!(*corner_radius, 0.0);
            assert!(label.is_none());
            assert!(!(*locked));
            assert!(curve_points.is_empty());
        }
        _ => panic!("Expected DrawObject::Shape"),
    }
}

#[test]
fn test_migrate_rejects_future_version() {
    let future_ver = CURRENT_SCHEMA_VERSION + 99;
    let raw = serde_json::json!({
        "schema_version": future_ver,
        "notebooks": [],
        "folders": []
    });

    let res = migrate(raw);
    assert!(res.is_err());
}

#[test]
fn test_storage_normal_save_and_load() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let mut lib = Library::default();
    lib.notebooks.push(Notebook::new(
        "Temp Note",
        PageTemplate::Grid,
        Color32::from_rgb(10, 20, 30),
    ));

    save_library_to_dir(dir, &lib).expect("save");
    let load_res = load_library_from_dir(dir);

    assert_eq!(load_res.status, LoadStatus::LoadedDirect);
    assert_eq!(load_res.library.notebooks.len(), 1);
    assert_eq!(load_res.library.notebooks[0].title, "Temp Note");
}

#[test]
fn test_storage_recovery_from_previous_when_current_corrupt() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let mut lib1 = Library::default();
    lib1.notebooks.push(Notebook::new(
        "Version 1 Note",
        PageTemplate::Ruled,
        Color32::from_rgb(10, 20, 30),
    ));
    save_library_to_dir(dir, &lib1).expect("save first");

    let mut lib2 = lib1.clone();
    lib2.notebooks.push(Notebook::new(
        "Version 2 Note",
        PageTemplate::Blank,
        Color32::from_rgb(40, 50, 60),
    ));
    save_library_to_dir(dir, &lib2).expect("save second");

    fs::write(dir.join("library.json"), "{ NOT A VALID JSON :::").expect("write corrupt");

    let load_res = load_library_from_dir(dir);
    assert_eq!(load_res.status, LoadStatus::RecoveredFromPrevious);
    assert_eq!(load_res.library.notebooks.len(), 1);
    assert_eq!(load_res.library.notebooks[0].title, "Version 1 Note");
}

#[test]
fn test_storage_quarantine_when_both_corrupt() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    fs::write(dir.join("library.json"), "CORRUPT JSON 1").expect("write corrupt");
    fs::write(dir.join("library.previous.json"), "CORRUPT JSON 2").expect("write corrupt");

    let load_res = load_library_from_dir(dir);
    match load_res.status {
        LoadStatus::CorruptedQuarantined { path } => {
            assert!(path.exists());
            assert!(path.to_string_lossy().contains("library.corrupt."));
        }
        other => panic!("Expected CorruptedQuarantined, got {:?}", other),
    }

    assert_eq!(load_res.library.notebooks.len(), 0);
}

#[test]
fn test_storage_future_version_readonly_and_no_overwrite() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let future_json = serde_json::json!({
        "schema_version": 999,
        "notebooks": [],
        "folders": []
    });
    fs::write(dir.join("library.json"), future_json.to_string()).expect("write future json");

    let load_res = load_library_from_dir(dir);
    match load_res.status {
        LoadStatus::NewerVersionReadOnly { version } => {
            assert_eq!(version, 999);
        }
        other => panic!("Expected NewerVersionReadOnly, got {:?}", other),
    }

    let save_res = save_library_to_dir(dir, &load_res.library);
    assert!(save_res.is_err());
}

#[test]
fn test_notebook_atomic_save_and_load() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let nb = Notebook::new("Fase 6 Test Book", PageTemplate::Grid, Color32::RED);
    let nb_id = nb.id.clone();

    save_notebook_to_dir(dir, &nb).expect("save notebook");
    assert!(
        dir.join("notebooks")
            .join(&nb_id)
            .join("notebook.json")
            .exists()
    );

    let loaded = load_notebook_from_dir(dir, &nb_id).expect("load notebook");
    assert_eq!(loaded.id, nb_id);
    assert_eq!(loaded.title, "Fase 6 Test Book");
    assert_eq!(loaded.schema_version, CURRENT_NOTEBOOK_SCHEMA_VERSION);
}

#[test]
fn test_notebook_recovery_and_quarantine() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let mut nb1 = Notebook::new("V1", PageTemplate::Blank, Color32::BLUE);
    let nb_id = nb1.id.clone();
    save_notebook_to_dir(dir, &nb1).expect("save v1");

    nb1.title = "V2".to_string();
    save_notebook_to_dir(dir, &nb1).expect("save v2");

    let nb_file = dir.join("notebooks").join(&nb_id).join("notebook.json");
    fs::write(&nb_file, "{ corrupted JSON...").expect("corrupt current");

    // Should recover from backup
    let rec = load_notebook_from_dir(dir, &nb_id).expect("recover");
    assert_eq!(rec.title, "V1");

    // Now corrupt all backup generations to verify quarantine trigger
    let prev_file = dir
        .join("notebooks")
        .join(&nb_id)
        .join("notebook.previous.json");
    let bak1_file = dir
        .join("notebooks")
        .join(&nb_id)
        .join("notebook.bak.1.json");
    let bak2_file = dir
        .join("notebooks")
        .join(&nb_id)
        .join("notebook.bak.2.json");
    let bak3_file = dir
        .join("notebooks")
        .join(&nb_id)
        .join("notebook.bak.3.json");
    fs::write(&nb_file, "{ bad1").expect("corrupt 1");
    let _ = fs::write(&prev_file, "{ bad2");
    let _ = fs::write(&bak1_file, "{ bad3");
    let _ = fs::write(&bak2_file, "{ bad4");
    let _ = fs::write(&bak3_file, "{ bad5");

    let err = load_notebook_from_dir(dir, &nb_id);
    assert!(err.is_err());
    assert!(err.unwrap_err().contains("quarantined"));
}

#[test]
fn test_notebook_rolling_backup_generations() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let mut nb = Notebook::new("Gen1", PageTemplate::Blank, Color32::WHITE);
    let nb_id = nb.id.clone();
    save_notebook_to_dir(dir, &nb).expect("save gen1");

    nb.title = "Gen2".to_string();
    save_notebook_to_dir(dir, &nb).expect("save gen2");

    nb.title = "Gen3".to_string();
    save_notebook_to_dir(dir, &nb).expect("save gen3");

    let nb_dir = dir.join("notebooks").join(&nb_id);
    assert!(nb_dir.join("notebook.json").exists());
    assert!(nb_dir.join("notebook.bak.1.json").exists());
    assert!(nb_dir.join("notebook.bak.2.json").exists());
}

#[test]
fn test_load_notebook_future_schema_version_no_quarantine() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let mut nb = Notebook::new("Future Note", PageTemplate::Blank, Color32::WHITE);
    nb.schema_version = CURRENT_NOTEBOOK_SCHEMA_VERSION + 10;
    let nb_id = nb.id.clone();

    let nb_dir = dir.join("notebooks").join(&nb_id);
    fs::create_dir_all(&nb_dir).expect("mkdir");
    fs::write(
        nb_dir.join("notebook.json"),
        serde_json::to_string(&nb).unwrap(),
    )
    .expect("write future nb");

    let res = load_notebook_from_dir(dir, &nb_id);
    assert!(res.is_err());
    assert!(res.unwrap_err().contains("lebih baru"));
    // Berkas tidak boleh dikarantina!
    assert!(nb_dir.join("notebook.json").exists());
}

#[test]
fn test_library_index_migration_from_legacy() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let mut legacy_lib = Library::default();
    legacy_lib.notebooks.push(Notebook::new(
        "Old Book 1",
        PageTemplate::Ruled,
        Color32::GREEN,
    ));
    legacy_lib.notebooks.push(Notebook::new(
        "Old Book 2",
        PageTemplate::Grid,
        Color32::KHAKI,
    ));
    let nb1_id = legacy_lib.notebooks[0].id.clone();
    let nb2_id = legacy_lib.notebooks[1].id.clone();

    save_library_to_dir(dir, &legacy_lib).expect("save legacy");
    assert!(dir.join("library.json").exists());
    assert!(!dir.join("library_index.json").exists());

    let index_res = load_library_index_from_dir(dir);
    assert_eq!(index_res.status, LoadIndexStatus::MigratedFromLegacy);
    assert_eq!(index_res.index.notebooks.len(), 2);
    assert!(dir.join("library_index.json").exists());
    assert!(!dir.join("library.json").exists());
    assert!(dir.join("backup").exists());

    let nb1 = load_notebook_from_dir(dir, &nb1_id).expect("load nb1");
    assert_eq!(nb1.title, "Old Book 1");
    let nb2 = load_notebook_from_dir(dir, &nb2_id).expect("load nb2");
    assert_eq!(nb2.title, "Old Book 2");
}

#[test]
fn test_notebook_zip_export_and_import() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let nb = Notebook::new("Zip Export Test", PageTemplate::Cornell, Color32::BLUE);
    let nb_id = nb.id.clone();
    save_notebook_to_dir(dir, &nb).expect("save");

    let mut index = LibraryIndex::default();
    index.notebooks.push(NotebookMeta::from_notebook(&nb));
    save_library_index_to_dir(dir, &index).expect("save index");

    let zip_path = dir.join("exported_notebook.zip");
    export_notebook_to_zip(dir, &nb_id, &zip_path).expect("export zip");
    assert!(zip_path.exists());

    let tmp_dest = tempfile::tempdir().expect("tempdir dest");
    let dest_dir = tmp_dest.path();

    let imported = import_notebook_from_zip(dest_dir, &zip_path).expect("import zip");
    assert_eq!(imported.id, nb_id);
    assert_eq!(imported.title, "Zip Export Test");

    let dest_index = load_library_index_from_dir(dest_dir);
    assert_eq!(dest_index.index.notebooks.len(), 1);
    assert_eq!(dest_index.index.notebooks[0].title, "Zip Export Test");
}

#[test]
fn test_import_notebook_from_zip_collision_resolution() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let nb = Notebook::new("Collision Book", PageTemplate::Blank, Color32::BLACK);
    let orig_id = nb.id.clone();
    save_notebook_to_dir(dir, &nb).expect("save initial");

    let zip_path = dir.join("export_collision.zip");
    export_notebook_to_zip(dir, &orig_id, &zip_path).expect("export");

    // Import ke direktori yang SAMA di mana ID sudah ada (Opsi 1A)
    let imported = import_notebook_from_zip(dir, &zip_path).expect("import with collision");
    // ID baru harus dibuat agar tidak menimpa
    assert_ne!(imported.id, orig_id);
    assert_eq!(imported.title, "Collision Book (Imported)");
    // Kedua buku harus ada di disk
    assert!(dir.join("notebooks").join(&orig_id).exists());
    assert!(dir.join("notebooks").join(&imported.id).exists());
}

#[test]
fn test_asset_saving_and_loading() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();
    let nb_id = "test-nb-assets";

    let sample_data = b"FAKE_IMAGE_DATA_123456";
    let asset_id = save_asset_to_notebook(dir, nb_id, sample_data, "png").expect("save asset");
    assert!(asset_id.ends_with(".png"));

    let loaded = load_asset_from_notebook(dir, nb_id, &asset_id).expect("load asset");
    assert_eq!(loaded, sample_data);
}

#[test]
fn test_custom_template_storage_roundtrip() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let tmpl = CustomTemplate {
        id: "tpl-abc-123".to_string(),
        name: "Template Sketsa".to_string(),
        template: PageTemplate::Dotted,
        background: None,
        paper_color: ColorData {
            r: 240,
            g: 240,
            b: 240,
            a: 255,
        },
        width: 800.0,
        height: 1100.0,
    };

    save_custom_template(dir, &tmpl).expect("save custom template");
    let loaded = load_custom_templates(dir);
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].id, tmpl.id);
    assert_eq!(loaded[0].name, tmpl.name);

    delete_custom_template(dir, &tmpl.id).expect("delete custom template");
    let after_del = load_custom_templates(dir);
    assert!(after_del.is_empty());
}

#[test]
fn test_export_and_import_rnote() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let nb = Notebook::new(
        "Catatan Resmi",
        PageTemplate::Ruled,
        Color32::from_rgb(40, 72, 114),
    );
    save_notebook_to_dir(dir, &nb).expect("save notebook");

    let rnote_file = dir.join("catatan.rnote");
    export_notebook_to_rnote(dir, &nb.id, &rnote_file).expect("export rnote");
    assert!(rnote_file.exists());

    let tmp_dest = tempfile::tempdir().expect("tempdir dest");
    let dest_dir = tmp_dest.path();

    let imported = import_notebook_from_rnote(dest_dir, &rnote_file).expect("import rnote");
    assert_eq!(imported.id, nb.id);
    assert_eq!(imported.title, nb.title);
    assert_eq!(imported.pages.len(), nb.pages.len());
}

#[test]
fn test_settings_save_and_load() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let initial = load_settings_from_dir(dir);
    assert_eq!(initial.theme_mode, ThemeMode::Dark);

    let mut custom = initial;
    custom.theme_mode = ThemeMode::Light;
    custom.pen_widths = vec![2.0, 4.0, 6.0];
    save_settings_to_dir(dir, &custom).expect("save settings");

    let reloaded = load_settings_from_dir(dir);
    assert_eq!(reloaded.theme_mode, ThemeMode::Light);
    assert_eq!(reloaded.pen_widths, vec![2.0, 4.0, 6.0]);
}

#[test]
fn test_duplicate_notebook_storage_without_assets() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let orig_nb = Notebook::new("Original Note", PageTemplate::Blank, Color32::WHITE);
    save_notebook_to_dir(dir, &orig_nb).expect("save original");

    let mut clone_nb = orig_nb.clone();
    clone_nb.id = uuid::Uuid::new_v4().to_string();
    clone_nb.title = "Original Note copy".to_string();

    duplicate_notebook_storage(dir, &orig_nb.id, &clone_nb).expect("duplicate");

    let loaded_clone = load_notebook_from_dir(dir, &clone_nb.id).expect("load clone");
    assert_eq!(loaded_clone.id, clone_nb.id);
    assert_eq!(loaded_clone.title, "Original Note copy");
}

#[test]
fn test_duplicate_notebook_storage_with_image_assets() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let mut orig_nb = Notebook::new("Notebook with Images", PageTemplate::Blank, Color32::WHITE);
    save_notebook_to_dir(dir, &orig_nb).expect("save orig");

    let fake_image_data = b"\x89PNG\r\n\x1a\nfake_image_content";
    let asset_id =
        save_asset_to_notebook(dir, &orig_nb.id, fake_image_data, "png").expect("save asset");

    orig_nb.pages[0].objects.push(DrawObject::Image {
        id: "img_obj_1".to_string(),
        asset_id: asset_id.clone(),
        x: 50.0,
        y: 50.0,
        width: 200.0,
        height: 150.0,
        rotation: 0.0,
        lock_aspect: true,
    });
    save_notebook_to_dir(dir, &orig_nb).expect("save orig with image");

    assert!(validate_notebook_assets(dir, &orig_nb).is_empty());

    let mut clone_nb = orig_nb.clone();
    clone_nb.id = uuid::Uuid::new_v4().to_string();
    clone_nb.title = "Notebook with Images copy".to_string();

    duplicate_notebook_storage(dir, &orig_nb.id, &clone_nb).expect("duplicate with assets");

    let missing = validate_notebook_assets(dir, &clone_nb);
    assert!(
        missing.is_empty(),
        "Clone should not have missing assets, but found: {missing:?}"
    );

    let loaded_bytes =
        load_asset_from_notebook(dir, &clone_nb.id, &asset_id).expect("load asset from clone");
    assert_eq!(loaded_bytes, fake_image_data);
}

#[test]
fn test_duplicate_notebook_storage_isolation_and_delete_original() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let mut orig_nb = Notebook::new("Temporary Notebook", PageTemplate::Blank, Color32::WHITE);
    save_notebook_to_dir(dir, &orig_nb).expect("save orig");

    let fake_data = b"pdf_content_or_image_12345";
    let asset_id = save_asset_to_notebook(dir, &orig_nb.id, fake_data, "jpg").expect("save asset");

    orig_nb.pages[0].background = Some(PageBackground::Image {
        asset_id: asset_id.clone(),
    });
    save_notebook_to_dir(dir, &orig_nb).expect("save orig");

    let mut clone_nb = orig_nb.clone();
    clone_nb.id = uuid::Uuid::new_v4().to_string();
    clone_nb.title = "Cloned Notebook".to_string();

    duplicate_notebook_storage(dir, &orig_nb.id, &clone_nb).expect("duplicate");

    let orig_dir = dir.join("notebooks").join(&orig_nb.id);
    std::fs::remove_dir_all(&orig_dir).expect("delete orig");
    assert!(!orig_dir.exists());

    let loaded_clone = load_notebook_from_dir(dir, &clone_nb.id).expect("load clone");
    assert_eq!(loaded_clone.title, "Cloned Notebook");

    let clone_asset_bytes = load_asset_from_notebook(dir, &clone_nb.id, &asset_id)
        .expect("load asset from clone after orig deleted");
    assert_eq!(clone_asset_bytes, fake_data);
    assert!(validate_notebook_assets(dir, &clone_nb).is_empty());
}

#[test]
fn test_validate_notebook_assets_detects_missing() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let mut nb = Notebook::new("Missing Asset Note", PageTemplate::Blank, Color32::WHITE);
    nb.pages[0].objects.push(DrawObject::Image {
        id: "missing_img".to_string(),
        asset_id: "non_existent_hash.png".to_string(),
        x: 0.0,
        y: 0.0,
        width: 100.0,
        height: 100.0,
        rotation: 0.0,
        lock_aspect: true,
    });

    let missing = validate_notebook_assets(dir, &nb);
    assert_eq!(missing, vec!["non_existent_hash.png".to_string()]);
}

#[test]
fn test_failed_notebook_save_does_not_rotate_existing_backups() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();

    let mut nb = Notebook::new("Backup Integrity NB", PageTemplate::Blank, Color32::WHITE);
    save_notebook_to_dir(dir, &nb).expect("initial save v1");

    nb.title = "Updated Title v2".to_string();
    save_notebook_to_dir(dir, &nb).expect("second save v2");

    let nb_dir = dir.join("notebooks").join(&nb.id);
    let bak1_path = nb_dir.join("notebook.bak.1.json");
    let bak1_before = fs::read_to_string(&bak1_path).expect("bak.1 exists");
    assert!(bak1_before.contains("Backup Integrity NB"));
    assert!(!nb_dir.join("notebook.bak.2.json").exists());

    // Simulasikan kegagalan save karena schema_version lebih baru
    nb.schema_version = CURRENT_NOTEBOOK_SCHEMA_VERSION + 10;
    nb.title = "Should Not Persist".to_string();
    let res = save_notebook_to_dir(dir, &nb);
    assert!(res.is_err());

    // Pastikan backup tidak bergeser dan file utama tetap v2
    let bak1_after = fs::read_to_string(&bak1_path).expect("bak.1 still exists");
    assert_eq!(bak1_before, bak1_after);
    assert!(!nb_dir.join("notebook.bak.2.json").exists());
    let loaded = load_notebook_from_dir(dir, &nb.id).expect("reload valid v2");
    assert_eq!(loaded.title, "Updated Title v2");
}

#[test]
fn test_atomic_write_failed_replacement_preserves_target_and_cleans_temp() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();

    // 1. Target berupa direktori harus ditolak tanpa memodifikasi isinya
    let target_dir_as_file = dir.join("locked_target.json");
    fs::create_dir_all(&target_dir_as_file).unwrap();
    let sentinel = target_dir_as_file.join("keep.txt");
    fs::write(&sentinel, "precious").unwrap();

    let res = atomic_write_file(&target_dir_as_file, "{\"new\":true}", None);
    assert!(res.is_err(), "atomic write over a directory must fail");
    assert!(
        sentinel.exists(),
        "existing target contents must remain untouched"
    );

    // 2. Target berupa berkas yang tidak bisa ditimpa (mis. read-only / terkunci) harus mempertahankan isi lama
    let locked_file = dir.join("readonly_target.json");
    fs::write(&locked_file, "{\"valid\":1}").unwrap();
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        // Buka handle tanpa FILE_SHARE_DELETE (share_mode = 1 = FILE_SHARE_READ) untuk memblokir rename di Windows
        let _lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&locked_file)
            .unwrap();
        let res_locked = atomic_write_file(&locked_file, "{\"corrupt\":2}", None);
        assert!(res_locked.is_err(), "atomic write to locked file must fail");
    }
    let preserved = fs::read_to_string(&locked_file).unwrap();
    assert_eq!(preserved, "{\"valid\":1}");

    // Pastikan tidak ada file .tmp.* atau .rollback.* yang tertinggal
    let leftovers: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .flatten()
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name.contains(".tmp.") || name.contains(".rollback.")
        })
        .collect();
    assert!(leftovers.is_empty(), "temporary files must be cleaned up");
}
