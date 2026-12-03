use super::*;
use crate::canvas::*;
use crate::model::{
    ColorData, DrawObject, Page, PageTemplate, ShapeKind, StrokePoint, StrokeStyle,
};
use eframe::egui::{Color32, Pos2, Vec2};

#[test]
fn test_pointer_sampling_very_short_micro_stroke_and_single_point_tap() {
    let ctx = eframe::egui::Context::default();
    let mut state = CanvasState {
        current_tool: ActiveTool::Pen,
        zoom: 1.0,
        ..Default::default()
    };
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "micro-stroke-page".to_string();

    let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |x: f32, y: f32| origin + Vec2::new(x, y);

    // 1. Goresan sangat pendek (0.35 pt dan 0.70 pt, jauh di bawah threshold lama 1.2 pt dan drag threshold 6.0 px egui)
    let p0 = to_screen(100.0, 100.0);
    let p1 = to_screen(100.35, 100.15);
    let p2 = to_screen(100.70, 100.30);

    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(p0)],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: p0,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        }],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(p1),
            eframe::egui::Event::PointerMoved(p2),
        ],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: p2,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    assert_eq!(
        page.objects.len(),
        1,
        "Micro-stroke harus menghasilkan tepat 1 objek Stroke"
    );
    match &page.objects[0] {
        DrawObject::Stroke { points, .. } => {
            assert_eq!(
                points.len(),
                3,
                "Seluruh 3 titik micro-stroke (0.35 pt step) harus tersimpan tanpa terbuang oleh threshold"
            );
            assert!((points[0].x - 100.0).abs() < 1e-3);
            assert!((points[1].x - 100.35).abs() < 1e-3);
            assert!((points[2].x - 100.70).abs() < 1e-3);
        }
        other => panic!("Expected Stroke, got {other:?}"),
    }
    assert_eq!(state.last_completed_raw_samples.len(), 3);

    // 2. Goresan satu titik (tap tanpa pergerakan)
    let tap_pos = to_screen(200.0, 200.0);
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(tap_pos)],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: tap_pos,
            button: eframe::egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        }],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: tap_pos,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    assert_eq!(page.objects.len(), 2);
    match &page.objects[1] {
        DrawObject::Stroke { points, .. } => {
            assert_eq!(points.len(), 1);
            assert!((points[0].x - 200.0).abs() < 1e-3);
            assert!((points[0].y - 200.0).abs() < 1e-3);
        }
        other => panic!("Expected single-point Stroke, got {other:?}"),
    }
}

#[test]
fn test_pointer_sampling_multiple_events_in_single_frame_and_directions() {
    let ctx = eframe::egui::Context::default();
    let mut state = CanvasState {
        current_tool: ActiveTool::Pen,
        zoom: 1.0,
        ..Default::default()
    };
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "multi-event-page".to_string();

    let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |x: f32, y: f32| origin + Vec2::new(x, y);

    // Uji goresan horizontal, vertikal, diagonal, dan perubahan arah tajam dalam satu frame burst
    let path = [
        (50.0, 50.0),
        (52.0, 50.0), // Horizontal
        (55.0, 50.0),
        (55.0, 53.0), // Belokan tajam 90 derajat ke Vertikal
        (55.0, 58.0),
        (60.0, 63.0), // Diagonal
        (65.0, 58.0), // Belokan tajam ke atas-kanan
        (70.0, 64.0), // Titik lepas akhir
    ];

    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(to_screen(path[0].0, path[0].1)),
            eframe::egui::Event::PointerButton {
                pos: to_screen(path[0].0, path[0].1),
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
            eframe::egui::Event::PointerMoved(to_screen(path[1].0, path[1].1)),
            eframe::egui::Event::PointerMoved(to_screen(path[2].0, path[2].1)),
            eframe::egui::Event::PointerMoved(to_screen(path[3].0, path[3].1)),
            eframe::egui::Event::PointerMoved(to_screen(path[4].0, path[4].1)),
            eframe::egui::Event::PointerMoved(to_screen(path[5].0, path[5].1)),
            eframe::egui::Event::PointerMoved(to_screen(path[6].0, path[6].1)),
        ],
    );

    // Lepaskan pointer pada titik terakhir yang bergerak sedikit dari titik ke-6
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(to_screen(path[7].0, path[7].1)),
            eframe::egui::Event::PointerButton {
                pos: to_screen(path[7].0, path[7].1),
                button: eframe::egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            },
        ],
    );

    assert_eq!(page.objects.len(), 1);
    match &page.objects[0] {
        DrawObject::Stroke { points, .. } => {
            assert_eq!(
                points.len(),
                path.len(),
                "Seluruh 8 sampel event dalam satu frame + release wajib diproses secara berurutan"
            );
            for (i, &(ex, ey)) in path.iter().enumerate() {
                assert!(
                    (points[i].x - ex).abs() < 1e-3 && (points[i].y - ey).abs() < 1e-3,
                    "Titik ke-{i} meleset: diharapkan ({ex}, {ey}), didapat ({}, {})",
                    points[i].x,
                    points[i].y
                );
            }
        }
        other => panic!("Expected Stroke, got {other:?}"),
    }

    // Pastikan raw samples menyimpan urutan sequence yang monoton dan konsisten
    assert_eq!(state.last_completed_raw_samples.len(), path.len());
    for (idx, sample) in state.last_completed_raw_samples.iter().enumerate() {
        assert_eq!(sample.sequence, idx as u64);
    }
}

#[test]
fn test_pointer_sampling_pressure_pairing_and_mouse_fallback() {
    let ctx = eframe::egui::Context::default();
    let mut state = CanvasState {
        current_tool: ActiveTool::Pen,
        zoom: 1.0,
        pressure_sensitivity_enabled: true,
        pressure_min: 0.2,
        pressure_multiplier: 1.0,
        ..Default::default()
    };
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "pressure-pairing-page".to_string();

    let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |x: f32, y: f32| origin + Vec2::new(x, y);

    let dev = eframe::egui::TouchDeviceId(0);
    let tid = eframe::egui::TouchId::from(42_u64);
    let p0 = to_screen(100.0, 100.0);
    let p1 = to_screen(110.0, 105.0);
    let p2 = to_screen(120.0, 110.0);
    let p3 = to_screen(130.0, 115.0);

    // 1. Input dengan variasi pressure pada beberapa Touch events dalam satu frame
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(p0),
            eframe::egui::Event::Touch {
                device_id: dev,
                id: tid,
                phase: eframe::egui::TouchPhase::Start,
                pos: p0,
                force: Some(0.0),
            },
            eframe::egui::Event::PointerButton {
                pos: p0,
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
        vec![
            eframe::egui::Event::Touch {
                device_id: dev,
                id: tid,
                phase: eframe::egui::TouchPhase::Move,
                pos: p1,
                force: Some(0.25),
            },
            eframe::egui::Event::PointerMoved(p1),
            eframe::egui::Event::Touch {
                device_id: dev,
                id: tid,
                phase: eframe::egui::TouchPhase::Move,
                pos: p2,
                force: Some(0.50),
            },
            eframe::egui::Event::PointerMoved(p2),
            eframe::egui::Event::Touch {
                device_id: dev,
                id: tid,
                phase: eframe::egui::TouchPhase::Move,
                pos: p3,
                force: Some(1.0),
            },
            eframe::egui::Event::PointerMoved(p3),
        ],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::Touch {
                device_id: dev,
                id: tid,
                phase: eframe::egui::TouchPhase::End,
                pos: p3,
                force: Some(1.0),
            },
            eframe::egui::Event::PointerButton {
                pos: p3,
                button: eframe::egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            },
        ],
    );

    assert_eq!(page.objects.len(), 1);
    match &page.objects[0] {
        DrawObject::Stroke { points, .. } => {
            assert_eq!(points.len(), 4);
            // Effective pressure = 0.2 + 0.8 * raw_force
            assert!((points[0].pressure - 0.20).abs() < 1e-4);
            assert!((points[1].pressure - 0.40).abs() < 1e-4);
            assert!((points[2].pressure - 0.60).abs() < 1e-4);
            assert!((points[3].pressure - 1.00).abs() < 1e-4);
        }
        other => panic!("Expected Stroke, got {other:?}"),
    }

    // 2. Input tanpa pressure (Mouse fallback -> effective_pressure(1.0) = 1.0)
    let m0 = to_screen(200.0, 200.0);
    let m1 = to_screen(220.0, 210.0);
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(m0),
            eframe::egui::Event::PointerButton {
                pos: m0,
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
            eframe::egui::Event::PointerMoved(m1),
        ],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: m1,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    assert_eq!(page.objects.len(), 2);
    match &page.objects[1] {
        DrawObject::Stroke { points, .. } => {
            assert_eq!(points.len(), 2);
            assert!((points[0].pressure - 1.0).abs() < 1e-4);
            assert!((points[1].pressure - 1.0).abs() < 1e-4);
        }
        other => panic!("Expected Stroke, got {other:?}"),
    }
    assert!(
        state
            .last_completed_raw_samples
            .iter()
            .all(|s| s.raw_pressure.is_none() && s.source == PointerSource::Mouse)
    );
}

#[test]
fn test_pointer_sampling_cancellation_via_pointer_gone_and_touch_cancel() {
    let ctx = eframe::egui::Context::default();
    let mut state = CanvasState {
        current_tool: ActiveTool::Pen,
        zoom: 1.0,
        ..Default::default()
    };
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "cancel-page".to_string();

    let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |x: f32, y: f32| origin + Vec2::new(x, y);

    // 1. Mulai menggambar lalu batalkan dengan Event::PointerGone
    let p0 = to_screen(80.0, 80.0);
    let p1 = to_screen(100.0, 90.0);
    step_test_canvas(
        &ctx,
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
        ],
    );
    assert!(state.draft_stroke.is_some());

    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerGone],
    );
    assert!(
        state.draft_stroke.is_none(),
        "PointerGone harus membatalkan draft_stroke aktif"
    );
    assert!(state.raw_stroke_samples.is_empty());
    assert!(
        page.objects.is_empty(),
        "Goresan yang dibatalkan tidak boleh disimpan ke page.objects"
    );

    // 2. Mulai menggambar dengan sentuhan lalu batalkan dengan TouchPhase::Cancel
    let dev = eframe::egui::TouchDeviceId(0);
    let tid = eframe::egui::TouchId::from(99_u64);
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(p0),
            eframe::egui::Event::Touch {
                device_id: dev,
                id: tid,
                phase: eframe::egui::TouchPhase::Start,
                pos: p0,
                force: Some(0.5),
            },
            eframe::egui::Event::PointerButton {
                pos: p0,
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
            eframe::egui::Event::Touch {
                device_id: dev,
                id: tid,
                phase: eframe::egui::TouchPhase::Move,
                pos: p1,
                force: Some(0.6),
            },
            eframe::egui::Event::PointerMoved(p1),
        ],
    );
    assert!(state.draft_stroke.is_some());

    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::Touch {
                device_id: dev,
                id: tid,
                phase: eframe::egui::TouchPhase::Cancel,
                pos: p1,
                force: None,
            },
            eframe::egui::Event::PointerButton {
                pos: p1,
                button: eframe::egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            },
        ],
    );
    assert!(state.draft_stroke.is_none());
    assert!(page.objects.is_empty());
}

#[test]
fn test_pointer_sampling_zoom_low_normal_high_and_page_space_consistency() {
    let ctx = eframe::egui::Context::default();
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "zoom-consistency-page".to_string();

    for &zoom in &[0.4_f32, 1.0_f32, 2.5_f32] {
        let mut state = CanvasState {
            current_tool: ActiveTool::Pen,
            zoom,
            ..Default::default()
        };
        page.objects.clear();

        let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
        let page_to_screen = |px: f32, py: f32| origin + Vec2::new(px * zoom, py * zoom);

        // Gerakan kecil dalam page-space (step 0.25 pt) pada berbagai tingkat zoom
        let p0 = page_to_screen(40.0, 50.0);
        let p1 = page_to_screen(40.25, 50.25);
        let p2 = page_to_screen(40.50, 50.50);

        step_test_canvas(
            &ctx,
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
            ],
        );
        step_test_canvas(
            &ctx,
            &mut page,
            &mut state,
            vec![eframe::egui::Event::PointerButton {
                pos: p2,
                button: eframe::egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
        );

        assert_eq!(page.objects.len(), 1, "Failed at zoom {zoom}");
        match &page.objects[0] {
            DrawObject::Stroke { points, .. } => {
                assert_eq!(points.len(), 3, "Points lost at zoom {zoom}");
                assert!((points[0].x - 40.0).abs() < 1e-3);
                assert!((points[1].x - 40.25).abs() < 1e-3);
                assert!((points[2].x - 40.50).abs() < 1e-3);
            }
            other => panic!("Expected Stroke, got {other:?}"),
        }
    }
}

#[test]
fn test_lasso_and_eraser_high_frequency_sampling() {
    let ctx = eframe::egui::Context::default();
    let mut state = CanvasState {
        current_tool: ActiveTool::Lasso,
        zoom: 1.0,
        ..Default::default()
    };
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "lasso-eraser-sampling".to_string();

    // Tempatkan goresan titik kecil di (52.0, 52.0) untuk diuji dengan lasso pendek & cepat
    page.objects.push(DrawObject::Stroke {
        id: "tiny-dot".to_string(),
        points: vec![StrokePoint::new(52.0, 52.0, 1.0)],
        color: ColorData::from(Color32::BLACK),
        width: 1.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    });
    // Tempatkan 3 goresan vertikal di x=120, x=160, x=200 untuk diuji dengan sapuan eraser cepat
    for (idx, x) in [120.0_f32, 160.0, 200.0].into_iter().enumerate() {
        page.objects.push(DrawObject::Stroke {
            id: format!("vline-{idx}"),
            points: vec![
                StrokePoint::new(x, 80.0, 1.0),
                StrokePoint::new(x, 140.0, 1.0),
            ],
            color: ColorData::from(Color32::BLACK),
            width: 2.0,
            is_highlighter: false,
            style: StrokeStyle::Solid,
        });
    }
    state.rebuild_spatial_grid(&page.id, &page.objects);

    let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |x: f32, y: f32| origin + Vec2::new(x, y);

    // 1. Lasso pendek (< 5px excursion) dengan banyak perubahan arah dalam satu frame
    let l0 = to_screen(50.0, 50.0);
    let l1 = to_screen(54.5, 50.0);
    let l2 = to_screen(54.5, 54.5);
    let l3 = to_screen(50.0, 54.5);

    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(l0),
            eframe::egui::Event::PointerButton {
                pos: l0,
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
            eframe::egui::Event::PointerMoved(l1),
            eframe::egui::Event::PointerMoved(l2),
            eframe::egui::Event::PointerMoved(l3),
        ],
    );
    assert_eq!(
        state.lasso_points.len(),
        4,
        "Seluruh 4 titik lasso dalam satu frame wajib terkumpul"
    );

    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: l3,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );
    assert_eq!(
        state.selected_ids,
        vec!["tiny-dot".to_string()],
        "Lasso pendek (< 6px) harus tetap berhasil memilih objek di dalamnya"
    );

    // 2. Eraser dengan gerakan cepat dari x=100 ke x=220 dalam satu langkah (melintasi x=120, 160, 200)
    state.current_tool = ActiveTool::Eraser;
    state.eraser_mode = EraserMode::WholeStroke;
    let e_start = to_screen(100.0, 110.0);
    let e_end = to_screen(220.0, 110.0);

    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(e_start),
            eframe::egui::Event::PointerButton {
                pos: e_start,
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
            eframe::egui::Event::PointerMoved(e_end),
        ],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: e_end,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    assert_eq!(
        page.objects.len(),
        1,
        "Gerakan cepat eraser dari x=100 ke x=220 harus menghapus ketiga garis vertikal tanpa melompati jalur"
    );
    assert_eq!(page.objects[0].id(), "tiny-dot");
}

#[test]
fn test_sampling_engine_high_frequency_benchmark() {
    let dev = eframe::egui::TouchDeviceId(0);
    let tid = eframe::egui::TouchId::from(7_u64);
    let mut raw_events = Vec::with_capacity(2000);
    for i in 0..1000 {
        let x = 50.0 + (i as f32) * 0.4;
        let y = 100.0 + ((i as f32) * 0.1).sin() * 8.0;
        let pos = Pos2::new(x, y);
        let force = 0.3 + 0.6 * ((i as f32) * 0.05).cos().abs();
        raw_events.push(eframe::egui::Event::Touch {
            device_id: dev,
            id: tid,
            phase: if i == 0 {
                eframe::egui::TouchPhase::Start
            } else {
                eframe::egui::TouchPhase::Move
            },
            pos,
            force: Some(force),
        });
        raw_events.push(eframe::egui::Event::PointerMoved(pos));
    }

    let start_time = std::time::Instant::now();
    let batch =
        collect_frame_pointer_batch(&raw_events, Some(tid), Some(Pos2::new(50.0, 100.0)), None);
    let mut raw_samples = Vec::with_capacity(batch.events.len());
    let mut draft_stroke = Vec::with_capacity(batch.events.len());
    for (seq, ev) in batch.events.iter().enumerate() {
        let sample = RawPointerSample {
            screen_pos: ev.screen_pos,
            page_pos: ev.screen_pos,
            raw_pressure: ev.raw_pressure,
            effective_pressure: ev.raw_pressure.unwrap_or(1.0),
            phase: ev.phase,
            source: ev.source,
            sequence: seq as u64,
            dt_secs: 0.001,
        };
        append_stroke_sample(&mut raw_samples, &mut draft_stroke, sample, true, false);
    }
    let filtered = crate::geometry::filter_stroke_points_adaptive(&draft_stroke, 3.0, false);
    let elapsed = start_time.elapsed();

    assert_eq!(batch.events.len(), 1000);
    assert_eq!(raw_samples.len(), 1000);
    assert_eq!(draft_stroke.len(), 1000);
    assert!(!filtered.is_empty());
    assert!(
        elapsed.as_millis() < 50,
        "Pemrosesan 1000 sampel high-frequency harus sangat cepat (< 50ms), aktual: {elapsed:?}"
    );
}

#[test]
fn test_track2_pen_pencil_highlighter_rendering_and_width_parity() {
    let ctx = eframe::egui::Context::default();
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "track2-tool-parity".to_string();

    for (tool, expected_width) in [
        (ActiveTool::Pen, 3.0_f32),
        (ActiveTool::Pencil, 2.5_f32),
        (ActiveTool::Highlighter, 18.0_f32),
    ] {
        let mut state = CanvasState {
            current_tool: tool,
            stroke_width: 3.0,
            zoom: 1.5,
            ..Default::default()
        };
        page.objects.clear();

        let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
        let to_screen = |x: f32, y: f32| origin + Vec2::new(x * 1.5, y * 1.5);

        let p0 = to_screen(40.0, 40.0);
        let p1 = to_screen(60.0, 50.0);
        let p2 = to_screen(45.0, 70.0); // Sudut tajam

        step_test_canvas(
            &ctx,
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
            ],
        );
        assert!(state.draft_stroke.is_some());

        step_test_canvas(
            &ctx,
            &mut page,
            &mut state,
            vec![eframe::egui::Event::PointerButton {
                pos: p2,
                button: eframe::egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
        );

        assert_eq!(page.objects.len(), 1);
        match &page.objects[0] {
            DrawObject::Stroke {
                width,
                is_highlighter,
                points,
                ..
            } => {
                assert!((*width - expected_width).abs() < 1e-4);
                assert_eq!(*is_highlighter, tool == ActiveTool::Highlighter);
                assert_eq!(points.len(), 3);
            }
            other => panic!("Expected Stroke, got {other:?}"),
        }

        // Render frame berikutnya untuk memverifikasi pembuatan dan pembacaan cache masing-masing alat
        step_test_canvas(&ctx, &mut page, &mut state, vec![]);
        if tool == ActiveTool::Highlighter {
            assert_eq!(state.highlighter_cache.len(), 1);
            assert!(state.mesh_cache.is_empty());
        } else {
            assert_eq!(state.mesh_cache.len(), 1);
        }
    }
}

#[test]
fn test_track4_canvas_lasso_selection_zoom_drag_and_stale_id_cleanup() {
    let ctx = eframe::egui::Context::default();
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "track4-lasso-page".to_string();

    // 1. Uji konsistensi seleksi lasso pada berbagai tingkat zoom (0.5x, 1.0x, 2.5x)
    for &zoom in &[0.5_f32, 1.0_f32, 2.5_f32] {
        let mut state = CanvasState {
            current_tool: ActiveTool::Lasso,
            lasso_selection_mode: crate::model::LassoSelectionMode::Containment,
            zoom,
            ..Default::default()
        };
        page.objects = vec![
            DrawObject::Stroke {
                id: "s-in".into(),
                points: vec![
                    StrokePoint::new(30.0, 30.0, 0.6),
                    StrokePoint::new(60.0, 60.0, 0.6),
                ],
                color: ColorData::from(Color32::BLACK),
                width: 3.0,
                is_highlighter: false,
                style: StrokeStyle::Solid,
            },
            DrawObject::Shape {
                id: "sh-partial".into(),
                shape_type: ShapeKind::Rectangle,
                x: 70.0,
                y: 30.0,
                width: 60.0, // x: 70..130 (keluar dari lasso x: 10..100)
                height: 40.0,
                color: ColorData::from(Color32::BLUE),
                stroke_width: 2.0,
                fill: None,
                rotation: 0.0,
                corner_radius: 0.0,
                label: None,
                locked: false,
                curve_points: Vec::new(),
            },
        ];
        state.rebuild_spatial_grid(&page.id, &page.objects);

        let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
        let to_screen = |px: f32, py: f32| origin + Vec2::new(px * zoom, py * zoom);

        let p0 = to_screen(10.0, 10.0);
        let p1 = to_screen(100.0, 10.0);
        let p2 = to_screen(100.0, 100.0);
        let p3 = to_screen(10.0, 100.0);

        step_test_canvas(
            &ctx,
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
            ],
        );
        step_test_canvas(
            &ctx,
            &mut page,
            &mut state,
            vec![eframe::egui::Event::PointerButton {
                pos: p3,
                button: eframe::egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
        );

        // Pada Containment mode, hanya "s-in" yang terpilih di semua level zoom
        assert_eq!(
            state.selected_ids,
            vec!["s-in".to_string()],
            "Hasil Containment lasso harus konsisten pada zoom={zoom}"
        );
        // Lasso tidak boleh menambahkan snapshot undo palsu
        assert!(!state.can_undo(&page.id));
    }

    // 2. Uji penghapusan objek terpilih menggunakan Eraser: tidak boleh meninggalkan stale ID di selected_ids
    let mut state = CanvasState {
        selected_ids: vec!["s-in".to_string(), "sh-partial".to_string()],
        eraser_mode: EraserMode::WholeStroke,
        ..Default::default()
    };
    state.rebuild_spatial_grid(&page.id, &page.objects);
    assert!(state.erase_at(&mut page, Pos2::new(45.0, 45.0), 6.0));
    assert_eq!(
        state.selected_ids,
        vec!["sh-partial".to_string()],
        "Objek yang dihapus dengan Eraser wajib langsung dibersihkan dari selected_ids (tanpa stale ID)"
    );
}

#[test]
fn test_hotfix_stylus_touch_end_with_pointer_gone_commits_once_and_preserves_metadata() {
    let ctx = eframe::egui::Context::default();
    let mut state = CanvasState {
        current_tool: ActiveTool::Pen,
        zoom: 1.0,
        pressure_sensitivity_enabled: true,
        pressure_min: 0.2,
        pressure_multiplier: 1.0,
        ..Default::default()
    };
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "stylus-pointer-gone-page".to_string();

    let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |x: f32, y: f32| origin + Vec2::new(x, y);

    let dev = eframe::egui::TouchDeviceId(1);
    let tid = eframe::egui::TouchId::from(42_u64);
    let p0 = to_screen(40.0, 50.0);
    let p1 = to_screen(80.0, 70.0);
    let p2 = to_screen(120.0, 90.0);

    // Frame 1: Stylus Start -> Move
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::Touch {
                device_id: dev,
                id: tid,
                phase: eframe::egui::TouchPhase::Start,
                pos: p0,
                force: Some(0.30),
            },
            eframe::egui::Event::PointerButton {
                pos: p0,
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
            eframe::egui::Event::Touch {
                device_id: dev,
                id: tid,
                phase: eframe::egui::TouchPhase::Move,
                pos: p1,
                force: Some(0.75),
            },
            eframe::egui::Event::PointerMoved(p1),
        ],
    );
    assert!(state.draft_stroke.is_some());

    // Frame 2: Stylus Move -> TouchPhase::End + PointerButton(released) + PointerGone dalam batch yang sama
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::Touch {
                device_id: dev,
                id: tid,
                phase: eframe::egui::TouchPhase::End,
                pos: p2,
                force: Some(0.45),
            },
            eframe::egui::Event::PointerButton {
                pos: p2,
                button: eframe::egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            },
            eframe::egui::Event::PointerGone,
        ],
    );

    // Wajib commit tepat 1 stroke ke page.objects, tidak ada draft tersisa, tidak ada duplikat
    assert_eq!(
        page.objects.len(),
        1,
        "Goresan stylus wajib tersimpan permanen meski PointerGone menyertai TouchPhase::End"
    );
    assert!(state.draft_stroke.is_none());
    assert!(state.active_stroke_page_id.is_none());
    assert!(!state.pointer_gesture_active);
    assert!(state.active_touch_id.is_none());

    match &page.objects[0] {
        DrawObject::Stroke { points, .. } => {
            assert_eq!(points.len(), 3);
            assert!((points[2].x - 120.0).abs() < 1e-3);
            assert!((points[2].y - 90.0).abs() < 1e-3);
            let expected_end_p = state.effective_pressure(0.45);
            assert!(
                (points[2].pressure - expected_end_p).abs() < 1e-4,
                "Pressure titik akhir stylus harus terjaga ({} vs {expected_end_p})",
                points[2].pressure
            );
        }
        other => panic!("Expected Stroke, got {other:?}"),
    }

    // Release sample metadata wajib mempertahankan PointerSource::Touch, bukan Mouse
    let last_sample = state
        .last_completed_raw_samples
        .last()
        .expect("raw samples recorded");
    assert_eq!(last_sample.phase, PointerSamplePhase::Release);
    assert_eq!(
        last_sample.source,
        PointerSource::Touch {
            device_id: dev,
            id: tid,
        }
    );
    assert_eq!(last_sample.raw_pressure, Some(0.45));

    // Frame 3: Frame berikutnya yang hanya berisi PointerGone tidak boleh merusak stroke yang sudah ter-commit
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerGone],
    );
    assert_eq!(page.objects.len(), 1);

    // Undo/Redo setelah stylus finalization harus bekerja normal (hanya 1 undo snapshot)
    assert_eq!(state.undo_stacks.get(&page.id).unwrap().len(), 1);
    state.undo(&mut page);
    assert!(page.objects.is_empty());
    state.redo(&mut page);
    assert_eq!(page.objects.len(), 1);
}

#[test]
fn test_hotfix_unrelated_touch_cancel_and_short_stylus_stroke_with_pointer_gone() {
    let ctx = eframe::egui::Context::default();
    let mut state = CanvasState {
        current_tool: ActiveTool::Pen,
        zoom: 1.0,
        ..Default::default()
    };
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "stylus-unrelated-cancel".to_string();

    let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |x: f32, y: f32| origin + Vec2::new(x, y);

    let dev = eframe::egui::TouchDeviceId(1);
    let stylus_tid = eframe::egui::TouchId::from(10_u64);
    let palm_tid = eframe::egui::TouchId::from(99_u64);
    let p0 = to_screen(50.0, 50.0);
    let p1 = to_screen(52.0, 51.0); // Goresan pendek (< 6px drag threshold)

    // 1. Pembatalan TouchId lain (mis. telapak tangan) tidak boleh membatalkan goresan stylus aktif
    let batch_with_unrelated_cancel = collect_frame_pointer_batch(
        &[
            eframe::egui::Event::Touch {
                device_id: dev,
                id: palm_tid,
                phase: eframe::egui::TouchPhase::Cancel,
                pos: to_screen(200.0, 200.0),
                force: None,
            },
            eframe::egui::Event::PointerMoved(p1),
        ],
        None,
        None,
        None,
    );
    assert!(
        !batch_with_unrelated_cancel.should_cancel(),
        "TouchPhase::Cancel tanpa sentuhan aktif tidak boleh membatalkan interaksi mouse"
    );

    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::Touch {
                device_id: dev,
                id: stylus_tid,
                phase: eframe::egui::TouchPhase::Start,
                pos: p0,
                force: Some(0.6),
            },
            eframe::egui::Event::PointerButton {
                pos: p0,
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );
    assert!(state.active_touch_id == Some(stylus_tid));

    // Frame dengan pembatalan palm_tid di tengah goresan stylus_tid + selesai dengan goresan pendek + PointerGone
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::Touch {
                device_id: dev,
                id: palm_tid,
                phase: eframe::egui::TouchPhase::Cancel,
                pos: to_screen(250.0, 250.0),
                force: None,
            },
            eframe::egui::Event::Touch {
                device_id: dev,
                id: stylus_tid,
                phase: eframe::egui::TouchPhase::Move,
                pos: p1,
                force: Some(0.8),
            },
            eframe::egui::Event::PointerMoved(p1),
            eframe::egui::Event::Touch {
                device_id: dev,
                id: stylus_tid,
                phase: eframe::egui::TouchPhase::End,
                pos: p1,
                force: Some(0.5),
            },
            eframe::egui::Event::PointerButton {
                pos: p1,
                button: eframe::egui::PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            },
            eframe::egui::Event::PointerGone,
        ],
    );

    assert_eq!(
        page.objects.len(),
        1,
        "Goresan pendek stylus tetap wajib ter-commit meski ada TouchPhase::Cancel dari ID lain dan PointerGone"
    );
    assert!(state.draft_stroke.is_none());
}

#[test]
fn test_canvas_1000_percent_zoom_drawing_lasso_and_eraser() {
    assert!((CanvasState::MAX_ZOOM - 10.0).abs() < 1e-6);

    let ctx = eframe::egui::Context::default();
    let zoom = CanvasState::MAX_ZOOM;
    let mut state = CanvasState {
        current_tool: ActiveTool::Pen,
        zoom,
        ..Default::default()
    };
    let mut page = Page::new(PageTemplate::Grid);
    page.id = "zoom-1000-page".to_string();

    let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |px: f32, py: f32| origin + Vec2::new(px * zoom, py * zoom);

    // 1. Gambar goresan presisi di zoom 1000%
    let p0 = to_screen(10.0, 10.0);
    let p1 = to_screen(12.5, 11.5);
    let p2 = to_screen(15.0, 10.0);
    step_test_canvas(
        &ctx,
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
        ],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: p2,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    assert_eq!(page.objects.len(), 1);
    if let DrawObject::Stroke { points, .. } = &page.objects[0] {
        assert_eq!(points.len(), 3);
        assert!((points[0].x - 10.0).abs() < 1e-3);
        assert!((points[1].x - 12.5).abs() < 1e-3);
        assert!((points[2].x - 15.0).abs() < 1e-3);
    } else {
        panic!("Expected Stroke");
    }

    // 2. Render mesh cache pada zoom 1000%
    step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    assert_eq!(state.mesh_cache.len(), 1);

    // 3. Lasso selection pada zoom 1000%
    state.current_tool = ActiveTool::Lasso;
    state.lasso_selection_mode = crate::model::LassoSelectionMode::Containment;
    let l0 = to_screen(5.0, 5.0);
    let l1 = to_screen(20.0, 5.0);
    let l2 = to_screen(20.0, 18.0);
    let l3 = to_screen(5.0, 18.0);
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(l0),
            eframe::egui::Event::PointerButton {
                pos: l0,
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
            eframe::egui::Event::PointerMoved(l1),
            eframe::egui::Event::PointerMoved(l2),
            eframe::egui::Event::PointerMoved(l3),
        ],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: l3,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );
    assert_eq!(state.selected_ids.len(), 1);

    // 4. Eraser pada zoom 1000%
    let erase_radius = (3.8 / state.zoom).clamp(1.8, 4.5);
    state.eraser_mode = EraserMode::WholeStroke;
    assert!(state.erase_at(&mut page, Pos2::new(12.5, 11.5), erase_radius));
    assert!(page.objects.is_empty());
    assert!(state.selected_ids.is_empty());
}

#[test]
fn test_highlighter_compositing_same_color_no_stacking_and_different_colors_distinct() {
    use crate::canvas::highlighter_renderer::composite_highlighter_groups_to_color_image;
    use crate::geometry::{HighlighterStrokeInput, MaskTransform, group_highlighters_by_rgb};

    let s_h = vec![
        StrokePoint::new(20.0, 50.0, 1.0),
        StrokePoint::new(80.0, 50.0, 1.0),
    ];
    let s_v = vec![
        StrokePoint::new(50.0, 20.0, 1.0),
        StrokePoint::new(50.0, 80.0, 1.0),
    ];
    let alpha = 95u8;
    let transform = MaskTransform {
        origin_x: 0.0,
        origin_y: 0.0,
        scale: 1.0,
    };

    // Single stroke vs overlapping same-color strokes
    let g1 = group_highlighters_by_rgb([HighlighterStrokeInput {
        points: &s_h,
        rgb: (255, 235, 59),
        width: 18.0,
        alpha,
        style: StrokeStyle::Solid,
    }]);
    let img1 = composite_highlighter_groups_to_color_image(&g1, 100, 100, transform, 3);

    let g2 = group_highlighters_by_rgb([
        HighlighterStrokeInput {
            points: &s_h,
            rgb: (255, 235, 59),
            width: 18.0,
            alpha,
            style: StrokeStyle::Solid,
        },
        HighlighterStrokeInput {
            points: &s_v,
            rgb: (255, 235, 59),
            width: 18.0,
            alpha,
            style: StrokeStyle::Solid,
        },
    ]);
    let img2 = composite_highlighter_groups_to_color_image(&g2, 100, 100, transform, 3);

    let px_single = img1.pixels[50 * 100 + 50];
    let px_overlap = img2.pixels[50 * 100 + 50];
    assert_eq!(px_single.a(), alpha);
    assert_eq!(
        px_overlap, px_single,
        "Overlapping same-color highlighters must have identical color and alpha as a single stroke"
    );

    // Different colors overlapping must blend and remain distinct from single color
    let g_diff = group_highlighters_by_rgb([
        HighlighterStrokeInput {
            points: &s_h,
            rgb: (255, 235, 59),
            width: 18.0,
            alpha,
            style: StrokeStyle::Solid,
        },
        HighlighterStrokeInput {
            points: &s_v,
            rgb: (0, 200, 255),
            width: 18.0,
            alpha,
            style: StrokeStyle::Solid,
        },
    ]);
    let img_diff = composite_highlighter_groups_to_color_image(&g_diff, 100, 100, transform, 3);
    let px_diff_overlap = img_diff.pixels[50 * 100 + 50];
    let px_only_cyan = img_diff.pixels[25 * 100 + 50];
    assert_ne!(px_diff_overlap, px_single);
    assert_ne!(px_diff_overlap, px_only_cyan);
    assert!(
        px_diff_overlap.a() > alpha,
        "Different-color overlap should accumulate SrcOver coverage"
    );
}

#[test]
fn test_highlighter_active_preview_commit_undo_redo_zoom_and_zoom_window() {
    let ctx = eframe::egui::Context::default();
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "hl-lifecycle-page".to_string();

    let mut state = CanvasState {
        current_tool: ActiveTool::Highlighter,
        stroke_color: Color32::from_rgb(255, 225, 50),
        stroke_width: 3.0,
        highlighter_opacity: 0.4,
        zoom: 1.0,
        ..Default::default()
    };

    let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |x: f32, y: f32| origin + Vec2::new(x, y);

    // 1. Active draft stroke preview populates highlighter_cache without mesh_cache
    let p0 = to_screen(40.0, 60.0);
    let p1 = to_screen(160.0, 60.0);
    step_test_canvas(
        &ctx,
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
        ],
    );
    assert!(state.draft_stroke.is_some());
    assert_eq!(state.highlighter_cache.len(), 1);
    assert!(state.mesh_cache.is_empty());

    // 2. Commit stroke -> ColorData stores unmultiplied RGB + expected alpha
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: p1,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );
    assert_eq!(page.objects.len(), 1);
    if let DrawObject::Stroke {
        color,
        is_highlighter,
        ..
    } = &page.objects[0]
    {
        assert!(*is_highlighter);
        assert_eq!((color.r, color.g, color.b), (255, 225, 50));
        assert_eq!(color.a, 102);
    } else {
        panic!("Expected highlighter stroke");
    }

    // 3. Second crossing stroke & Zoom Window rendering
    let q0 = to_screen(100.0, 30.0);
    let q1 = to_screen(100.0, 120.0);
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(q0),
            eframe::egui::Event::PointerButton {
                pos: q0,
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
            eframe::egui::Event::PointerMoved(q1),
        ],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: q1,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );
    assert_eq!(page.objects.len(), 2);
    assert_eq!(state.highlighter_cache.len(), 1);

    // Zoom Window renders into HighlighterCacheScope::ZoomWindow cleanly
    state.zoom_target_rect =
        eframe::egui::Rect::from_min_size(Pos2::new(20.0, 20.0), Vec2::new(180.0, 120.0));
    let _ = ctx.run(
        eframe::egui::RawInput {
            screen_rect: Some(eframe::egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1000.0, 1000.0),
            )),
            ..Default::default()
        },
        |ctx| {
            eframe::egui::CentralPanel::default().show(ctx, |ui| {
                crate::canvas::zoom_window::render_zoom_window_canvas(
                    ui, &mut page, &mut state, 2.0,
                );
            });
        },
    );
    assert_eq!(state.highlighter_cache.len(), 2);
    assert!(state.mesh_cache.is_empty());

    // 4. Undo & Redo invalidate cache properly
    state.undo(&mut page);
    assert_eq!(page.objects.len(), 1);
    assert!(state.highlighter_cache.is_empty());
    step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    assert_eq!(state.highlighter_cache.len(), 1);

    state.undo(&mut page);
    assert!(page.objects.is_empty());
    step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    assert!(state.highlighter_cache.is_empty());

    state.redo(&mut page);
    assert_eq!(page.objects.len(), 1);
    step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    assert_eq!(state.highlighter_cache.len(), 1);

    // 5. Opacity change & Zoom In / Out (0.5x .. 10.0x) render cleanly
    state.highlighter_opacity = 0.6;
    step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    state.zoom = 0.5;
    step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    state.zoom = 10.0;
    step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    assert_eq!(state.highlighter_cache.len(), 1);
}

#[test]
fn test_hold_to_snap_wavy_stroke_converts_to_line_with_undo_and_respects_smart_guides() {
    let ctx = eframe::egui::Context::default();
    let mut page = Page::new(PageTemplate::Blank);
    page.id = "hold-wavy-smart-guides-test".to_string();

    let mut state = CanvasState {
        current_tool: ActiveTool::Pen,
        auto_shape_enabled: true,
        smart_guides: false,
        zoom: 1.0,
        ..Default::default()
    };

    let origin = step_test_canvas(&ctx, &mut page, &mut state, vec![]);
    let to_screen = |x: f32, y: f32| origin + Vec2::new(x, y);

    // 1. Gambar goresan acak bergelombang dari (40, 120) ke (240, 120)
    let mut pts = Vec::new();
    for i in 0..=20 {
        let t = i as f32 / 20.0;
        let x = 40.0 + t * 200.0;
        let y = 120.0 - (t * std::f32::consts::TAU * 2.5).sin() * 35.0;
        pts.push(to_screen(x, y));
    }

    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(pts[0]),
            eframe::egui::Event::PointerButton {
                pos: pts[0],
                button: eframe::egui::PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            },
        ],
    );
    for &pt in &pts[1..] {
        step_test_canvas(
            &ctx,
            &mut page,
            &mut state,
            vec![eframe::egui::Event::PointerMoved(pt)],
        );
    }

    // Simulasikan hold >500ms di ujung akhir -> konversi ke garis lurus antara titik awal dan akhir
    state.last_stroke_move_time =
        Some(std::time::Instant::now() - std::time::Duration::from_millis(650));
    step_test_canvas(&ctx, &mut page, &mut state, vec![]);

    let rec = state
        .recognized_draft_shape
        .as_ref()
        .expect("Wavy open stroke held at end must convert to straight Line");
    assert_eq!(rec.kind, ShapeKind::Line);
    assert!((rec.x - 40.0).abs() < 1e-2);
    assert!((rec.y - 120.0).abs() < 1e-2);
    assert!((rec.width - 200.0).abs() < 1e-2);
    assert!(rec.height.abs() < 1e-1);

    // 2. Saat smart_guides == false, geser ujung garis ke (140, 125) (~2.86 deg) -> TIDAK boleh snap ke 0 deg
    let drag_target = to_screen(140.0, 125.0);
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(drag_target)],
    );
    let rec_free = state.recognized_draft_shape.as_ref().unwrap();
    assert!(
        (rec_free.width - 100.0).abs() < 1e-2 && (rec_free.height - 5.0).abs() < 1e-2,
        "With smart_guides=false, line endpoint must follow cursor freely without 15-deg magnetic snap, got ({}, {})",
        rec_free.width,
        rec_free.height
    );

    // 3. Menahan Shift tetap mengunci sudut ke kelipatan 15 deg meskipun smart_guides == false
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(to_screen(142.0, 125.0))],
    );
    let _ = ctx.run(
        eframe::egui::RawInput {
            screen_rect: Some(eframe::egui::Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(1000.0, 1000.0),
            )),
            events: vec![eframe::egui::Event::PointerMoved(drag_target)],
            modifiers: eframe::egui::Modifiers::SHIFT,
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
    let rec_shift = state.recognized_draft_shape.as_ref().unwrap();
    assert!(
        rec_shift.height.abs() < 1e-3,
        "Shift-drag must still snap angle to 0 deg, got height={}",
        rec_shift.height
    );

    // 4. Saat smart_guides == true (tanpa Shift), sudut ~2.86 deg kembali snap magnetik ke 0 deg
    state.smart_guides = true;
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(drag_target)],
    );
    let rec_guided = state.recognized_draft_shape.as_ref().unwrap();
    assert!(
        rec_guided.height.abs() < 1e-3,
        "With smart_guides=true, near-horizontal line must snap to 0 deg, got height={}",
        rec_guided.height
    );

    // 5. Matikan kembali smart_guides, geser bebas ke (140, 125) dan lepaskan untuk commit
    state.smart_guides = false;
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerMoved(drag_target)],
    );
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: drag_target,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );

    assert_eq!(page.objects.len(), 1);
    let line_id = match &page.objects[0] {
        DrawObject::Shape {
            id,
            shape_type,
            x,
            y,
            width,
            height,
            ..
        } => {
            assert_eq!(*shape_type, ShapeKind::Line);
            assert!((*x - 40.0).abs() < 1e-2);
            assert!((*y - 120.0).abs() < 1e-2);
            assert!((*width - 100.0).abs() < 1e-2);
            assert!((*height - 5.0).abs() < 1e-2);
            id.clone()
        }
        other => panic!("Expected committed Line shape, got {other:?}"),
    };

    // Undo #1 -> kembali ke goresan bergelombang asli; Undo #2 -> halaman kosong
    state.undo(&mut page);
    assert_eq!(page.objects.len(), 1);
    assert!(matches!(page.objects[0], DrawObject::Stroke { .. }));
    state.undo(&mut page);
    assert!(page.objects.is_empty());

    // Redo x2 -> kembali ke garis lurus yang telah di-commit
    state.redo(&mut page);
    state.redo(&mut page);
    assert_eq!(page.objects.len(), 1);

    // 6. Geser garis yang sudah di-commit di dekat objek lain saat smart_guides == false -> bebas tanpa snapping
    page.objects.push(DrawObject::Shape {
        id: "ref-rect".to_string(),
        shape_type: ShapeKind::Rectangle,
        x: 100.0,
        y: 220.0,
        width: 120.0,
        height: 60.0,
        color: ColorData {
            r: 0,
            g: 0,
            b: 0,
            a: 255,
        },
        stroke_width: 2.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    });
    state.current_tool = ActiveTool::Lasso;
    state.selected_ids = vec![line_id];
    let grab = to_screen(90.0, 122.5);
    let drop_near_align = to_screen(147.0, 122.5); // geser +57 -> x menjadi 97.0 (dalam radius 8px dari x=100)
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![
            eframe::egui::Event::PointerMoved(grab),
            eframe::egui::Event::PointerButton {
                pos: grab,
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
        vec![eframe::egui::Event::PointerMoved(drop_near_align)],
    );
    assert!(
        state.active_alignment_guides.is_empty(),
        "Alignment guides must stay empty when smart_guides=false"
    );
    if let DrawObject::Shape { x, .. } = &page.objects[0] {
        assert!(
            (*x - 97.0).abs() < 1e-2,
            "Line must not snap to x=100.0 when smart_guides=false, got x={x}"
        );
    }
    step_test_canvas(
        &ctx,
        &mut page,
        &mut state,
        vec![eframe::egui::Event::PointerButton {
            pos: drop_near_align,
            button: eframe::egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
    );
}
