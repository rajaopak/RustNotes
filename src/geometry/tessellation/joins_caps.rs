use super::ribbon::{aa_radii, push_quad};
use eframe::egui::{Color32, Mesh, Pos2, Vec2};

/// Menambahkan kipas busur melingkar (Round Join) pada sudut tajam untuk mencegah ujung bergerigi atau lonjakan miter.
#[allow(clippy::too_many_arguments)]
pub(super) fn add_round_join_fan_aa(
    mesh: &mut Mesh,
    aa_indices: &mut Vec<u32>,
    core_indices: &mut Vec<u32>,
    center_idx: u32,
    center: Pos2,
    radius: f32,
    start_norm: Vec2,
    end_norm: Vec2,
    cross: f32,
    color: Color32,
    aa_feather: f32,
) {
    if radius <= 1e-4 {
        return;
    }
    let a0 = start_norm.y.atan2(start_norm.x);
    let a1 = end_norm.y.atan2(end_norm.x);
    let mut delta = a1 - a0;
    while delta <= -std::f32::consts::PI {
        delta += std::f32::consts::TAU;
    }
    while delta > std::f32::consts::PI {
        delta -= std::f32::consts::TAU;
    }
    // Pada belokan hampir 180 derajat (hairpin), pastikan arah sapuan mengikuti tanda cross product
    if delta.abs() > std::f32::consts::PI - 0.05 {
        delta = if cross >= 0.0 {
            std::f32::consts::PI
        } else {
            -std::f32::consts::PI
        };
    }

    let (r_core, r_outer) = aa_radii(radius, aa_feather);
    let has_aa = aa_feather > 1e-4;
    let steps = ((delta.abs() / 0.32).ceil() as usize).clamp(2, 8);
    let start_idx = mesh.vertices.len() as u32;
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        let angle = a0 + delta * t;
        let pos = center + Vec2::new(angle.cos(), angle.sin()) * r_core;
        mesh.colored_vertex(pos, color);
    }
    for s in 0..steps as u32 {
        core_indices.extend_from_slice(&[center_idx, start_idx + s, start_idx + s + 1]);
    }

    if has_aa {
        let outer_start = mesh.vertices.len() as u32;
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let angle = a0 + delta * t;
            let pos = center + Vec2::new(angle.cos(), angle.sin()) * r_outer;
            mesh.colored_vertex(pos, Color32::TRANSPARENT);
        }
        for s in 0..steps as u32 {
            push_quad(
                aa_indices,
                start_idx + s,
                outer_start + s,
                start_idx + s + 1,
                outer_start + s + 1,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn add_semicircle_cap_aa(
    mesh: &mut Mesh,
    aa_indices: &mut Vec<u32>,
    core_indices: &mut Vec<u32>,
    center: Pos2,
    radius: f32,
    outward_dir: Vec2,
    color: Color32,
    aa_feather: f32,
    segments: usize,
) {
    if outward_dir.length_sq() < 1e-6 {
        return;
    }
    let (r_core, r_outer) = aa_radii(radius, aa_feather);
    let has_aa = aa_feather > 1e-4;
    let center_idx = mesh.vertices.len() as u32;
    mesh.colored_vertex(center, color);

    let base_angle = outward_dir.y.atan2(outward_dir.x);
    let start_idx = mesh.vertices.len() as u32;

    for i in 0..=segments {
        let offset_angle =
            -std::f32::consts::FRAC_PI_2 + (i as f32 / segments as f32) * std::f32::consts::PI;
        let angle = base_angle + offset_angle;
        let pos = center + Vec2::new(angle.cos(), angle.sin()) * r_core;
        mesh.colored_vertex(pos, color);
    }

    for i in 0..segments as u32 {
        core_indices.extend_from_slice(&[center_idx, start_idx + i, start_idx + i + 1]);
    }

    if has_aa {
        let outer_start = mesh.vertices.len() as u32;
        for i in 0..=segments {
            let offset_angle =
                -std::f32::consts::FRAC_PI_2 + (i as f32 / segments as f32) * std::f32::consts::PI;
            let angle = base_angle + offset_angle;
            let pos = center + Vec2::new(angle.cos(), angle.sin()) * r_outer;
            mesh.colored_vertex(pos, Color32::TRANSPARENT);
        }
        for i in 0..segments as u32 {
            push_quad(
                aa_indices,
                start_idx + i,
                outer_start + i,
                start_idx + i + 1,
                outer_start + i + 1,
            );
        }
    }
}

pub(super) fn add_round_cap_aa(
    mesh: &mut Mesh,
    center: Pos2,
    radius: f32,
    color: Color32,
    aa_feather: f32,
    segments: usize,
) {
    let (r_core, r_outer) = aa_radii(radius, aa_feather);
    let has_aa = aa_feather > 1e-4;
    let mut aa_indices = Vec::new();
    let mut core_indices = Vec::new();

    let center_idx = mesh.vertices.len() as u32;
    mesh.colored_vertex(center, color);

    let start_idx = mesh.vertices.len() as u32;
    for i in 0..=segments {
        let angle = (i as f32 / segments as f32) * std::f32::consts::TAU;
        let pos = center + Vec2::new(angle.cos(), angle.sin()) * r_core;
        mesh.colored_vertex(pos, color);
    }

    for i in 0..segments as u32 {
        core_indices.extend_from_slice(&[center_idx, start_idx + i, start_idx + i + 1]);
    }

    if has_aa {
        let outer_start = mesh.vertices.len() as u32;
        for i in 0..=segments {
            let angle = (i as f32 / segments as f32) * std::f32::consts::TAU;
            let pos = center + Vec2::new(angle.cos(), angle.sin()) * r_outer;
            mesh.colored_vertex(pos, Color32::TRANSPARENT);
        }
        for i in 0..segments as u32 {
            push_quad(
                &mut aa_indices,
                start_idx + i,
                outer_start + i,
                start_idx + i + 1,
                outer_start + i + 1,
            );
        }
    }

    mesh.indices.extend_from_slice(&aa_indices);
    mesh.indices.extend_from_slice(&core_indices);
}
