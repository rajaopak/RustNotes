use crate::model::{CURRENT_NOTEBOOK_SCHEMA_VERSION, Notebook, Page, PageBackground, PageTemplate};
use crate::storage::*;
use std::fs;

#[test]
fn test_asset_path_traversal_protection() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    // 1. sanitize_path_component harus memblokir traversal
    assert!(
        crate::storage::notebook_store::sanitize_path_component("../../../etc/passwd").is_err()
    );
    assert!(
        crate::storage::notebook_store::sanitize_path_component("..\\..\\windows\\system32")
            .is_err()
    );
    assert!(crate::storage::notebook_store::sanitize_path_component("").is_err());
    assert!(crate::storage::notebook_store::sanitize_path_component("   ").is_err());
    assert!(crate::storage::notebook_store::sanitize_path_component("folder/file.png").is_err());
    assert!(crate::storage::notebook_store::sanitize_path_component("folder\\file.png").is_err());

    // Valid components pass
    assert!(
        crate::storage::notebook_store::sanitize_path_component("valid-asset-id_123.png").is_ok()
    );
    assert!(
        crate::storage::notebook_store::sanitize_path_component(
            "550e8400-e29b-41d4-a716-446655440000"
        )
        .is_ok()
    );

    // 2. load_asset_from_notebook menolak path traversal
    let res =
        crate::storage::notebook_store::load_asset_from_notebook(dir, "nb_1", "../secret.txt");
    assert!(res.is_err());

    let res_nb =
        crate::storage::notebook_store::load_asset_from_notebook(dir, "../nb_1", "asset.png");
    assert!(res_nb.is_err());

    // 3. save_asset_to_notebook menolak traversal di notebook_id dan extension
    let res_save =
        crate::storage::notebook_store::save_asset_to_notebook(dir, "../nb_1", b"data", "png");
    assert!(res_save.is_err());

    // Extension berbahaya dinetralisir ke alfanumerik aman atau "bin"
    let ok_save = crate::storage::notebook_store::save_asset_to_notebook(
        dir,
        "nb_1",
        b"data",
        "../../../evil",
    );
    assert!(ok_save.is_ok());
    let saved_name = ok_save.unwrap();
    assert!(!saved_name.contains('/') && !saved_name.contains('\\') && !saved_name.contains(".."));

    // 4. validate_notebook_assets mendeteksi asset_id berbahaya sebagai missing
    let mut nb = Notebook::new("Test", PageTemplate::Blank, eframe::egui::Color32::WHITE);
    nb.id = "nb_1".to_string();
    let mut page = Page::with_size(PageTemplate::Blank, 200.0, 300.0);
    page.background = Some(PageBackground::Image {
        asset_id: "../../evil.png".to_string(),
    });
    nb.pages.push(page);
    let missing = crate::storage::notebook_store::validate_notebook_assets(dir, &nb);
    assert_eq!(missing, vec!["../../evil.png".to_string()]);
}

#[test]
fn test_transactional_archive_import_staging_leaves_no_zombies() {
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    // Buat berkas zip yang memiliki notebook.json valid, namun berisi asset dengan nama berbahaya (path traversal)
    let bad_zip = dir.join("bad_archive.rnote");
    {
        let file = std::fs::File::create(&bad_zip).expect("create zip");
        let mut zip = zip::ZipWriter::new(file);
        let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);

        let mut nb = Notebook::new(
            "Corrupt Import Test",
            PageTemplate::Blank,
            eframe::egui::Color32::WHITE,
        );
        nb.id = "target-nb-id-123".to_string();
        let nb_json = serde_json::to_string(&nb).unwrap();
        zip.start_file("notebook.json", opts).unwrap();
        zip.write_all(nb_json.as_bytes()).unwrap();

        // Tambahkan asset berbahaya yang mencoba path traversal
        zip.start_file("assets/.._.._evil.png", opts).unwrap();
        zip.write_all(b"malicious payload").unwrap();

        zip.finish().unwrap();
    }

    // Eksekusi impor dari arsip berbahaya
    let res = crate::storage::archive::import_notebook_from_zip(dir, &bad_zip);
    assert!(
        res.is_err(),
        "Impor arsip dengan nama aset tidak sah harus ditolak"
    );

    // Verifikasi bahwa direktori target notebook TIDAK pernah dibuat atau ditinggalkan di disk
    let nb_target_dir = dir.join("notebooks").join("target-nb-id-123");
    assert!(
        !nb_target_dir.exists(),
        "Transactional staging harus menjamin tidak ada direktori parsial/zombie yang tertinggal di disk jika impor gagal"
    );
}

#[test]
fn test_archive_import_rejects_future_schema_version_and_migrates_legacy() {
    use std::io::Write;
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();

    // 1. Arsip dengan schema_version masa depan harus ditolak
    let future_zip = dir.join("future.rnote");
    {
        let file = fs::File::create(&future_zip).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default();
        zip.start_file("notebook.json", opts).unwrap();
        let future_nb = serde_json::json!({
            "schema_version": CURRENT_NOTEBOOK_SCHEMA_VERSION + 5,
            "id": "nb-future-1",
            "title": "Future Notebook",
            "cover_color": { "r": 10, "g": 20, "b": 30, "a": 255 },
            "pages": [],
            "created_at": 1700000000,
            "updated_at": 1700000000
        });
        zip.write_all(future_nb.to_string().as_bytes()).unwrap();
        zip.finish().unwrap();
    }

    let err = import_notebook_from_zip(dir, &future_zip).unwrap_err();
    assert!(
        err.contains("lebih baru") || err.contains("schema"),
        "Unexpected error message: {err}"
    );
    assert!(
        !dir.join("notebooks").join("nb-future-1").exists(),
        "Failed import must not create notebook directory"
    );

    // 2. Arsip legacy (v1 tanpa field schema_version) harus tetap berhasil diimpor & dimigrasi
    let legacy_zip = dir.join("legacy_v1.rnote");
    {
        let file = fs::File::create(&legacy_zip).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default();
        zip.start_file("notebook.json", opts).unwrap();
        let legacy_nb = serde_json::json!({
            "id": "nb-legacy-zip-1",
            "title": "Legacy v1 Archive",
            "cover_color": { "r": 50, "g": 80, "b": 120, "a": 255 },
            "pages": [
                {
                    "id": "p1",
                    "width": 595.0,
                    "height": 842.0,
                    "template": "Blank",
                    "paper_color": { "r": 255, "g": 255, "b": 255, "a": 255 },
                    "bookmarked": false,
                    "objects": []
                }
            ],
            "created_at": 1700000000,
            "updated_at": 1700000000
        });
        zip.write_all(legacy_nb.to_string().as_bytes()).unwrap();
        zip.finish().unwrap();
    }

    let imported = import_notebook_from_zip(dir, &legacy_zip).expect("import legacy v1 archive");
    assert_eq!(imported.id, "nb-legacy-zip-1");
    let reloaded =
        load_notebook_from_dir(dir, "nb-legacy-zip-1").expect("reload migrated notebook");
    assert_eq!(reloaded.schema_version, CURRENT_NOTEBOOK_SCHEMA_VERSION);
}
