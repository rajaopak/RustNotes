use super::super::gizmo::SelectionData;
use super::super::state::CanvasState;
use super::super::types::ActiveTool;
use crate::geometry::{find_connector_snap_site, next_shape_rect};
use crate::model::{
    ColorData, ConnectionSite, ConnectorEnd, ConnectorRoute, ConnectorStyle, DrawObject,
    MarkerKind, Page, Point2D,
};
use eframe::egui::{Key, Pos2, Ui};
use uuid::Uuid;

/// Mode penempatan bentuk baru untuk aksi Quick Diagramming.
#[derive(Clone, Copy, Debug)]
pub(super) enum QuickDiagramPlacement {
    Directional,
    AtPosition(Pos2),
}

/// Hasil hit-test titik tepi Quick Diagram dengan memprioritaskan handle transformasi jika lebih dekat.
pub(crate) fn hit_test_quick_diagram_dot(
    sel: &SelectionData,
    state: &CanvasState,
    page_p: Pos2,
) -> Option<(String, ConnectionSite)> {
    let (source_id, dots) = sel.single_shape_quick_dots.as_ref()?;
    let dot_hit_dist = 14.0 / state.zoom;
    let (site, best_dot_dist) = dots
        .iter()
        .filter_map(|&(site, dpos, _)| {
            let dist = page_p.distance(dpos);
            (dist <= dot_hit_dist).then_some((site, dist))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))?;

    // Hindari menangkap handle resize tepi atau rotasi ketika kursor lebih dekat ke handle tersebut
    if matches!(state.current_tool, ActiveTool::Lasso | ActiveTool::Shape(_))
        && !sel.all_locked
        && let Some(frame) = &sel.frame
    {
        let handle_dist = 14.0 / state.zoom;
        let nearest_handle_dist = frame
            .handles
            .iter()
            .filter_map(|h| {
                let dist = page_p.distance(h.pos.to_pos2());
                (dist <= handle_dist).then_some(dist)
            })
            .min_by(|a, b| a.total_cmp(b));
        if let Some(h_dist) = nearest_handle_dist
            && h_dist <= best_dot_dist
        {
            return None;
        }
    }

    Some((source_id.clone(), site))
}

/// Menyelesaikan pelepasan gesture drag Quick Diagram Dot (tap -> bentuk baru, drag ke target -> konektor, drag ke kosong -> bentuk di posisi lepas).
pub(crate) fn complete_quick_diagram_dot_interaction(
    page: &mut Page,
    state: &mut CanvasState,
    site: ConnectionSite,
    drag_start_pos: Option<Pos2>,
    stop_page_p: Pos2,
) {
    let drag_dist = drag_start_pos.map_or(0.0, |p| (stop_page_p - p).length());
    if let Some(ConnectorEnd::Attached {
        shape_id: source_id,
        ..
    }) = state.draft_connector_start.take()
    {
        if drag_dist <= 6.0 {
            append_quick_diagram_connected_shape(
                page,
                state,
                &source_id,
                site,
                QuickDiagramPlacement::Directional,
            );
        } else {
            let snap_target = state.connector_snap_candidate.take().or_else(|| {
                find_connector_snap_site(
                    &page.objects,
                    Point2D::new(stop_page_p.x, stop_page_p.y),
                    24.0 / state.zoom,
                    Some(source_id.as_str()),
                )
            });
            if let Some((target_id, target_site, _)) = snap_target {
                // Task 9.3: Lepas pada bentuk lain -> sambungkan konektor
                state.push_undo(&page.id, &page.objects);
                let new_conn = make_quick_diagram_connector(
                    ConnectorEnd::Attached {
                        shape_id: source_id,
                        site,
                    },
                    ConnectorEnd::Attached {
                        shape_id: target_id,
                        site: target_site,
                    },
                );
                page.objects.push(new_conn);
            } else {
                // Task 9.3: Lepas di ruang kosong -> buat bentuk baru di sana
                append_quick_diagram_connected_shape(
                    page,
                    state,
                    &source_id,
                    site,
                    QuickDiagramPlacement::AtPosition(stop_page_p),
                );
            }
        }
    }
    state.clear_active_draft_state();
}

/// Membuat connector standar untuk fitur Quick Diagramming.
fn make_quick_diagram_connector(start: ConnectorEnd, end: ConnectorEnd) -> DrawObject {
    DrawObject::Connector {
        id: Uuid::new_v4().to_string(),
        start,
        end,
        route: ConnectorRoute::Orthogonal,
        control_points: Vec::new(),
        style: ConnectorStyle {
            stroke_color: ColorData {
                r: 40,
                g: 45,
                b: 55,
                a: 255,
            },
            stroke_width: 2.0,
            start_marker: MarkerKind::None,
            end_marker: MarkerKind::Arrow,
        },
        locked: false,
    }
}

/// Menambahkan bentuk baru yang terhubung ke bentuk sumber beserta connector penghubungnya.
pub(super) fn append_quick_diagram_connected_shape(
    page: &mut Page,
    state: &mut CanvasState,
    source_id: &str,
    site: ConnectionSite,
    placement: QuickDiagramPlacement,
) -> bool {
    let Some((sx, sy, sw, sh, shape_type, color, stroke_width, fill, corner_radius)) =
        page.objects.iter().find_map(|obj| match obj {
            DrawObject::Shape {
                id,
                x,
                y,
                width,
                height,
                shape_type,
                color,
                stroke_width,
                fill,
                corner_radius,
                ..
            } if id == source_id => Some((
                *x,
                *y,
                *width,
                *height,
                *shape_type,
                color.clone(),
                *stroke_width,
                fill.clone(),
                *corner_radius,
            )),
            _ => None,
        })
    else {
        return false;
    };

    state.push_undo(&page.id, &page.objects);
    let (nx, ny, nw, nh, end_site) = match placement {
        QuickDiagramPlacement::Directional => next_shape_rect(
            (sx, sy, sw, sh),
            site,
            60.0,
            &page.objects,
            (page.width, page.height),
        ),
        QuickDiagramPlacement::AtPosition(stop_page_p) => {
            let margin = 16.0_f32;
            let nw = sw.abs();
            let nh = sh.abs();
            let nx =
                (stop_page_p.x - nw * 0.5).clamp(margin, (page.width - nw - margin).max(margin));
            let ny =
                (stop_page_p.y - nh * 0.5).clamp(margin, (page.height - nh - margin).max(margin));
            (nx, ny, nw, nh, ConnectionSite::Auto)
        }
    };

    let new_shape_id = Uuid::new_v4().to_string();
    let new_shape = DrawObject::Shape {
        id: new_shape_id.clone(),
        x: nx,
        y: ny,
        width: nw,
        height: nh,
        color: color.clone(),
        stroke_width,
        fill,
        shape_type,
        rotation: 0.0,
        corner_radius,
        curve_points: Vec::new(),
        label: Some(Box::new(crate::model::ShapeLabel {
            text: String::new(),
            font_size: 16.0,
            color,
            alignment: crate::model::TextAlign::Center,
            vertical_alignment: crate::model::VerticalAlign::Middle,
        })),
        locked: false,
    };
    let new_conn = make_quick_diagram_connector(
        ConnectorEnd::Attached {
            shape_id: source_id.to_string(),
            site,
        },
        ConnectorEnd::Attached {
            shape_id: new_shape_id.clone(),
            site: end_site,
        },
    );
    page.objects.push(new_shape);
    page.objects.push(new_conn);
    state.selected_ids = vec![new_shape_id.clone()];
    state.editing_text_id = Some(new_shape_id);
    state.focus_text_edit = true;
    true
}

/// Menangani pintasan keyboard Quick Diagramming (`Tab` untuk child kanan, `Enter` untuk sibling bawah).
pub(super) fn handle_quick_diagramming_shortcuts(
    ui: &Ui,
    page: &mut Page,
    state: &mut CanvasState,
    updated_sel: &SelectionData,
) {
    if state.editing_text_id.is_none()
        && let Some((source_id, _)) = &updated_sel.single_shape_quick_dots
    {
        let tab_pressed = ui.input(|i| i.key_pressed(Key::Tab));
        let enter_pressed = ui.input(|i| i.key_pressed(Key::Enter));
        if tab_pressed || enter_pressed {
            let target_site = if tab_pressed {
                ConnectionSite::Right
            } else {
                ConnectionSite::Bottom
            };
            if append_quick_diagram_connected_shape(
                page,
                state,
                source_id,
                target_site,
                QuickDiagramPlacement::Directional,
            ) {
                state.rebuild_spatial_grid(&page.id, &page.objects);
                ui.ctx().request_repaint();
            }
        }
    }
}
