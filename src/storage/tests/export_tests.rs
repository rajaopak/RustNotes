use crate::model::{
    ColorData, DrawObject, FontFamilyPreset, Notebook, Page, PageBackground, PageTemplate,
    StrokePoint, StrokeStyle, TextAlign,
};
use crate::storage::*;
use eframe::egui::Color32;
use std::fs;

#[test]
fn test_export_page_to_png() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();
    let nb_id = "png-export-test";

    let mut page = Page::with_size(PageTemplate::Blank, 200.0, 300.0);
    page.objects.push(DrawObject::Stroke {
        id: "s-export-1".to_string(),
        points: vec![
            StrokePoint {
                x: 50.0,
                y: 50.0,
                pressure: 1.0,
            },
            StrokePoint {
                x: 150.0,
                y: 50.0,
                pressure: 1.0,
            },
        ],
        color: ColorData {
            r: 220,
            g: 20,
            b: 20,
            a: 255,
        },
        width: 6.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    });
    page.objects.push(DrawObject::Text {
        id: "t-export-1".to_string(),
        x: 40.0,
        y: 100.0,
        text: "HELLO".to_string(),
        font_size: 20.0,
        color: ColorData {
            r: 10,
            g: 20,
            b: 200,
            a: 255,
        },
        rotation: 0.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Left,
    });

    let out_png = dir.join("test_page.png");
    export_page_to_png(dir, nb_id, &page, &out_png).expect("export png");
    assert!(out_png.exists());
    let img = image::open(&out_png).expect("load exported png").to_rgba8();
    let px = img.get_pixel(200, 100);
    assert_eq!(px[0], 220);
    assert_eq!(px[1], 20);
    assert_eq!(px[2], 20);
}

#[test]
fn test_export_notebook_to_pdf_and_reimport() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let nb = Notebook::new("PDF Roundtrip", PageTemplate::Blank, Color32::WHITE);
    let out_pdf = dir.join("exported.pdf");

    let export_res = export_notebook_to_pdf(dir, &nb, &out_pdf);
    export_res.expect("Ekspor PDF harus berhasil");
    assert!(out_pdf.exists());
    let pdf_bytes = fs::read(&out_pdf).expect("read exported pdf");
    let imported_pages = import_pdf_to_pages(dir, &nb.id, &pdf_bytes).expect("import pages");
    assert_eq!(imported_pages.len(), nb.pages.len());
    assert!(imported_pages[0].background.is_some());
}

#[test]
fn test_export_pdf_temporary_file_cleanup() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let nb = Notebook::new("Temp Cleanup", PageTemplate::Blank, Color32::WHITE);
    let out_pdf = dir.join("clean.pdf");

    let export_res = export_notebook_to_pdf(dir, &nb, &out_pdf);
    assert!(export_res.is_ok());
    assert!(out_pdf.exists());

    // Pastikan tidak ada berkas *.tmp.* yang tertinggal di direktori tujuan
    let read_dir = fs::read_dir(dir).expect("read_dir");
    for entry in read_dir.flatten() {
        let fname = entry.file_name().to_string_lossy().to_string();
        assert!(
            !fname.contains("tmp."),
            "Berkas sementara tidak boleh tertinggal setelah export: {fname}"
        );
    }
}

#[test]
fn test_export_empty_notebook_to_pdf_rejects() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let mut nb = Notebook::new("Empty Notebook", PageTemplate::Blank, Color32::WHITE);
    nb.pages.clear();
    let out_pdf = dir.join("empty.pdf");

    let export_res = export_notebook_to_pdf(dir, &nb, &out_pdf);
    assert!(export_res.is_err());
    let err_msg = export_res.unwrap_err();
    assert!(err_msg.contains("tidak memiliki halaman") || err_msg.contains("PDFium"));
}

#[test]
fn test_render_page_to_rgba_image_in_memory() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();

    let mut page = Page::new(PageTemplate::Grid);
    page.width = 400.0;
    page.height = 300.0;

    let res = render_page_to_rgba_image(dir, "nb_mem", &page);
    assert!(res.is_ok());
    let img = res.unwrap();
    // 2x resolution: 400 * 2 = 800, 300 * 2 = 600
    assert_eq!(img.width(), 800);
    assert_eq!(img.height(), 600);
}

#[test]
fn test_export_page_to_svg_and_file() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let svg_path = tmp.path().join("test_page.svg");

    let mut page = Page::new(PageTemplate::Ruled);
    page.width = 600.0;
    page.height = 800.0;
    let starter = crate::geometry::generate_diagram_starter(
        crate::geometry::DiagramStarterKind::Flowchart,
        600.0,
        800.0,
    );
    page.objects.extend(starter);

    page.objects.push(DrawObject::Stroke {
        id: uuid::Uuid::new_v4().to_string(),
        points: vec![
            StrokePoint {
                x: 50.0,
                y: 50.0,
                pressure: 1.0,
            },
            StrokePoint {
                x: 100.0,
                y: 60.0,
                pressure: 1.0,
            },
        ],
        color: ColorData {
            r: 255,
            g: 0,
            b: 0,
            a: 255,
        },
        width: 3.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    });
    page.objects.push(DrawObject::Text {
        id: uuid::Uuid::new_v4().to_string(),
        x: 200.0,
        y: 40.0,
        text: "Header Alur".to_string(),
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

    let svg = export_page_to_svg(&page);
    assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\""));
    assert!(svg.contains("viewBox=\"0 0 600 800\""));
    assert!(svg.contains("<rect width=\"600\" height=\"800\""));
    assert!(svg.contains("<line x1=\"0\""));
    assert!(svg.contains("<path d=\"M 50.0 50.0 L 100.0 60.0\""));
    assert!(svg.contains("<polyline points="));
    assert!(svg.contains("<polygon points="));
    assert!(svg.contains("Mulai"));
    assert!(svg.contains("Header Alur"));
    assert!(svg.ends_with("</svg>\n"));

    export_page_to_svg_file(&svg_path, &page).expect("export svg file");
    assert!(svg_path.exists());
    let read_back = std::fs::read_to_string(&svg_path).expect("read svg");
    assert_eq!(read_back, svg);
}

#[test]
fn test_highlighter_underlay_layering_and_mask_export() {
    let mut page = Page::new(PageTemplate::Blank);
    page.width = 400.0;
    page.height = 300.0;

    // First add a pen stroke
    page.objects.push(DrawObject::Stroke {
        id: "pen_1".to_string(),
        points: vec![
            StrokePoint {
                x: 50.0,
                y: 50.0,
                pressure: 1.0,
            },
            StrokePoint {
                x: 150.0,
                y: 50.0,
                pressure: 1.0,
            },
        ],
        color: ColorData {
            r: 10,
            g: 10,
            b: 10,
            a: 255,
        },
        width: 3.0,
        is_highlighter: false,
        style: StrokeStyle::Solid,
    });

    // Then add a highlighter stroke (drawn after pen)
    page.objects.push(DrawObject::Stroke {
        id: "hl_1".to_string(),
        points: vec![
            StrokePoint {
                x: 40.0,
                y: 50.0,
                pressure: 1.0,
            },
            StrokePoint {
                x: 160.0,
                y: 50.0,
                pressure: 1.0,
            },
        ],
        color: ColorData {
            r: 255,
            g: 220,
            b: 0,
            a: 95,
        },
        width: 15.0,
        is_highlighter: true,
        style: StrokeStyle::Solid,
    });

    // In SVG export, the highlighters group must appear BEFORE the pen stroke
    let svg = export_page_to_svg(&page);
    let hl_idx = svg
        .find("<g id=\"highlighters\">")
        .expect("Must contain highlighters group");
    let pen_idx = svg
        .find("<path d=\"M 50.0 50.0 L 150.0 50.0\"")
        .expect("Must contain pen stroke");
    assert!(
        hl_idx < pen_idx,
        "Highlighters must be rendered in the underlay layer before pen strokes"
    );

    // In PNG export, verify export succeeds without error
    let tmp = tempfile::tempdir().expect("tempdir");
    let out_png = tmp.path().join("hl_test.png");
    export_page_to_png(tmp.path(), "nb_hl", &page, &out_png).expect("PNG export must succeed");
    assert!(out_png.exists());
}

#[test]
fn test_sticky_note_png_rotation_rendering() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path();
    let nb_id = "sticky_rot_test";

    let mut page = Page::with_size(PageTemplate::Blank, 400.0, 400.0);
    page.paper_color = ColorData {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    };

    // Tambahkan Sticky Note di tengah halaman yang diputar 45 derajat (PI / 4)
    page.objects.push(DrawObject::StickyNote {
        id: "sticky-1".to_string(),
        x: 150.0,
        y: 150.0,
        width: 100.0,
        height: 100.0,
        text: "Catatan".to_string(),
        color: ColorData {
            r: 254,
            g: 226,
            b: 114,
            a: 255,
        },
        text_color: ColorData {
            r: 30,
            g: 30,
            b: 30,
            a: 255,
        },
        font_size: 16.0,
        font_family: FontFamilyPreset::SansSerif,
        bold: false,
        italic: false,
        alignment: TextAlign::Center,
        rotation: std::f32::consts::FRAC_PI_4, // 45 derajat
    });

    let img = crate::storage::export_png::render_page_to_rgba_image(dir, nb_id, &page)
        .expect("render page to rgba image");

    // Center sticky note adalah Pos2(200, 200). Pada skala 2x: Pos2(400, 400).
    // Pixel pusat harus berwarna kuning Sticky Note (#FEE272 = 254, 226, 114)
    let center_px = img.get_pixel(400, 400);
    assert_eq!(center_px[0], 254);
    assert_eq!(center_px[1], 226);
    assert_eq!(center_px[2], 114);

    // Titik (200, 130) di kanvas (skala 2x: 400, 260) berada di luar kotak unrotated (y: 150..250),
    // tetapi berada di dalam kotak yang berputar 45 derajat (ujung atas berputar ke y = 200 - 50*sqrt(2) ≈ 129.3).
    // Pada skala 2x: y = 200 * 2 - 100*sqrt(2) ≈ 400 - 141.4 = 258.6.
    // Di pixel (400, 280), harus terisi warna Sticky Note karena rotasi!
    let top_rot_px = img.get_pixel(400, 280);
    assert_eq!(
        top_rot_px[0], 254,
        "Pixel rotated top-tip harus terisi warna sticky note kuning"
    );
    assert_eq!(top_rot_px[1], 226);
    assert_eq!(top_rot_px[2], 114);

    // Titik sudut unrotated (155, 155) -> (skala 2x: 310, 310) sekarang berada di LUAR kotak berotasi 45 derajat,
    // sehingga harus berwarna kertas putih murni (255, 255, 255).
    let corner_outside_px = img.get_pixel(310, 310);
    assert_eq!(
        corner_outside_px[0], 255,
        "Corner yang ditinggalkan saat rotasi harus tetap berwarna kertas putih"
    );
    assert_eq!(corner_outside_px[1], 255);
    assert_eq!(corner_outside_px[2], 255);
}

#[test]
fn test_export_svg_renders_page_background_image_and_ignores_traversal() {
    let dir = crate::storage::io::app_storage_dir();
    let nb = Notebook::new("SVG BG NB", PageTemplate::Blank, Color32::WHITE);
    save_notebook_to_dir(&dir, &nb).unwrap();

    // Buat PNG 1x1 valid di folder assets notebook
    let mut png_bytes = Vec::new();
    let img = image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 0, 0, 255]));
    image::DynamicImage::ImageRgba8(img)
        .write_to(
            &mut std::io::Cursor::new(&mut png_bytes),
            image::ImageFormat::Png,
        )
        .unwrap();
    let asset_id = save_asset_to_notebook(&dir, &nb.id, &png_bytes, "png").unwrap();

    let mut page = Page::new(PageTemplate::Blank);
    page.background = Some(PageBackground::Image {
        asset_id: asset_id.clone(),
    });
    let svg = export_page_to_svg(&page);
    assert!(
        svg.contains("href=\"data:image/png;base64,"),
        "SVG export must embed PageBackground::Image"
    );

    // Path traversal asset_id harus diabaikan dengan aman
    let mut bad_page = Page::new(PageTemplate::Blank);
    bad_page.background = Some(PageBackground::Image {
        asset_id: "../../etc/passwd".to_string(),
    });
    let bad_svg = export_page_to_svg(&bad_page);
    assert!(!bad_svg.contains("<image"));
}

#[test]
fn test_highlighter_png_and_svg_rounded_caps_and_non_stacking_consistency() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let mut page = Page::new(PageTemplate::Blank);
    page.width = 240.0;
    page.height = 180.0;

    // Two crossing yellow highlighters + one single-point yellow tap + one cyan crossing highlighter
    page.objects.push(DrawObject::Stroke {
        id: "hl_horiz".to_string(),
        points: vec![
            StrokePoint::new(40.0, 60.0, 1.0),
            StrokePoint::new(140.0, 60.0, 1.0),
        ],
        color: ColorData {
            r: 255,
            g: 235,
            b: 59,
            a: 95,
        },
        width: 20.0, // r = 10.0 page units -> 20px at 2x PNG scale
        is_highlighter: true,
        style: StrokeStyle::Solid,
    });
    page.objects.push(DrawObject::Stroke {
        id: "hl_vert".to_string(),
        points: vec![
            StrokePoint::new(90.0, 20.0, 1.0),
            StrokePoint::new(90.0, 120.0, 1.0),
        ],
        color: ColorData {
            r: 255,
            g: 235,
            b: 59,
            a: 95,
        },
        width: 20.0,
        is_highlighter: true,
        style: StrokeStyle::Solid,
    });
    page.objects.push(DrawObject::Stroke {
        id: "hl_dot".to_string(),
        points: vec![StrokePoint::new(200.0, 60.0, 0.1)], // low pressure must not shrink highlighter dot
        color: ColorData {
            r: 255,
            g: 235,
            b: 59,
            a: 95,
        },
        width: 20.0,
        is_highlighter: true,
        style: StrokeStyle::Solid,
    });
    page.objects.push(DrawObject::Stroke {
        id: "hl_cyan".to_string(),
        points: vec![
            StrokePoint::new(60.0, 100.0, 1.0),
            StrokePoint::new(120.0, 100.0, 1.0),
        ],
        color: ColorData {
            r: 0,
            g: 200,
            b: 255,
            a: 95,
        },
        width: 20.0,
        is_highlighter: true,
        style: StrokeStyle::Solid,
    });

    // 1. PNG Export checks (2x scale: page (x,y) -> pixel (2x, 2y))
    let img =
        crate::storage::export_png::render_page_to_rgba_image(tmp.path(), "nb_hl_cons", &page)
            .expect("render PNG");
    // Overlap of same yellow color at (90, 60) -> (180, 120) must equal non-overlap interior (55, 60) -> (110, 120)
    assert_eq!(
        img.get_pixel(180, 120),
        img.get_pixel(110, 120),
        "Overlapping same-color highlighters in PNG export must not darken"
    );
    // Rounded cap at (140, 60): centerline extension (145, 60) -> (290, 120) is yellow,
    // while square corner (148, 68) -> (296, 136) (dist=11.3 > r=10) stays paper white
    let cap_tip = img.get_pixel(290, 120);
    let square_corner = img.get_pixel(296, 136);
    assert_eq!(cap_tip, img.get_pixel(110, 120));
    assert_eq!(
        square_corner.0,
        [
            page.paper_color.r,
            page.paper_color.g,
            page.paper_color.b,
            255
        ]
    );
    // Single-point highlighter at (200, 60) has full radius 10 (pressure-independent): (208, 60) -> (416, 120) is tinted
    assert_eq!(img.get_pixel(416, 120), img.get_pixel(110, 120));
    // Different colors overlap at (90, 100) -> (180, 200) differs from pure yellow and pure cyan
    assert_ne!(img.get_pixel(180, 200), img.get_pixel(110, 120));
    assert_ne!(img.get_pixel(180, 200), img.get_pixel(140, 200));

    // 2. SVG Export checks
    let svg = export_page_to_svg(&page);
    assert!(svg.contains("stroke-linecap=\"round\" stroke-linejoin=\"round\""));
    // Single-point highlighter dot must use radius 10.00 (not 1.00 from pressure 0.1)
    assert!(
        svg.contains("<circle cx=\"200.0\" cy=\"60.0\" r=\"10.00\""),
        "Single-point highlighter in SVG must ignore pressure, got:\n{svg}"
    );
    // Two distinct color groups under <g id="highlighters">
    assert!(svg.contains("stroke=\"rgb(255,235,59)\""));
    assert!(svg.contains("stroke=\"rgb(0,200,255)\""));
}

#[test]
fn test_export_svg_and_png_text_alignment_not_offside_left() {
    let tmp = tempfile::tempdir().unwrap();
    let mut page = Page::new(PageTemplate::Blank);
    page.objects.push(DrawObject::Text {
        id: "svg-png-center".to_string(),
        x: 120.0,
        y: 80.0,
        text: "Centered Text".to_string(),
        font_size: 20.0,
        color: ColorData {
            r: 0,
            g: 0,
            b: 0,
            a: 255,
        },
        rotation: 0.0,
        font_family: FontFamilyPreset::Serif,
        bold: true,
        italic: true,
        alignment: TextAlign::Center,
    });
    page.objects.push(DrawObject::Text {
        id: "svg-png-right".to_string(),
        x: 120.0,
        y: 160.0,
        text: "Right Text".to_string(),
        font_size: 20.0,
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
        alignment: TextAlign::Right,
    });

    let svg = export_page_to_svg(&page);
    assert!(
        !svg.contains("<text x=\"120.0\" y=\"97.0\""),
        "Centered SVG text anchor must shift into box middle (not x=120.0 left edge), got:\n{svg}"
    );
    assert!(svg.contains("text-anchor=\"middle\""));
    assert!(svg.contains("text-anchor=\"end\""));

    let img = crate::storage::export_png::render_page_to_rgba_image(tmp.path(), "nb_align", &page)
        .expect("render PNG");
    // Pada skala 2x, x=120 berada di pixel 240. Tidak boleh ada piksel teks gelap offside ke kiri (< 236).
    let mut min_dark_x = u32::MAX;
    for y in 0..img.height() {
        for x in 0..img.width() {
            let p = img.get_pixel(x, y);
            if p[0] < 100 && p[1] < 100 && p[2] < 100 {
                min_dark_x = min_dark_x.min(x);
            }
        }
    }
    assert!(
        min_dark_x >= 236 && min_dark_x < img.width(),
        "PNG exported Center/Right text must stay inside [x=120..], found offside dark pixel at x={min_dark_x}"
    );
}

#[test]
fn test_export_png_and_svg_latex_graph_geometry_and_table() {
    let tmp = tempfile::tempdir().unwrap();
    let mut page = Page::new(PageTemplate::Blank);
    let col = ColorData {
        r: 25,
        g: 28,
        b: 35,
        a: 255,
    };

    page.objects.push(DrawObject::Equation {
        id: "eq-graph".into(),
        latex: r"\begin{axis}[grid=major]\addplot[blue, domain=-2:2]{x^2};\end{axis}".into(),
        x: 30.0,
        y: 30.0,
        font_size: 16.0,
        scale: 1.0,
        color: col.clone(),
        rotation: 0.0,
        locked: false,
    });
    page.objects.push(DrawObject::Equation {
        id: "eq-geom".into(),
        latex: r"\begin{tikzpicture}\filldraw[fill=red!25, draw=red] (0,0) -- (2,0) -- (1,2) -- cycle;\draw[green] (1,1) circle (0.6);\end{tikzpicture}".into(),
        x: 30.0,
        y: 300.0,
        font_size: 16.0,
        scale: 1.0,
        color: col.clone(),
        rotation: 0.0,
        locked: false,
    });
    page.objects.push(DrawObject::Equation {
        id: "eq-table".into(),
        latex: r"\begin{tabular}{|l|r|}\hline Nama & Skor \\\hline Andi & 95 \\\hline\end{tabular}"
            .into(),
        x: 30.0,
        y: 500.0,
        font_size: 16.0,
        scale: 1.0,
        color: col,
        rotation: 0.0,
        locked: false,
    });

    let svg = export_page_to_svg(&page);
    assert!(svg.contains("<polyline"));
    assert!(svg.contains("<polygon"));
    assert!(svg.contains("<ellipse"));
    assert!(svg.contains("<line"));
    assert!(svg.contains("Andi"));

    let img =
        crate::storage::export_png::render_page_to_rgba_image(tmp.path(), "nb_latex_all", &page)
            .expect("PNG render of graph/geometry/table must succeed");
    let non_white = img
        .pixels()
        .filter(|p| p[0] < 245 || p[1] < 245 || p[2] < 245)
        .count();
    assert!(
        non_white > 500,
        "Rendered PNG of LaTeX graph, geometry & table must contain rich visible pixels, got {non_white}"
    );
}

#[test]
fn test_export_png_and_svg_latex_3d_graph_and_scaled_data_graph() {
    let tmp = tempfile::tempdir().unwrap();
    let mut page = Page::new(PageTemplate::Blank);
    let col = ColorData {
        r: 25,
        g: 28,
        b: 35,
        a: 255,
    };

    page.objects.push(DrawObject::Equation {
        id: "eq-3d".into(),
        latex: r"\documentclass{article}
\usepackage{pgfplots}
\begin{document}
\begin{tikzpicture}
  \begin{axis}[domain=-1:1,y domain=-1:1]
    \addplot3[surf] {x*y*exp(x+2*y-9*x^2-9*y^2)};
  \end{axis}
\end{tikzpicture}
\end{document}"
            .into(),
        x: 30.0,
        y: 30.0,
        font_size: 20.0,
        scale: 1.0,
        color: col.clone(),
        rotation: 0.0,
        locked: false,
    });
    page.objects.push(DrawObject::Equation {
        id: "eq-bar-scaled".into(),
        latex: r"\begin{axis}[title={Data Scaled}, grid=major, ybar]
\addplot[teal] coordinates {(1, 3) (2, 7) (3, 5)};
\end{axis}"
            .into(),
        x: 30.0,
        y: 400.0,
        font_size: 16.0,
        scale: 1.8,
        color: col,
        rotation: 0.0,
        locked: false,
    });

    let svg = export_page_to_svg(&page);
    assert!(svg.contains("<polygon") && svg.contains("Data Scaled"));

    let img = crate::storage::export_png::render_page_to_rgba_image(
        tmp.path(),
        "nb_latex_3d_scaled",
        &page,
    )
    .expect("PNG render of 3D LaTeX graph and scaled data graph must succeed");
    let non_white = img
        .pixels()
        .filter(|p| p[0] < 245 || p[1] < 245 || p[2] < 245)
        .count();
    assert!(
        non_white > 1200,
        "Rendered PNG of 3D surface and scaled bar graph must emit rich pixels, got {non_white}"
    );
}

#[test]
fn test_streaming_save_notebook_roundtrip_and_previous_backup() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();

    let mut nb = Notebook::new("Streaming NB", PageTemplate::Ruled, Color32::DARK_BLUE);
    let id = nb.id.clone();
    save_notebook_to_dir(dir, &nb).unwrap();

    nb.title = "Streaming NB Updated".to_string();
    nb.insert_page(1, PageTemplate::Grid, 595.0, 842.0);
    save_notebook_to_dir(dir, &nb).unwrap();

    let loaded = load_notebook_from_dir(dir, &id).unwrap();
    assert_eq!(loaded.title, "Streaming NB Updated");
    assert_eq!(loaded.pages.len(), 2);

    let nb_dir = dir.join("notebooks").join(&id);
    assert!(nb_dir.join("notebook.previous.json").exists());
    assert!(nb_dir.join("notebook.bak.1.json").exists());
    let prev: Notebook = serde_json::from_str(
        &std::fs::read_to_string(nb_dir.join("notebook.previous.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(prev.title, "Streaming NB");
    assert_eq!(prev.pages.len(), 1);
}

#[test]
fn test_cover_thumbnail_save_and_load_preserves_orientation_and_320px_bound() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();

    // Landscape 16:9 notebook
    let mut wide_nb = Notebook::new("Wide Slide", PageTemplate::Grid, Color32::DARK_BLUE);
    wide_nb.pages[0].width = 960.0;
    wide_nb.pages[0].height = 540.0;
    save_notebook_to_dir(dir, &wide_nb).unwrap();

    let wide_bytes = load_cover_thumbnail_bytes(dir, &wide_nb.id)
        .expect("save_notebook_to_dir must generate cover_thumb.png for landscape notebook");
    let wide_img = image::load_from_memory(&wide_bytes).expect("decode wide cover_thumb.png");
    assert!(wide_img.width() <= COVER_THUMB_MAX_SIDE);
    assert!(wide_img.height() <= COVER_THUMB_MAX_SIDE);
    assert!(
        wide_img.width() > wide_img.height(),
        "Landscape page must yield width > height thumbnail"
    );

    // Portrait A4 notebook
    let mut tall_nb = Notebook::new("Tall A4", PageTemplate::Ruled, Color32::WHITE);
    tall_nb.pages[0].width = 595.0;
    tall_nb.pages[0].height = 842.0;
    save_cover_thumbnail_to_dir(dir, &tall_nb).unwrap();

    let tall_bytes = load_cover_thumbnail_bytes(dir, &tall_nb.id)
        .expect("save_cover_thumbnail_to_dir must write cover_thumb.png");
    let tall_img = image::load_from_memory(&tall_bytes).expect("decode tall cover_thumb.png");
    assert!(tall_img.width() <= COVER_THUMB_MAX_SIDE);
    assert!(tall_img.height() <= COVER_THUMB_MAX_SIDE);
    assert!(
        tall_img.height() > tall_img.width(),
        "Portrait page must yield height > width thumbnail"
    );
}

#[test]
fn test_export_png_rotated_shape_uses_radians() {
    let tmp = tempfile::tempdir().unwrap();
    let mut page = Page::new(PageTemplate::Blank);
    page.width = 200.0;
    page.height = 200.0;
    // Persegi panjang vertikal 20x120 di pusat (100,100), diputar PI/2 radian -> horizontal 120x20
    page.objects.push(DrawObject::Shape {
        id: "rot-rect".to_string(),
        shape_type: crate::model::ShapeKind::Rectangle,
        x: 90.0,
        y: 40.0,
        width: 20.0,
        height: 120.0,
        color: ColorData {
            r: 220,
            g: 20,
            b: 20,
            a: 255,
        },
        stroke_width: 4.0,
        fill: Some(ColorData {
            r: 220,
            g: 20,
            b: 20,
            a: 255,
        }),
        rotation: std::f32::consts::FRAC_PI_2,
        corner_radius: 0.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    });

    // render_page_to_rgba_image memakai skala 2x -> ukuran 400x400, pusat di (200, 200)
    let img = crate::storage::export_png::render_page_to_rgba_image(tmp.path(), "nb_rot", &page)
        .expect("render rotated PNG");
    // Setelah diputar 90 deg, titik di kiri pusat (x=55 pt -> 110 px, y=100 pt -> 200 px) harus merah,
    // sedangkan titik atas (x=100 pt -> 200 px, y=55 pt -> 110 px) harus tetap warna kertas putih.
    assert_eq!(img.get_pixel(110, 200).0[0], 220);
    assert_eq!(img.get_pixel(200, 110).0[0], page.paper_color.r);
}

#[test]
fn test_export_png_text_is_solid_not_stippled_and_correct_scale() {
    let tmp = tempfile::tempdir().unwrap();
    let mut page = Page::new(PageTemplate::Blank);
    page.width = 240.0;
    page.height = 120.0;
    page.objects.push(DrawObject::Text {
        id: "txt-solid".to_string(),
        x: 20.0,
        y: 30.0,
        text: "Hello".to_string(),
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

    // EXPORT_RENDER_SCALE = 2.0 -> 480x240 px, tinggi teks ~32px (16pt * 2.0)
    let img =
        crate::storage::export_png::render_page_to_rgba_image(tmp.path(), "nb_solid_txt", &page)
            .expect("render solid text PNG");

    let mut even_x_even_y = 0usize;
    let mut odd_x_even_y = 0usize;
    let mut even_x_odd_y = 0usize;
    let mut odd_x_odd_y = 0usize;
    let mut min_y = u32::MAX;
    let mut max_y = 0u32;

    for y in 0..img.height() {
        for x in 0..img.width() {
            let p = img.get_pixel(x, y);
            if p[0] < 160 && p[1] < 160 && p[2] < 160 {
                min_y = min_y.min(y);
                max_y = max_y.max(y);
                match (x % 2, y % 2) {
                    (0, 0) => even_x_even_y += 1,
                    (1, 0) => odd_x_even_y += 1,
                    (0, 1) => even_x_odd_y += 1,
                    _ => odd_x_odd_y += 1,
                }
            }
        }
    }

    assert!(
        even_x_even_y > 10 && odd_x_even_y > 10 && even_x_odd_y > 10 && odd_x_odd_y > 10,
        "Piksel teks PNG harus solid di baris/kolom genap maupun ganjil (bukan dot-matrix stipple): ee={even_x_even_y}, oe={odd_x_even_y}, eo={even_x_odd_y}, oo={odd_x_odd_y}"
    );

    let rendered_h = max_y.saturating_sub(min_y) + 1;
    assert!(
        (14..=42).contains(&rendered_h),
        "Tinggi piksel teks 16pt pada skala 2x harus ~32px (tidak membesar 2x/4x menjadi >60px), got {rendered_h}px"
    );
}

#[test]
fn test_export_png_shape_rounded_corners_label_bounds_and_filled_arrow() {
    use crate::model::{
        ConnectionSite, ConnectorEnd, ConnectorRoute, ConnectorStyle, MarkerKind, ShapeKind,
        ShapeLabel, VerticalAlign,
    };

    let tmp = tempfile::tempdir().unwrap();
    let mut page = Page::new(PageTemplate::Blank);
    page.width = 240.0;
    page.height = 220.0;

    let green = ColorData {
        r: 40,
        g: 167,
        b: 69,
        a: 255,
    };
    let dark_arrow = ColorData {
        r: 45,
        g: 55,
        b: 72,
        a: 255,
    };

    page.objects.push(DrawObject::Shape {
        id: "box-start".into(),
        shape_type: ShapeKind::Rectangle,
        x: 60.0,
        y: 30.0,
        width: 120.0,
        height: 36.0,
        color: green.clone(),
        stroke_width: 1.5,
        fill: Some(ColorData {
            r: 40,
            g: 167,
            b: 69,
            a: 45,
        }),
        rotation: 0.0,
        corner_radius: 18.0,
        label: Some(Box::new(ShapeLabel {
            text: "Mulai (Start)".into(),
            font_size: 11.0,
            color: ColorData {
                r: 20,
                g: 30,
                b: 50,
                a: 255,
            },
            alignment: TextAlign::Center,
            vertical_alignment: VerticalAlign::Middle,
        })),
        locked: false,
        curve_points: Vec::new(),
    });
    page.objects.push(DrawObject::Shape {
        id: "box-end".into(),
        shape_type: ShapeKind::Rectangle,
        x: 60.0,
        y: 120.0,
        width: 120.0,
        height: 36.0,
        color: green.clone(),
        stroke_width: 1.5,
        fill: None,
        rotation: 0.0,
        corner_radius: 8.0,
        label: None,
        locked: false,
        curve_points: Vec::new(),
    });
    page.objects.push(DrawObject::Connector {
        id: "conn-arrow".into(),
        start: ConnectorEnd::Attached {
            shape_id: "box-start".into(),
            site: ConnectionSite::Bottom,
        },
        end: ConnectorEnd::Attached {
            shape_id: "box-end".into(),
            site: ConnectionSite::Top,
        },
        route: ConnectorRoute::Straight,
        control_points: Vec::new(),
        style: ConnectorStyle {
            stroke_color: dark_arrow,
            stroke_width: 2.0,
            start_marker: MarkerKind::None,
            end_marker: MarkerKind::Arrow,
        },
        locked: false,
    });

    let img =
        crate::storage::export_png::render_page_to_rgba_image(tmp.path(), "nb_shape_arrow", &page)
            .expect("render PNG");

    // 1. Sudut tajam bounding box (x=60, y=30 -> px=(120, 60)) harus tetap warna kertas putih karena rounded pill!
    let corner_px = img.get_pixel(121, 61).0;
    assert_eq!(
        corner_px,
        [
            page.paper_color.r,
            page.paper_color.g,
            page.paper_color.b,
            255
        ],
        "Sudut luar kotak pill harus membulat (warna kertas, bukan kotak tajam)"
    );

    // 2. Label "Mulai (Start)" (x in [60..180], y in [30..66] -> px x in [120..360], y in [60..132]) tidak boleh keluar kotak!
    let mut label_dark_count = 0usize;
    for y in 45..148 {
        for x in 100..380 {
            // Abaikan segmen vertikal konektor yang dimulai tepat di anchor bawah (x=240, y=132, radius ~2px)
            if (237..=243).contains(&x) && y >= 129 {
                continue;
            }
            let p = img.get_pixel(x, y).0;
            if p[0] < 60 && p[1] < 60 && p[2] < 80 {
                assert!(
                    (124..=356).contains(&x) && (64..=128).contains(&y),
                    "Label shape harus berada di dalam batas kotak, ditemukan piksel gelap di ({x}, {y})"
                );
                label_dark_count += 1;
            }
        }
    }
    assert!(label_dark_count > 20);

    // 3. Sayap dalam kepala panah (arrow_len=9pt=18px, half_w=3.24pt=6.48px; di 6pt=12px di atas tip y=228px,
    // lebar segitiga +-4.32px) harus terisi solid simetris pada (243, 228) dan (237, 228), bukan kopong.
    for &(px, py) in &[(243, 228), (237, 228)] {
        let wing_px = img.get_pixel(px, py).0;
        assert!(
            wing_px[0] < 80 && wing_px[1] < 80 && wing_px[2] < 100,
            "Sayap dalam kepala panah konektor di ({px}, {py}) harus terisi solid, got {:?}",
            wing_px
        );
    }
}

#[test]
fn test_export_svg_and_png_latex_translucent_color_unpremultiplied() {
    let mut page = Page::new(PageTemplate::Blank);
    page.objects.push(DrawObject::Equation {
        id: "eq-tri".into(),
        latex: r"\begin{tikzpicture}\filldraw[fill=blue!20, draw=blue] (0,0) -- (2,0) -- (1,2) -- cycle;\end{tikzpicture}".into(),
        x: 20.0,
        y: 20.0,
        font_size: 16.0,
        scale: 1.0,
        color: ColorData {
            r: 0,
            g: 0,
            b: 0,
            a: 255,
        },
        rotation: 0.0,
        locked: false,
    });

    let svg = export_page_to_svg(&page);
    // Warna semi-transparan di SVG harus memakai RGB unpremultiplied (tidak tergelap 2x menjadi < 50 pada channel cerah)
    assert!(
        !svg.contains("fill=\"rgba(0,0,"),
        "Fill warna unpremultiplied tidak boleh menghitam akibat double premultiplication"
    );
}
