use crate::canvas::state::CanvasState;
use crate::canvas::types::{ActiveTool, ResizeCorner};
use crate::canvas::widgets::{
    render_floating_connector_toolbar, render_floating_shape_toolbar, render_floating_text_toolbar,
    safe_clamp_x,
};
use crate::geometry::{
    AlignmentGuide, TransformHandleKind, combined_bounds_with_context, connector_polyline,
    hit_test_connector_details, hit_test_connector_midpoint, hit_test_transform_handles,
    shape_connection_point,
};
use crate::model::{ConnectionSite, DrawObject, Page, Point2D, ShapeKind};
use eframe::egui::{self, Color32, CursorIcon, Painter, Pos2, Rect, Stroke, Ui, Vec2};
use std::collections::HashMap;

pub type QuickDiagramDot = (ConnectionSite, Pos2, Point2D);

/// Informasi data seleksi yang aktif pada halaman
#[derive(Clone, Debug)]
pub struct SelectionData {
    pub frame: Option<crate::geometry::SelectionFrame>,
    pub rect: Option<Rect>,
    pub single_line: Option<(Pos2, Pos2)>,
    pub single_connector: Option<(String, Option<Vec<Point2D>>)>,
    pub single_shape_quick_dots: Option<(String, Vec<QuickDiagramDot>)>,
    pub single_text_id: Option<String>,
    pub single_sticky_id: Option<String>,
    pub is_single_selected: bool,
    pub has_shapes_selected: bool,
    pub any_locked: bool,
    pub all_locked: bool,
}

impl SelectionData {
    pub fn empty() -> Self {
        Self {
            frame: None,
            rect: None,
            single_line: None,
            single_connector: None,
            single_shape_quick_dots: None,
            single_text_id: None,
            single_sticky_id: None,
            is_single_selected: false,
            has_shapes_selected: false,
            any_locked: false,
            all_locked: false,
        }
    }

    pub fn compute(page: &Page, state: &CanvasState) -> Self {
        if state.selected_ids.is_empty() {
            return Self::empty();
        }
        let selected: Vec<&DrawObject> = page
            .objects
            .iter()
            .filter(|o| state.selected_ids.iter().any(|s| s == o.id()))
            .collect();
        let rect = combined_bounds_with_context(&selected, &page.objects);
        let frame = crate::geometry::SelectionFrame::from_objects_with_context(
            &selected,
            &page.objects,
            20.0 / state.zoom,
        );
        let single_line = if selected.len() == 1 {
            if let DrawObject::Shape {
                shape_type: ShapeKind::Line,
                x,
                y,
                width,
                height,
                locked,
                ..
            } = selected[0]
            {
                if *locked {
                    None
                } else {
                    Some((Pos2::new(*x, *y), Pos2::new(*x + *width, *y + *height)))
                }
            } else {
                None
            }
        } else {
            None
        };
        let single_connector = if selected.len() == 1 {
            if let DrawObject::Connector { id, .. } = selected[0] {
                Some((id.clone(), connector_polyline(selected[0], &page.objects)))
            } else {
                None
            }
        } else {
            None
        };
        let single_text_id = if selected.len() == 1 {
            if let DrawObject::Text { id, .. } = selected[0] {
                Some(id.clone())
            } else {
                None
            }
        } else {
            None
        };
        let single_sticky_id = if selected.len() == 1 {
            if let DrawObject::StickyNote { id, .. } = selected[0] {
                Some(id.clone())
            } else {
                None
            }
        } else {
            None
        };
        let quick_dots = if selected.len() == 1
            && let DrawObject::Shape { id, locked, .. } = selected[0]
            && !*locked
        {
            let shape = selected[0];
            let sites = [
                ConnectionSite::Top,
                ConnectionSite::Right,
                ConnectionSite::Bottom,
                ConnectionSite::Left,
            ];
            let dots: Vec<(ConnectionSite, Pos2, Point2D)> = sites
                .iter()
                .map(|&site| {
                    let (pt, dir) = shape_connection_point(shape, site, None);
                    let dot_pt = pt + dir.to_vector() * 12.0;
                    (site, dot_pt.to_pos2(), pt)
                })
                .collect();
            Some((id.clone(), dots))
        } else {
            None
        };

        let has_shapes_selected = selected
            .iter()
            .any(|o| matches!(o, DrawObject::Shape { .. }));
        let any_locked = selected.iter().any(|o| o.is_locked());
        let all_locked = !selected.is_empty() && selected.iter().all(|o| o.is_locked());

        Self {
            frame,
            rect,
            single_line,
            single_connector,
            single_shape_quick_dots: quick_dots,
            single_text_id,
            single_sticky_id,
            is_single_selected: selected.len() == 1,
            has_shapes_selected,
            any_locked,
            all_locked,
        }
    }
}

/// Render garis panduan magnetik (Alignment Guides)
pub fn render_alignment_guides(
    painter: &Painter,
    guides: &[AlignmentGuide],
    page_to_screen: impl Fn(Pos2) -> Pos2,
) {
    if guides.is_empty() {
        return;
    }
    let guide_stroke = Stroke::new(1.3_f32, Color32::from_rgb(235, 0, 140));
    for guide in guides {
        match guide.orientation {
            crate::geometry::GuideOrientation::Horizontal => {
                let y = guide.position;
                let p1 = page_to_screen(Pos2::new(guide.min_span, y));
                let p2 = page_to_screen(Pos2::new(guide.max_span, y));
                painter.line_segment([p1, p2], guide_stroke);
                painter.circle_filled(p1, 2.5, Color32::from_rgb(235, 0, 140));
                painter.circle_filled(p2, 2.5, Color32::from_rgb(235, 0, 140));
            }
            crate::geometry::GuideOrientation::Vertical => {
                let x = guide.position;
                let p1 = page_to_screen(Pos2::new(x, guide.min_span));
                let p2 = page_to_screen(Pos2::new(x, guide.max_span));
                painter.line_segment([p1, p2], guide_stroke);
                painter.circle_filled(p1, 2.5, Color32::from_rgb(235, 0, 140));
                painter.circle_filled(p2, 2.5, Color32::from_rgb(235, 0, 140));
            }
        }
    }
}

/// Merender gizmo seleksi, handle transformasi, dan toolbar mengambang terkait
#[allow(clippy::too_many_arguments)]
pub fn render_selection_gizmo(
    painter: &Painter,
    ui: &mut Ui,
    page: &mut Page,
    state: &mut CanvasState,
    sel: &SelectionData,
    canvas_rect: Rect,
    pointer_pos: Option<Pos2>,
    page_to_screen: impl Fn(Pos2) -> Pos2,
    screen_to_page: impl Fn(Pos2) -> Pos2,
) {
    let palette = crate::app::theme::UiPalette::from_visuals(ui.visuals());
    let accent = palette.accent;
    let lang = state.language;

    if let Some((conn_id, Some(poly))) = &sel.single_connector
        && poly.len() >= 2
    {
        let is_conn_locked = page
            .objects
            .iter()
            .any(|o| o.id() == conn_id && o.is_locked());
        let handle_stroke = if is_conn_locked {
            Stroke::new(2.0_f32, palette.text_muted)
        } else {
            Stroke::new(2.0_f32, accent)
        };

        let highlight_col = if is_conn_locked {
            Color32::from_rgba_unmultiplied(
                palette.text_muted.r(),
                palette.text_muted.g(),
                palette.text_muted.b(),
                50,
            )
        } else {
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 50)
        };
        for i in 0..poly.len() - 1 {
            let p1 = page_to_screen(poly[i].to_pos2());
            let p2 = page_to_screen(poly[i + 1].to_pos2());
            painter.line_segment([p1, p2], Stroke::new(6.0_f32, highlight_col));
        }

        if is_conn_locked {
            let mid_idx = poly.len() / 2;
            let lock_pos = page_to_screen(poly[mid_idx].to_pos2());
            painter.circle(
                lock_pos,
                11.0,
                palette.bg_elevated,
                Stroke::new(1.5_f32, palette.danger),
            );
            crate::app::icons::paint_icon(
                painter,
                lock_pos,
                12.0,
                palette.danger,
                crate::app::icons::Icon::Lock,
            );
            if let Some(pos) = pointer_pos
                && (pos - lock_pos).length() <= 14.0
            {
                egui::show_tooltip(
                    ui.ctx(),
                    ui.layer_id(),
                    egui::Id::new("locked_conn_badge_tooltip"),
                    |ui| {
                        ui.label(lang.tr(
                            "Konektor terkunci. Tekan Ctrl+L atau gunakan bilah alat untuk membuka",
                            "Connector locked. Press Ctrl+L or use toolbar to unlock",
                        ));
                    },
                );
            }
        } else {
            // Start Handle di poly[0]
            let s_start = page_to_screen(poly[0].to_pos2());
            painter.circle(s_start, 6.5, Color32::WHITE, handle_stroke);
            painter.circle_filled(s_start, 3.0, accent);

            // End Handle di poly[last]
            let s_end = page_to_screen(poly[poly.len() - 1].to_pos2());
            painter.circle(s_end, 6.5, Color32::WHITE, handle_stroke);
            painter.circle_filled(s_end, 3.0, accent);

            // Waypoint handles di titik tikungan (Task 8.1, 8.3)
            for pt in poly.iter().take(poly.len() - 1).skip(1) {
                let s_cp = page_to_screen(pt.to_pos2());
                painter.circle(s_cp, 5.0, Color32::WHITE, handle_stroke);
                painter.circle_filled(s_cp, 2.5, accent);
            }

            // Midpoint ghost handles untuk menambah tikungan baru (Task 8.1, 8.2)
            let mid_stroke = Stroke::new(
                1.2_f32,
                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 180),
            );
            for i in 0..poly.len() - 1 {
                let mid = (poly[i] + poly[i + 1]) * 0.5;
                let s_mid = page_to_screen(mid.to_pos2());
                painter.circle(s_mid, 4.0, Color32::WHITE, mid_stroke);
                painter.circle_filled(s_mid, 1.5, accent);
            }

            // Task 8.1 & 8.3: Tooltip & kursor pada handle connector saat hover
            if let Some(pos) = pointer_pos
                && state.resize_corner.is_none()
                && !state.is_dragging_selection
            {
                let page_p = screen_to_page(pos);
                let handle_dist = 14.0 / state.zoom;
                if let Some((_seg_idx, _mid_pt)) =
                    hit_test_connector_midpoint(Point2D::new(page_p.x, page_p.y), poly, handle_dist)
                {
                    ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
                    egui::show_tooltip(
                        ui.ctx(),
                        ui.layer_id(),
                        egui::Id::new("connector_mid_tooltip"),
                        |ui| {
                            ui.label(lang.tr(
                                "Seret untuk menambah titik kontrol baru",
                                "Drag to add a control point",
                            ));
                        },
                    );
                } else if let Some(target) =
                    hit_test_connector_details(Point2D::new(page_p.x, page_p.y), poly, handle_dist)
                {
                    match target {
                        crate::geometry::ConnectorHitTarget::StartHandle
                        | crate::geometry::ConnectorHitTarget::EndHandle => {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            egui::show_tooltip(
                                ui.ctx(),
                                ui.layer_id(),
                                egui::Id::new("connector_end_tooltip"),
                                |ui| {
                                    ui.label(lang.tr(
                                        "Seret ujung untuk menyambung atau melepas jangkar",
                                        "Drag endpoint to attach or detach anchor",
                                    ));
                                },
                            );
                        }
                        crate::geometry::ConnectorHitTarget::ControlPoint(_) => {
                            ui.ctx().set_cursor_icon(CursorIcon::Grab);
                            egui::show_tooltip(
                                ui.ctx(),
                                ui.layer_id(),
                                egui::Id::new("connector_cp_tooltip"),
                                |ui| {
                                    ui.label("Titik Kontrol: Seret untuk memindahkan jalur. Klik ganda untuk menghapus.");
                                },
                            );
                        }
                        crate::geometry::ConnectorHitTarget::LineSegment(_) => {
                            ui.ctx().set_cursor_icon(CursorIcon::Crosshair);
                        }
                    }
                }
            }
        }

        // Floating Toolbar untuk Connector Terpilih (disembunyikan saat drag/resize agar tidak mengganggu mouse)
        if state.resize_corner.is_none() && !state.is_dragging_selection {
            render_floating_connector_toolbar(
                ui,
                page,
                state,
                conn_id,
                poly,
                canvas_rect,
                &page_to_screen,
            );
        }
    } else if let Some((line_start, line_end)) = sel.single_line {
        let s_start = page_to_screen(line_start);
        let s_end = page_to_screen(line_end);
        let handle_stroke = Stroke::new(2.0_f32, Color32::from_rgb(0, 114, 206));

        // Garis bantu seleksi antara titik awal (pusat) dan titik akhir
        painter.line_segment(
            [s_start, s_end],
            Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(0, 114, 206, 160)),
        );

        // Titik awal garis sebagai Pusat Rotasi (Pivot Anchor: lingkaran ganda)
        painter.circle(s_start, 7.0, Color32::WHITE, handle_stroke);
        painter.circle_filled(s_start, 3.5, Color32::from_rgb(0, 114, 206));

        // Titik akhir garis yang dapat dirotasi
        painter.circle(s_end, 6.5, Color32::WHITE, handle_stroke);

        // Tangkai & tombol rotasi (⟳) di ujung titik akhir garis
        let dir = s_end - s_start;
        let dir_norm = if dir.length() > 1e-3 {
            dir / dir.length()
        } else {
            Vec2::new(1.0, 0.0)
        };
        let rot_pos = s_end + dir_norm * 22.0;
        painter.line_segment([s_end + dir_norm * 6.5, rot_pos], handle_stroke);
        painter.circle(rot_pos, 7.5, Color32::WHITE, handle_stroke);
        painter.text(
            rot_pos,
            egui::Align2::CENTER_CENTER,
            "⟳",
            egui::FontId::proportional(11.0),
            Color32::from_rgb(0, 114, 206),
        );
    } else if let Some(frame) = &sel.frame {
        if state.editing_text_id.is_some() && state.editing_text_id == sel.single_text_id {
            return;
        }
        let mut handle_screen_map = HashMap::new();
        for h in &frame.handles {
            handle_screen_map.insert(h.kind, page_to_screen(h.pos.to_pos2()));
        }

        let s_nw = page_to_screen(frame.corners[0]);
        let s_ne = page_to_screen(frame.corners[1]);
        let s_se = page_to_screen(frame.corners[2]);
        let s_sw = page_to_screen(frame.corners[3]);
        let s_n = handle_screen_map[&TransformHandleKind::North];
        let s_e = handle_screen_map[&TransformHandleKind::East];
        let s_s = handle_screen_map[&TransformHandleKind::South];
        let s_w = handle_screen_map[&TransformHandleKind::West];
        let s_rot = handle_screen_map[&TransformHandleKind::Rotation];

        // Garis batas seleksi berotasi
        let box_stroke = if sel.all_locked {
            Stroke::new(1.5_f32, Color32::from_rgb(140, 150, 165))
        } else {
            Stroke::new(1.5_f32, Color32::from_rgb(0, 114, 206))
        };
        painter.line_segment([s_nw, s_ne], box_stroke);
        painter.line_segment([s_ne, s_se], box_stroke);
        painter.line_segment([s_se, s_sw], box_stroke);
        painter.line_segment([s_sw, s_nw], box_stroke);

        let active_handle_kind = state.resize_corner.and_then(|c| match c {
            ResizeCorner::NorthWest => Some(TransformHandleKind::NorthWest),
            ResizeCorner::North => Some(TransformHandleKind::North),
            ResizeCorner::NorthEast => Some(TransformHandleKind::NorthEast),
            ResizeCorner::East => Some(TransformHandleKind::East),
            ResizeCorner::SouthEast => Some(TransformHandleKind::SouthEast),
            ResizeCorner::South => Some(TransformHandleKind::South),
            ResizeCorner::SouthWest => Some(TransformHandleKind::SouthWest),
            ResizeCorner::West => Some(TransformHandleKind::West),
            ResizeCorner::Rotation => Some(TransformHandleKind::Rotation),
            _ => None,
        });
        let hovered_handle_kind = if state.resize_corner.is_none()
            && !state.is_dragging_selection
            && matches!(state.current_tool, ActiveTool::Lasso | ActiveTool::Shape(_))
            && !sel.all_locked
        {
            pointer_pos.and_then(|pos| {
                let page_p = screen_to_page(pos);
                hit_test_transform_handles(
                    &frame.handles,
                    Point2D::new(page_p.x, page_p.y),
                    14.0 / state.zoom,
                )
            })
        } else {
            None
        };

        if !sel.all_locked {
            let corner_stroke = Stroke::new(2.0_f32, accent);
            let accent_halo_active =
                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 65);
            let accent_halo_hover =
                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 45);

            // 4 Corner handles: Lingkaran dengan efek halo hover & aktif agar sangat interaktif
            for (kind, pos) in [
                (TransformHandleKind::NorthWest, s_nw),
                (TransformHandleKind::NorthEast, s_ne),
                (TransformHandleKind::SouthEast, s_se),
                (TransformHandleKind::SouthWest, s_sw),
            ] {
                let is_active = active_handle_kind == Some(kind);
                let is_hovered = hovered_handle_kind == Some(kind);
                if is_active {
                    painter.circle_filled(pos, 10.5, accent_halo_active);
                    painter.circle(
                        pos,
                        7.2,
                        accent,
                        Stroke::new(2.0_f32, palette.text_on_accent),
                    );
                } else if is_hovered {
                    painter.circle_filled(pos, 10.0, accent_halo_hover);
                    painter.circle(pos, 7.2, palette.bg_elevated, Stroke::new(2.4_f32, accent));
                } else {
                    painter.circle(pos, 6.0, palette.bg_elevated, corner_stroke);
                }
            }

            // 4 Edge handles: Persegi biru di tengah sisi dengan highlight hover & aktif
            for (kind, pos) in [
                (TransformHandleKind::North, s_n),
                (TransformHandleKind::East, s_e),
                (TransformHandleKind::South, s_s),
                (TransformHandleKind::West, s_w),
            ] {
                let is_active = active_handle_kind == Some(kind);
                let is_hovered = hovered_handle_kind == Some(kind);
                if is_active {
                    painter.rect_filled(
                        Rect::from_center_size(pos, Vec2::splat(15.0)),
                        3.0,
                        accent_halo_active,
                    );
                    let edge_rect = Rect::from_center_size(pos, Vec2::splat(11.0));
                    painter.rect_filled(edge_rect, 2.0, accent);
                    painter.rect_stroke(
                        edge_rect,
                        2.0,
                        Stroke::new(1.5_f32, palette.text_on_accent),
                        egui::StrokeKind::Outside,
                    );
                } else if is_hovered {
                    painter.rect_filled(
                        Rect::from_center_size(pos, Vec2::splat(14.0)),
                        2.5,
                        accent_halo_hover,
                    );
                    let edge_rect = Rect::from_center_size(pos, Vec2::splat(10.5));
                    painter.rect_filled(edge_rect, 1.5, accent);
                    painter.rect_stroke(
                        edge_rect,
                        1.5,
                        Stroke::new(1.3_f32, palette.text_on_accent),
                        egui::StrokeKind::Outside,
                    );
                } else {
                    let edge_rect = Rect::from_center_size(pos, Vec2::splat(9.0));
                    painter.rect_filled(edge_rect, 1.5, accent);
                    painter.rect_stroke(
                        edge_rect,
                        1.5,
                        Stroke::new(1.0_f32, palette.text_on_accent),
                        egui::StrokeKind::Outside,
                    );
                }
            }

            // 1 Rotation handle: Lingkaran menonjol di atas dengan ikon vector RotateCw
            painter.line_segment([s_n, s_rot], corner_stroke);
            let rot_active = active_handle_kind == Some(TransformHandleKind::Rotation);
            let rot_hover = hovered_handle_kind == Some(TransformHandleKind::Rotation);
            if rot_active || rot_hover {
                painter.circle_filled(
                    s_rot,
                    11.5,
                    if rot_active {
                        accent_halo_active
                    } else {
                        accent_halo_hover
                    },
                );
            }
            painter.circle(
                s_rot,
                if rot_active || rot_hover { 8.5 } else { 7.5 },
                if rot_active {
                    accent
                } else {
                    palette.bg_elevated
                },
                if rot_active {
                    Stroke::new(2.0_f32, palette.text_on_accent)
                } else {
                    corner_stroke
                },
            );
            crate::app::icons::paint_icon(
                painter,
                s_rot,
                10.0,
                if rot_active {
                    palette.text_on_accent
                } else {
                    accent
                },
                crate::app::icons::Icon::RotateCw,
            );
        }

        // Badge umpan balik ukuran/font secara langsung selama proses resize aktif
        if let Some(corner) = state.resize_corner
            && matches!(
                corner,
                ResizeCorner::NorthWest
                    | ResizeCorner::North
                    | ResizeCorner::NorthEast
                    | ResizeCorner::East
                    | ResizeCorner::SouthEast
                    | ResizeCorner::South
                    | ResizeCorner::SouthWest
                    | ResizeCorner::West
            )
        {
            let readout = if let Some(text_id) = &sel.single_text_id {
                page.objects.iter().find_map(|o| {
                    if o.id() == text_id
                        && let DrawObject::Text { font_size, .. } = o
                    {
                        Some(format!("{font_size:.0} pt"))
                    } else {
                        None
                    }
                })
            } else if sel.is_single_selected {
                page.objects.iter().find_map(|o| {
                    if state.selected_ids.iter().any(|id| id == o.id()) {
                        match o {
                            DrawObject::Equation { scale, .. } => {
                                Some(format!("{:.0}%", scale * 100.0))
                            }
                            DrawObject::Shape { width, height, .. }
                            | DrawObject::Image { width, height, .. }
                            | DrawObject::StickyNote { width, height, .. } => {
                                Some(format!("{:.0} × {:.0}", width.abs(), height.abs()))
                            }
                            _ => Some(format!(
                                "{:.0} × {:.0}",
                                frame.local_size.x, frame.local_size.y
                            )),
                        }
                    } else {
                        None
                    }
                })
            } else {
                Some(format!(
                    "{:.0} × {:.0}",
                    frame.local_size.x, frame.local_size.y
                ))
            };
            if let Some(label) = readout {
                let bottom_anchor = Pos2::new(
                    safe_clamp_x((s_sw.x + s_se.x) * 0.5, canvas_rect, 48.0),
                    (s_sw.y.max(s_se.y) + 22.0).clamp(
                        canvas_rect.top() + 18.0,
                        (canvas_rect.bottom() - 18.0).max(canvas_rect.top() + 18.0),
                    ),
                );
                let pill_rect = Rect::from_center_size(bottom_anchor, Vec2::new(84.0, 22.0));
                painter.rect(
                    pill_rect,
                    6.0,
                    palette.bg_elevated,
                    Stroke::new(1.0_f32, palette.border_subtle),
                    egui::StrokeKind::Outside,
                );
                painter.text(
                    pill_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    label,
                    egui::FontId::monospace(11.0),
                    palette.text_primary,
                );
            }
        }

        // Kursor dinamis saat hover di atas handle seleksi
        if let Some(pos) = pointer_pos {
            let page_p = screen_to_page(pos);
            if let Some(corner) = state.resize_corner {
                match corner {
                    ResizeCorner::Rotation => ui.ctx().set_cursor_icon(CursorIcon::Crosshair),
                    ResizeCorner::North | ResizeCorner::South => {
                        ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical)
                    }
                    ResizeCorner::East | ResizeCorner::West => {
                        ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal)
                    }
                    ResizeCorner::NorthWest | ResizeCorner::SouthEast => {
                        ui.ctx().set_cursor_icon(CursorIcon::ResizeNwSe)
                    }
                    ResizeCorner::NorthEast | ResizeCorner::SouthWest => {
                        ui.ctx().set_cursor_icon(CursorIcon::ResizeNeSw)
                    }
                    ResizeCorner::LineStart | ResizeCorner::LineEnd => {
                        ui.ctx().set_cursor_icon(CursorIcon::Crosshair)
                    }
                    ResizeCorner::ConnectorStart | ResizeCorner::ConnectorEnd => {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand)
                    }
                    ResizeCorner::ConnectorControl(_) => ui.ctx().set_cursor_icon(CursorIcon::Grab),
                    ResizeCorner::QuickDiagramDot(_) => {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand)
                    }
                }
            } else if state.is_dragging_selection {
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            } else if matches!(state.current_tool, ActiveTool::Lasso | ActiveTool::Shape(_))
                && !sel.all_locked
            {
                let handle_dist = 14.0 / state.zoom;
                if let Some(h_kind) = hit_test_transform_handles(
                    &frame.handles,
                    Point2D::new(page_p.x, page_p.y),
                    handle_dist,
                ) {
                    match h_kind {
                        TransformHandleKind::Rotation => {
                            ui.ctx().set_cursor_icon(CursorIcon::Crosshair)
                        }
                        TransformHandleKind::North | TransformHandleKind::South => {
                            ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical)
                        }
                        TransformHandleKind::East | TransformHandleKind::West => {
                            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal)
                        }
                        TransformHandleKind::NorthWest | TransformHandleKind::SouthEast => {
                            ui.ctx().set_cursor_icon(CursorIcon::ResizeNwSe)
                        }
                        TransformHandleKind::NorthEast | TransformHandleKind::SouthWest => {
                            ui.ctx().set_cursor_icon(CursorIcon::ResizeNeSw)
                        }
                    }
                } else if sel.rect.map(|r| r.contains(page_p)).unwrap_or(false) {
                    ui.ctx().set_cursor_icon(CursorIcon::Grab);
                }
            }
        }

        // Locked Badge tunggal bila ada objek terkunci yang sedang dipilih
        if sel.any_locked {
            let lock_pos = s_ne + Vec2::new(12.0, -12.0);
            painter.circle(
                lock_pos,
                11.0,
                palette.bg_elevated,
                Stroke::new(1.5_f32, palette.danger),
            );
            crate::app::icons::paint_icon(
                painter,
                lock_pos,
                12.0,
                palette.danger,
                crate::app::icons::Icon::Lock,
            );
            if let Some(pos) = pointer_pos
                && (pos - lock_pos).length() <= 14.0
            {
                egui::show_tooltip(
                    ui.ctx(),
                    ui.layer_id(),
                    egui::Id::new("locked_shape_badge_tooltip"),
                    |ui| {
                        let msg = lang.tr(
                            "Terkunci: Tidak dapat digeser atau diubah ukurannya. Tekan Ctrl+L atau gunakan toolbar untuk membuka kunci",
                            "Locked: Cannot move or resize. Press Ctrl+L or use toolbar to unlock",
                        );
                        ui.label(msg);
                    },
                );
            }
        }

        // Sembunyikan toolbar mengambang saat sedang menyeret/me-resize agar fokus tetap pada kursor
        let is_transforming = state.resize_corner.is_some() || state.is_dragging_selection;

        // Panel Gaya Melayang untuk Bentuk
        if sel.has_shapes_selected && !is_transforming {
            render_floating_shape_toolbar(
                ui,
                page,
                state,
                s_nw,
                s_ne,
                s_se,
                s_rot,
                canvas_rect,
                sel.all_locked,
            );
        }

        // Panel Gaya Melayang untuk Teks & Catatan Tempel
        if state.editing_text_id.is_none() && !is_transforming {
            if let Some(text_id) = &sel.single_text_id {
                let s_top_mid = Pos2::new((s_nw.x + s_ne.x) * 0.5, s_nw.y.min(s_ne.y));
                render_floating_text_toolbar(
                    ui,
                    page,
                    state,
                    text_id,
                    s_top_mid,
                    canvas_rect,
                    sel.all_locked,
                );
            } else if let Some(sticky_id) = &sel.single_sticky_id {
                let s_top_mid = Pos2::new((s_nw.x + s_ne.x) * 0.5, s_nw.y.min(s_ne.y));
                render_floating_text_toolbar(
                    ui,
                    page,
                    state,
                    sticky_id,
                    s_top_mid,
                    canvas_rect,
                    sel.all_locked,
                );
            }
        }

        // Task 9.1: Visual feedback 4 titik tepi (Quick Diagramming edge dots)
        if let Some((_source_id, dots)) = &sel.single_shape_quick_dots {
            let dot_stroke = Stroke::new(1.8_f32, accent);
            let accent_halo =
                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 40);
            let hover_p = pointer_pos.map(&screen_to_page);
            for &(site, dpos, _) in dots {
                let s_dot = page_to_screen(dpos);
                let is_hovered = hover_p.is_some_and(|p| (p - dpos).length() <= 14.0 / state.zoom);

                if is_hovered {
                    painter.circle(s_dot, 10.0, accent_halo, Stroke::NONE);
                    painter.circle(
                        s_dot,
                        8.5,
                        palette.accent_soft_bg,
                        Stroke::new(2.2_f32, accent),
                    );
                    crate::app::icons::paint_icon(
                        painter,
                        s_dot,
                        10.0,
                        accent,
                        crate::app::icons::Icon::Plus,
                    );
                    egui::show_tooltip(
                        ui.ctx(),
                        ui.layer_id(),
                        egui::Id::new(format!("quick_diagram_tooltip_{:?}", site)),
                        |ui| {
                            let msg = lang.tr(
                                "Diagram Cepat: Ketuk untuk membuat bentuk terhubung, seret untuk menarik konektor",
                                "Quick Diagram: Click to add connected shape, drag to draw connector",
                            );
                            ui.label(msg);
                        },
                    );
                } else {
                    painter.circle(s_dot, 7.0, palette.bg_elevated, dot_stroke);
                    painter.circle_filled(s_dot, 2.5, accent);
                }
            }
        }
    }
}
