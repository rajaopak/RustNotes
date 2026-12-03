use eframe::egui;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};

/// Computes the target rasterization tier (`512`, `1024`, or `1600` px max side)
/// based on page/image size, active zoom, and display DPI scale (`pixels_per_point`).
pub fn target_canvas_texture_side(page_max_side: f32, zoom: f32, ppp: f32) -> u32 {
    let desired = (page_max_side.max(1.0) * zoom.max(0.1) * ppp.max(1.0)).ceil() as u32;
    if desired <= 512 {
        512
    } else if desired <= 1024 {
        1024
    } else {
        1600
    }
}

pub(crate) struct TextureLoadResult {
    pub key: (String, String),
    pub generation: u64,
    pub max_side: u32,
    pub image: Option<egui::ColorImage>,
}

struct TextureLoadRequest {
    key: (String, String),
    max_side: u32,
    generation: u64,
    ctx: egui::Context,
}

fn decode_texture_image(
    notebook_id: &str,
    asset_id: &str,
    max_side: u32,
) -> Option<egui::ColorImage> {
    let bytes = crate::storage::load_asset_from_notebook(
        &crate::storage::app_storage_dir(),
        notebook_id,
        asset_id,
    )
    .ok()?;
    let dyn_img = image::load_from_memory(&bytes).ok()?;
    drop(bytes);

    let w = dyn_img.width();
    let h = dyn_img.height();
    let scaled = if w.max(h) > max_side {
        dyn_img.resize(max_side, max_side, image::imageops::FilterType::Triangle)
    } else {
        dyn_img
    };
    let rgba = scaled.into_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Some(egui::ColorImage::from_rgba_unmultiplied(
        size,
        rgba.as_raw(),
    ))
}

/// Background worker that decodes and downscales page/image textures off the UI thread.
pub(crate) struct AsyncTextureLoader {
    req_tx: Sender<TextureLoadRequest>,
    res_rx: Receiver<TextureLoadResult>,
    generation: Arc<AtomicU64>,
}

impl AsyncTextureLoader {
    pub fn new() -> Self {
        let (req_tx, req_rx) = mpsc::channel::<TextureLoadRequest>();
        let (res_tx, res_rx) = mpsc::channel::<TextureLoadResult>();
        let generation = Arc::new(AtomicU64::new(1));
        let worker_gen = Arc::clone(&generation);

        let _ = std::thread::Builder::new()
            .name("rustnotes-tex-loader".to_string())
            .spawn(move || {
                while let Ok(req) = req_rx.recv() {
                    if req.generation != worker_gen.load(Ordering::Acquire) {
                        continue;
                    }
                    let image = decode_texture_image(&req.key.0, &req.key.1, req.max_side);
                    if req.generation != worker_gen.load(Ordering::Acquire) {
                        continue;
                    }
                    if res_tx
                        .send(TextureLoadResult {
                            key: req.key,
                            generation: req.generation,
                            max_side: req.max_side,
                            image,
                        })
                        .is_ok()
                    {
                        req.ctx.request_repaint();
                    }
                }
            });

        Self {
            req_tx,
            res_rx,
            generation,
        }
    }

    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Acquire)
    }

    pub fn cancel_all(&self) -> u64 {
        self.generation.fetch_add(1, Ordering::AcqRel) + 1
    }

    pub fn enqueue(&self, ctx: egui::Context, key: (String, String), max_side: u32) {
        let generation = self.generation();
        let _ = self.req_tx.send(TextureLoadRequest {
            key,
            max_side,
            generation,
            ctx,
        });
    }

    pub fn try_recv(&self) -> Option<TextureLoadResult> {
        self.res_rx.try_recv().ok()
    }
}
