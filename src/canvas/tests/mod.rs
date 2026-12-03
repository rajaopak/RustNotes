mod equation_cache_tests;
mod eraser_laser_tests;
mod interaction_diagram_tests;
mod sampling_track2_tests;
mod state_undo_tests;
mod text_resize_tests;

use crate::canvas::*;
use crate::model::{
    ColorData, DrawObject, FontFamilyPreset, Page, PageTemplate, ShapeKind, StrokePoint,
    StrokeStyle, TextAlign,
};
use eframe::egui::{Color32, Pos2, Vec2};

pub(super) fn make_test_page() -> Page {
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "p1".to_string();
    page.objects.push(DrawObject::Shape {
        id: "s1".to_string(),
        shape_type: ShapeKind::Rectangle,
        x: 100.0,
        y: 100.0,
        width: 50.0,
        height: 50.0,
        color: ColorData::from(Color32::RED),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    });
    page.objects.push(DrawObject::Text {
        id: "t1".to_string(),
        x: 200.0,
        y: 200.0,
        text: "Hello".to_string(),
        font_size: 16.0,
        color: ColorData::from(Color32::BLACK),
        rotation: 0.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
    });
    page
}

pub(super) fn step_test_canvas(
    ctx: &eframe::egui::Context,
    page: &mut Page,
    state: &mut CanvasState,
    events: Vec<eframe::egui::Event>,
) -> Pos2 {
    let mut origin = Pos2::ZERO;
    let input = eframe::egui::RawInput {
        screen_rect: Some(eframe::egui::Rect::from_min_size(
            Pos2::ZERO,
            Vec2::new(1200.0, 1200.0),
        )),
        events,
        ..Default::default()
    };
    let _ = ctx.run(input, |ctx| {
        eframe::egui::CentralPanel::default()
            .frame(eframe::egui::Frame::NONE)
            .show(ctx, |ui| {
                origin = ui.next_widget_position();
                let _ = render_page_canvas(ui, page, state);
            });
    });
    origin
}

pub(super) fn step_two_pages_vertical(
    ctx: &eframe::egui::Context,
    page1: &mut Page,
    page2: &mut Page,
    state: &mut CanvasState,
    events: Vec<eframe::egui::Event>,
) -> (Pos2, Pos2, eframe::egui::FullOutput) {
    let mut origin1 = Pos2::ZERO;
    let mut origin2 = Pos2::ZERO;
    let output = ctx.run(
        eframe::egui::RawInput {
            screen_rect: Some(eframe::egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1000.0, 2000.0),
            )),
            events,
            ..Default::default()
        },
        |ctx| {
            eframe::egui::CentralPanel::default()
                .frame(eframe::egui::Frame::NONE)
                .show(ctx, |ui| {
                    let r1 = render_page_canvas(ui, page1, state);
                    origin1 = r1.rect.min;
                    ui.add_space(16.0);
                    let r2 = render_page_canvas(ui, page2, state);
                    origin2 = r2.rect.min;
                });
        },
    );
    (origin1, origin2, output)
}

pub(super) fn collect_circle_shapes(
    shape: &eframe::egui::Shape,
    out: &mut Vec<eframe::egui::epaint::CircleShape>,
) {
    match shape {
        eframe::egui::Shape::Circle(c) => out.push(*c),
        eframe::egui::Shape::Vec(children) => {
            for child in children {
                collect_circle_shapes(child, out);
            }
        }
        _ => {}
    }
}

pub(super) fn make_box_with_diagonals(prefix: &str) -> Vec<DrawObject> {
    let black = ColorData {
        r: 20,
        g: 22,
        b: 28,
        a: 255,
    };
    vec![
        DrawObject::Shape {
            id: format!("{prefix}-rect"),
            shape_type: ShapeKind::Rectangle,
            x: 200.0,
            y: 80.0,
            width: 160.0,
            height: 100.0,
            color: black.clone(),
            stroke_width: 2.0,
            fill: None,
            rotation: 0.0,
            corner_radius: 0.0,
            label: None,
            locked: false,
            curve_points: Vec::new(),
        },
        DrawObject::Stroke {
            id: format!("{prefix}-diag1"),
            points: vec![
                StrokePoint {
                    x: 200.0,
                    y: 80.0,
                    pressure: 1.0,
                },
                StrokePoint {
                    x: 360.0,
                    y: 180.0,
                    pressure: 1.0,
                },
            ],
            color: black.clone(),
            width: 2.0,
            is_highlighter: false,
            style: StrokeStyle::Solid,
        },
        DrawObject::Stroke {
            id: format!("{prefix}-diag2"),
            points: vec![
                StrokePoint {
                    x: 360.0,
                    y: 80.0,
                    pressure: 1.0,
                },
                StrokePoint {
                    x: 200.0,
                    y: 180.0,
                    pressure: 1.0,
                },
            ],
            color: black,
            width: 2.0,
            is_highlighter: false,
            style: StrokeStyle::Solid,
        },
    ]
}

pub(super) fn collect_mesh_vertex_colors(
    shape: &eframe::egui::Shape,
    out: &mut Vec<eframe::egui::Color32>,
) {
    match shape {
        eframe::egui::Shape::Mesh(mesh) => {
            for v in &mesh.vertices {
                out.push(v.color);
            }
        }
        eframe::egui::Shape::Vec(children) => {
            for child in children {
                collect_mesh_vertex_colors(child, out);
            }
        }
        _ => {}
    }
}
