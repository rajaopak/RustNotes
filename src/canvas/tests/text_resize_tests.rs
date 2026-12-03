use super::*;
use crate::canvas::*;
use crate::model::{
    ColorData, ConnectorEnd, ConnectorRoute, ConnectorStyle, DrawObject, FontFamilyPreset, Page,
    PageTemplate, Point2D, ShapeKind, StrokePoint, StrokeStyle, TextAlign,
};
use eframe::egui::{Color32, Pos2, Vec2};

#[test]
fn test_all_draw_objects_resize_audit_no_errors() {
    let ctx = eframe::egui::Context::default();
    let run_drag = |ctx: &eframe::egui::Context,
                    page: &mut Page,
                    state: &mut CanvasState,
                    start_page: Pos2,
                    end_page: Pos2| {
        let origin = step_test_canvas(ctx, page, state, vec![]);
        let s = origin + start_page.to_vec2();
        let e = origin + end_page.to_vec2();
        step_test_canvas(
            ctx,
            page,
            state,
            vec![
                eframe::egui::Event::PointerMoved(s),
                eframe::egui::Event::PointerButton {
                    pos: s,
                    button: eframe::egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ],
        );
        step_test_canvas(ctx, page, state, vec![eframe::egui::Event::PointerMoved(e)]);
        step_test_canvas(
            ctx,
            page,
            state,
            vec![eframe::egui::Event::PointerButton {
                pos: e,
                button: eframe::egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
        );
    };

    // 1. Shape::Rectangle: melewati titik minimum lalu balik keluar dalam 1 drag -> rasio aspek 2:1 tetap utuh berkat snapshot
    {
        let mut page = Page::new(PageTemplate::Blank);
        page.id = "audit-rect".into();
        page.objects.push(DrawObject::Shape {
            id: "r1".into(),
            shape_type: ShapeKind::Rectangle,
            x: 100.0,
            y: 100.0,
            width: 120.0,
            height: 60.0,
            color: ColorData::from(Color32::BLACK),
            stroke_width: 2.0,
            fill: None,
            rotation: 0.0,
            corner_radius: 0.0,
            label: None,
            locked: false,
            curve_points: Vec::new(),
        });
        let mut state = CanvasState {
            current_tool: ActiveTool::Lasso,
            zoom: 1.0,
            selected_ids: vec!["r1".into()],
            ..Default::default()
        };
        let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
        let p_se = origin + Vec2::new(220.0, 160.0);
        let p_past_min = origin + Vec2::new(50.0, 50.0);
        let p_restore = origin + Vec2::new(340.0, 220.0);
        step_test_canvas(
            &ctx,
            &mut page,
            &mut state,
            vec![
                eframe::egui::Event::PointerMoved(p_se),
                eframe::egui::Event::PointerButton {
                    pos: p_se,
                    button: eframe::egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ],
        );
        step_test_canvas(
            &ctx,
            &mut page,
            &mut state,
            vec![eframe::egui::Event::PointerMoved(p_past_min)],
        );
        step_test_canvas(
            &ctx,
            &mut page,
            &mut state,
            vec![eframe::egui::Event::PointerMoved(p_restore)],
        );
        step_test_canvas(
            &ctx,
            &mut page,
            &mut state,
            vec![eframe::egui::Event::PointerButton {
                pos: p_restore,
                button: eframe::egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
        );
        if let DrawObject::Shape { width, height, .. } = &page.objects[0] {
            assert!((width / height - 2.0).abs() < 1e-3);
            assert!((width - 240.0).abs() < 1e-2);
        }
    }

    // 2. Shape::Curve: curve_points ikut terskala saat bounding box di-resize
    {
        let mut page = Page::new(PageTemplate::Blank);
        page.id = "audit-curve".into();
        page.objects.push(DrawObject::Shape {
            id: "c1".into(),
            shape_type: ShapeKind::Curve,
            x: 100.0,
            y: 100.0,
            width: 100.0,
            height: 60.0,
            color: ColorData::from(Color32::BLUE),
            stroke_width: 2.0,
            fill: None,
            rotation: 0.0,
            corner_radius: 0.0,
            label: None,
            locked: false,
            curve_points: vec![
                Point2D::new(100.0, 100.0),
                Point2D::new(150.0, 130.0),
                Point2D::new(200.0, 160.0),
            ],
        });
        let mut state = CanvasState {
            current_tool: ActiveTool::Lasso,
            zoom: 1.0,
            selected_ids: vec!["c1".into()],
            ..Default::default()
        };
        let frame = crate::canvas::gizmo::SelectionData::compute(&page, &state)
            .frame
            .unwrap();
        let se = frame.corners[2];
        let nw = frame.corners[0];
        run_drag(&ctx, &mut page, &mut state, se, nw + (se - nw) * 2.0);
        if let DrawObject::Shape { curve_points, .. } = &page.objects[0] {
            assert!(curve_points[2].x > 280.0 && curve_points[2].y > 200.0);
        }
    }

    // 3. Flipped RightTriangle (width negatif): tanda negatif tetap terjaga (tidak ter-unflip)
    {
        let mut page = Page::new(PageTemplate::Blank);
        page.id = "audit-flipped".into();
        page.objects.push(DrawObject::Shape {
            id: "rt1".into(),
            shape_type: ShapeKind::RightTriangle,
            x: 200.0,
            y: 100.0,
            width: -80.0,
            height: 60.0,
            color: ColorData::from(Color32::BLACK),
            stroke_width: 2.0,
            fill: None,
            rotation: 0.0,
            corner_radius: 0.0,
            label: None,
            locked: false,
            curve_points: Vec::new(),
        });
        let mut state = CanvasState {
            current_tool: ActiveTool::Lasso,
            zoom: 1.0,
            selected_ids: vec!["rt1".into()],
            ..Default::default()
        };
        let frame = crate::canvas::gizmo::SelectionData::compute(&page, &state)
            .frame
            .unwrap();
        let se = frame.corners[2];
        let nw = frame.corners[0];
        run_drag(&ctx, &mut page, &mut state, se, nw + (se - nw) * 1.5);
        if let DrawObject::Shape { width, .. } = &page.objects[0] {
            assert!(
                *width < -100.0,
                "Negative flip width must remain negative, got {width}"
            );
        }
    }

    // 4. Image berotasi + StickyNote berotasi + Equation berotasi
    {
        let mut page = Page::new(PageTemplate::Blank);
        page.id = "audit-rotated".into();
        page.objects.push(DrawObject::Image {
            id: "img1".into(),
            asset_id: "missing".into(),
            x: 120.0,
            y: 120.0,
            width: 100.0,
            height: 80.0,
            rotation: 0.5,
            lock_aspect: true,
        });
        let mut state = CanvasState {
            current_tool: ActiveTool::Lasso,
            zoom: 1.0,
            selected_ids: vec!["img1".into()],
            ..Default::default()
        };
        let frame = crate::canvas::gizmo::SelectionData::compute(&page, &state)
            .frame
            .unwrap();
        let se = frame.corners[2];
        let nw = frame.corners[0];
        run_drag(&ctx, &mut page, &mut state, se, nw + (se - nw) * 1.5);
        if let DrawObject::Image { width, height, .. } = &page.objects[0] {
            assert!(*width >= 140.0 && (*width / *height - 1.25).abs() < 1e-2);
        }

        page.objects[0] = DrawObject::StickyNote {
            id: "sn1".into(),
            x: 120.0,
            y: 120.0,
            width: 160.0,
            height: 120.0,
            text: "Note".into(),
            color: ColorData::from(Color32::YELLOW),
            text_color: ColorData::from(Color32::BLACK),
            font_size: 16.0,
            font_family: FontFamilyPreset::SansSerif,
            bold: false,
            italic: false,
            alignment: TextAlign::Left,
            rotation: 0.4,
        };
        state.selected_ids = vec!["sn1".into()];
        let f_sn = crate::canvas::gizmo::SelectionData::compute(&page, &state)
            .frame
            .unwrap();
        let e_handle = f_sn
            .handles
            .iter()
            .find(|h| h.kind == crate::geometry::TransformHandleKind::East)
            .unwrap()
            .pos
            .to_pos2();
        let e_out = e_handle + Vec2::new(40.0 * 0.4_f32.cos(), 40.0 * 0.4_f32.sin());
        run_drag(&ctx, &mut page, &mut state, e_handle, e_out);
        if let DrawObject::StickyNote {
            width, font_size, ..
        } = &page.objects[0]
        {
            assert!(*width > 180.0);
            assert!(
                (*font_size - 16.0).abs() < 1e-3,
                "Edge resize on StickyNote must keep font_size stable"
            );
        }

        page.objects[0] = DrawObject::Equation {
            id: "eq1".into(),
            x: 140.0,
            y: 140.0,
            latex: r"\frac{a}{b}".into(),
            font_size: 22.0,
            scale: 1.0,
            color: ColorData::from(Color32::BLACK),
            rotation: 0.35,
            locked: false,
        };
        state.selected_ids = vec!["eq1".into()];
        let f_eq = crate::canvas::gizmo::SelectionData::compute(&page, &state)
            .frame
            .unwrap();
        let eq_se = f_eq.corners[2];
        let eq_nw = f_eq.corners[0];
        run_drag(
            &ctx,
            &mut page,
            &mut state,
            eq_se,
            eq_nw + (eq_se - eq_nw) * 1.8,
        );
        if let DrawObject::Equation { scale, .. } = &page.objects[0] {
            assert!(
                (*scale - 1.8).abs() < 0.2,
                "Expected ~1.8 scale, got {scale}"
            );
        }
    }

    // 5. Multi-selection Stroke + Locked Connector: Stroke terskala mulus, Connector terkunci tidak tersentuh
    {
        let mut page = Page::new(PageTemplate::Blank);
        page.id = "audit-multi-lock".into();
        page.objects.push(DrawObject::Stroke {
            id: "st1".into(),
            points: vec![
                StrokePoint::new(100.0, 100.0, 1.0),
                StrokePoint::new(200.0, 150.0, 1.0),
            ],
            color: ColorData::from(Color32::BLACK),
            width: 3.0,
            is_highlighter: false,
            style: StrokeStyle::Solid,
        });
        let locked_conn = DrawObject::Connector {
            id: "c-lock".into(),
            start: ConnectorEnd::Free { x: 120.0, y: 120.0 },
            end: ConnectorEnd::Free { x: 180.0, y: 140.0 },
            route: ConnectorRoute::Straight,
            control_points: Vec::new(),
            style: ConnectorStyle::default(),
            locked: true,
        };
        page.objects.push(locked_conn.clone());
        let mut state = CanvasState {
            current_tool: ActiveTool::Lasso,
            zoom: 1.0,
            selected_ids: vec!["st1".into(), "c-lock".into()],
            ..Default::default()
        };
        let b = crate::canvas::gizmo::SelectionData::compute(&page, &state)
            .rect
            .unwrap();
        run_drag(
            &ctx,
            &mut page,
            &mut state,
            b.right_bottom(),
            b.left_top() + b.size() * 2.0,
        );
        if let DrawObject::Stroke { points, .. } = &page.objects[0] {
            assert!(points[1].x > 260.0);
        }
        assert_eq!(
            page.objects[1], locked_conn,
            "Locked connector inside multi-selection must stay untouched"
        );
    }
}

#[test]
fn test_text_alignment_left_center_right_stays_inside_box_never_offside_left() {
    use crate::canvas::primitives::draw_non_stroke_object;

    let ctx = eframe::egui::Context::default();
    ctx.set_fonts(crate::model::build_app_font_definitions());

    for rot in [0.0_f32, 0.45_f32] {
        let mut left_min_xs = std::collections::HashMap::new();
        let mut row1_ranges = std::collections::HashMap::new();
        let mut row2_ranges = std::collections::HashMap::new();

        for align in [TextAlign::Left, TextAlign::Center, TextAlign::Right] {
            let txt = DrawObject::Text {
                id: format!("align-{align:?}"),
                x: 200.0,
                y: 150.0,
                text: "Wide Header Line\nHi".to_string(),
                font_size: 20.0,
                color: ColorData::from(Color32::BLACK),
                rotation: rot,
                font_family: FontFamilyPreset::SansSerif,
                bold: false,
                italic: false,
                alignment: align,
            };
            let out = ctx.run(
                eframe::egui::RawInput {
                    screen_rect: Some(eframe::egui::Rect::from_min_size(
                        Pos2::ZERO,
                        Vec2::new(800.0, 600.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    eframe::egui::CentralPanel::default()
                        .frame(eframe::egui::Frame::NONE)
                        .show(ctx, |ui| {
                            draw_non_stroke_object(
                                ui.painter(),
                                &txt,
                                std::slice::from_ref(&txt),
                                |p| p,
                                1.0,
                                |_| None,
                            );
                        });
                },
            );

            fn find_text_shape(
                shape: &eframe::egui::Shape,
            ) -> Option<eframe::egui::epaint::TextShape> {
                match shape {
                    eframe::egui::Shape::Text(ts) => Some(ts.clone()),
                    eframe::egui::Shape::Vec(v) => v.iter().find_map(find_text_shape),
                    _ => None,
                }
            }

            let ts = out
                .shapes
                .iter()
                .find_map(|c| find_text_shape(&c.shape))
                .expect("Must emit TextShape");

            if rot.abs() < 1e-4 {
                let min_x = ts.pos.x + ts.galley.rect.min.x;
                assert!(
                    min_x >= 199.5,
                    "Alignment {align:?} must stay >= x=200 (never offside left!), got min_x={min_x}"
                );
                left_min_xs.insert(format!("{align:?}"), min_x);

                assert_eq!(ts.galley.rows.len(), 2);
                let r0 = ts.galley.rows[0].rect;
                let r1 = ts.galley.rows[1].rect;
                row1_ranges.insert(
                    format!("{align:?}"),
                    (ts.pos.x + r0.min.x, ts.pos.x + r0.max.x),
                );
                row2_ranges.insert(
                    format!("{align:?}"),
                    (ts.pos.x + r1.min.x, ts.pos.x + r1.max.x),
                );
            } else {
                // Terrotasi: pos utama berada di sepanjang vektor tepi atas kotak (dx = cos*offset, dy = sin*offset)
                assert!(ts.pos.x.is_finite() && ts.pos.y.is_finite());
                if align != TextAlign::Left {
                    assert!(
                        ts.pos.x > 200.0 && ts.pos.y > 150.0,
                        "Rotated {align:?} anchor must shift forward along rotated top edge, got {:?}",
                        ts.pos
                    );
                }
            }
        }

        if rot.abs() < 1e-4 {
            let l_x = left_min_xs["Left"];
            let c_x = left_min_xs["Center"];
            let r_x = left_min_xs["Right"];
            assert!(
                c_x >= l_x && r_x >= c_x,
                "Expected Left <= Center <= Right box position: L={l_x}, C={c_x}, R={r_x}"
            );

            // Multi-line alignment checks inside the box:
            let (c1_min, c1_max) = row1_ranges["Center"];
            let (c2_min, c2_max) = row2_ranges["Center"];
            let c1_mid = (c1_min + c1_max) * 0.5;
            let c2_mid = (c2_min + c2_max) * 0.5;
            assert!(
                (c1_mid - c2_mid).abs() < 1.5 && c2_min >= 199.5,
                "Centered line 2 must align around line 1's center ({c1_mid} vs {c2_mid}) without going offside left"
            );

            let (_r1_min, r1_max) = row1_ranges["Right"];
            let (r2_min, r2_max) = row2_ranges["Right"];
            assert!(
                (r1_max - r2_max).abs() < 1.5 && r2_min >= 199.5,
                "Right-aligned line 2 must match line 1's right edge ({r1_max} vs {r2_max}) without going offside left"
            );
        }
    }
}

#[test]
fn test_text_initialization_has_no_border_no_gizmo_and_no_placeholder_hint() {
    let ctx = eframe::egui::Context::default();
    ctx.set_fonts(crate::model::build_app_font_definitions());
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "text-init-clean".to_string();
    let mut state = CanvasState {
        current_tool: ActiveTool::Text,
        zoom: 1.0,
        ..Default::default()
    };

    let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    let click_pos = origin + Vec2::new(220.0, 180.0);

    // Klik kanvas dengan tool Text untuk menginisialisasi objek teks baru
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(click_pos),
            eframe::egui::Event::PointerButton {
                pos: click_pos,
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
            eframe::egui::Event::PointerButton {
                pos: click_pos,
                button: eframe::egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            },
        ],
    );

    assert_eq!(page.objects.len(), 1);
    assert!(state.editing_text_id.is_some());

    // Render frame berikutnya dalam kondisi aktif menginisialisasi/mengetik teks kosong
    let out = ctx.run(
        eframe::egui::RawInput {
            screen_rect: Some(eframe::egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1200.0, 1200.0),
            )),
            ..Default::default()
        },
        |ctx| {
            eframe::egui::CentralPanel::default()
                .frame(eframe::egui::Frame::NONE)
                .show(ctx, |ui| {
                    let _ = render_page_canvas(ui, &mut page, &mut state);
                });
        },
    );

    let accent = Color32::from_rgb(0, 114, 206);
    fn check_shape_clean(shape: &eframe::egui::Shape, accent: Color32, page_origin: Pos2) {
        match shape {
            eframe::egui::Shape::Rect(r) => {
                // Pastikan tidak ada stroke kotak border biru editor di area kanvas (floating toolbar di atas y<100 tetap diperbolehkan)
                if r.rect.min.y >= page_origin.y + 40.0 {
                    assert_ne!(
                        r.stroke.color, accent,
                        "Inline text initialization must not render blue border rect, found {:?}",
                        r
                    );
                    assert!(
                        !(r.stroke.color.b() > 180
                            && r.stroke.color.r() < 40
                            && r.stroke.width > 0.0),
                        "Inline text initialization must not render any blue border stroke"
                    );
                }
            }
            eframe::egui::Shape::LineSegment { stroke, points } => {
                if points[0].y >= page_origin.y + 40.0 {
                    assert_ne!(
                        stroke.color, accent,
                        "Gizmo selection box border must stay hidden while editing newly initialized text"
                    );
                }
            }
            eframe::egui::Shape::Text(ts) => {
                let txt = ts.galley.job.text.as_str();
                assert!(
                    !txt.contains("Ketik teks"),
                    "Placeholder 'Ketik teks di sini...' must be removed, found '{txt}'"
                );
            }
            eframe::egui::Shape::Vec(v) => {
                for s in v {
                    check_shape_clean(s, accent, page_origin);
                }
            }
            _ => {}
        }
    }

    for clipped in &out.shapes {
        check_shape_clean(&clipped.shape, accent, origin);
    }
}

#[test]
fn test_all_text_settings_font_bold_italic_color_size_alignment_work_end_to_end() {
    use crate::canvas::primitives::draw_non_stroke_object;

    let defs = crate::model::build_app_font_definitions();
    let has_fam = |f: &eframe::egui::FontFamily| defs.families.contains_key(f);

    let (serif_reg, faux_reg) = FontFamilyPreset::Serif.resolve_egui_font_family(false, has_fam);
    assert!(!faux_reg);
    let (sans_reg, _) = FontFamilyPreset::SansSerif.resolve_egui_font_family(false, has_fam);
    assert_ne!(
        serif_reg, sans_reg,
        "Serif font family must differ from SansSerif when system fonts are registered"
    );

    let (serif_bold, _) = FontFamilyPreset::Serif.resolve_egui_font_family(true, has_fam);
    assert_ne!(serif_bold, serif_reg);

    // Fallback aman bila Context::default() tidak memuat custom fonts
    let (fallback_fam, fallback_faux) =
        FontFamilyPreset::Serif.resolve_egui_font_family(true, |_| false);
    assert_eq!(fallback_fam, eframe::egui::FontFamily::Proportional);
    assert!(fallback_faux);

    // Uji render kanvas penuh untuk Serif + Bold + Italic + Center + Custom Color + 32pt
    let ctx = eframe::egui::Context::default();
    ctx.set_fonts(defs);
    let custom_col = Color32::from_rgb(180, 40, 220);
    let txt = DrawObject::Text {
        id: "t-styled".into(),
        x: 100.0,
        y: 100.0,
        text: "Styled Serif Text".into(),
        font_size: 32.0,
        color: ColorData::from(custom_col),
        rotation: 0.0,
        font_family: FontFamilyPreset::Serif,
        bold: true,
        italic: true,
        alignment: TextAlign::Center,
    };

    let out = ctx.run(
        eframe::egui::RawInput {
            screen_rect: Some(eframe::egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(600.0, 400.0),
            )),
            ..Default::default()
        },
        |ctx| {
            eframe::egui::CentralPanel::default()
                .frame(eframe::egui::Frame::NONE)
                .show(ctx, |ui| {
                    draw_non_stroke_object(
                        ui.painter(),
                        &txt,
                        std::slice::from_ref(&txt),
                        |p| p,
                        1.0,
                        |_| None,
                    );
                });
        },
    );

    fn find_ts(shape: &eframe::egui::Shape) -> Option<eframe::egui::epaint::TextShape> {
        match shape {
            eframe::egui::Shape::Text(ts) => Some(ts.clone()),
            eframe::egui::Shape::Vec(v) => v.iter().find_map(find_ts),
            _ => None,
        }
    }
    let ts = out.shapes.iter().find_map(|c| find_ts(&c.shape)).unwrap();
    let fmt = &ts.galley.job.sections[0].format;
    assert_eq!(fmt.font_id.size, 32.0);
    assert_eq!(fmt.font_id.family, serif_bold);
    assert!(fmt.italics);
    assert_eq!(fmt.color, custom_col);
    assert_eq!(ts.galley.job.halign, eframe::egui::Align::Center);
}

#[test]
fn test_equation_modal_preview_renders_graph_geometry_and_table() {
    let ctx = egui::Context::default();
    let cases = [
        (
            "graph",
            "\\begin{axis}[title={Parabola}, grid=major, axis lines=middle]\n\\addplot[blue, domain=-2:2]{x^2};\n\\end{axis}",
        ),
        (
            "graph3d",
            "\\documentclass{article}\n\\usepackage{pgfplots}\n\\begin{document}\n\\begin{tikzpicture}\n  \\begin{axis}[domain=-1:1,y domain=-1:1]\n    \\addplot3[surf] {x*y*exp(x+2*y-9*x^2-9*y^2)};\n  \\end{axis}\n\\end{tikzpicture}\n\\end{document}",
        ),
        (
            "geometry",
            "\\begin{tikzpicture}\n\\filldraw[fill=blue!20, draw=blue] (0,0) -- (3,0) -- (1.5,2) -- cycle;\n\\draw[red] (1.5,1) circle (0.5);\n\\end{tikzpicture}",
        ),
        (
            "table",
            "\\begin{tabular}{|l|c|}\n\\hline\nA & B \\\\\n\\hline\n1 & 2 \\\\\n\\hline\n\\end{tabular}",
        ),
    ];

    for (label, code) in cases {
        let mut page = Page::new(PageTemplate::Blank);
        page.id = format!("preview-{label}");
        let mut state = CanvasState {
            show_equation_dialog: true,
            equation_latex_buffer: code.to_string(),
            equation_font_size: 20.0,
            ..Default::default()
        };
        assert!(
            crate::geometry::math::parse_latex_math(&state.equation_latex_buffer).is_ok(),
            "{label} LaTeX code must validate cleanly"
        );
        let out = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(1024.0, 800.0),
                )),
                ..Default::default()
            },
            |ctx| {
                crate::canvas::widgets::render_equation_modal_dialog(ctx, &mut state, &mut page);
            },
        );
        assert!(
            !out.shapes.is_empty(),
            "Preview modal for {label} must emit shapes cleanly"
        );
    }
}

#[test]
fn test_continuous_vertical_lasso_drag_does_not_teleport_object_across_pages() {
    let ctx = egui::Context::default();
    let mut page1 = Page::new(PageTemplate::Blank);
    page1.id = "cv-lasso-p1".into();
    page1.width = 500.0;
    page1.height = 350.0;
    page1.objects.push(DrawObject::Stroke {
        id: "st-p1".into(),
        points: vec![
            StrokePoint::new(100.0, 100.0, 1.0),
            StrokePoint::new(180.0, 140.0, 1.0),
        ],
        color: ColorData::from(Color32::BLACK),
        width: 3.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    });

    let mut page2 = Page::new(PageTemplate::Blank);
    page2.id = "cv-lasso-p2".into();
    page2.width = 500.0;
    page2.height = 350.0;
    page2.objects.push(DrawObject::Text {
        id: "txt-p2".into(),
        x: 120.0,
        y: 80.0,
        text: "Catatan Halaman 2".into(),
        font_size: 20.0,
        color: ColorData::from(Color32::BLACK),
        rotation: 0.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
    });

    // 1. Pilih & seret objek di Halaman 1 sementara Halaman 2 ikut terlihat dalam scroll viewport
    let mut state = CanvasState {
        current_tool: ActiveTool::Lasso,
        zoom: 1.0,
        selected_ids: vec!["st-p1".into()],
        ..Default::default()
    };
    let (orig1, orig2, _) =
        step_two_pages_vertical(&ctx, &mut page1, &mut page2, &mut state, vec![]);
    let p1_grab = orig1 + Vec2::new(140.0, 120.0);
    let p1_mid = p1_grab + Vec2::new(20.0, 12.0);
    let p1_end = p1_grab + Vec2::new(35.0, 24.0);

    step_two_pages_vertical(
        &ctx,
        &mut page1,
        &mut page2,
        &mut state,
        vec![
            egui::Event::PointerMoved(p1_grab),
            egui::Event::PointerButton {
                pos: p1_grab,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );
    step_two_pages_vertical(
        &ctx,
        &mut page1,
        &mut page2,
        &mut state,
        vec![egui::Event::PointerMoved(p1_mid)],
    );
    step_two_pages_vertical(
        &ctx,
        &mut page1,
        &mut page2,
        &mut state,
        vec![egui::Event::PointerMoved(p1_end)],
    );
    step_two_pages_vertical(
        &ctx,
        &mut page1,
        &mut page2,
        &mut state,
        vec![egui::Event::PointerButton {
            pos: p1_end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    if let DrawObject::Stroke { points, .. } = &page1.objects[0] {
        assert!(
            (points[0].x - 135.0).abs() < 6.0 && (points[0].y - 124.0).abs() < 6.0,
            "Page 1 object must move cleanly by drag delta (~35, ~24) without teleporting off-page; got ({}, {})",
            points[0].x,
            points[0].y
        );
    }
    assert!(state.active_stroke_page_id.is_none());

    // 2. Pilih & seret objek di Halaman 2 sementara Halaman 1 ikut terlihat di atasnya
    state.selected_ids = vec!["txt-p2".into()];
    let p2_grab = orig2 + Vec2::new(145.0, 90.0);
    let p2_end = p2_grab + Vec2::new(40.0, 30.0);
    step_two_pages_vertical(
        &ctx,
        &mut page1,
        &mut page2,
        &mut state,
        vec![
            egui::Event::PointerMoved(p2_grab),
            egui::Event::PointerButton {
                pos: p2_grab,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );
    step_two_pages_vertical(
        &ctx,
        &mut page1,
        &mut page2,
        &mut state,
        vec![egui::Event::PointerMoved(p2_end)],
    );
    step_two_pages_vertical(
        &ctx,
        &mut page1,
        &mut page2,
        &mut state,
        vec![egui::Event::PointerButton {
            pos: p2_end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    if let DrawObject::Text { x, y, .. } = &page2.objects[0] {
        assert!(
            (*x - 160.0).abs() < 6.0 && (*y - 110.0).abs() < 6.0,
            "Page 2 object must move cleanly by drag delta (~40, ~30) without teleporting off-page; got ({x}, {y})"
        );
    }
}

#[test]
fn test_equation_modal_insert_switches_to_lasso_and_allows_move_and_resize() {
    fn find_text_rect(shape: &egui::Shape, needle: &str) -> Option<egui::Rect> {
        match shape {
            egui::Shape::Text(ts) => {
                if ts.galley.text().contains(needle) {
                    Some(ts.visual_bounding_rect())
                } else {
                    None
                }
            }
            egui::Shape::Vec(v) => v.iter().find_map(|s| find_text_rect(s, needle)),
            _ => None,
        }
    }

    let ctx = egui::Context::default();
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "eq-init-transform".into();
    let mut state = CanvasState {
        current_tool: ActiveTool::Equation,
        show_equation_dialog: true,
        equation_target_page_id: Some(page.id.clone()),
        equation_insert_pos: Pos2::new(80.0, 90.0),
        equation_font_size: 20.0,
        equation_latex_buffer: "\\begin{axis}[title={Data}, grid=major, ybar]\n\\addplot[teal] coordinates {(1, 3) (2, 7) (3, 5)};\n\\end{axis}".into(),
        ..Default::default()
    };

    let screen = egui::Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 900.0));
    let mut out1 = egui::FullOutput::default();
    for _ in 0..2 {
        out1 = ctx.run(
            egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ctx| {
                crate::canvas::widgets::render_equation_modal_dialog(ctx, &mut state, &mut page);
            },
        );
    }
    let btn_center = out1
        .shapes
        .iter()
        .find_map(|cs| find_text_rect(&cs.shape, "Sisipkan ke Halaman"))
        .expect("Sisipkan button must be visible")
        .center();

    // Klik tombol "Sisipkan ke Halaman"
    let _ = ctx.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![
                egui::Event::PointerMoved(btn_center),
                egui::Event::PointerButton {
                    pos: btn_center,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ],
            ..Default::default()
        },
        |ctx| {
            crate::canvas::widgets::render_equation_modal_dialog(ctx, &mut state, &mut page);
        },
    );
    let _ = ctx.run(
        egui::RawInput {
            screen_rect: Some(screen),
            events: vec![egui::Event::PointerButton {
                pos: btn_center,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
            ..Default::default()
        },
        |ctx| {
            crate::canvas::widgets::render_equation_modal_dialog(ctx, &mut state, &mut page);
        },
    );

    assert!(!state.show_equation_dialog);
    assert_eq!(
        state.current_tool,
        ActiveTool::Lasso,
        "Inserting LaTeX must switch active tool to Lasso so user can immediately move or resize"
    );
    assert_eq!(page.objects.len(), 1);
    assert_eq!(state.selected_ids.len(), 1);

    let drag_canvas = |page: &mut Page, state: &mut CanvasState, from: Pos2, to: Pos2| {
        step_test_canvas(
            &ctx,
            page,
            state,
            vec![
                egui::Event::PointerMoved(from),
                egui::Event::PointerButton {
                    pos: from,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Default::default(),
                },
            ],
        );
        step_test_canvas(&ctx, page, state, vec![egui::Event::PointerMoved(to)]);
        step_test_canvas(
            &ctx,
            page,
            state,
            vec![egui::Event::PointerButton {
                pos: to,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
        );
    };

    // 1. Geser grafik data langsung setelah inisialisasi
    let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    let frame1 = crate::canvas::gizmo::SelectionData::compute(&page, &state)
        .frame
        .unwrap();
    let grab_center = origin + frame1.pivot.to_vec2();
    drag_canvas(
        &mut page,
        &mut state,
        grab_center,
        grab_center + Vec2::new(45.0, 35.0),
    );

    let moved_x = match &page.objects[0] {
        DrawObject::Equation { x, .. } => *x,
        _ => unreachable!(),
    };
    assert!(
        (moved_x - 125.0).abs() < 6.0,
        "Newly initialized LaTeX data graph must be immediately draggable, got x={moved_x}"
    );

    // 2. Perbesar grafik data dengan menyeret handle SE keluar
    let frame2 = crate::canvas::gizmo::SelectionData::compute(&page, &state)
        .frame
        .unwrap();
    let (base_w, base_h) = match &page.objects[0] {
        DrawObject::Equation {
            latex,
            font_size,
            scale,
            ..
        } => crate::geometry::equation_approx_size(latex, *font_size, *scale),
        _ => unreachable!(),
    };
    let se2 = origin + frame2.corners[2].to_vec2();
    let nw2 = origin + frame2.corners[0].to_vec2();
    drag_canvas(&mut page, &mut state, se2, nw2 + (se2 - nw2) * 1.75);

    let (big_scale, big_w, big_h) = match &page.objects[0] {
        DrawObject::Equation {
            latex,
            font_size,
            scale,
            ..
        } => {
            let (w, h) = crate::geometry::equation_approx_size(latex, *font_size, *scale);
            (*scale, w, h)
        }
        _ => unreachable!(),
    };
    assert!(
        big_scale > 1.5 && big_w > base_w * 1.5 && big_h > base_h * 1.5,
        "Data graph must physically grow when scaled up: scale={big_scale}, w={big_w} vs base_w={base_w}"
    );

    // 3. Perkecil grafik data dengan menyeret handle SE ke dalam
    let frame3 = crate::canvas::gizmo::SelectionData::compute(&page, &state)
        .frame
        .unwrap();
    let se3 = origin + frame3.corners[2].to_vec2();
    let nw3 = origin + frame3.corners[0].to_vec2();
    drag_canvas(&mut page, &mut state, se3, nw3 + (se3 - nw3) * 0.35);

    let (small_scale, small_w, small_h) = match &page.objects[0] {
        DrawObject::Equation {
            latex,
            font_size,
            scale,
            ..
        } => {
            let (w, h) = crate::geometry::equation_approx_size(latex, *font_size, *scale);
            (*scale, w, h)
        }
        _ => unreachable!(),
    };
    assert!(
        small_scale < 0.8 && small_w < base_w * 0.8 && small_h < base_h * 0.8,
        "Data graph must physically shrink when scaled down: scale={small_scale}, w={small_w} vs base_w={base_w}"
    );
}
