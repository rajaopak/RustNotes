use super::io::{atomic_write_bytes, atomic_write_json_with_hook, rotate_notebook_backups};
use crate::model::{CURRENT_NOTEBOOK_SCHEMA_VERSION, ColorData, Notebook, OutlineItem, Page};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

pub const COVER_THUMB_FILENAME: &str = "cover_thumb.png";
pub const COVER_THUMB_MAX_SIDE: u32 = 220;

/// Mengembalikan path berkas cache thumbnail sampul halaman 1 (`cover_thumb.png`) setelah validasi ID.
pub fn cover_thumbnail_path(dir: &Path, notebook_id: &str) -> Result<PathBuf, String> {
    let safe_id = sanitize_path_component(notebook_id)?;
    Ok(dir
        .join("notebooks")
        .join(safe_id)
        .join(COVER_THUMB_FILENAME))
}

/// Merender halaman pertama notebook ke PNG 320px (`cover_thumb.png`) dan menyimpannya secara atomik.
pub fn save_cover_thumbnail_to_dir(dir: &Path, notebook: &Notebook) -> Result<(), String> {
    let path = cover_thumbnail_path(dir, &notebook.id)?;
    let Some(first_page) = notebook.pages.first() else {
        if path.exists() {
            let _ = fs::remove_file(&path);
        }
        return Ok(());
    };

    let thumb = crate::storage::export_png::render_page_thumbnail_rgba(
        dir,
        &notebook.id,
        first_page,
        COVER_THUMB_MAX_SIDE,
    )?;
    let mut png_bytes = Vec::new();
    image::DynamicImage::ImageRgba8(thumb)
        .write_to(
            &mut std::io::Cursor::new(&mut png_bytes),
            image::ImageFormat::Png,
        )
        .map_err(|e| format!("Failed to encode cover thumbnail PNG: {e}"))?;

    atomic_write_bytes(&path, &png_bytes)
}

/// Membaca byte mentah cache thumbnail sampul halaman 1 jika sudah tersedia di disk.
pub fn load_cover_thumbnail_bytes(dir: &Path, notebook_id: &str) -> Option<Vec<u8>> {
    let path = cover_thumbnail_path(dir, notebook_id).ok()?;
    fs::read(path).ok()
}

#[derive(Serialize)]
struct NotebookSaveRef<'a> {
    schema_version: u32,
    id: &'a str,
    title: &'a str,
    cover_color: &'a ColorData,
    pages: &'a [Page],
    folder_id: &'a Option<String>,
    outline: &'a [OutlineItem],
    trashed: bool,
    favorite: bool,
    created_at: i64,
    updated_at: i64,
}

/// Menyimpan data `notebook.json` secara atomik beserta rotasi backup tanpa me-render ulang
/// `cover_thumb.png` (digunakan oleh autosave berkala agar hemat CPU & RAM).
pub fn save_notebook_json_only_to_dir(dir: &Path, notebook: &Notebook) -> Result<(), String> {
    if notebook.schema_version > CURRENT_NOTEBOOK_SCHEMA_VERSION {
        return Err(format!(
            "Cannot save notebook '{}': schema version {} is newer than supported {}.",
            notebook.id, notebook.schema_version, CURRENT_NOTEBOOK_SCHEMA_VERSION
        ));
    }

    let nb_ref = NotebookSaveRef {
        schema_version: CURRENT_NOTEBOOK_SCHEMA_VERSION,
        id: &notebook.id,
        title: &notebook.title,
        cover_color: &notebook.cover_color,
        pages: &notebook.pages,
        folder_id: &notebook.folder_id,
        outline: &notebook.outline,
        trashed: notebook.trashed,
        favorite: notebook.favorite,
        created_at: notebook.created_at,
        updated_at: notebook.updated_at,
    };

    let nb_dir = dir.join("notebooks").join(&notebook.id);
    fs::create_dir_all(&nb_dir).map_err(|e| {
        format!(
            "Failed to create notebook directory {}: {e}",
            nb_dir.display()
        )
    })?;
    fs::create_dir_all(nb_dir.join("assets"))
        .map_err(|e| format!("Failed to create notebook assets directory: {e}"))?;

    let target_path = nb_dir.join("notebook.json");

    // Rotasi backup 3 generasi hanya dijalankan setelah serialisasi streaming & penulisan
    // berkas temporer berhasil, sehingga kegagalan save tidak menggeser histori backup valid.
    // `rotate_notebook_backups` juga menulis `notebook.previous.json`.
    let rotate_hook = || {
        rotate_notebook_backups(&nb_dir, 3);
    };

    atomic_write_json_with_hook(&target_path, &nb_ref, None, Some(&rotate_hook))
}

pub fn save_notebook_to_dir(dir: &Path, notebook: &Notebook) -> Result<(), String> {
    save_notebook_json_only_to_dir(dir, notebook)?;
    // Cache thumbnail sampul bersifat best-effort agar kegagalan render preview tidak menggagalkan penyimpanan utama.
    let _ = save_cover_thumbnail_to_dir(dir, notebook);
    Ok(())
}

pub fn load_notebook_from_dir(dir: &Path, notebook_id: &str) -> Result<Notebook, String> {
    let nb_dir = dir.join("notebooks").join(notebook_id);
    let target_path = nb_dir.join("notebook.json");

    if !nb_dir.exists() {
        return Err(format!("Notebook {} not found", notebook_id));
    }

    enum ReadOutcome {
        Success(Notebook),
        NewerVersion(u32),
        IoError(String),
        Corrupt(String),
    }

    let try_read = |p: &Path| -> ReadOutcome {
        if !p.exists() {
            return ReadOutcome::IoError("File does not exist".to_string());
        }
        match std::fs::File::open(p) {
            Ok(file) => {
                let reader = std::io::BufReader::new(file);
                match serde_json::from_reader::<_, Notebook>(reader) {
                    Ok(nb) => {
                        if nb.schema_version > CURRENT_NOTEBOOK_SCHEMA_VERSION {
                            ReadOutcome::NewerVersion(nb.schema_version)
                        } else {
                            ReadOutcome::Success(nb)
                        }
                    }
                    Err(e) if e.is_io() => ReadOutcome::IoError(format!("I/O read error: {e}")),
                    Err(e) => ReadOutcome::Corrupt(format!("JSON error: {e}")),
                }
            }
            Err(e) => ReadOutcome::IoError(format!("I/O read error: {e}")),
        }
    };

    // 1. Coba baca notebook.json utama
    match try_read(&target_path) {
        ReadOutcome::Success(nb) => return Ok(nb),
        ReadOutcome::NewerVersion(ver) => {
            return Err(format!(
                "Notebook '{notebook_id}' dibuat dengan versi RustNotes yang lebih baru (schema v{ver}). Harap perbarui aplikasi Anda."
            ));
        }
        ReadOutcome::IoError(e) => {
            // Transient error (misal file lock) — jangan langsung anggap korup!
            // Coba backup generasi jika ada
            for backup_name in &[
                "notebook.bak.1.json",
                "notebook.previous.json",
                "notebook.bak.2.json",
                "notebook.bak.3.json",
            ] {
                let backup_path = nb_dir.join(backup_name);
                if let ReadOutcome::Success(nb) = try_read(&backup_path) {
                    return Ok(nb);
                }
            }
            return Err(format!("Gagal membaca notebook '{notebook_id}': {e}"));
        }
        ReadOutcome::Corrupt(err_msg) => {
            eprintln!(
                "[Storage] Berkas utama notebook '{notebook_id}' korup: {err_msg}. Mencoba pemulihan backup..."
            );
            // 2. Coba pulihkan dari backup rolling generasi
            for backup_name in &[
                "notebook.bak.1.json",
                "notebook.previous.json",
                "notebook.bak.2.json",
                "notebook.bak.3.json",
            ] {
                let backup_path = nb_dir.join(backup_name);
                if let ReadOutcome::Success(nb) = try_read(&backup_path) {
                    eprintln!(
                        "[Storage] Berhasil memulihkan notebook '{notebook_id}' dari {backup_name}"
                    );
                    let _ = save_notebook_to_dir(dir, &nb);
                    return Ok(nb);
                }
            }

            // 3. Hanya karantina jika berkas utama benar-benar terbaca tapi rusak secara sintaksis dan seluruh backup gagal
            if target_path.exists() {
                let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S").to_string();
                let corrupt_path = nb_dir.join(format!("notebook.corrupt.{timestamp}.json"));
                let _ = fs::rename(&target_path, &corrupt_path);
                return Err(format!(
                    "Notebook corrupted; quarantined to {}",
                    corrupt_path.display()
                ));
            }
        }
    }

    Err(format!("Notebook {} not found", notebook_id))
}

/// Memvalidasi bahwa sebuah komponen path (misal notebook_id atau asset_id) aman dari ancaman path traversal.
pub fn sanitize_path_component(component: &str) -> Result<&str, String> {
    let trimmed = component.trim();
    if trimmed.is_empty() {
        return Err("Komponen path tidak boleh kosong".to_string());
    }
    if trimmed.contains('/') || trimmed.contains('\\') || trimmed.contains("..") {
        return Err(format!(
            "Komponen path tidak aman (mengandung traversal atau pemisah folder): '{trimmed}'"
        ));
    }
    if let Some(file_name) = Path::new(trimmed).file_name()
        && file_name.to_str() == Some(trimmed)
    {
        return Ok(trimmed);
    }
    Err(format!("Komponen path tidak valid: '{trimmed}'"))
}

pub fn save_asset_to_notebook(
    dir: &Path,
    notebook_id: &str,
    data: &[u8],
    extension: &str,
) -> Result<String, String> {
    let safe_nb_id = sanitize_path_component(notebook_id)?;
    let mut hasher = Sha256::new();
    hasher.update(data);
    let hash_hex = format!("{:x}", hasher.finalize());
    let ext_raw = extension.trim_start_matches('.').to_lowercase();
    let ext = if ext_raw.chars().all(|c| c.is_ascii_alphanumeric()) && !ext_raw.is_empty() {
        ext_raw
    } else {
        "bin".to_string()
    };
    let asset_filename = format!("{hash_hex}.{ext}");

    let assets_dir = dir.join("notebooks").join(safe_nb_id).join("assets");
    let _ = fs::create_dir_all(&assets_dir);
    let target_path = assets_dir.join(&asset_filename);
    if !target_path.exists() {
        fs::write(&target_path, data)
            .map_err(|e| format!("Failed to save asset {asset_filename}: {e}"))?;
    }
    Ok(asset_filename)
}

pub fn load_asset_from_notebook(
    dir: &Path,
    notebook_id: &str,
    asset_id: &str,
) -> Result<Vec<u8>, String> {
    let safe_nb_id = sanitize_path_component(notebook_id)?;
    let safe_asset_id = sanitize_path_component(asset_id)?;
    let asset_path = dir
        .join("notebooks")
        .join(safe_nb_id)
        .join("assets")
        .join(safe_asset_id);
    fs::read(&asset_path).map_err(|e| format!("Failed to read asset {safe_asset_id}: {e}"))
}

/// Menyalin seluruh aset gambar/PDF dari direktori notebook sumber ke direktori notebook target.
pub fn copy_notebook_assets(
    dir: &Path,
    source_notebook_id: &str,
    target_notebook_id: &str,
) -> Result<(), String> {
    let safe_src = sanitize_path_component(source_notebook_id)?;
    let safe_dst = sanitize_path_component(target_notebook_id)?;

    let src_assets = dir.join("notebooks").join(safe_src).join("assets");
    let dst_assets = dir.join("notebooks").join(safe_dst).join("assets");

    if !src_assets.exists() {
        let _ = fs::create_dir_all(&dst_assets);
        return Ok(());
    }

    fs::create_dir_all(&dst_assets)
        .map_err(|e| format!("Gagal membuat direktori aset tujuan: {e}"))?;

    let entries = fs::read_dir(&src_assets)
        .map_err(|e| format!("Gagal membaca direktori aset sumber: {e}"))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("Gagal membaca item aset: {e}"))?;
        let file_type = entry
            .file_type()
            .map_err(|e| format!("Gagal membaca tipe berkas aset: {e}"))?;
        if file_type.is_file() {
            let file_name = entry.file_name();
            let name_str = file_name.to_string_lossy();
            if sanitize_path_component(&name_str).is_err() {
                continue;
            }
            let src_path = entry.path();
            let dst_path = dst_assets.join(&file_name);
            fs::copy(&src_path, &dst_path)
                .map_err(|e| format!("Gagal menyalin aset {}: {e}", file_name.to_string_lossy()))?;
        }
    }

    Ok(())
}

/// Menduplikasi buku catatan di tingkat disk:
/// 1. Menyimpan data notebook klon ke `notebooks/<new_id>/notebook.json`.
/// 2. Menyalin seluruh aset fisik dari buku sumber ke `notebooks/<new_id>/assets/`.
/// 3. Rollback otomatis (menghapus folder klon) jika terjadi kegagalan.
pub fn duplicate_notebook_storage(
    dir: &Path,
    source_notebook_id: &str,
    target_notebook: &Notebook,
) -> Result<(), String> {
    let target_nb_dir = dir.join("notebooks").join(&target_notebook.id);

    // 1. Simpan notebook.json target
    if let Err(e) = save_notebook_to_dir(dir, target_notebook) {
        if target_nb_dir.exists() {
            let _ = fs::remove_dir_all(&target_nb_dir);
        }
        return Err(format!("Gagal menyimpan berkas buku catatan duplikat: {e}"));
    }

    // 2. Salin seluruh aset
    if let Err(e) = copy_notebook_assets(dir, source_notebook_id, &target_notebook.id) {
        if target_nb_dir.exists() {
            let _ = fs::remove_dir_all(&target_nb_dir);
        }
        return Err(format!("Gagal menyalin aset buku catatan duplikat: {e}"));
    }

    // Perbarui thumbnail sampul setelah aset latar belakang halaman 1 ikut tersalin.
    let _ = save_cover_thumbnail_to_dir(dir, target_notebook);

    Ok(())
}

/// Memvalidasi seluruh referensi aset di dalam notebook apakah berkas fisiknya ada di disk.
/// Mengembalikan daftar `asset_id` yang hilang (jika ada).
pub fn validate_notebook_assets(dir: &Path, notebook: &Notebook) -> Vec<String> {
    if sanitize_path_component(&notebook.id).is_err() {
        return vec!["invalid_notebook_id".to_string()];
    }
    let assets_dir = dir.join("notebooks").join(&notebook.id).join("assets");
    let mut missing = Vec::new();
    let mut checked = std::collections::HashSet::new();

    for page in &notebook.pages {
        // Cek background
        match page.effective_background().as_ref() {
            crate::model::PageBackground::Image { asset_id }
            | crate::model::PageBackground::Pdf { asset_id, .. }
                if checked.insert(asset_id.clone()) =>
            {
                if sanitize_path_component(asset_id).is_err() {
                    missing.push(asset_id.clone());
                } else {
                    let asset_path = assets_dir.join(asset_id);
                    if !asset_path.exists() {
                        missing.push(asset_id.clone());
                    }
                }
            }
            _ => {}
        }

        // Cek objek
        for obj in &page.objects {
            if let crate::model::DrawObject::Image { asset_id, .. } = obj
                && checked.insert(asset_id.clone())
            {
                if sanitize_path_component(asset_id).is_err() {
                    missing.push(asset_id.clone());
                } else {
                    let asset_path = assets_dir.join(asset_id);
                    if !asset_path.exists() {
                        missing.push(asset_id.clone());
                    }
                }
            }
        }
    }

    missing
}
