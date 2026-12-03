# 📝 RustNotes

<p align="center">
  <img src="assets/icon.png" alt="RustNotes Logo" width="128" height="128">
</p>

<p align="center">
  <strong>A high-performance digital notebook application inspired by Goodnotes, built 100% in Pure Rust (Native Desktop GUI).</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Language-Rust%202024%20Edition-orange?logo=rust" alt="Rust 2024">
  <img src="https://img.shields.io/badge/GUI-eframe%20%2F%20egui%200.31-blue" alt="egui 0.31">
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20(x64)-0078D6?logo=windows" alt="Windows 64-bit">
  <img src="https://img.shields.io/badge/Runtime-Zero%20Web%20Runtime-success" alt="Zero Web Runtime">
  <img src="https://img.shields.io/badge/Tests-367%20Passing-brightgreen" alt="Tests">
</p>

---

## ⚡ Overview & Why Pure Rust

Most modern note-taking apps rely on heavy web stacks (Electron, Chromium, React, Node.js) that consume hundreds of megabytes of RAM and introduce inking latency. **RustNotes** is engineered from scratch in **Pure Rust** using Immediate Mode GUI (**`eframe` / `egui 0.31`**) driving native GPU meshes directly — with zero Electron, Chromium, Node.js, or WebView dependencies.

### 📊 Metrics: Web / Electron vs RustNotes

| Metric | Web / Electron Note Apps | **RustNotes (Pure Rust)** |
|---|:---:|:---:|
| **Distribution Size** | 150 MB – 300 MB+ | **~10.4 MB** (`rustnotes.exe`) + **~7.5 MB** (`pdfium.dll` x64 for PDF) |
| **Memory Usage** | 450 MB – 1.2 GB | **~42.6 MB Private RAM** *(~86.1 MB Working Set incl. Windows GPU driver; active target < 70 MB)* |
| **Cold Startup** | 2 – 5 seconds | **< 0.1 seconds (Instant)** |
| **Rendering Pipeline** | DOM / HTML Canvas / SVG | **Native GPU Immediate Mode Painter (60–144+ FPS)** |
| **Runtime Dependencies** | Node.js, V8, Chromium, WebView | **Zero Web Runtime** *(only BSD-3-Clause `pdfium.dll` beside `.exe`)* |
| **Undo / Redo Reliability** | Prone to DOM state desync | **Deterministic (Structural-Sharing `Arc` Snapshots)** |

---

## ✨ Key Features

### 🖋️ 1. High-Precision Inking & 12 Canvas Tools
- **12 Canvas Tools:** `Pen`, `Pencil`, `Highlighter`, `Eraser`, `Lasso`, `Shape`, `Connector`, `Text`, `StickyNote`, `Equation` (LaTeX), `Laser`, and `Hand`.
- **Pen & Pencil:** Quadratic Bézier midpoint curve interpolation (`smooth_stroke_points`) with configurable stylus pressure sensitivity.
- **Overlap-Free Highlighter:** Composited semi-transparent underlay layer with rounded/chisel ends, configurable opacity, optional pressure sensitivity, and zero dark-overlap artifacts where strokes cross.
- **Multi-Layer Neon Laser Pointer:** 4-layer glowing laser trail with smooth hold/fade decay plus **Solid** and **Rainbow** color modes.
- **Smart Shape Recognition & Connector Diagrams:** Recognizes 9 shapes (`Rectangle`, `Ellipse`, `Line`, `Triangle`, `RightTriangle`, `ScaleneTriangle`, `Parallelogram`, `Diamond`, `Curve`), supports `Straight` / `Orthogonal` / `Curved` attached connectors with snap sites, *Quick Diagramming* (`Tab` / `Enter`), *Smart Alignment Guides*, and object locking (`Ctrl+L`).
- **Precision Inline Text Tool:** Clean inline editing without cluttered borders, font family presets (`Sans-Serif`, `Serif`, `Monospace`), **Bold**, *Italic*, Underline, Strikethrough, accurate Left/Center/Right alignment inside rotated/unrotated bounds, and smooth interactive scaling.
- **Smart Eraser & Zoom Window:** Partial stroke splitter (`Partial`) and whole-stroke eraser (`Whole`) accelerated by a 2D spatial hash grid, paired with an auto-advancing *Zoom Window* and *Palm Rejection*.

### 🎛️ 2. 4-Side Floating Quick Tool Bar & Transparent Editor Chrome
- **4-Edge Flexible Docking:** Drag-to-redock the Floating Quick Tool Bar onto **Top**, **Bottom**, **Left**, or **Right** canvas edges (with live drop-zone previews) or via quick dock menus.
- **Contextual & Collision-Free:** Dynamically exposes active tool controls (color presets, stroke width, stroke style, shape kind, text alignment, eraser/lasso/laser modes) while automatically avoiding the page sidebar, Undo/Redo pill, Page pill, Zoom capsule, Zoom Window, and popups.
- **Frameless Navbar & Unified Floating Accent:** Customize navbar and floating control surface colors and opacity (`alpha = 0..255`), including full transparency (`A = 0`) with automatic frosted-contrast chips over light/white paper.

### 🧮 3. Offline Native LaTeX Engine (Math, Tables, TikZ Geometry & 2D/3D Plots)
- **Rich Offline LaTeX & PGFPlots Support:**
  - **Math Formulas:** Fractions, roots, exponents/subscripts, integrals/sums, matrices (`pmatrix`/`bmatrix`/`cases`), Greek letters, and operators.
  - **Tables:** `tabular` and `array` environments with column alignment and cell borders.
  - **TikZ Diagrams:** Supports `\documentclass{article}`, `\usepackage{pgfplots}`, and `\begin{tikzpicture}` for lines, circles, polygons, curves, labels, and arrow heads.
  - **2D Plots & 3D Surfaces:** Supports `\begin{axis}` with 2D `\addplot` and 3D `\addplot3[surf]` surface meshes with lighting and colormaps.
- **Spike-Free Scaling & Export:** Direct triangle-mesh triangulation (`build_polygon_fill_mesh` / `build_ellipse_fill_mesh`) eliminates polygon miter extrusion spikes when zoomed out or scaled down, with crisp vector SVG, high-DPI PNG, and PDF export.

### 📐 4. Lasso Selection & Multi-Object Diagram Transforms
- **Flexible Selection:** Freeform lasso and rectangular selection powered by ray-casting and CCW segment intersection.
- **Context-Aware Bounds & Transforms:** Selection frames resolve `Attached` connector endpoints against page objects so starter diagrams (`Flowchart`, `MindMap`, `Architecture3Tier`) move, resize, align, flip, copy, and paste accurately without pinning to `(0, 0)`.
- **Independent Clipboard & OS Image Paste:** Copy, Cut, Paste, Duplicate (`Ctrl+D`), Bring to Front / Send to Back, Lock (`Ctrl+L`), and paste images directly from the Windows clipboard (`Ctrl+V`).

### 📑 5. Page Templates, Covers & Library Organization
- **Live Page-1 Cover Previews:** Library cards render real Page-1 thumbnails matching each page's true aspect ratio and Portrait/Landscape orientation, cached asynchronously with bounded memory.
- **7 Paper Size Presets & 10 Pixel-Snapped Templates:** `A4`, `Letter`, `A5`, `16:9 Slide`, `4:3 Standard`, `Square`, and `Legacy` (Portrait/Landscape or Custom pt) with `Blank`, `Ruled`, `RuledNarrow`, `RuledWide`, `Grid`, `GridFine`, `Dotted`, `DottedFine`, `Cornell`, and `Isometric` — snapped to physical pixels using sRGB premultiplied alpha so hairlines never flicker or wash out to white across zoom levels. Plus Custom Templates and full 90°/180° page rotation.
- **Organization & Search:** Nested folders, *Favorites*, *Trash* with recovery, in-notebook & global search (`Ctrl+F`) with local handwriting OCR, bilingual UI (**English / Indonesian**), and **Dark / Light / System** themes.

### 📦 6. Windows Distribution (Version-Guarded Installer & Portable Edition)
- **Windows Installer (`RustNotes-Setup.exe`):**
  - Bundles `rustnotes.exe`, x64 **`pdfium.dll`**, icons, and `.rnote` file associations via Inno Setup 6 (`installer/rustnotes.iss`).
  - **Newer version:** Detects existing installations (`HKCU` / `HKLM`) and upgrades binaries in-place while preserving all user notes in `%LOCALAPPDATA%\RustNotes\`.
  - **Same version:** Notifies the user and exits cleanly unless `/REINSTALL` is passed.
  - **Older version:** Warns and blocks installation so outdated installers never overwrite newer installations.
- **Portable Edition (`RustNotes-Portable.zip`):**
  - Runs standalone (`portable.txt` + `rustnotes.exe` + `pdfium.dll`), storing notebooks, settings, templates, and crash logs inside `.\data\`.

---

## ⌨️ Default Keyboard Shortcuts

All **27 shortcuts** can be customized in the Shortcuts modal (`F1` or `?`) and persisted to `settings.json`.

| Default Shortcut | Action |
|---|---|
| `Ctrl + Z` / `Ctrl + Y` | Undo / Redo |
| `Ctrl + S` | Save current notebook immediately |
| `Ctrl + F` | Open text & handwriting OCR search inside notebook |
| `Ctrl + A` | Select all objects on active page |
| `Ctrl + C` / `Ctrl + X` | Copy / Cut selected objects |
| `Ctrl + V` | Paste copied objects or Windows clipboard image |
| `Ctrl + D` | Duplicate selected objects in place |
| `Ctrl + L` | Lock / Unlock selected objects |
| `Delete` | Delete selected objects |
| `P` / `B` / `H` / `E` | Pen / Pencil / Highlighter / Eraser |
| `L` / `T` / `S` / `C` / `N` | Lasso / Text / Shape / Connector / Sticky Note |
| `Alt + E` / `R` / `Space` | Equation (LaTeX) / Laser Pointer / Hand (Pan Canvas) |
| `F6` / `Alt + Z` / `Alt + G` | Toggle Pages Sidebar / Zoom Window / Grid Snapping |
| `Tab` / `Enter` | Quick Diagramming: add child shape (right) / sibling (below) |
| `Ctrl + Scroll` / `Ctrl + 0` | Zoom In/Out at cursor / Reset Zoom to 100% |
| `F1` / `?` | Open Keyboard Shortcuts & Canvas Guide |

---

## 🚀 Getting Started (Build, Test & Package)

### Prerequisites
- **OS:** Windows 10 or Windows 11 (64-bit).
- **Rust Toolchain:** Rust 2024 edition (`>= 1.85`), target `x86_64-pc-windows-msvc`.
- *(Optional for installer)* **Inno Setup 6** (`ISCC.exe`) for compiling `installer/rustnotes.iss`.

### Build, Verify & Package Commands

```powershell
git clone https://github.com/rajaopak/RustNotes.git
cd rustnotes-app

# 1. Check formatting, clippy lints (zero warnings), and run all 367 tests
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# 2. Build Release binary (build.rs validates and copies x64 pdfium.dll automatically)
cargo build --release

# 3. Validate runtime and PDFium initialization
.\target\release\rustnotes.exe --verify-runtime

# 4. (Optional) Build Portable ZIP (dist\RustNotes-Portable.zip)
.\package_portable.ps1

# 5. (Optional, requires Inno Setup 6) Build & lifecycle-test Windows Installer
.\scripts\build_installer.ps1 -Verify
```

See [docs/RELEASE.md](docs/RELEASE.md) for full release checklists, PDFium diagnostics, and installer version policies.

---

## 🏗️ Codebase Architecture (Feature-Based Modular Monolith / DDD)

RustNotes is structured as a **Feature-Based Modular Monolith** with strict boundaries between Domain (`model`, `geometry`), Canvas Engine (`canvas`), Storage/Export Infrastructure (`storage`), and Application Shell (`app/{ui, ops, features}`) — spanning **192 `.rs` files** and **367 tests**:

```text
rustnotes-app/
├── Cargo.toml                        # Dependencies and LTO release profile
├── build.rs                          # x64 PE validation & auto-copy for pdfium.dll
├── pdfium.dll                        # PDF import/export runtime library (x86_64, BSD-3-Clause)
├── lib/pdfium.dll.lib                # MSVC import library (compile-time only)
├── package_portable.ps1              # Assembles & validates dist\RustNotes-Portable.zip
├── installer/rustnotes.iss           # Inno Setup 6 script (SemVer upgrade/downgrade guards)
├── scripts/
│   ├── build_installer.ps1           # Validates binaries, builds RustNotes-Setup.exe & optionally verifies lifecycle
│   └── verify_installer.ps1          # Automated 4-stage installer lifecycle & canary smoke test
├── docs/RELEASE.md                   # Release, PDFium & installer policy documentation
├── .github/workflows/                # Windows CI (ci.yml) & release automation (windows-release.yml)
├── assets/                           # Application icons (icon.ico, icon.png)
└── src/
    ├── main.rs                       # Entry point, --verify-runtime, .rnote association, font init
    ├── lib.rs                        # Crate root
    ├── crash_handler.rs              # Panic hook writing logs to <storage_dir>\logs\ (2 tests)
    ├── model/                        # Domain Model (8 files, 25 tests)
    │   └──                           # mod.rs, document.rs, page.rs, objects.rs, color.rs, typography.rs, settings.rs, tests.rs
    ├── app/                          # Presentation & App Orchestration (68 files, 62 tests)
    │   ├── mod.rs, state.rs, types.rs
    │   ├── ui/                       # cover.rs, icons/ (paint_ui, paint_tools, widgets), theme/ (palette, chrome, tests)
    │   ├── ops/                      # cover_cache (4 MB), navigation, persistence, undo (Arc<Page>), media_import, tests
    │   └── features/                 # Package-by-Feature:
    │       ├── library/              # layout.rs, modals/ (notebook & folder), view/ (sidebar, toolbar, grid, list, tests)
    │       ├── editor/               # shortcuts.rs, navbar/ (bar, popups, more_menu, tools_strip), floating_bar/, sidebar/, view/, modals/
    │       └── settings/             # appearance_tab, guide_tab, inking_tab, shortcuts_tab, persistence, tests
    ├── canvas/                       # Rendering, Input Pipeline & Interaction (37 files, 96 tests)
    │   ├── mod.rs, types.rs, sampling.rs, primitives.rs, highlighter_renderer.rs, gizmo.rs, laser.rs, zoom_window.rs
    │   ├── state/                    # mod, cache (6 MB mesh + 16 MB texture cap), texture_loader, eraser, selection_ops, undo (Arc<DrawObject>)
    │   ├── interaction/              # mod, pointer_drag, drag_start, drag_move, drag_stop, post_render, quick_diagram
    │   ├── render/                   # mod, objects (viewport culling), overlays
    │   ├── widgets/                  # mod, connector_toolbar, shape_toolbar, text_toolbar, inline_editors, equation_dialog
    │   └── tests/                    # 6 isolated canvas test suites
    ├── geometry/                     # Pure 2D Geometry & LaTeX Engine (58 files, 134 tests)
    │   ├── mod.rs, primitives.rs, curves.rs, eraser.rs, highlighter.rs, hit_test.rs, shapes.rs, snapping.rs, spatial_grid.rs, palm_rejection.rs, ocr.rs
    │   ├── tessellation/             # stroke_math, style_decompose, ribbon, joins_caps
    │   ├── transform/                # affine, page_rotation
    │   ├── connectors/               # anchors, hit_test, routing
    │   ├── shape_ops/                # diagram_starters, selection_frame, resize_ops
    │   ├── math/                     # ast, expr, layout, parser, render, svg, symbols, utils, table/, tikz/ (2D & 3D PGFPlots)
    │   └── tests/                    # 10 geometry & LaTeX test suites
    └── storage/                      # Atomic Persistence & Export Subsystem (18 files, 48 tests)
        ├── mod.rs, io.rs, library_store.rs, notebook_store.rs, archive.rs, templates.rs
        ├── export/                   # mod, pdf.rs (PDFium), svg.rs (vector XML), png/ (background, content, equation_raster, primitives)
        └── tests/                    # persistence_tests, archive_tests, export_tests
```

### ⚡ Scalability & Memory Optimization Highlights
- **Viewport Virtualization (500+ Pages):** Both `ContinuousVertical` canvas ([canvas_host.rs](src/app/features/editor/view/canvas_host.rs)) and the sidebar thumbnails panel ([thumbnails.rs](src/app/features/editor/sidebar/thumbnails.rs)) use `ScrollArea::show_viewport` + binary search (`visible_page_range`), iterating and building widgets strictly for visible pages.
- **Batched Single-Mesh Paper Patterns:** Each page's background template emits a single pixel-snapped GPU `Mesh` with sRGB premultiplied alpha ([primitives.rs](src/canvas/primitives.rs)), keeping zoom `0.40x..5.0x` stutter-free.
- **Async Zoom-Aware Texture LOD:** Background worker ([texture_loader.rs](src/canvas/state/texture_loader.rs)) decodes & downscales PDF/image backgrounds into `512` / `1024` / `1600` px tiers with generation cancellation, 2 GPU uploads/frame cap, and non-visible-first LRU eviction inside a **16 MB** texture budget.
- **Bounded Caches, Zero-Alloc Fast Paths & Streaming I/O:** **6 MB** mesh cache (`AA` bucketing `1/2/4/8`), **4 MB / 24-entry** cover/sidebar thumbnail caches, quantized font atlas with auto-reset at `>= 512 px`, `Arc`-shared undo history, `SelectionData::empty()` zero-alloc fast path, and `BufReader` streaming JSON deserialization ([notebook_store.rs](src/storage/notebook_store.rs)).

---

## 🛡️ Data Security & Privacy

- **100% Offline & Local:** No data or telemetry ever leaves your machine.
  - **Installed Mode:** Stores notebooks and settings in **`%LOCALAPPDATA%\RustNotes\`** (never writes into `Program Files`, preserving all notes across upgrades and standard uninstalls).
  - **Portable Mode:** Enabled when `portable.txt` (or `.portable` / `data/`) exists beside `rustnotes.exe`, storing everything locally inside **`.\data\`**.
- **Atomic Saves & Rolling Backups:** Writes temporary `.tmp` files, calls `sync_all`, and rotates `.previous.json` & `.bak.1..3.json` backups before atomic replacement.
- **Schema Versioning & Safe Archives:** Rejects overwriting newer schema files (`CURRENT_SCHEMA_VERSION = 3` / `CURRENT_NOTEBOOK_SCHEMA_VERSION`) and enforces path-traversal & size guards on `.rnote`/`.zip` imports.

---

## 📄 License

Licensed under the [MIT License](LICENSE).
`pdfium.dll` is open-source software licensed under the **BSD 3-Clause License**.
