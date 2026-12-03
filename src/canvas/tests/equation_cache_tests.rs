use crate::canvas::*;
use crate::model::{
    ColorData, ConnectorEnd, ConnectorRoute, ConnectorStyle, DrawObject, FontFamilyPreset, Page,
    PageTemplate, ShapeKind, StrokePoint, StrokeStyle, TextAlign,
};
use eframe::egui::{Color32, Pos2, Vec2};

#[test]
fn test_texture_cache_byte_budget_lru_and_release_editor_caches() {
    let mut state = CanvasState::default();
    let ctx = egui::Context::default();

    // 2048 x 1024 RGBA8 = 8 MB per texture (batas baru 16 MB)
    let big_img = egui::ColorImage::new([2048, 1024], Color32::WHITE);
    let h1 = ctx.load_texture("big1", big_img.clone(), Default::default());
    let h2 = ctx.load_texture("big2", big_img.clone(), Default::default());
    let h3 = ctx.load_texture("big3", big_img, Default::default());

    state.insert_texture_entry("nb", "a1", h1);
    state.insert_texture_entry("nb", "a2", h2);
    assert_eq!(state.texture_cache.len(), 2);
    assert_eq!(state.texture_cache_bytes, 16 * 1024 * 1024);

    // Memasukkan tekstur ke-3 (8 MB) harus menggusur a1 (LRU) agar tetap <= 16 MB
    state.insert_texture_entry("nb", "a3", h3);
    assert!(
        state.texture_cache_bytes <= CanvasState::MAX_TEXTURE_CACHE_BYTES,
        "texture_cache_bytes={} exceeded limit",
        state.texture_cache_bytes
    );
    assert!(state.get_texture_for_notebook("nb", "a1").is_none());
    assert!(state.get_texture_for_notebook("nb", "a2").is_some());
    assert!(state.get_texture_for_notebook("nb", "a3").is_some());

    // release_editor_caches wajib mengosongkan seluruh cache editor dan byte counter
    state
        .failed_texture_loads
        .insert(("nb".into(), "bad".into()));
    state.release_editor_caches();
    assert!(state.texture_cache.is_empty());
    assert_eq!(state.texture_cache_bytes, 0);
    assert!(state.failed_texture_loads.is_empty());
    assert!(state.mesh_cache.is_empty());
    assert!(state.highlighter_cache.is_empty());
}

#[test]
fn test_highlighter_cache_enforces_entry_and_byte_budget() {
    use crate::canvas::highlighter_renderer::{
        HighlighterCacheScope, build_highlighter_layer_shape,
    };

    let ctx = egui::Context::default();
    let mut cache = crate::canvas::HighlighterLayerCache::new();

    // 9 halaman kecil -> dibatasi maksimal 8 entri
    for i in 0..9 {
        let mut p = Page::new(PageTemplate::Blank);
        p.id = format!("hl-small-{i}");
        p.objects.push(DrawObject::Stroke {
            id: format!("s-{i}"),
            points: vec![
                StrokePoint::new(10.0, 10.0, 1.0),
                StrokePoint::new(100.0, 100.0, 1.0),
            ],
            color: ColorData::from(Color32::YELLOW),
            width: 12.0,
            is_highlighter: true,
            style: StrokeStyle::Solid,
        });
        let page_rect = egui::Rect::from_min_size(Pos2::ZERO, Vec2::new(p.width, p.height));
        let _ = build_highlighter_layer_shape(
            &ctx,
            HighlighterCacheScope::MainCanvas,
            &p,
            None,
            &mut cache,
            0.35,
            0,
            1.0,
            page_rect,
            page_rect,
            page_rect,
            |pt| pt,
        );
    }
    assert!(cache.len() <= crate::canvas::HighlighterLayerCache::MAX_ENTRIES);
    assert!(cache.total_bytes() <= crate::canvas::HighlighterLayerCache::MAX_TOTAL_BYTES);
    cache.clear();
    assert_eq!(cache.total_bytes(), 0);
    assert!(cache.is_empty());
}

#[test]
fn test_build_app_font_definitions_excludes_heavy_emoji_font() {
    let defs = crate::model::build_app_font_definitions();
    assert!(
        !defs.font_data.contains_key("seguiemj"),
        "seguiemj.ttf (12MB) should not be loaded at startup"
    );
    assert!(defs.families.contains_key(&egui::FontFamily::Name(
        crate::model::FONT_FAMILY_SERIF.into()
    )));
    assert!(defs.families.contains_key(&egui::FontFamily::Name(
        crate::model::FONT_FAMILY_UI_MEDIUM.into()
    )));
}

#[test]
fn test_safe_clamp_x_handles_narrow_and_zero_width_bounds() {
    use crate::canvas::widgets::safe_clamp_x;

    let wide = egui::Rect::from_min_max(Pos2::new(100.0, 0.0), Pos2::new(900.0, 100.0));
    assert_eq!(safe_clamp_x(500.0, wide, 250.0), 500.0);
    assert_eq!(safe_clamp_x(120.0, wide, 250.0), 350.0);
    assert_eq!(safe_clamp_x(880.0, wide, 250.0), 650.0);

    // Apabila bounds lebih sempit daripada 2 * margin (mis. A4 di zoom 40%: 238px < 500px),
    // clamp standar akan panic; safe_clamp_x harus memusatkan di bounds.center().x.
    let a4_40_pct = egui::Rect::from_min_max(Pos2::new(50.0, 0.0), Pos2::new(288.0, 336.8));
    assert!((safe_clamp_x(120.0, a4_40_pct, 250.0) - a4_40_pct.center().x).abs() < 1e-4);

    let zero_w = egui::Rect::from_min_max(Pos2::new(75.0, 0.0), Pos2::new(75.0, 100.0));
    assert!((safe_clamp_x(10.0, zero_w, 48.0) - 75.0).abs() < 1e-4);
}

#[test]
fn test_lasso_selection_at_min_zoom_40_percent_and_narrow_page_never_panics() {
    let run_case = |screen_size: Vec2, page_size: (f32, f32)| {
        let ctx = eframe::egui::Context::default();
        let mut page = Page::new(PageTemplate::Blank);
        page.id = format!("zoom40-{}-{}", page_size.0, page_size.1);
        page.width = page_size.0;
        page.height = page_size.1;

        let shape = DrawObject::Shape {
            id: "sh40".into(),
            shape_type: ShapeKind::Rectangle,
            x: 20.0,
            y: 20.0,
            width: 80.0,
            height: 60.0,
            color: ColorData::from(Color32::BLUE),
            stroke_width: 2.0,
            fill: None,
            rotation: 0.0,
            corner_radius: 0.0,
            label: None,
            locked: false,
            curve_points: Vec::new(),
        };
        let text = DrawObject::Text {
            id: "tx40".into(),
            x: 30.0,
            y: 30.0,
            text: "Zoom 40%".into(),
            font_size: 16.0,
            color: ColorData::from(Color32::BLACK),
            rotation: 0.0,
            font_family: FontFamilyPreset::SansSerif,
            bold: false,
            italic: false,
            alignment: TextAlign::Left,
        };
        let sticky = DrawObject::StickyNote {
            id: "st40".into(),
            x: 25.0,
            y: 25.0,
            width: 90.0,
            height: 70.0,
            text: "Sticky 40%".into(),
            color: ColorData::from(Color32::YELLOW),
            text_color: ColorData::from(Color32::BLACK),
            font_size: 14.0,
            font_family: FontFamilyPreset::SansSerif,
            bold: false,
            italic: false,
            alignment: TextAlign::Left,
            rotation: 0.0,
        };
        let connector = DrawObject::Connector {
            id: "cn40".into(),
            start: ConnectorEnd::Free { x: 20.0, y: 40.0 },
            end: ConnectorEnd::Free { x: 110.0, y: 90.0 },
            route: ConnectorRoute::Straight,
            control_points: Vec::new(),
            style: ConnectorStyle::default(),
            locked: false,
        };
        let stroke = DrawObject::Stroke {
            id: "sk40".into(),
            points: vec![
                StrokePoint::new(25.0, 25.0, 0.7),
                StrokePoint::new(95.0, 85.0, 0.7),
            ],
            color: ColorData::from(Color32::BLACK),
            width: 3.0,
            is_highlighter: false,
            style: StrokeStyle::Solid,
        };

        let objects_to_test = vec![
            (shape, Some("floating_shape_toolbar")),
            (text, None),
            (sticky, None),
            (connector, Some("floating_connector_toolbar")),
            (stroke, None),
        ];

        for (obj, area_name) in objects_to_test {
            let obj_id = obj.id().to_string();
            page.objects = vec![obj];
            let mut state = CanvasState {
                current_tool: ActiveTool::Lasso,
                lasso_selection_mode: crate::model::LassoSelectionMode::Intersection,
                zoom: 0.4,
                ..Default::default()
            };
            state.rebuild_spatial_grid(&page.id, &page.objects);

            let step = |page: &mut Page,
                        state: &mut CanvasState,
                        events: Vec<eframe::egui::Event>|
             -> Pos2 {
                let mut origin = Pos2::ZERO;
                let input = eframe::egui::RawInput {
                    screen_rect: Some(eframe::egui::Rect::from_min_size(Pos2::ZERO, screen_size)),
                    events,
                    ..Default::default()
                };
                let _ = ctx.run(input, |ctx| {
                    eframe::egui::CentralPanel::default().show(ctx, |ui| {
                        let resp = crate::canvas::render_page_canvas(ui, page, state);
                        origin = resp.rect.min;
                    });
                });
                origin
            };

            let origin = step(&mut page, &mut state, vec![]);
            let to_screen = |px: f32, py: f32| origin + Vec2::new(px * 0.4, py * 0.4);
            let p0 = to_screen(10.0, 10.0);
            let p1 = to_screen(130.0, 10.0);
            let p2 = to_screen(130.0, 120.0);
            let p3 = to_screen(10.0, 120.0);

            step(
                &mut page,
                &mut state,
                vec![
                    eframe::egui::Event::PointerMoved(p0),
                    eframe::egui::Event::PointerButton {
                        pos: p0,
                        button: eframe::egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: Default::default(),
                    },
                    eframe::egui::Event::PointerMoved(p1),
                    eframe::egui::Event::PointerMoved(p2),
                    eframe::egui::Event::PointerMoved(p3),
                    eframe::egui::Event::PointerButton {
                        pos: p3,
                        button: eframe::egui::PointerButton::Primary,
                        pressed: false,
                        modifiers: Default::default(),
                    },
                ],
            );
            // Render ulang satu frame setelah objek terpilih untuk memastikan floating toolbar & gizmo aman
            step(&mut page, &mut state, vec![]);
            assert_eq!(
                state.selected_ids,
                vec![obj_id.clone()],
                "Lasso at 40% zoom must select {obj_id}"
            );

            if let Some(name) = area_name {
                let area_rect = ctx
                    .memory(|m| m.area_rect(egui::Id::new(name)))
                    .expect("Floating toolbar area must be registered cleanly at 40% zoom");
                assert!(area_rect.left().is_finite() && area_rect.top().is_finite());
            }

            // Simulasikan drag aktif agar pill pembaca dimensi di gizmo.rs ikut terender tanpa panic
            state.is_dragging_selection = true;
            step(&mut page, &mut state, vec![]);
            state.is_dragging_selection = false;
        }
    };

    // 1. A4 standar pada zoom minimum 40% (lebar kanvas 238 px < 500 px!) di jendela normal
    run_case(Vec2::new(1280.0, 800.0), (595.0, 842.0));
    // 2. Halaman kustom sangat sempit (160x240 -> 64x96 px di 40% zoom) dan jendela kecil (320x240)
    run_case(Vec2::new(320.0, 240.0), (160.0, 240.0));
}

#[test]
fn test_quantize_canvas_font_size_clamps_extreme_zoom_and_buckets() {
    use crate::model::quantize_canvas_font_size;
    assert_eq!(quantize_canvas_font_size(3.0), 6.0);
    assert_eq!(quantize_canvas_font_size(400.0), 96.0);
    assert_eq!(quantize_canvas_font_size(f32::NAN), 14.0);
    assert_eq!(quantize_canvas_font_size(14.23), 14.0);
    assert_eq!(quantize_canvas_font_size(14.28), 14.5);
    assert_eq!(quantize_canvas_font_size(61.0), 62.0);
}

#[test]
fn test_undo_structural_sharing_reuses_unchanged_object_arcs() {
    let mut state = CanvasState::default();
    let obj_unchanged = DrawObject::Shape {
        id: "shape-keep".to_string(),
        shape_type: ShapeKind::Rectangle,
        x: 10.0,
        y: 10.0,
        width: 40.0,
        height: 40.0,
        color: ColorData::from(Color32::BLACK),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    let obj_edit_v1 = DrawObject::Shape {
        id: "shape-edit".to_string(),
        shape_type: ShapeKind::Ellipse,
        x: 80.0,
        y: 80.0,
        width: 30.0,
        height: 30.0,
        color: ColorData::from(Color32::RED),
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    };
    let mut obj_edit_v2 = obj_edit_v1.clone();
    if let DrawObject::Shape { x, .. } = &mut obj_edit_v2 {
        *x = 120.0;
    }

    state.push_undo("p1", &[obj_unchanged.clone(), obj_edit_v1]);
    state.push_undo("p1", &[obj_unchanged, obj_edit_v2]);

    let stack = state.undo_stacks.get("p1").unwrap();
    assert_eq!(stack.len(), 2);
    assert!(
        std::sync::Arc::ptr_eq(&stack[0][0], &stack[1][0]),
        "Unchanged objects across undo snapshots must share the same Arc allocation"
    );
    assert!(
        !std::sync::Arc::ptr_eq(&stack[0][1], &stack[1][1]),
        "Mutated object must allocate a new Arc snapshot"
    );
}

#[test]
fn test_sidebar_thumb_cache_byte_budget_and_release() {
    let mut state = CanvasState::default();
    let ctx = egui::Context::default();
    // 1024 x 512 RGBA8 = 2 MB per dummy thumb -> MAX_SIDEBAR_THUMB_BYTES = 4 MB
    let img = egui::ColorImage::new([1024, 512], Color32::WHITE);
    for i in 0..4 {
        let h = ctx.load_texture(format!("sb_{i}"), img.clone(), Default::default());
        state.insert_sidebar_thumb_entry("nb", &format!("a_{i}"), h);
    }
    assert!(state.sidebar_thumb_bytes <= CanvasState::MAX_SIDEBAR_THUMB_BYTES);
    assert!(state.get_sidebar_thumb("nb", "a_0").is_none());
    assert!(state.get_sidebar_thumb("nb", "a_3").is_some());

    state.release_editor_caches();
    assert!(state.sidebar_thumb_cache.is_empty());
    assert_eq!(state.sidebar_thumb_bytes, 0);
}

#[test]
fn test_insert_mesh_cached_enforces_byte_budget() {
    let mut state = CanvasState::default();
    let mut big_mesh = egui::Mesh::default();
    big_mesh.vertices.resize(
        100_000,
        egui::epaint::Vertex {
            pos: Pos2::ZERO,
            uv: Pos2::ZERO,
            color: Color32::BLACK,
        },
    );
    // Vertex size ~20 bytes -> 100k vertices ~2 MB per mesh
    for i in 0..5 {
        state.insert_mesh_cached((format!("obj_{i}"), 1), big_mesh.clone());
    }
    assert!(
        state.mesh_cache_bytes <= CanvasState::MAX_MESH_CACHE_BYTES,
        "mesh_cache_bytes={} exceeded limit",
        state.mesh_cache_bytes
    );
    state.clear_mesh_cache();
    assert!(state.mesh_cache.is_empty());
    assert_eq!(state.mesh_cache_bytes, 0);
}

#[test]
fn test_draw_paper_pattern_batches_into_single_mesh_with_lod() {
    let ctx = egui::Context::default();
    let templates = [
        PageTemplate::Blank,
        PageTemplate::Ruled,
        PageTemplate::RuledNarrow,
        PageTemplate::RuledWide,
        PageTemplate::Grid,
        PageTemplate::GridFine,
        PageTemplate::Dotted,
        PageTemplate::DottedFine,
        PageTemplate::Cornell,
        PageTemplate::Isometric,
    ];
    for zoom in [0.40_f32, 1.0_f32] {
        for tmpl in templates {
            let page_rect =
                egui::Rect::from_min_size(Pos2::ZERO, Vec2::new(595.0 * zoom, 842.0 * zoom));
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(1280.0, 800.0),
                )),
                ..Default::default()
            };
            let out = ctx.run(raw, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let painter = ui.painter_at(page_rect);
                    crate::canvas::draw_paper_pattern(&painter, page_rect, tmpl, zoom);
                });
            });
            let mut pattern_meshes = 0usize;
            for clipped in &out.shapes {
                if let egui::Shape::Mesh(m) = &clipped.shape {
                    pattern_meshes += 1;
                    assert!(
                        m.vertices.len() <= 12_000,
                        "{tmpl:?} at zoom {zoom} exceeded vertex cap: {}",
                        m.vertices.len()
                    );
                }
                assert!(
                    !matches!(clipped.shape, egui::Shape::Circle(_)),
                    "{tmpl:?} at zoom {zoom} should not emit individual Circle shapes"
                );
            }
            if matches!(tmpl, PageTemplate::Blank) {
                assert_eq!(pattern_meshes, 0);
            } else {
                assert!(
                    pattern_meshes >= 1,
                    "{tmpl:?} at zoom {zoom} should emit batched mesh"
                );
            }
        }
    }
}

#[test]
fn test_target_canvas_texture_side_scales_with_zoom() {
    use crate::canvas::state::target_canvas_texture_side;
    assert_eq!(target_canvas_texture_side(842.0, 0.40, 1.0), 512);
    assert_eq!(target_canvas_texture_side(842.0, 1.0, 1.0), 1024);
    assert_eq!(target_canvas_texture_side(842.0, 2.0, 1.0), 1600);
}

#[test]
fn test_low_lod_textures_fit_without_thrashing_and_prefer_non_visible_eviction() {
    let ctx = egui::Context::default();
    let mut state = CanvasState::default();
    let low_lod_img = egui::ColorImage::new([362, 512], Color32::WHITE);
    for i in 0..8 {
        let h = ctx.load_texture(format!("low_{i}"), low_lod_img.clone(), Default::default());
        state.insert_texture_entry_with_lod("nb", &format!("page_{i}"), h, 512);
    }
    assert_eq!(state.texture_cache.len(), 8);
    assert!(state.texture_cache_bytes <= CanvasState::MAX_TEXTURE_CACHE_BYTES);

    // Mark vis_0 and vis_1 visible while nonvis is offscreen; exceed budget with 1600x1600 textures.
    let mut state2 = CanvasState::default();
    let big_img = egui::ColorImage::new([1600, 1600], Color32::WHITE);
    let med_img = egui::ColorImage::new([512, 512], Color32::WHITE);
    let h_vis0 = ctx.load_texture("vis_0", med_img.clone(), Default::default());
    let h_nonvis = ctx.load_texture("nonvis", med_img, Default::default());
    let h_big = ctx.load_texture("big_0", big_img, Default::default());

    state2.visible_texture_keys.clear();
    state2.insert_texture_entry_with_lod("nb", "vis_0", h_vis0, 512);
    state2.insert_texture_entry_with_lod("nb", "nonvis", h_nonvis, 512);
    // Keep only vis_0 marked visible when inserting large entries (~10.24 MB each).
    state2
        .visible_texture_keys
        .insert(("nb".to_string(), "vis_0".to_string()));
    state2
        .visible_texture_keys
        .insert(("nb".to_string(), "big_0".to_string()));
    state2.insert_texture_entry_with_lod("nb", "big_0", h_big.clone(), 1600);
    // Add one more texture exceeding the 16 MB cap by < 1 MB so evicting `nonvis` alone suffices
    let med2 = egui::ColorImage::new([1100, 1100], Color32::WHITE);
    let h_med2 = ctx.load_texture("big_1", med2, Default::default());
    state2.insert_texture_entry_with_lod("nb", "big_1", h_med2, 1600);

    assert!(state2.texture_cache_bytes <= CanvasState::MAX_TEXTURE_CACHE_BYTES);
    assert!(
        state2.get_texture_for_notebook("nb", "vis_0").is_some(),
        "Visible texture should be retained while non-visible textures are evicted first"
    );
    assert!(
        state2.get_texture_for_notebook("nb", "nonvis").is_none(),
        "Non-visible texture should have been evicted first"
    );
}

#[test]
fn test_selection_data_empty_fast_path() {
    let mut page = Page::new(PageTemplate::Blank);
    page.objects.push(DrawObject::Stroke {
        id: "s1".to_string(),
        points: vec![
            StrokePoint::new(10.0, 10.0, 1.0),
            StrokePoint::new(50.0, 40.0, 1.0),
        ],
        color: ColorData::from(Color32::BLACK),
        width: 2.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    });
    let state = CanvasState::default();
    let sel = SelectionData::compute(&page, &state);
    assert!(sel.rect.is_none());
    assert!(sel.frame.is_none());
    assert!(!sel.is_single_selected);
    assert!(!sel.has_shapes_selected);
    assert!(!sel.any_locked);
    assert!(!sel.all_locked);
}

#[test]
fn test_draw_paper_pattern_pixel_snapped_prevents_subpixel_dropout() {
    let ctx = egui::Context::default();
    let templates = [
        PageTemplate::GridFine,
        PageTemplate::Grid,
        PageTemplate::Ruled,
        PageTemplate::DottedFine,
        PageTemplate::Isometric,
        PageTemplate::Cornell,
    ];
    let zooms = [0.40_f32, 0.73_f32, 0.95_f32, 1.08_f32, 1.37_f32];
    let ppp = 1.0_f32;

    for &zoom in &zooms {
        for tmpl in templates {
            let page_rect =
                egui::Rect::from_min_size(Pos2::ZERO, Vec2::new(595.0 * zoom, 842.0 * zoom));
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(1280.0, 1400.0),
                )),
                ..Default::default()
            };
            let out = ctx.run(raw, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let painter = ui.painter_at(page_rect);
                    crate::canvas::draw_paper_pattern(&painter, page_rect, tmpl, zoom);
                });
            });
            let mut quad_count = 0usize;
            for clipped in &out.shapes {
                if let egui::Shape::Mesh(m) = &clipped.shape {
                    assert_eq!(m.vertices.len() % 4, 0);
                    for quad in m.vertices.as_chunks::<4>().0 {
                        quad_count += 1;
                        let min_x = quad[0].pos.x;
                        let min_y = quad[0].pos.y;
                        let max_x = quad[2].pos.x;
                        let max_y = quad[2].pos.y;
                        let w = max_x - min_x;
                        let h = max_y - min_y;
                        assert!(
                            w >= (1.0 / ppp) - 1e-4 && h >= (1.0 / ppp) - 1e-4,
                            "{tmpl:?} at zoom {zoom} emitted subpixel quad {w}x{h}"
                        );
                        if matches!(tmpl, PageTemplate::DottedFine | PageTemplate::Isometric) {
                            assert!(
                                (min_x * ppp - (min_x * ppp).round()).abs() < 1e-3,
                                "dot x={min_x} must snap to pixel boundary"
                            );
                            assert!(
                                (min_y * ppp - (min_y * ppp).round()).abs() < 1e-3,
                                "dot y={min_y} must snap to pixel boundary"
                            );
                        } else if w >= h {
                            assert!(
                                (min_y * ppp - (min_y * ppp).round()).abs() < 1e-3,
                                "horizontal line y={min_y} must snap to pixel boundary"
                            );
                        } else {
                            assert!(
                                (min_x * ppp - (min_x * ppp).round()).abs() < 1e-3,
                                "vertical line x={min_x} must snap to pixel boundary"
                            );
                        }
                    }
                }
            }
            assert!(
                quad_count > 0,
                "{tmpl:?} at zoom {zoom} must emit snapped quads"
            );
            if matches!(tmpl, PageTemplate::GridFine) && (zoom - 0.95).abs() < 1e-3 {
                // On A4 595x842 with 15pt GridFine, expect ~38 vertical + ~55 horizontal lines (>= 90 quads)
                assert!(
                    quad_count >= 90,
                    "GridFine at zoom 0.95 must not skip lines; got {quad_count} quads"
                );
            }
        }
    }
}

#[test]
fn test_draw_paper_pattern_srgb_premul_never_blows_out_to_white() {
    let ctx = egui::Context::default();
    let templates = [
        PageTemplate::Ruled,
        PageTemplate::RuledNarrow,
        PageTemplate::RuledWide,
        PageTemplate::Grid,
        PageTemplate::GridFine,
        PageTemplate::Dotted,
        PageTemplate::DottedFine,
        PageTemplate::Isometric,
        PageTemplate::Cornell,
    ];
    let backgrounds = [Color32::WHITE, Color32::from_rgb(255, 254, 250)];

    for zoom in [0.40_f32, 0.95_f32, 1.0_f32] {
        for tmpl in templates {
            let page_rect =
                egui::Rect::from_min_size(Pos2::ZERO, Vec2::new(595.0 * zoom, 842.0 * zoom));
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(1280.0, 1200.0),
                )),
                ..Default::default()
            };
            let out = ctx.run(raw, |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        let painter = ui.painter_at(page_rect);
                        crate::canvas::draw_paper_pattern(&painter, page_rect, tmpl, zoom);
                    });
            });

            let mut checked_vertices = 0usize;
            for clipped in &out.shapes {
                if let egui::Shape::Mesh(m) = &clipped.shape {
                    for v in &m.vertices {
                        checked_vertices += 1;
                        let c = v.color;
                        assert!(
                            c.r() <= c.a() && c.g() <= c.a() && c.b() <= c.a(),
                            "{tmpl:?} at zoom {zoom} emitted non-premultiplied/additive vertex color {c:?}"
                        );
                        let inv_a = 1.0 - (c.a() as f32 / 255.0);
                        for bg in backgrounds {
                            let out_r = (c.r() as f32 + inv_a * bg.r() as f32).round();
                            assert!(
                                out_r <= 242.0,
                                "{tmpl:?} at zoom {zoom} blended over {bg:?} washed out to R={out_r} (vertex color {c:?})"
                            );
                        }
                    }
                }
            }
            assert!(checked_vertices > 0);
        }
    }
}
