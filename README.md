# 📝 RustNotes

<p align="center">
  <img src="assets/icon.png" alt="RustNotes Logo" width="128" height="128">
</p>

<p align="center">
  <strong>Aplikasi buku catatan digital (digital notebook) berkinerja tinggi yang terinspirasi dari Goodnotes, dibangun 100% menggunakan Pure Rust (Native Desktop GUI).</strong>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Language-Rust%202024%20Edition-orange?logo=rust" alt="Rust 2024">
  <img src="https://img.shields.io/badge/GUI-eframe%20%2F%20egui%200.31-blue" alt="egui 0.31">
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20(x64)-0078D6?logo=windows" alt="Windows 64-bit">
  <img src="https://img.shields.io/badge/Runtime-Zero%20Web%20Runtime-success" alt="Zero Web Runtime">
  <img src="https://img.shields.io/badge/Tests-355%20Passing-brightgreen" alt="Tests">
</p>

---

## ⚡ Ikhtisar & Keunggulan

Sebagian besar aplikasi catatan modern dibangun menggunakan tumpukan teknologi berbasis web (Electron, Chromium, React, Node.js) yang memakan ratusan megabyte RAM dan sering mengalami latensi *inking*. **RustNotes** dirancang dari nol menggunakan **Pure Rust** dengan pustaka Immediate Mode GUI **`eframe` / `egui 0.31`** yang berkomunikasi langsung dengan GPU melalui painter native, tanpa Electron, Chromium, Node.js, maupun WebView.

### 📊 Perbandingan Metrik: Electron vs RustNotes

| Metrik | Aplikasi Catatan Berbasis Web/Electron | **RustNotes (Pure Rust)** |
|---|:---:|:---:|
| **Ukuran Distribusi** | 150 MB – 300 MB+ | **~10.2 MB** (`rustnotes.exe`) + **~7.5 MB** (`pdfium.dll` x64 untuk PDF) |
| **Konsumsi Memori RAM** | 450 MB – 1.2 GB | **~42.6 MB Private RAM** *(~86.1 MB Working Set inkl. driver GPU Windows; target aktif < 70 MB)* |
| **Waktu Startup** | 2 – 5 detik | **< 0.1 detik (Instan)** |
| **Mesin Render** | Web DOM / HTML Canvas / SVG | **Native GPU Immediate Mode Painter (60–144+ FPS)** |
| **Ketergantungan Runtime** | Node.js, V8 Engine, Chromium, WebView | **Nol Web Runtime** *(hanya `pdfium.dll` BSD-3-Clause di samping `.exe`)* |
| **Undo / Redo Reliability** | Sering desinkronisasi pada state DOM | **Deterministik (Per-Page Immutable Snapshot Stack)** |

---

## ✨ Fitur Utama

### 🖋️ 1. Mesin Inking & 12 Peralatan Kanvas Lengkap
- **12 Alat Aktif:** `Pen`, `Pencil`, `Highlighter`, `Eraser`, `Lasso`, `Shape`, `Connector`, `Text`, `StickyNote`, `Equation` (LaTeX), `Laser`, dan `Hand`.
- **Pen & Pencil:** Interpolasi kurva kuadratik Bézier (*midpoint smoothing*) dengan sensitivitas tekanan stylus yang dapat dikonfigurasi.
- **Highlighter Bebas Tumpukan Gelap (*Overlap-Free*):** Menghasilkan pita semi-transparan rata (*flat chisel ends*) dengan pengaturan opasitas dan opsi sensitivitas tekanan tanpa bintik gelap di persimpangan goresan.
- **Multi-layer Neon Laser Pointer:** Laser interaktif dengan 4 lapisan cahaya neon berlapis, peluruhan halus, serta mode warna **Solid** maupun **Rainbow**.
- **Smart Shape Recognition & Connector Diagram:** Mendukung 9 jenis bentuk (`Rectangle`, `Ellipse`, `Line`, `Triangle`, `RightTriangle`, `ScaleneTriangle`, `Parallelogram`, `Diamond`, `Curve`), konektor `Straight` / `Orthogonal` / `Curved` dengan *connection sites*, *Quick Diagramming* (`Tab` / `Enter`), *Smart Alignment Guides*, dan kunci objek (`Ctrl+L`).
- **Text Tool Presisi:** Inisialisasi bebas border/placeholder mengganggu, dukungan keluarga font (`Sans-Serif`, `Serif`, `Monospace`), gaya **Bold**, *Italic*, *Underline*, dan *Strikethrough*, perataan Kiri/Tengah/Kanan yang akurat di dalam bounding box, serta pengubahan ukuran interaktif yang mulus.
- **Penghapus Cerdas:** Mode penghapus parsial (*Partial Stroke Splitter*) dan penghapus utuh (*Whole Stroke Eraser*) berbasis *spatial hash grid* + *Zoom Window* dengan *auto-advance* dan *Palm Rejection*.

### 🎛️ 2. Floating Quick Tool Bar 4 Sisi (Kontekstual & Fleksibel)
- **Tata Letak 4 Sisi Fleksibel:** Dapat di-*dock* pada sisi **Atas (Top)**, **Bawah (Bottom)**, **Kiri (Left)**, atau **Kanan (Right)** kanvas melalui *drag-to-redock* (dengan pratinjau zona drop di 4 sisi) maupun menu dock cepat.
- **Toggle Tampil / Sembunyi:** Dapat ditampilkan atau disembunyikan kapan saja dari bilah editor, dan preferensi posisi serta visibilitasnya disimpan persisten ke `settings.json`.
- **Kontrol Kontekstual Per-Tool & Anti-Tabrakan:** Menampilkan pengaturan cepat sesuai alat yang aktif (warna, ukuran/ketebalan, tipe garis, bentuk, perataan teks, mode eraser/lasso, mode warna laser, dll.) beserta tombol akses cepat ke pengaturan lengkap tool. Posisi bar otomatis menghindari panel *Side Pages*, kapsul Undo/Page, kapsul Zoom, *Zoom Window*, dan modal/popup.

### 🧮 3. Mesin LaTeX Native (Formula, Tabel, Geometri TikZ, & Grafik 2D/3D)
- **Dukungan LaTeX Kaya Secara Offline:**
  - **Formula Matematika:** Fraksi, akar, eksponen/subskrip, integral/penjumlahan, matriks (`pmatrix`/`bmatrix`/`cases`), simbol Yunani & operator.
  - **Tabel:** Lingkungan `tabular` dan `array` dengan perataan kolom serta garis pemisah sel.
  - **Geometri & Diagram TikZ:** Mendukung `\documentclass{article}`, `\usepackage{pgfplots}`, dan `\begin{tikzpicture}` untuk garis, lingkaran, poligon, kurva, koordinat, dan label.
  - **Grafik 2D & Permukaan 3D PGFPlots:** Mendukung `\begin{axis}` dengan `\addplot` 2D maupun `\addplot3[surf]` 3D lengkap dengan domain $x, y$ dan pewarnaan permukaan.
- **Pratinjau & Transformasi Akurat:** Modal penyunting dengan pratinjau langsung + template cepat, skalabilitas linear proporsional saat di-resize langsung maupun lewat Lasso, serta dukungan penuh pada ekspor PNG, SVG vektor, dan PDF.

### 📐 4. Seleksi Lasso & Transformasi Objek Multi-Halaman
- **Seleksi Fleksibel:** Seleksi bebas maupun persegi panjang dengan kurva lasso (*ray-casting* & deteksi perpotongan CCW).
- **Transformasi Terisolasi & Stabil:** Geser (*move*), skala (*resize*), putar (*rotate*), serta *flip* horizontal/vertikal yang terisolasi bersih per halaman.
- **Manajemen Objek & Clipboard Independen:** Salin, Potong, Tempel, Duplikasi, *Bring to Front / Send to Back*, kunci objek (`Ctrl+L`), serta integrasi tempel gambar dari clipboard OS Windows (`Ctrl+V`).

### 📑 5. Manajemen Halaman, Template, & Organisasi Dokumen
- **Rotasi Penuh Halaman:** Putar halaman 90° CW, 90° CCW, atau 180° — dimensi kertas dan seluruh objek (termasuk LaTeX, teks, shape, konektor, dan gambar) ikut berputar presisi.
- **7 Preset Ukuran Kertas & 10 Template Bawaan:** `A4`, `Letter`, `A5`, `16:9 Slide`, `4:3 Standard`, `Square`, dan `Legacy` (Portrait/Landscape) dengan template `Blank`, `Ruled`, `RuledNarrow`, `RuledWide`, `Grid`, `GridFine`, `Dotted`, `DottedFine`, `Cornell`, dan `Isometric`, plus dukungan *Custom Templates*.
- **Organisasi & Pencarian:** Folder bersarang, *Favorites*, *Trash* dengan pemulihan, pencarian global dan per-buku (`Ctrl+F`) berbasis OCR tulisan tangan lokal, serta UI dwibahasa (**Indonesia / English**) dan tema (**Dark / Light / System**).

### 📦 6. Distribusi Windows (Installer Berbasis Versi & Edisi Portabel)
- **Windows Installer (`RustNotes-Setup.exe`):**
  - Membundel `rustnotes.exe`, pustaka PDF **`pdfium.dll`** (x64), aset ikon, serta asosiasi berkas `.rnote`.
  - **Versi lebih baru:** Otomatis mendeteksi instalasi RustNotes di Windows dan memperbarui aplikasi secara *in-place* tanpa mengganggu atau menghapus catatan pengguna.
  - **Versi sama:** Memberi tahu pengguna bahwa versi tersebut sudah terpasang dan keluar dengan aman (kecuali diminta `/REINSTALL`).
  - **Versi lebih lama (*outdated*):** Menampilkan peringatan dan memblokir instalasi agar pengguna tidak menimpa instalasi baru dengan versi lama yang berisiko memicu bug atau masalah kompatibilitas.
- **Edisi Portabel (`RustNotes-Portable.zip`):**
  - Berjalan mandiri di foldernya sendiri (`portable.txt` + `rustnotes.exe` + `pdfium.dll`) dengan seluruh catatan, pengaturan, template, dan log disimpan di `.\data\` di samping `rustnotes.exe`.

---

## ⌨️ Pintasan Keyboard Default

Seluruh **27 pintasan** dapat dikustomisasi secara bebas melalui dialog pintasan (`F1` atau `?`) dan disimpan ke `settings.json`.

| Pintasan Default | Aksi |
|---|---|
| `Ctrl + Z` / `Ctrl + Y` | Membatalkan (*Undo*) / Mengulang (*Redo*) |
| `Ctrl + S` | Simpan dokumen saat ini secara instan |
| `Ctrl + F` | Buka pencarian teks & OCR di dalam buku catatan |
| `Ctrl + A` | Pilih semua objek di halaman aktif |
| `Ctrl + C` / `Ctrl + X` | Salin (*Copy*) / Potong (*Cut*) objek seleksi |
| `Ctrl + V` | Tempelkan (*Paste*) objek aplikasi atau gambar Windows clipboard |
| `Ctrl + D` | Duplikasi objek seleksi langsung di tempat |
| `Ctrl + L` | Kunci (*Lock*) / Buka kunci (*Unlock*) objek terpilih |
| `Delete` | Hapus objek terpilih |
| `P` / `B` / `H` / `E` | Pen / Pencil / Highlighter / Eraser |
| `L` / `T` / `S` / `C` / `N` | Lasso / Text / Shape / Connector / Sticky Note |
| `Alt + E` / `R` / `Space` | Equation (LaTeX) / Laser Pointer / Hand (Geser Kanvas) |
| `F6` / `Alt + Z` / `Alt + G` | Toggle Panel Halaman / Zoom Window / Grid Snapping |
| `Tab` / `Enter` | *Quick Diagramming* bentuk anak (kanan) / saudara (bawah) |
| `Ctrl + Scroll` / `Ctrl + 0` | Zoom In/Out pada kursor / Reset Zoom 100% |
| `F1` / `?` | Buka dialog pintasan keyboard & panduan |

---

## 🚀 Memulai (Build & Paket Distribusi)

### Prasyarat
- **Sistem Operasi:** Windows 10 atau Windows 11 (64-bit).
- **Rust Toolchain:** Rust edisi 2024 ($\ge 1.85$) target `x86_64-pc-windows-msvc`.
- *(Opsional untuk installer)* **Inno Setup 6** (`ISCC.exe`) untuk mengompilasi `installer/rustnotes.iss`.

### Langkah Kompilasi & Verifikasi

```powershell
git clone https://github.com/rajaopak/RustNotes.git
cd rustnotes-app

# 1. Verifikasi format, linter, dan seluruh unit/integration tests (355 tests)
cargo fmt --check
cargo clippy -- -D warnings
cargo test

# 2. Kompilasi biner Release (build.rs otomatis memvalidasi & menyalin pdfium.dll x64)
cargo build --release

# 3. Validasi runtime lokal & inisialisasi PDFium
.\target\release\rustnotes.exe --verify-runtime

# 4. (Opsional) Paketkan Edisi Portabel ke dist\RustNotes-Portable.zip
.\package_portable.ps1

# 5. (Opsional, butuh Inno Setup 6) Bangun & uji lifecycle Windows Installer
iscc installer\rustnotes.iss
.\scripts\verify_installer.ps1 -InstallerPath "dist\RustNotes-Setup.exe"
```

Lihat [docs/RELEASE.md](docs/RELEASE.md) untuk rincian lengkap aturan rilis, PDFium, dan kebijakan versi installer.

---

## 🏗️ Struktur Arsitektur Kode (Feature-Based Modular Monolith / DDD)

Basis kode RustNotes menggunakan pendekatan **Feature-Based Architecture / Modular Monolith** dengan batas tegas antara Domain (`model`, `geometry`), Canvas Engine (`canvas`), Storage/Infrastructure (`storage`), dan Application Shell (`app/{ui, ops, features}`) — terdiri dari **191 berkas `.rs`** yang terfokus dan bebas *dead code*:

```text
rustnotes-app/
├── Cargo.toml                      # Konfigurasi dependensi dan profil rilis (LTO)
├── build.rs                        # Validasi PE x64 & penyalinan otomatis pdfium.dll
├── pdfium.dll                      # Pustaka rendering & impor/ekspor PDF (x86_64, BSD-3-Clause)
├── lib/pdfium.dll.lib              # Import library untuk link build (tidak dibundel)
├── package_portable.ps1            # Skrip pemaketan RustNotes-Portable.zip
├── installer/rustnotes.iss         # Skrip Inno Setup 6 (upgrade/same-version/downgrade guard)
├── scripts/verify_installer.ps1    # Uji otomatis installer (lifecycle, PDFium, & proteksi notes)
├── docs/RELEASE.md                 # Panduan rilis, PDFium, dan kebijakan versi installer
├── .github/workflows/              # CI Windows (ci.yml & windows-release.yml)
├── assets/                         # Aset ikon aplikasi (icon.ico, icon.png)
└── src/
    ├── main.rs                     # Entry point, --verify-runtime, file association, fonts
    ├── lib.rs                      # Root crate library
    ├── crash_handler.rs            # Panic hook otomatis menulis log ke folder data aktif\logs\
    ├── model/                      # Domain Model (8 berkas, 25 unit tests)
    │   └──                         # mod.rs, document.rs, page.rs, objects.rs, color.rs, typography.rs, settings.rs, tests.rs
    ├── app/                        # Antarmuka & Orkestrasi Aplikasi (68 berkas, 58 unit tests)
    │   ├── mod.rs, state.rs, types.rs
    │   ├── ui/                     # cover.rs, icons/ (paint_ui, paint_tools, widgets), theme/ (palette, chrome, tests)
    │   ├── ops/                    # cover_cache (4 MB), navigation, persistence, undo (Arc<Page>), media_import, tests
    │   └── features/               # Package-by-Feature:
    │       ├── library/            # layout.rs, modals/ (notebook & folder), view/ (sidebar, toolbar, grid, list, tests)
    │       ├── editor/             # shortcuts.rs, navbar/ (bar, popups, more_menu, tools_strip), floating_bar/, sidebar/, view/, modals/
    │       └── settings/           # appearance_tab, guide_tab, inking_tab, shortcuts_tab, persistence, tests
    ├── canvas/                     # Mesin Render Kanvas, Input, & Interaksi (36 berkas, 89 unit tests)
    │   ├── mod.rs, types.rs, sampling.rs, primitives.rs, highlighter_renderer.rs, gizmo.rs, laser.rs, zoom_window.rs
    │   ├── state/                  # mod, cache (6 MB mesh + 16 MB texture cap), eraser, selection_ops, undo (Arc<DrawObject>)
    │   ├── interaction/            # mod, pointer_drag, drag_start, drag_move, drag_stop, post_render, quick_diagram
    │   ├── render/                 # mod, objects (viewport culling), overlays
    │   ├── widgets/                # mod, connector_toolbar, shape_toolbar, text_toolbar, inline_editors, equation_dialog
    │   └── tests/                  # 6 suite uji kanvas terisolasi
    ├── geometry/                   # Matematika 2D Murni & Mesin LaTeX (58 berkas, 133 unit tests)
    │   ├── mod.rs, primitives.rs, curves.rs, eraser.rs, highlighter.rs, hit_test.rs, shapes.rs, snapping.rs, spatial_grid.rs, palm_rejection.rs, ocr.rs
    │   ├── tessellation/           # stroke_math, style_decompose, ribbon, joins_caps
    │   ├── transform/              # affine, page_rotation
    │   ├── connectors/             # anchors, hit_test, routing
    │   ├── shape_ops/              # diagram_starters, selection_frame, resize_ops
    │   ├── math/                   # ast, expr, layout, parser, render, svg, symbols, utils, table/, tikz/ (PGFPlots 2D & 3D)
    │   └── tests/                  # 10 suite uji geometri & LaTeX
    └── storage/                    # Subsistem Penyimpanan Atomik & Ekspor (18 berkas, 48 unit tests)
        ├── mod.rs, io.rs, library_store.rs, notebook_store.rs, archive.rs, templates.rs
        ├── export/                 # mod, pdf.rs (PDFium), svg.rs (vektor XML), png/ (background, content, equation_raster, primitives)
        └── tests/                  # persistence_tests, archive_tests, export_tests
```

### ⚡ Optimasi Memori & Performa Runtime (Target < 70 MB)
- **Font Atlas Terkuantisasi & Reset Otomatis:** Ukuran font kanvas dikuantisasi + definisi font di-*cache* global (`OnceLock`) + reset atlas otomatis ketika ukuran atlas $\ge 512\text{ px}$ saat keluar editor.
- **Texture & Cover Thumbnail Cache Terbatas:** Cache gambar kanvas dibatasi **16 MB** (sisi maks `1600 px`) dengan *viewport culling*, sedangkan thumbnail sampul sidebar dibatasi **4 MB / 24 entri** (`220 px`, maks 2 pemuatan disk per frame).
- **Mesh Cache Beranggaran Byte:** Cache tesselasi dibatasi **6 MB** dengan *AA bucketing* kasar (`1/2/4/8`) dan batas *join segments* (`2..=8`).
- **Structural-Sharing Undo & Debounced Autosave:** Riwayat undo/redo kanvas memakai `Arc<DrawObject>` dan riwayat dokumen memakai `Arc<Page>`; autosave menggunakan debounce `1.5s` tanpa kloning seluruh `Notebook` maupun render ulang sampul yang tidak berubah.

---

## 🛡️ Keamanan & Privasi Data

- **100% Offline & Lokal:** Tidak ada data atau telemetri yang dikirim ke server eksternal.
  - **Installed Mode:** Data disimpan di **`%LOCALAPPDATA%\RustNotes\`** (tidak menulis ke `Program Files`, sehingga aman saat update/reinstall installer).
  - **Portable Mode:** Jika terdapat berkas `portable.txt` (atau `.portable` / folder `data/`) di samping `rustnotes.exe`, seluruh data disimpan lokal di **`.\data\`**.
- **Penyimpanan Atomik & Rolling Backup:** Menggunakan berkas temporer `.tmp` $\rightarrow$ `sync_all` $\rightarrow$ rotasi cadangan `.previous.json` & `.bak.1..3.json` sebelum *rename* atomik (lengkap dengan mekanisme rollback jika file terkunci sementara di Windows).
- **Schema Versioning:** `CURRENT_SCHEMA_VERSION = 3` (Library) dan `CURRENT_NOTEBOOK_SCHEMA_VERSION` dengan penolakan penimpaan berkas dari versi aplikasi yang lebih baru.
- **Ekstraksi Arsip Aman:** Proteksi path traversal (`..`) dan batas ukuran ekstraksi untuk arsip `.rnote`/`.zip`.

---

## 📄 Lisensi

Proyek ini dilisensikan di bawah lisensi terbuka [MIT License](LICENSE).
`pdfium.dll` merupakan perangkat lunak sumber terbuka berlisensi **BSD 3-Clause License**.
