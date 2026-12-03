use crate::app::state::RustNotesApp;
use crate::canvas::ActiveTool;
use crate::model::{Notebook, PageTemplate};
use crate::storage::{app_storage_dir, import_pdf_to_pages, save_asset_to_notebook};
use eframe::egui::{Color32, Pos2};

impl RustNotesApp {
    pub(crate) fn insert_image_to_page(
        &mut self,
        nb_idx: usize,
        page_idx: usize,
        img_bytes: &[u8],
        extension: &str,
        target_pos: Option<Pos2>,
    ) -> bool {
        let storage_dir = app_storage_dir();
        let nb_id = self.library.notebooks[nb_idx].id.clone();
        if page_idx >= self.library.notebooks[nb_idx].pages.len() {
            return false;
        }

        if let Ok(asset_id) = save_asset_to_notebook(&storage_dir, &nb_id, img_bytes, extension)
            && let Ok(reader) =
                image::ImageReader::new(std::io::Cursor::new(img_bytes)).with_guessed_format()
            && let Ok((img_w, img_h)) = reader.into_dimensions()
        {
            let (orig_w, orig_h) = (img_w as f32, img_h as f32);
            let (page_w, page_h) = {
                let p = &self.library.notebooks[nb_idx].pages[page_idx];
                (p.width, p.height)
            };

            let target_w = orig_w.min(page_w * 0.75).max(100.0);
            let target_h = target_w * (orig_h / orig_w.max(1.0));

            let (pos_x, pos_y) = if let Some(target) = target_pos {
                let x =
                    (target.x - target_w / 2.0).clamp(10.0, (page_w - target_w - 10.0).max(10.0));
                let y =
                    (target.y - target_h / 2.0).clamp(10.0, (page_h - target_h - 10.0).max(10.0));
                (x, y)
            } else {
                let x = (page_w - target_w) / 2.0;
                let y = ((page_h - target_h) / 2.0).max(40.0);
                (x, y)
            };

            let page = &mut self.library.notebooks[nb_idx].pages[page_idx];
            self.canvas_state.push_undo(&page.id, &page.objects);
            let new_img_id = uuid::Uuid::new_v4().to_string();
            let img_obj = crate::model::DrawObject::Image {
                id: new_img_id.clone(),
                asset_id,
                x: pos_x,
                y: pos_y,
                width: target_w,
                height: target_h,
                rotation: 0.0,
                lock_aspect: true,
            };

            page.objects.push(img_obj);
            self.canvas_state.selected_ids = vec![new_img_id];
            self.canvas_state.current_tool = ActiveTool::Lasso;
            self.canvas_state.spatial_grid.rebuild(&page.objects);
            self.mark_dirty(&nb_id);
            return true;
        }
        false
    }

    // Fase 3: Menempel gambar dari clipboard (Ctrl+V) ke halaman tertentu
    pub(crate) fn try_paste_clipboard_image(
        &mut self,
        nb_idx: usize,
        page_idx: usize,
        target_pos: Option<Pos2>,
    ) -> bool {
        let lang = self.settings.language;
        for attempt in 0..4 {
            if let Ok(mut clipboard) = arboard::Clipboard::new() {
                // 1. Coba baca bitmap/image langsung dari clipboard
                if let Ok(img) = clipboard.get_image()
                    && let Some(buf) = image::RgbaImage::from_raw(
                        img.width as u32,
                        img.height as u32,
                        img.bytes.into_owned(),
                    )
                {
                    let dyn_img = image::DynamicImage::ImageRgba8(buf);
                    let mut cursor = std::io::Cursor::new(Vec::new());
                    let encoded = dyn_img
                        .write_to(&mut cursor, image::ImageFormat::Png)
                        .is_ok();
                    drop(dyn_img);
                    if encoded {
                        let bytes = cursor.into_inner();
                        if self.insert_image_to_page(nb_idx, page_idx, &bytes, "png", target_pos) {
                            self.set_toast_success(lang.tr(
                                "Gambar ditempel dari clipboard",
                                "Image pasted from clipboard",
                            ));
                            return true;
                        }
                    }
                }

                // 2. Jika bukan bitmap mentah, periksa apakah clipboard berisi teks path berkas gambar
                if let Ok(txt) = clipboard.get_text() {
                    let trimmed = txt.trim().trim_matches('"').trim_matches('\'');
                    let path_str = trimmed.strip_prefix("file:///").unwrap_or(trimmed);
                    let candidate_path = std::path::Path::new(path_str);
                    if candidate_path.is_file()
                        && let Some(ext) = candidate_path.extension().and_then(|s| s.to_str())
                    {
                        let ext_lower = ext.to_lowercase();
                        if ["png", "jpg", "jpeg", "webp", "bmp", "gif"]
                            .contains(&ext_lower.as_str())
                            && let Ok(bytes) = std::fs::read(candidate_path)
                            && self.insert_image_to_page(
                                nb_idx, page_idx, &bytes, &ext_lower, target_pos,
                            )
                        {
                            self.set_toast_success(
                                lang.tr("Gambar ditempel dari berkas", "Image pasted from file"),
                            );
                            return true;
                        }
                    }
                }
            }

            // 3. Di Windows: periksa apakah ada daftar file CF_HDROP (misal dicopy langsung dari Windows File Explorer)
            #[cfg(target_os = "windows")]
            {
                let hdrop_files = try_get_clipboard_hdrop_files();
                for candidate_path in hdrop_files {
                    if candidate_path.is_file()
                        && let Some(ext) = candidate_path.extension().and_then(|s| s.to_str())
                    {
                        let ext_lower = ext.to_lowercase();
                        if ["png", "jpg", "jpeg", "webp", "bmp", "gif"]
                            .contains(&ext_lower.as_str())
                            && let Ok(bytes) = std::fs::read(&candidate_path)
                            && self.insert_image_to_page(
                                nb_idx, page_idx, &bytes, &ext_lower, target_pos,
                            )
                        {
                            self.set_toast_success(lang.tr(
                                "Gambar ditempel dari File Explorer",
                                "Image pasted from File Explorer",
                            ));
                            return true;
                        }
                    }
                }
            }

            if attempt < 3 {
                std::thread::sleep(std::time::Duration::from_millis(15));
            }
        }
        false
    }

    // Fase 3: Import PDF sebagai notebook baru
    pub(crate) fn import_pdf_as_notebook(&mut self, pdf_path: &std::path::Path) -> bool {
        let lang = self.settings.language;
        if let Ok(pdf_bytes) = std::fs::read(pdf_path) {
            let file_stem = pdf_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Imported Document");

            let storage_dir = app_storage_dir();
            let mut nb = Notebook::new(
                file_stem,
                PageTemplate::Blank,
                Color32::from_rgb(49, 85, 119),
            );
            let nb_id = nb.id.clone();

            match import_pdf_to_pages(&storage_dir, &nb_id, &pdf_bytes) {
                Ok(pages) => {
                    nb.pages = pages;
                    self.library.notebooks.push(nb);
                    self.force_save_notebook(&nb_id);
                    self.sync_library_index();
                    if !self.open_notebook_ids.contains(&nb_id) {
                        self.open_notebook_ids.push(nb_id.clone());
                    }
                    self.active_notebook_id = Some(nb_id);
                    self.current_page_index = 0;
                    self.set_toast_success(format!(
                        "{} '{file_stem}'",
                        lang.tr("Dokumen PDF diimpor:", "PDF imported:"),
                    ));
                    return true;
                }
                Err(e) => {
                    self.set_toast_error(format!(
                        "{}: {e}",
                        lang.tr("Gagal mengimpor PDF", "Failed to import PDF"),
                    ));
                }
            }
        }
        false
    }

    // Fase 3: Import halaman PDF ke dalam notebook yang sedang dibuka
    pub(crate) fn import_pdf_pages_to_active(
        &mut self,
        nb_idx: usize,
        pdf_path: &std::path::Path,
    ) -> bool {
        let lang = self.settings.language;
        if let Ok(pdf_bytes) = std::fs::read(pdf_path) {
            let storage_dir = app_storage_dir();
            let nb_id = self.library.notebooks[nb_idx].id.clone();

            match import_pdf_to_pages(&storage_dir, &nb_id, &pdf_bytes) {
                Ok(new_pages) => {
                    let count = new_pages.len();
                    self.push_doc_undo(nb_idx);
                    let insert_pos = (self.current_page_index + 1)
                        .min(self.library.notebooks[nb_idx].pages.len());
                    for (i, p) in new_pages.into_iter().enumerate() {
                        self.library.notebooks[nb_idx]
                            .pages
                            .insert(insert_pos + i, p);
                    }
                    self.current_page_index = insert_pos;
                    self.mark_dirty(&nb_id);
                    self.set_toast_success(format!(
                        "{count} {}",
                        lang.tr("halaman PDF disisipkan", "PDF pages inserted"),
                    ));
                    return true;
                }
                Err(e) => {
                    self.set_toast_error(format!(
                        "{}: {e}",
                        lang.tr("Gagal mengimpor halaman PDF", "Failed to import PDF pages"),
                    ));
                }
            }
        }
        false
    }
}

#[cfg(target_os = "windows")]
fn try_get_clipboard_hdrop_files() -> Vec<std::path::PathBuf> {
    unsafe extern "system" {
        fn OpenClipboard(hWndNewOwner: *mut std::ffi::c_void) -> i32;
        fn CloseClipboard() -> i32;
        fn GetClipboardData(uFormat: u32) -> *mut std::ffi::c_void;
        fn DragQueryFileW(
            hDrop: *mut std::ffi::c_void,
            iFile: u32,
            lpszFile: *mut u16,
            cch: u32,
        ) -> u32;
    }
    const CF_HDROP: u32 = 15;
    let mut paths = Vec::new();
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) != 0 {
            let hdrop = GetClipboardData(CF_HDROP);
            if !hdrop.is_null() {
                let count = DragQueryFileW(hdrop, 0xFFFFFFFF, std::ptr::null_mut(), 0);
                for i in 0..count {
                    let len = DragQueryFileW(hdrop, i, std::ptr::null_mut(), 0);
                    if len > 0 {
                        let mut buf = vec![0u16; (len + 1) as usize];
                        if DragQueryFileW(hdrop, i, buf.as_mut_ptr(), len + 1) > 0 {
                            let s = String::from_utf16_lossy(&buf[..len as usize]);
                            paths.push(std::path::PathBuf::from(s));
                        }
                    }
                }
            }
            CloseClipboard();
        }
    }
    paths
}
