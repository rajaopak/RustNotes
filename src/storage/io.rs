use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Direktori penyimpanan lokal default untuk data RustNotes.
///
/// Binary aplikasi (debug maupun release) memakai `%LOCALAPPDATA%\RustNotes`.
#[cfg(not(test))]
pub fn app_storage_dir() -> PathBuf {
    user_storage_dir()
}

/// Build unit test (`cargo test`) memakai direktori sementara yang terisolasi
/// per-thread test, sehingga pengujian tidak pernah membaca maupun menulis
/// library milik pengguna (mis. membuat notebook uji di aplikasi release).
#[cfg(test)]
pub fn app_storage_dir() -> PathBuf {
    test_isolation::thread_storage_dir()
}

/// Menentukan apakah direktori executable `exe_dir` berjalan dalam Portable Mode.
/// Portable Mode aktif jika terdapat berkas penanda `portable.txt` / `.portable`
/// atau folder `data/` di samping `rustnotes.exe`, atau env `RUSTNOTES_PORTABLE=1`.
pub fn is_portable_mode_for_exe(exe_dir: &Path) -> bool {
    if let Ok(val) = std::env::var("RUSTNOTES_PORTABLE")
        && (val == "1" || val.eq_ignore_ascii_case("true"))
    {
        return true;
    }
    exe_dir.join("portable.txt").exists()
        || exe_dir.join(".portable").exists()
        || exe_dir.join("data").is_dir()
}

/// Mengembalikan `true` jika aplikasi berjalan dalam Portable Mode.
pub fn is_portable_mode() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(is_portable_mode_for_exe))
        .unwrap_or(false)
}

/// Menentukan lokasi penyimpanan pengguna berdasarkan direktori executable.
/// - Portable Mode: `<exe_dir>/data`
/// - Installed / Standard Mode: `%LOCALAPPDATA%\RustNotes`
pub fn resolve_storage_dir_for_exe(exe_dir: Option<&Path>) -> PathBuf {
    if let Some(dir) = exe_dir
        && is_portable_mode_for_exe(dir)
    {
        return dir.join("data");
    }
    dirs::data_local_dir()
        .map(|p| p.join("RustNotes"))
        .unwrap_or_else(|| PathBuf::from("./rustnotes_data"))
}

/// Lokasi data pengguna yang sebenarnya di sistem operasi.
fn user_storage_dir() -> PathBuf {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));
    resolve_storage_dir_for_exe(exe_dir.as_deref())
}

/// Rotasi berkas backup notebook hingga `max_generations` generasi.
/// Menyimpan `notebook.bak.1.json`, `notebook.bak.2.json`, `notebook.bak.3.json`,
/// dan memperbarui `notebook.previous.json` sebagai alias generasi 1.
pub fn rotate_notebook_backups(nb_dir: &Path, max_generations: usize) {
    let target_path = nb_dir.join("notebook.json");
    if !target_path.exists() {
        return;
    }

    // Rotasi generasi mundur: e.g. 2 -> 3, 1 -> 2
    for generation in (1..max_generations).rev() {
        let src = nb_dir.join(format!("notebook.bak.{generation}.json"));
        let dst = nb_dir.join(format!("notebook.bak.{}.json", generation + 1));
        if src.exists() {
            let _ = fs::rename(&src, &dst);
        }
    }

    // Target saat ini disalin sebagai generasi 1 dan alias previous
    let bak1 = nb_dir.join("notebook.bak.1.json");
    let prev = nb_dir.join("notebook.previous.json");
    let _ = fs::copy(&target_path, &bak1);
    let _ = fs::copy(&target_path, &prev);
}

/// Penulisan berkas secara atomik menggunakan file temporer dan rename.
/// Menjamin berkas target tidak terpotong atau korup jika terjadi crash di tengah proses.
pub fn atomic_write_file(
    target_path: &Path,
    content: &str,
    backup_path: Option<&Path>,
) -> Result<(), String> {
    atomic_write_file_with_hook(target_path, content, backup_path, None)
}

/// Penulisan berkas JSON secara streaming & atomik menggunakan `BufWriter`, menghindari
/// alokasi String besar di heap saat menyimpan dokumen tebal.
pub fn atomic_write_json_with_hook<T: serde::Serialize>(
    target_path: &Path,
    value: &T,
    backup_path: Option<&Path>,
    pre_replace_hook: Option<&dyn Fn()>,
) -> Result<(), String> {
    if target_path.is_dir() {
        return Err(format!(
            "Target path {} is a directory",
            target_path.display()
        ));
    }
    if let Some(parent) = target_path.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            format!(
                "Failed to create parent directory {}: {e}",
                parent.display()
            )
        })?;
    }
    let unique_id = uuid::Uuid::new_v4();
    let temp_path = target_path.with_extension(format!("tmp.{}", unique_id));

    let write_res = (|| -> Result<(), String> {
        let file = fs::File::create(&temp_path).map_err(|e| {
            format!(
                "Failed to create temporary file {}: {e}",
                temp_path.display()
            )
        })?;
        let mut writer = std::io::BufWriter::with_capacity(64 * 1024, file);
        serde_json::to_writer(&mut writer, value)
            .map_err(|e| format!("Failed to serialize JSON to temporary file: {e}"))?;
        writer
            .flush()
            .map_err(|e| format!("Failed to flush temporary file: {e}"))?;
        writer
            .into_inner()
            .map_err(|e| format!("Failed to unwrap buffered writer: {e}"))?
            .sync_all()
            .map_err(|e| format!("Failed to sync temporary file: {e}"))?;
        Ok(())
    })();

    if let Err(e) = write_res {
        let _ = fs::remove_file(&temp_path);
        return Err(e);
    }

    if let Some(hook) = pre_replace_hook {
        hook();
    }

    if let Some(prev) = backup_path
        && target_path.exists()
    {
        let _ = fs::copy(target_path, prev);
    }

    let mut rename_success = false;
    for _ in 0..5 {
        if fs::rename(&temp_path, target_path).is_ok() {
            rename_success = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }

    if !rename_success && target_path.exists() {
        let rollback_path = target_path.with_extension(format!("rollback.{}", unique_id));
        if fs::rename(target_path, &rollback_path).is_ok() {
            let mut replaced = false;
            for _ in 0..3 {
                if fs::rename(&temp_path, target_path).is_ok() {
                    replaced = true;
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(30));
            }
            if replaced {
                let _ = fs::remove_file(&rollback_path);
                rename_success = true;
            } else {
                let _ = fs::rename(&rollback_path, target_path);
            }
        }
    }

    if !rename_success {
        let _ = fs::remove_file(&temp_path);
        return Err(format!(
            "Failed to atomically write to {}",
            target_path.display()
        ));
    }

    Ok(())
}

/// Penulisan berkas biner secara atomik menggunakan temp file dan rename aman Windows.
pub fn atomic_write_bytes(target_path: &Path, bytes: &[u8]) -> Result<(), String> {
    atomic_write_bytes_with_hook(target_path, bytes, None, None)
}

/// Penulisan berkas secara atomik dengan hook opsional yang dijalankan tepat setelah
/// berkas temporer selesai ditulis dan di-sync, sesaat sebelum penggantian target.
pub fn atomic_write_file_with_hook(
    target_path: &Path,
    content: &str,
    backup_path: Option<&Path>,
    pre_replace_hook: Option<&dyn Fn()>,
) -> Result<(), String> {
    atomic_write_bytes_with_hook(
        target_path,
        content.as_bytes(),
        backup_path,
        pre_replace_hook,
    )
}

fn atomic_write_bytes_with_hook(
    target_path: &Path,
    bytes: &[u8],
    backup_path: Option<&Path>,
    pre_replace_hook: Option<&dyn Fn()>,
) -> Result<(), String> {
    if target_path.is_dir() {
        return Err(format!(
            "Target path {} is a directory",
            target_path.display()
        ));
    }
    if let Some(parent) = target_path.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            format!(
                "Failed to create parent directory {}: {e}",
                parent.display()
            )
        })?;
    }
    let unique_id = uuid::Uuid::new_v4();
    let temp_path = target_path.with_extension(format!("tmp.{}", unique_id));

    let write_res = (|| -> Result<(), String> {
        let mut file = fs::File::create(&temp_path).map_err(|e| {
            format!(
                "Failed to create temporary file {}: {e}",
                temp_path.display()
            )
        })?;
        file.write_all(bytes)
            .map_err(|e| format!("Failed to write temporary file: {e}"))?;
        file.sync_all()
            .map_err(|e| format!("Failed to sync temporary file: {e}"))?;
        Ok(())
    })();

    if let Err(e) = write_res {
        let _ = fs::remove_file(&temp_path);
        return Err(e);
    }

    if let Some(hook) = pre_replace_hook {
        hook();
    }

    if let Some(prev) = backup_path
        && target_path.exists()
    {
        let _ = fs::copy(target_path, prev);
    }

    let mut rename_success = false;
    for _ in 0..5 {
        if fs::rename(&temp_path, target_path).is_ok() {
            rename_success = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }

    // Strategi penggantian dua tahap yang aman untuk Windows apabila rename langsung gagal:
    // pindahkan target ke rollback sementara, pindahkan temp ke target, lalu hapus rollback.
    // Jika langkah kedua gagal, pulihkan rollback agar target sebelumnya tetap utuh.
    if !rename_success && target_path.exists() {
        let rollback_path = target_path.with_extension(format!("rollback.{}", unique_id));
        if fs::rename(target_path, &rollback_path).is_ok() {
            let mut replaced = false;
            for _ in 0..3 {
                if fs::rename(&temp_path, target_path).is_ok() {
                    replaced = true;
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(30));
            }
            if replaced {
                let _ = fs::remove_file(&rollback_path);
                rename_success = true;
            } else {
                let _ = fs::rename(&rollback_path, target_path);
            }
        }
    }

    if !rename_success {
        let _ = fs::remove_file(&temp_path);
        return Err(format!(
            "Failed to atomically write to {}",
            target_path.display()
        ));
    }

    Ok(())
}

#[cfg(test)]
mod test_isolation {
    use std::path::PathBuf;

    thread_local! {
        /// Libtest menjalankan setiap test pada thread tersendiri, sehingga setiap
        /// test memperoleh root storage unik. Direktori dihapus otomatis saat
        /// thread selesai (drop `TempDir`).
        static STORAGE_ROOT: tempfile::TempDir = tempfile::Builder::new()
            .prefix("rustnotes-test-")
            .tempdir()
            .expect("failed to create isolated test storage directory");
    }

    pub(super) fn thread_storage_dir() -> PathBuf {
        STORAGE_ROOT.with(|root| root.path().to_path_buf())
    }

    #[test]
    fn test_storage_dir_is_isolated_from_user_data() {
        let test_dir = super::app_storage_dir();
        assert_ne!(test_dir, super::user_storage_dir());
        assert!(test_dir.starts_with(std::env::temp_dir()));
        // Stabil dalam satu test (thread) yang sama.
        assert_eq!(test_dir, super::app_storage_dir());
    }

    #[test]
    fn test_storage_dir_is_unique_per_test_thread() {
        let here = super::app_storage_dir();
        let other = std::thread::spawn(super::app_storage_dir)
            .join()
            .expect("thread panicked");
        assert_ne!(here, other);
    }

    #[test]
    fn test_portable_mode_detection_and_storage_resolution() {
        let temp = tempfile::tempdir().expect("tempdir");
        let exe_dir = temp.path();

        // Tanpa penanda portabel -> kembali ke %LOCALAPPDATA%\RustNotes
        assert!(!super::is_portable_mode_for_exe(exe_dir));
        let installed_dir = super::resolve_storage_dir_for_exe(Some(exe_dir));
        assert!(installed_dir.ends_with("RustNotes"));

        // Dengan berkas penanda portable.txt -> gunakan <exe_dir>/data
        std::fs::write(exe_dir.join("portable.txt"), b"portable").expect("write marker");
        assert!(super::is_portable_mode_for_exe(exe_dir));
        assert_eq!(
            super::resolve_storage_dir_for_exe(Some(exe_dir)),
            exe_dir.join("data")
        );
    }
}
