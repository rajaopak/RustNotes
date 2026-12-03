use crate::model::Point2D;
use eframe::egui::{Pos2, Vec2};

/// Jenis-jenis handle kontrol transformasi geometri untuk bentuk atau seleksi.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TransformHandleKind {
    /// Sudut Kiri Atas (Scale proporsional)
    NorthWest,
    /// Tepi Atas (Resize satu sumbu vertikal)
    North,
    /// Sudut Kanan Atas (Scale proporsional)
    NorthEast,
    /// Tepi Kanan (Resize satu sumbu horizontal)
    East,
    /// Sudut Kanan Bawah (Scale proporsional)
    SouthEast,
    /// Tepi Bawah (Resize satu sumbu vertikal)
    South,
    /// Sudut Kiri Bawah (Scale proporsional)
    SouthWest,
    /// Tepi Kiri (Resize satu sumbu horizontal)
    West,
    /// Tangkai rotasi di atas
    Rotation,
}

/// Struktur data posisi handle transformasi di ruang koordinat halaman.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformHandle {
    pub kind: TransformHandleKind,
    pub pos: Point2D,
}

/// Menghitung seluruh posisi 9 handle transformasi (4 sudut, 4 tepi sisi, 1 rotasi)
/// untuk bounding box yang dapat berotasi dengan sudut `rotation` (radian).
pub fn compute_transform_handles(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    rotation: f32,
    stem_length: f32,
) -> Vec<TransformHandle> {
    let cx = x + width * 0.5;
    let cy = y + height * 0.5;
    let hw = width.abs() * 0.5;
    let hh = height.abs() * 0.5;

    let cos_r = rotation.cos();
    let sin_r = rotation.sin();

    // Fungsi rotasi lokal terhadap titik pusat bentuk
    let to_world = |lx: f32, ly: f32| -> Point2D {
        Point2D::new(cx + lx * cos_r - ly * sin_r, cy + lx * sin_r + ly * cos_r)
    };

    vec![
        // 4 Sudut (lingkaran skala proporsional)
        TransformHandle {
            kind: TransformHandleKind::NorthWest,
            pos: to_world(-hw, -hh),
        },
        TransformHandle {
            kind: TransformHandleKind::NorthEast,
            pos: to_world(hw, -hh),
        },
        TransformHandle {
            kind: TransformHandleKind::SouthEast,
            pos: to_world(hw, hh),
        },
        TransformHandle {
            kind: TransformHandleKind::SouthWest,
            pos: to_world(-hw, hh),
        },
        // 4 Tepi Sisi (persegi resize satu sumbu)
        TransformHandle {
            kind: TransformHandleKind::North,
            pos: to_world(0.0, -hh),
        },
        TransformHandle {
            kind: TransformHandleKind::East,
            pos: to_world(hw, 0.0),
        },
        TransformHandle {
            kind: TransformHandleKind::South,
            pos: to_world(0.0, hh),
        },
        TransformHandle {
            kind: TransformHandleKind::West,
            pos: to_world(-hw, 0.0),
        },
        // 1 Tangkai Rotasi (menonjol di atas sisi North)
        TransformHandle {
            kind: TransformHandleKind::Rotation,
            pos: to_world(0.0, -hh - stem_length.max(14.0)),
        },
    ]
}

/// Hit-test untuk mendeteksi handle yang disentuh oleh kursor pointer.
/// Mengembalikan handle terdekat dalam jarak `tolerance`.
pub fn hit_test_transform_handles(
    handles: &[TransformHandle],
    click_pos: Point2D,
    tolerance: f32,
) -> Option<TransformHandleKind> {
    let mut best_hit = None;
    let mut min_dist_sq = tolerance * tolerance;

    for handle in handles {
        let d_sq = handle.pos.dist_sq(click_pos);
        if d_sq <= min_dist_sq {
            min_dist_sq = d_sq;
            best_hit = Some(handle.kind);
        }
    }

    best_hit
}

/// Representasi bingkai seleksi berotasi yang otoritatif (Task 7).
#[derive(Clone, Debug, PartialEq)]
pub struct SelectionFrame {
    /// Titik pusat / poros rotasi dalam koordinat halaman
    pub pivot: Pos2,
    /// Dimensi lokal (lebar dan tinggi sebelum rotasi)
    pub local_size: Vec2,
    /// Sudut orientasi bingkai dalam radian
    pub rotation: f32,
    /// 4 Sudut bingkai terotasi: [NorthWest, NorthEast, SouthEast, SouthWest]
    pub corners: [Pos2; 4],
    /// Kumpulan 9 handle transformasi (8 resize + 1 rotasi)
    pub handles: Vec<TransformHandle>,
}

impl SelectionFrame {
    /// Membuat bingkai seleksi berotasi dari objek-objek yang dipilih.
    pub fn from_objects(selected: &[&crate::model::DrawObject], stem_length: f32) -> Option<Self> {
        Self::from_objects_with_context(selected, &[], stem_length)
    }

    /// Membuat bingkai seleksi berotasi dengan konteks seluruh objek halaman
    /// agar Connector bertaut (`Attached`) terhitung dari posisi endpoint aslinya.
    pub fn from_objects_with_context(
        selected: &[&crate::model::DrawObject],
        all_objects: &[crate::model::DrawObject],
        stem_length: f32,
    ) -> Option<Self> {
        if selected.is_empty() {
            return None;
        }

        // Jika hanya 1 objek dipilih
        if selected.len() == 1 {
            let obj = selected[0];
            match obj {
                crate::model::DrawObject::Shape {
                    x,
                    y,
                    width,
                    height,
                    rotation,
                    shape_type,
                    ..
                } => {
                    if *shape_type == crate::model::ShapeKind::Line {
                        // Garis memiliki penanganan handle ujung tersendiri (single_line)
                        return None;
                    }
                    let w = width.abs().max(4.0);
                    let h = height.abs().max(4.0);
                    let pivot = Pos2::new(*x + *width * 0.5, *y + *height * 0.5);
                    let rot = *rotation;
                    return Some(Self::new(pivot, Vec2::new(w, h), rot, stem_length));
                }
                crate::model::DrawObject::Image {
                    x,
                    y,
                    width,
                    height,
                    rotation,
                    ..
                } => {
                    let w = width.abs().max(4.0);
                    let h = height.abs().max(4.0);
                    let pivot = Pos2::new(*x + *width * 0.5, *y + *height * 0.5);
                    let rot = *rotation;
                    return Some(Self::new(pivot, Vec2::new(w, h), rot, stem_length));
                }
                crate::model::DrawObject::StickyNote {
                    x,
                    y,
                    width,
                    height,
                    rotation,
                    ..
                } => {
                    let w = width.abs().max(4.0);
                    let h = height.abs().max(4.0);
                    let pivot = Pos2::new(*x + *width * 0.5, *y + *height * 0.5);
                    let rot = *rotation;
                    return Some(Self::new(pivot, Vec2::new(w, h), rot, stem_length));
                }
                crate::model::DrawObject::Text {
                    x,
                    y,
                    font_size,
                    text,
                    rotation,
                    ..
                } => {
                    let (approx_w, approx_h) =
                        super::super::primitives::text_approx_size(text, *font_size);
                    let cos_a = rotation.cos();
                    let sin_a = rotation.sin();
                    let rot_v = |lx: f32, ly: f32| {
                        Vec2::new(lx * cos_a - ly * sin_a, lx * sin_a + ly * cos_a)
                    };
                    let p0 = Pos2::new(*x, *y);
                    let pivot = p0 + rot_v(approx_w * 0.5, approx_h * 0.5);
                    let rot = *rotation;
                    return Some(Self::new(
                        pivot,
                        Vec2::new(approx_w, approx_h),
                        rot,
                        stem_length,
                    ));
                }
                crate::model::DrawObject::Equation {
                    x,
                    y,
                    latex,
                    font_size,
                    scale,
                    rotation,
                    ..
                } => {
                    let (w, h) =
                        super::super::primitives::equation_approx_size(latex, *font_size, *scale);
                    let pivot = Pos2::new(*x + w * 0.5, *y + h * 0.5);
                    let rot = *rotation;
                    return Some(Self::new(pivot, Vec2::new(w, h), rot, stem_length));
                }
                crate::model::DrawObject::Connector { .. } => {
                    // Connector menggunakan waypoint handles tersendiri
                    return None;
                }
                crate::model::DrawObject::Stroke { .. } => {
                    let b = crate::geometry::object_bounds(obj);
                    if !b.is_finite() {
                        return None;
                    }
                    return Some(Self::new(b.center(), b.size(), 0.0, stem_length));
                }
            }
        }

        // Multi-selection:
        // Gunakan combined bounding box axis-aligned dengan konteks seluruh objek halaman
        let b = crate::geometry::combined_bounds_with_context(selected, all_objects)?;
        if !b.is_finite() {
            return None;
        }
        Some(Self::new(b.center(), b.size(), 0.0, stem_length))
    }

    /// Konstruktor dari poros, dimensi lokal, dan rotasi
    pub fn new(pivot: Pos2, local_size: Vec2, rotation: f32, stem_length: f32) -> Self {
        let hw = local_size.x * 0.5;
        let hh = local_size.y * 0.5;
        let cos_a = rotation.cos();
        let sin_a = rotation.sin();
        let rot_v = |lx: f32, ly: f32| Vec2::new(lx * cos_a - ly * sin_a, lx * sin_a + ly * cos_a);

        let corners = [
            pivot + rot_v(-hw, -hh), // NW
            pivot + rot_v(hw, -hh),  // NE
            pivot + rot_v(hw, hh),   // SE
            pivot + rot_v(-hw, hh),  // SW
        ];

        let handles = compute_transform_handles(
            pivot.x - hw,
            pivot.y - hh,
            local_size.x,
            local_size.y,
            rotation,
            stem_length,
        );

        Self {
            pivot,
            local_size,
            rotation,
            corners,
            handles,
        }
    }
}

/// Geometri kotak transformasi bentuk untuk perhitungan skala dan resize.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeTransformBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub rotation: f32,
}

impl ShapeTransformBox {
    pub fn new(x: f32, y: f32, width: f32, height: f32, rotation: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            rotation,
        }
    }
}
