mod bounds_lasso_tests;
mod connector_diagram_tests;
mod lasso_precision_tests;
mod latex_hit_tests;
mod precision_math_tests;
mod recognition_scale_tests;
mod stroke_recognition_tests;
mod track2_3_tests;
mod track4_lasso_tests;
mod transform_connector_tests;

use crate::model::ColorData;

pub(super) fn dummy_color() -> ColorData {
    ColorData {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    }
}

pub(super) fn assert_mesh_valid_and_finite(mesh: &eframe::egui::Mesh, label: &str) {
    assert!(
        !mesh.vertices.is_empty(),
        "Mesh vertices must not be empty for {label}"
    );
    assert!(
        !mesh.indices.is_empty(),
        "Mesh indices must not be empty for {label}"
    );
    assert_eq!(
        mesh.indices.len() % 3,
        0,
        "Mesh indices must form valid triangles for {label}"
    );
    for &idx in &mesh.indices {
        assert!(
            (idx as usize) < mesh.vertices.len(),
            "Triangle index out of bounds for {label}"
        );
    }
    for v in &mesh.vertices {
        assert!(
            v.pos.x.is_finite() && v.pos.y.is_finite(),
            "Mesh vertex must be finite for {label}"
        );
    }
}
