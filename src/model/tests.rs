use super::objects::default_sticky_text_color;
use super::*;
use eframe::egui::Color32;

#[test]
fn test_draw_object_stroke_roundtrip() {
    let obj = DrawObject::Stroke {
        id: "stroke-123".to_string(),
        points: vec![
            StrokePoint {
                x: 10.0,
                y: 20.0,
                pressure: 0.8,
            },
            StrokePoint {
                x: 30.0,
                y: 40.0,
                pressure: 0.9,
            },
        ],
        color: ColorData {
            r: 255,
            g: 0,
            b: 0,
            a: 255,
        },
        width: 3.5,
        is_highlighter: false,
        style: StrokeStyle::Dashed,
    };

    let json = serde_json::to_string(&obj).expect("serialize");
    let decoded: DrawObject = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(obj, decoded);

    // Backward compatibility: verify legacy JSON without `style` defaults to Solid
    let legacy_json = r#"{
            "type": "Stroke",
            "id": "legacy-stroke",
            "points": [{"x": 0.0, "y": 0.0, "pressure": 1.0}],
            "color": {"r": 0, "g": 0, "b": 0, "a": 255},
            "width": 2.0,
            "is_highlighter": false
        }"#;
    let legacy_decoded: DrawObject =
        serde_json::from_str(legacy_json).expect("deserialize legacy stroke");
    if let DrawObject::Stroke { style, points, .. } = legacy_decoded {
        assert_eq!(style, StrokeStyle::Solid);
        assert_eq!(points.len(), 1);
    } else {
        panic!("Expected Stroke object");
    }
}

#[test]
fn test_app_settings_pressure_calculation() {
    let mut settings = AppSettings::default();
    assert!(settings.pressure_sensitivity_enabled);
    assert!((settings.effective_pressure(0.5) - 0.55).abs() < 1e-4);
    assert!((settings.effective_pressure(0.0) - 0.1).abs() < 1e-4); // clamped to min 0.1
    assert_eq!(settings.effective_pressure(1.0), 1.0);

    settings.pressure_multiplier = 1.5;
    assert!((settings.effective_pressure(0.4) - 0.64).abs() < 1e-4);

    settings.pressure_sensitivity_enabled = false;
    assert_eq!(settings.effective_pressure(0.2), 1.0); // when disabled, always 1.0
}

#[test]
fn test_draw_object_shape_roundtrip() {
    let obj = DrawObject::Shape {
        id: "shape-123".to_string(),
        shape_type: ShapeKind::Ellipse,
        x: 15.0,
        y: 25.0,
        width: 100.0,
        height: 80.0,
        color: ColorData {
            r: 0,
            g: 120,
            b: 255,
            a: 255,
        },
        stroke_width: 2.0,
        fill: Some(ColorData {
            r: 200,
            g: 220,
            b: 255,
            a: 100,
        }),
        rotation: 0.5,
        corner_radius: 8.0,
        label: Some(Box::new(ShapeLabel {
            text: "Node A".to_string(),
            font_size: 14.0,
            color: ColorData {
                r: 0,
                g: 0,
                b: 0,
                a: 255,
            },
            alignment: TextAlign::Center,
            vertical_alignment: VerticalAlign::Middle,
        })),
        locked: true,
        curve_points: Vec::new(),
    };

    let json = serde_json::to_string(&obj).expect("serialize");
    let decoded: DrawObject = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(obj, decoded);
}

#[test]
fn test_draw_object_compacted_size_and_shape_label_roundtrip() {
    assert!(
        std::mem::size_of::<DrawObject>() <= 128,
        "DrawObject size {} exceeded 128-byte target",
        std::mem::size_of::<DrawObject>()
    );
    let legacy_json = r#"{
            "type": "Shape",
            "id": "s-legacy",
            "shape_type": "Rectangle",
            "x": 10.0,
            "y": 20.0,
            "width": 100.0,
            "height": 50.0,
            "color": {"r": 0, "g": 0, "b": 0, "a": 255},
            "stroke_width": 2.0,
            "fill": null,
            "label": {
                "text": "Legacy Node",
                "font_size": 14.0,
                "color": {"r": 0, "g": 0, "b": 0, "a": 255}
            }
        }"#;
    let decoded: DrawObject = serde_json::from_str(legacy_json).expect("decode legacy label");
    if let DrawObject::Shape { label, .. } = decoded {
        assert_eq!(label.unwrap().text, "Legacy Node");
    } else {
        panic!("expected Shape");
    }
}

#[test]
fn test_draw_object_text_and_sticky_roundtrip() {
    let text_obj = DrawObject::Text {
        id: "text-1".to_string(),
        x: 50.0,
        y: 50.0,
        text: "Hello RustNotes!\nLine 2".to_string(),
        font_size: 18.0,
        color: ColorData {
            r: 30,
            g: 30,
            b: 30,
            a: 255,
        },
        rotation: 0.0,
        font_family: FontFamilyPreset::Monospace,
        bold: true,
        italic: true,
        alignment: TextAlign::Right,
    };
    let json_text = serde_json::to_string(&text_obj).expect("serialize");
    let decoded_text: DrawObject = serde_json::from_str(&json_text).expect("deserialize");
    assert_eq!(text_obj, decoded_text);

    let sticky_obj = DrawObject::StickyNote {
        id: "sticky-1".to_string(),
        x: 100.0,
        y: 100.0,
        width: 200.0,
        height: 150.0,
        text: "Remember to test edge cases".to_string(),
        color: ColorData {
            r: 254,
            g: 243,
            b: 189,
            a: 255,
        },
        text_color: ColorData {
            r: 20,
            g: 20,
            b: 20,
            a: 255,
        },
        font_size: 16.0,
        font_family: FontFamilyPreset::Serif,
        bold: true,
        italic: false,
        alignment: TextAlign::Center,
        rotation: 0.15,
    };
    let json_sticky = serde_json::to_string(&sticky_obj).expect("serialize");
    let decoded_sticky: DrawObject = serde_json::from_str(&json_sticky).expect("deserialize");
    assert_eq!(sticky_obj, decoded_sticky);

    // Backward compatibility test: legacy JSON without formatting fields
    let legacy_text_json = r#"{"type":"Text","id":"t-old","x":10.0,"y":20.0,"text":"Old Text","font_size":14.0,"color":{"r":0,"g":0,"b":0,"a":255}}"#;
    let decoded_legacy_text: DrawObject =
        serde_json::from_str(legacy_text_json).expect("deserialize legacy text");
    if let DrawObject::Text {
        font_family,
        bold,
        italic,
        alignment,
        ..
    } = decoded_legacy_text
    {
        assert_eq!(font_family, FontFamilyPreset::SansSerif);
        assert!(!bold);
        assert!(!italic);
        assert_eq!(alignment, TextAlign::Left);
    } else {
        panic!("Expected Text variant");
    }

    let legacy_sticky_json = r#"{"type":"StickyNote","id":"s-old","x":5.0,"y":5.0,"width":100.0,"height":100.0,"text":"Old Sticky","color":{"r":254,"g":243,"b":189,"a":255}}"#;
    let decoded_legacy_sticky: DrawObject =
        serde_json::from_str(legacy_sticky_json).expect("deserialize legacy sticky");
    if let DrawObject::StickyNote {
        text_color,
        font_size,
        alignment,
        bold,
        rotation,
        ..
    } = decoded_legacy_sticky
    {
        assert_eq!(text_color, default_sticky_text_color());
        assert_eq!(font_size, 14.0);
        assert_eq!(alignment, TextAlign::Left);
        assert!(!bold);
        assert_eq!(rotation, 0.0);
    } else {
        panic!("Expected StickyNote variant");
    }
}

#[test]
fn test_page_and_notebook_roundtrip() {
    let mut page = Page::new(PageTemplate::Cornell);
    page.objects.push(DrawObject::Text {
        id: "t1".into(),
        x: 10.0,
        y: 10.0,
        text: "Cornell Notes Header".into(),
        font_size: 16.0,
        color: ColorData {
            r: 0,
            g: 0,
            b: 0,
            a: 255,
        },
        rotation: 0.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
    });

    let mut nb = Notebook::new(
        "Test Notebook",
        PageTemplate::Cornell,
        Color32::from_rgb(49, 85, 119),
    );
    nb.pages = vec![page];
    nb.favorite = true;

    let json = serde_json::to_string(&nb).expect("serialize");
    let decoded: Notebook = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(nb, decoded);
}

#[test]
fn test_legacy_library_json_compatibility() {
    // Old JSON without schema_version field
    let legacy_json = r#"{
            "notebooks": [],
            "folders": []
        }"#;

    let lib: Library =
        serde_json::from_str(legacy_json).expect("parse legacy without schema_version");
    assert_eq!(lib.schema_version, 1);

    // Old JSON with "version": 1
    let legacy_v1 = r#"{
            "version": 1,
            "notebooks": [],
            "folders": []
        }"#;

    let lib_v1: Library = serde_json::from_str(legacy_v1).expect("parse legacy with version: 1");
    assert_eq!(lib_v1.schema_version, 1);
}

#[test]
fn test_legacy_notebook_schema_version_compatibility() {
    // Legacy JSON without schema_version field defaults to 1
    let legacy_nb_json = r#"{
            "id": "legacy-nb-1",
            "title": "Legacy Notebook",
            "cover_color": {"r": 255, "g": 255, "b": 255, "a": 255},
            "pages": [],
            "created_at": 1000,
            "updated_at": 1000
        }"#;

    let nb: Notebook =
        serde_json::from_str(legacy_nb_json).expect("parse legacy notebook without schema_version");
    assert_eq!(nb.schema_version, 1);

    // Current created notebook uses CURRENT_NOTEBOOK_SCHEMA_VERSION (2)
    let new_nb = Notebook::new("Current NB", PageTemplate::Blank, Color32::WHITE);
    assert_eq!(new_nb.schema_version, CURRENT_NOTEBOOK_SCHEMA_VERSION);
}

#[test]
fn test_paper_size_presets_and_orientation() {
    assert_eq!(
        PaperSizePreset::A4.dimensions(PageOrientation::Portrait),
        (595.0, 842.0)
    );
    assert_eq!(
        PaperSizePreset::A4.dimensions(PageOrientation::Landscape),
        (842.0, 595.0)
    );
    assert_eq!(
        PaperSizePreset::Letter.dimensions(PageOrientation::Portrait),
        (612.0, 792.0)
    );
    assert_eq!(
        PaperSizePreset::A5.dimensions(PageOrientation::Portrait),
        (420.0, 595.0)
    );
    assert_eq!(
        PaperSizePreset::Legacy.dimensions(PageOrientation::Portrait),
        (800.0, 1100.0)
    );
    assert_eq!(
        PaperSizePreset::Slide16x9.dimensions(PageOrientation::Landscape),
        (1280.0, 720.0)
    );
    assert_eq!(
        PaperSizePreset::Slide16x9.dimensions(PageOrientation::Portrait),
        (720.0, 1280.0)
    );
    assert_eq!(
        PaperSizePreset::Standard4x3.dimensions(PageOrientation::Landscape),
        (1024.0, 768.0)
    );
    assert_eq!(
        PaperSizePreset::Square.dimensions(PageOrientation::Portrait),
        (800.0, 800.0)
    );

    // Test match_dimensions
    assert_eq!(
        PaperSizePreset::match_dimensions(1280.0, 720.0),
        Some((PaperSizePreset::Slide16x9, PageOrientation::Landscape))
    );
    assert_eq!(
        PaperSizePreset::match_dimensions(720.0, 1280.0),
        Some((PaperSizePreset::Slide16x9, PageOrientation::Portrait))
    );
    assert_eq!(
        PaperSizePreset::match_dimensions(595.0, 842.0),
        Some((PaperSizePreset::A4, PageOrientation::Portrait))
    );
    assert_eq!(
        PaperSizePreset::match_dimensions(842.0, 595.0),
        Some((PaperSizePreset::A4, PageOrientation::Landscape))
    );
    assert_eq!(PaperSizePreset::match_dimensions(999.0, 123.0), None);

    // Test PageTemplate ALL and descriptions
    assert_eq!(PageTemplate::ALL.len(), 10);
    for tmpl in PageTemplate::ALL {
        assert!(!tmpl.name().is_empty());
        assert!(!tmpl.description().is_empty());
    }

    let p_a4 = Page::new_preset(
        PageTemplate::Grid,
        PaperSizePreset::A4,
        PageOrientation::Portrait,
    );
    assert_eq!(p_a4.width, 595.0);
    assert_eq!(p_a4.height, 842.0);

    let nb = Notebook::new_with_preset(
        "A4 Notebook",
        PageTemplate::Ruled,
        Color32::BLUE,
        PaperSizePreset::A4,
        PageOrientation::Landscape,
    );
    assert_eq!(nb.pages[0].width, 842.0);
    assert_eq!(nb.pages[0].height, 595.0);
}

#[test]
fn test_notebook_page_operations() {
    let mut nb = Notebook::new("Multi-Page Test", PageTemplate::Blank, Color32::BLACK);
    assert_eq!(nb.pages.len(), 1);

    // Insert page after
    let idx1 = nb.insert_page(1, PageTemplate::Ruled, 600.0, 800.0);
    assert_eq!(idx1, 1);
    assert_eq!(nb.pages.len(), 2);
    assert_eq!(nb.pages[1].template, PageTemplate::Ruled);

    // Insert page with color and template
    let test_color = Color32::from_rgb(240, 245, 235);
    let idx2 = nb.insert_page_with_color(2, PageTemplate::Isometric, 1280.0, 720.0, test_color);
    assert_eq!(idx2, 2);
    assert_eq!(nb.pages.len(), 3);
    assert_eq!(nb.pages[2].template, PageTemplate::Isometric);
    assert_eq!(nb.pages[2].width, 1280.0);
    assert_eq!(nb.pages[2].height, 720.0);
    assert_eq!(nb.pages[2].paper_color.to_color32(), test_color);

    // Duplicate page
    let dup_idx = nb.duplicate_page(1).expect("duplicate page 1");
    assert_eq!(dup_idx, 2);
    assert_eq!(nb.pages.len(), 4);
    assert_ne!(nb.pages[1].id, nb.pages[2].id);

    // Reorder / move page: move page at index 0 to index 2
    let p0_id = nb.pages[0].id.clone();
    assert!(nb.move_page(0, 2));
    assert_eq!(nb.pages[2].id, p0_id);

    // Resize page
    assert!(nb.resize_page(0, 595.0, 842.0));
    assert_eq!(nb.pages[0].width, 595.0);
    assert_eq!(nb.pages[0].height, 842.0);

    // Delete page
    let after_del = nb.delete_page(1).expect("delete page 1");
    assert_eq!(nb.pages.len(), 3);
    assert_eq!(after_del, 1);

    // Delete pages down to last remaining
    let _ = nb.delete_page(0);
    let _ = nb.delete_page(0);
    assert_eq!(nb.pages.len(), 1);
    let err = nb.delete_page(0);
    assert!(err.is_err());
}

#[test]
fn test_draw_object_image_roundtrip() {
    let img = DrawObject::Image {
        id: "img-123".to_string(),
        asset_id: "hash-456.png".to_string(),
        x: 50.0,
        y: 75.0,
        width: 320.0,
        height: 240.0,
        rotation: 0.0,
        lock_aspect: true,
    };

    let json = serde_json::to_string(&img).expect("serialize image");
    let decoded: DrawObject = serde_json::from_str(&json).expect("deserialize image");
    assert_eq!(img, decoded);
}

#[test]
fn test_page_background_roundtrip() {
    let mut page = Page::with_size(PageTemplate::Blank, 595.0, 842.0);
    page.background = Some(PageBackground::Pdf {
        asset_id: "doc-sample.pdf".to_string(),
        page_index: 3,
    });

    let json = serde_json::to_string(&page).expect("serialize page");
    let decoded: Page = serde_json::from_str(&json).expect("deserialize page");
    assert_eq!(page, decoded);
    assert_eq!(
        decoded.effective_background().as_ref(),
        &PageBackground::Pdf {
            asset_id: "doc-sample.pdf".to_string(),
            page_index: 3,
        }
    );
}

#[test]
fn test_outline_and_bookmark_roundtrip() {
    let mut nb = Notebook::new_with_preset(
        "Test Outline",
        PageTemplate::Ruled,
        Color32::from_rgb(10, 20, 30),
        PaperSizePreset::A4,
        PageOrientation::Portrait,
    );
    nb.pages[0].bookmarked = true;
    nb.outline.push(OutlineItem {
        id: "out-1".to_string(),
        title: "Bab 1: Pendahuluan".to_string(),
        page_index: 0,
    });

    let json = serde_json::to_string(&nb).expect("serialize notebook with outline");
    let decoded: Notebook = serde_json::from_str(&json).expect("deserialize notebook");
    assert!(decoded.pages[0].bookmarked);
    assert_eq!(decoded.outline.len(), 1);
    assert_eq!(decoded.outline[0].title, "Bab 1: Pendahuluan");
}

#[test]
fn test_custom_template_roundtrip() {
    let tmpl = CustomTemplate {
        id: "ct-1".to_string(),
        name: "Planner Mingguan".to_string(),
        template: PageTemplate::Grid,
        background: None,
        paper_color: ColorData::from(Color32::from_rgb(250, 248, 240)),
        width: 595.0,
        height: 842.0,
    };

    let json = serde_json::to_string(&tmpl).expect("serialize custom template");
    let decoded: CustomTemplate = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(tmpl, decoded);
}

#[test]
fn test_folder_nesting_model() {
    let root_f = Folder::new("Root Folder", None);
    let child_f = Folder::new("Sub Folder", Some(root_f.id.clone()));

    assert_eq!(child_f.parent_id.as_deref(), Some(root_f.id.as_str()));
}

#[test]
fn test_app_settings_roundtrip() {
    let mut settings = AppSettings {
        theme_mode: ThemeMode::System,
        zoom_window_scale: 3.0,
        palm_rejection: false,
        language: AppLanguage::English,
        ..Default::default()
    };
    settings.pen_widths.push(12.0);

    let json = serde_json::to_string(&settings).expect("serialize settings");
    let decoded: AppSettings = serde_json::from_str(&json).expect("deserialize settings");
    assert_eq!(settings, decoded);
    assert_eq!(decoded.theme_mode, ThemeMode::System);
    assert_eq!(decoded.language, AppLanguage::English);
    assert!(!decoded.palm_rejection);
    assert_eq!(decoded.pen_widths.len(), 5);
    assert_eq!(decoded.language.tr("Halo", "Hello"), "Hello");
}

#[test]
fn test_connector_roundtrip_and_relation_index() {
    let conn = DrawObject::Connector {
        id: "conn-1".to_string(),
        start: ConnectorEnd::Attached {
            shape_id: "s1".to_string(),
            site: ConnectionSite::Right,
        },
        end: ConnectorEnd::Attached {
            shape_id: "s2".to_string(),
            site: ConnectionSite::Left,
        },
        route: ConnectorRoute::Orthogonal,
        control_points: vec![Point2D::new(100.0, 50.0), Point2D::new(100.0, 150.0)],
        style: ConnectorStyle {
            stroke_color: ColorData {
                r: 40,
                g: 80,
                b: 200,
                a: 255,
            },
            stroke_width: 2.5,
            start_marker: MarkerKind::None,
            end_marker: MarkerKind::Arrow,
        },
        locked: false,
    };

    let json = serde_json::to_string(&conn).expect("serialize connector");
    let decoded: DrawObject = serde_json::from_str(&json).expect("deserialize connector");
    assert_eq!(conn, decoded);

    let objects = vec![
        DrawObject::Shape {
            id: "s1".to_string(),
            shape_type: ShapeKind::Rectangle,
            x: 10.0,
            y: 10.0,
            width: 80.0,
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
            corner_radius: 6.0,
            label: None,
            locked: false,
            curve_points: Vec::new(),
        },
        DrawObject::Shape {
            id: "s2".to_string(),
            shape_type: ShapeKind::Diamond,
            x: 200.0,
            y: 120.0,
            width: 80.0,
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
        },
        conn,
    ];

    let mut index = ConnectorRelationIndex::default();
    index.rebuild_from_objects(&objects);
    assert_eq!(index.connectors_for_shape("s1"), vec!["conn-1".to_string()]);
    assert_eq!(index.connectors_for_shape("s2"), vec!["conn-1".to_string()]);
    assert!(index.connectors_for_shape("non-existent").is_empty());
}

#[test]
fn test_sanitize_orphan_connector_references() {
    let mut page = Page::new(PageTemplate::Blank);
    page.objects.push(DrawObject::Shape {
        id: "valid-shape".to_string(),
        shape_type: ShapeKind::Rectangle,
        x: 0.0,
        y: 0.0,
        width: 100.0,
        height: 100.0,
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
    page.objects.push(DrawObject::Connector {
        id: "conn-orphan".to_string(),
        start: ConnectorEnd::Attached {
            shape_id: "valid-shape".to_string(),
            site: ConnectionSite::Bottom,
        },
        end: ConnectorEnd::Attached {
            shape_id: "deleted-shape".to_string(),
            site: ConnectionSite::Top,
        },
        route: ConnectorRoute::Straight,
        control_points: Vec::new(),
        style: ConnectorStyle::default(),
        locked: false,
    });

    let repaired = page.sanitize_connector_references();
    assert_eq!(repaired, 1);

    if let DrawObject::Connector { start, end, .. } = &page.objects[1] {
        assert!(matches!(start, ConnectorEnd::Attached { .. }));
        assert!(matches!(end, ConnectorEnd::Free { .. }));
    } else {
        panic!("Expected connector object");
    }
}

#[test]
fn test_shape_curve_and_diamond_variants() {
    let curve_obj = DrawObject::Shape {
        id: "curve-1".to_string(),
        shape_type: ShapeKind::Curve,
        x: 10.0,
        y: 20.0,
        width: 100.0,
        height: 80.0,
        color: ColorData {
            r: 255,
            g: 0,
            b: 0,
            a: 255,
        },
        stroke_width: 3.0,
        fill: None,
        rotation: 0.0,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: vec![
            Point2D::new(10.0, 20.0),
            Point2D::new(40.0, 80.0),
            Point2D::new(80.0, 10.0),
            Point2D::new(110.0, 100.0),
        ],
    };
    let json = serde_json::to_string(&curve_obj).expect("serialize curve");
    let decoded: DrawObject = serde_json::from_str(&json).expect("deserialize curve");
    assert_eq!(curve_obj, decoded);
}

#[test]
fn test_shortcut_settings_and_keybindings_roundtrip() {
    let mut settings = ShortcutSettings::default();
    assert_eq!(
        settings.get(ShortcutAction::ToolPen),
        KeyBinding::plain("P")
    );
    assert_eq!(settings.get(ShortcutAction::Undo), KeyBinding::ctrl("Z"));
    assert_eq!(
        settings.get(ShortcutAction::ToggleGrid),
        KeyBinding::alt("G")
    );

    // Test display_string
    assert_eq!(KeyBinding::plain("P").display_string(), "P");
    assert_eq!(KeyBinding::ctrl("S").display_string(), "Ctrl + S");
    assert_eq!(KeyBinding::alt("G").display_string(), "Alt + G");
    assert_eq!(
        KeyBinding::new("Z", true, false, true).display_string(),
        "Ctrl + Shift + Z"
    );

    // Test set and persistence
    settings.set(
        ShortcutAction::ToolPen,
        KeyBinding::new("B", true, false, false),
    );
    assert_eq!(settings.get(ShortcutAction::ToolPen), KeyBinding::ctrl("B"));

    // Test JSON roundtrip
    let json = serde_json::to_string(&settings).expect("serialize shortcuts");
    let decoded: ShortcutSettings = serde_json::from_str(&json).expect("deserialize shortcuts");
    assert_eq!(settings, decoded);

    // Test reset_all
    settings.reset_all();
    assert_eq!(
        settings.get(ShortcutAction::ToolPen),
        KeyBinding::plain("P")
    );
}

#[test]
fn test_all_shortcut_actions_have_unique_non_empty_defaults_and_legacy_fallback() {
    let mut seen = std::collections::HashSet::new();
    for action in ShortcutAction::ALL {
        let binding = action.default_binding();
        let disp = binding.display_string();
        assert!(!disp.trim().is_empty(), "{action:?} must not be empty");
        assert!(
            seen.insert(disp.clone()),
            "Duplicate default shortcut binding '{disp}' on {action:?}"
        );
    }

    // Legacy JSON missing ToolPencil, ToolLaser, ToolHand must fall back cleanly to defaults
    let legacy_json =
        r#"{"bindings":{"ToolPen":{"key":"K","ctrl":false,"alt":false,"shift":false}}}"#;
    let decoded: ShortcutSettings =
        serde_json::from_str(legacy_json).expect("deserialize legacy shortcuts");
    assert_eq!(decoded.get(ShortcutAction::ToolPen), KeyBinding::plain("K"));
    assert_eq!(
        decoded.get(ShortcutAction::ToolPencil),
        KeyBinding::plain("B")
    );
    assert_eq!(
        decoded.get(ShortcutAction::ToolLaser),
        KeyBinding::plain("R")
    );
    assert_eq!(
        decoded.get(ShortcutAction::ToolHand),
        KeyBinding::plain("Space")
    );
}

#[test]
fn test_laser_settings_roundtrip_and_legacy_defaults() {
    let custom = ColorData {
        r: 0,
        g: 212,
        b: 255,
        a: 255,
    };
    let settings = AppSettings {
        laser_color: custom.clone(),
        laser_color_mode: LaserColorMode::Rainbow,
        ..Default::default()
    };
    let json = serde_json::to_string(&settings).expect("serialize settings");
    let decoded: AppSettings = serde_json::from_str(&json).expect("deserialize settings");
    assert_eq!(decoded.laser_color, custom);
    assert_eq!(decoded.laser_color_mode, LaserColorMode::Rainbow);

    // Legacy settings JSON without laser fields falls back cleanly to defaults
    let legacy: AppSettings = serde_json::from_str("{}").expect("deserialize legacy empty json");
    assert_eq!(legacy.laser_color, default_laser_color());
    assert_eq!(legacy.laser_color_mode, LaserColorMode::Solid);
}

#[test]
fn test_floating_tool_bar_settings_roundtrip_and_legacy_defaults() {
    let settings = AppSettings {
        floating_tool_bar_visible: false,
        floating_tool_bar_dock: FloatingToolBarDock::Right,
        ..Default::default()
    };
    let json = serde_json::to_string(&settings).expect("serialize floating bar settings");
    let decoded: AppSettings =
        serde_json::from_str(&json).expect("deserialize floating bar settings");
    assert!(!decoded.floating_tool_bar_visible);
    assert_eq!(decoded.floating_tool_bar_dock, FloatingToolBarDock::Right);

    let legacy: AppSettings = serde_json::from_str("{}").expect("deserialize legacy empty json");
    assert!(legacy.floating_tool_bar_visible);
    assert_eq!(legacy.floating_tool_bar_dock, FloatingToolBarDock::Top);
}

#[test]
fn test_editor_navbar_accent_settings_roundtrip_and_legacy_defaults() {
    let custom_navy = ColorData {
        r: 31,
        g: 74,
        b: 62,
        a: 255,
    };
    let custom_translucent = ColorData {
        r: 18,
        g: 36,
        b: 60,
        a: 0,
    };
    let settings = AppSettings {
        editor_navbar_accent_enabled: false,
        editor_navbar_accent_color: custom_navy.clone(),
        editor_floating_accent_enabled: true,
        editor_floating_accent_color: custom_translucent.clone(),
        ..Default::default()
    };
    let json = serde_json::to_string(&settings).expect("serialize navbar accent settings");
    let decoded: AppSettings =
        serde_json::from_str(&json).expect("deserialize navbar accent settings");
    assert!(!decoded.editor_navbar_accent_enabled);
    assert_eq!(decoded.editor_navbar_accent_color, custom_navy);
    assert!(decoded.editor_floating_accent_enabled);
    assert_eq!(decoded.editor_floating_accent_color, custom_translucent);

    let legacy: AppSettings = serde_json::from_str("{}").expect("deserialize legacy empty json");
    assert!(legacy.editor_navbar_accent_enabled);
    assert_eq!(
        legacy.editor_navbar_accent_color,
        default_editor_navbar_accent_color()
    );
    assert!(!legacy.editor_floating_accent_enabled);
    assert_eq!(
        legacy.editor_floating_accent_color,
        default_editor_navbar_accent_color()
    );
}

#[test]
fn test_notebook_meta_first_page_dimensions_and_legacy_defaults() {
    let mut portrait_nb = Notebook::new("A4 Note", PageTemplate::Ruled, Color32::WHITE);
    portrait_nb.pages[0].width = 595.0;
    portrait_nb.pages[0].height = 842.0;
    let meta_p = NotebookMeta::from_notebook(&portrait_nb);
    assert_eq!(meta_p.first_page_width, 595.0);
    assert_eq!(meta_p.first_page_height, 842.0);

    let mut landscape_nb = Notebook::new("Slide", PageTemplate::Blank, Color32::BLACK);
    landscape_nb.pages[0].width = 960.0;
    landscape_nb.pages[0].height = 540.0;
    let meta_l = NotebookMeta::from_notebook(&landscape_nb);
    assert_eq!(meta_l.first_page_width, 960.0);
    assert_eq!(meta_l.first_page_height, 540.0);

    // Legacy library_index JSON without first_page_width/height deserializes cleanly
    let legacy_json = r#"{
            "id": "legacy-1",
            "title": "Old Note",
            "cover_color": {"r": 10, "g": 20, "b": 30, "a": 255},
            "page_count": 3,
            "has_pdf_pages": false,
            "folder_id": null,
            "trashed": false,
            "favorite": false,
            "created_at": 100,
            "updated_at": 200
        }"#;
    let legacy_meta: NotebookMeta =
        serde_json::from_str(legacy_json).expect("deserialize legacy NotebookMeta");
    assert_eq!(legacy_meta.first_page_width, 0.0);
    assert_eq!(legacy_meta.first_page_height, 0.0);
}
