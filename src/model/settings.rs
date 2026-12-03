use super::color::{ColorData, HIGHLIGHTER_OPACITY_F32};
use super::objects::default_true;
use serde::{Deserialize, Serialize};

/// Mode seleksi untuk Lasso Tool (Task 6)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LassoSelectionMode {
    /// Hanya memilih objek yang seluruh geometrinya tercakup di dalam batas lasso (default)
    #[default]
    Containment,
    /// Memilih objek jika sebagian titik atau garis memotong/menyentuh lasso
    Intersection,
}

impl LassoSelectionMode {
    pub const ALL: [Self; 2] = [Self::Containment, Self::Intersection];

    pub fn label(&self) -> &'static str {
        match self {
            Self::Containment => "Lingkup Penuh (Containment)",
            Self::Intersection => "Sentuhan / Irisan (Intersection)",
        }
    }

    pub fn label_tr(&self, lang: AppLanguage) -> &'static str {
        match (self, lang) {
            (Self::Containment, AppLanguage::Indonesian) => "Lingkup Penuh (Containment)",
            (Self::Containment, AppLanguage::English) => "Full Enclosure (Containment)",
            (Self::Intersection, AppLanguage::Indonesian) => "Sentuhan / Irisan (Intersection)",
            (Self::Intersection, AppLanguage::English) => "Touch / Intersect (Intersection)",
        }
    }
}

/// Fase 8.7: Pilihan Tema UI (Gelap / Terang / Ikuti Sistem OS Windows).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

impl ThemeMode {
    pub fn next(self) -> Self {
        match self {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::System,
            ThemeMode::System => ThemeMode::Dark,
        }
    }

    pub fn label_tr(self, lang: AppLanguage) -> &'static str {
        match (self, lang) {
            (ThemeMode::Dark, AppLanguage::Indonesian) => "Gelap",
            (ThemeMode::Dark, AppLanguage::English) => "Dark",
            (ThemeMode::Light, AppLanguage::Indonesian) => "Terang",
            (ThemeMode::Light, AppLanguage::English) => "Light",
            (ThemeMode::System, AppLanguage::Indonesian) => "Sistem",
            (ThemeMode::System, AppLanguage::English) => "System",
        }
    }
}

/// Fase 8.8: Pilihan Bahasa Antarmuka (Bahasa Indonesia & Bahasa Inggris).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AppLanguage {
    #[default]
    Indonesian,
    English,
}

impl AppLanguage {
    pub fn toggle(self) -> Self {
        match self {
            AppLanguage::Indonesian => AppLanguage::English,
            AppLanguage::English => AppLanguage::Indonesian,
        }
    }

    pub fn tr<'a>(self, id_text: &'a str, en_text: &'a str) -> &'a str {
        match self {
            AppLanguage::Indonesian => id_text,
            AppLanguage::English => en_text,
        }
    }

    pub fn badge(self) -> &'static str {
        match self {
            AppLanguage::Indonesian => "ID",
            AppLanguage::English => "EN",
        }
    }
}

fn default_pen_widths() -> Vec<f32> {
    vec![1.5, 3.0, 5.0, 8.0]
}

fn default_color_swatches() -> Vec<ColorData> {
    vec![
        ColorData {
            r: 25,
            g: 27,
            b: 32,
            a: 255,
        }, // Black
        ColorData {
            r: 0,
            g: 114,
            b: 206,
            a: 255,
        }, // Goodnotes Blue
        ColorData {
            r: 226,
            g: 56,
            b: 56,
            a: 255,
        }, // Red
        ColorData {
            r: 130,
            g: 76,
            b: 163,
            a: 255,
        }, // Purple
        ColorData {
            r: 43,
            g: 149,
            b: 101,
            a: 255,
        }, // Emerald Green
        ColorData {
            r: 230,
            g: 182,
            b: 64,
            a: 255,
        }, // Amber
        ColorData {
            r: 255,
            g: 255,
            b: 255,
            a: 255,
        }, // White
    ]
}

fn default_zoom_window_scale() -> f32 {
    2.5
}

fn default_palm_rejection() -> bool {
    true
}

fn default_pressure_min() -> f32 {
    0.1
}

fn default_pressure_multiplier() -> f32 {
    1.0
}

/// Fase 8.3, 8.4, 8.5, 8.7, 8.8: Pengaturan pengguna yang disimpan di `%APPDATA%\RustNotes\settings.json`.
/// Mode warna untuk alat Penunjuk Laser (Solid kustom vs Rainbow spektrum animasi).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LaserColorMode {
    #[default]
    Solid,
    Rainbow,
}

/// Posisi docking 4 sisi untuk Floating Quick Tool Bar pada kanvas editor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FloatingToolBarDock {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

impl FloatingToolBarDock {
    pub const ALL: [Self; 4] = [Self::Top, Self::Bottom, Self::Left, Self::Right];

    #[inline]
    pub fn is_horizontal(self) -> bool {
        matches!(self, Self::Top | Self::Bottom)
    }

    #[inline]
    pub fn is_vertical(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    pub fn label(self, lang: AppLanguage) -> &'static str {
        match (self, lang) {
            (Self::Top, AppLanguage::Indonesian) => "Atas",
            (Self::Top, AppLanguage::English) => "Top",
            (Self::Bottom, AppLanguage::Indonesian) => "Bawah",
            (Self::Bottom, AppLanguage::English) => "Bottom",
            (Self::Left, AppLanguage::Indonesian) => "Kiri",
            (Self::Left, AppLanguage::English) => "Left",
            (Self::Right, AppLanguage::Indonesian) => "Kanan",
            (Self::Right, AppLanguage::English) => "Right",
        }
    }
}

pub fn default_laser_color() -> ColorData {
    ColorData {
        r: 255,
        g: 0,
        b: 35,
        a: 255,
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default)]
    pub theme_mode: ThemeMode,
    #[serde(default = "default_pen_widths")]
    pub pen_widths: Vec<f32>,
    #[serde(default = "default_color_swatches")]
    pub color_swatches: Vec<ColorData>,
    #[serde(default = "default_zoom_window_scale")]
    pub zoom_window_scale: f32,
    #[serde(default = "default_palm_rejection")]
    pub palm_rejection: bool,
    #[serde(default)]
    pub language: AppLanguage,
    /// Fase G4.4: Opsi otomatis mengonversi bentuk saat pena ditahan (Hold-to-Snap).
    #[serde(default = "default_true")]
    pub auto_shape_enabled: bool,
    /// Pengaturan pintasan keyboard yang dapat disesuaikan pengguna.
    #[serde(default)]
    pub shortcuts: ShortcutSettings,
    /// Pengaturan sensitivitas tekanan stylus (Stage 1: Inking & Stroke System)
    #[serde(default = "default_true")]
    pub pressure_sensitivity_enabled: bool,
    #[serde(default = "default_pressure_min")]
    pub pressure_min: f32,
    #[serde(default = "default_pressure_multiplier")]
    pub pressure_multiplier: f32,
    /// Pengaturan transparansi highlighter (0.15 - 0.70, default HIGHLIGHTER_OPACITY_F32)
    #[serde(default = "default_highlighter_opacity")]
    pub highlighter_opacity: f32,
    #[serde(default = "default_false")]
    pub highlighter_pressure_enabled: bool,
    /// Warna utama Penunjuk Laser saat mode Solid aktif.
    #[serde(default = "default_laser_color")]
    pub laser_color: ColorData,
    /// Mode warna Penunjuk Laser (Solid atau Rainbow).
    #[serde(default)]
    pub laser_color_mode: LaserColorMode,
    /// Menampilkan atau menyembunyikan Floating Quick Tool Bar pada editor.
    #[serde(default = "default_true")]
    pub floating_tool_bar_visible: bool,
    /// Posisi docking 4 sisi Floating Quick Tool Bar (Top / Bottom / Left / Right).
    #[serde(default)]
    pub floating_tool_bar_dock: FloatingToolBarDock,
    /// Mengaktifkan warna aksen khusus pada navbar editor (default: aktif dengan Classic Navy).
    #[serde(default = "default_true")]
    pub editor_navbar_accent_enabled: bool,
    /// Warna aksen navbar editor (default: Classic RustNotes Navy #223E62).
    #[serde(default = "default_editor_navbar_accent_color")]
    pub editor_navbar_accent_color: ColorData,
    /// Mengaktifkan warna aksen khusus terpadu pada 4 kontrol mengambang editor
    /// (Floating Quick Tool Bar, Undo/Redo, Navigasi Halaman, dan Zoom In/Out).
    #[serde(default)]
    pub editor_floating_accent_enabled: bool,
    /// Warna aksen terpadu kontrol mengambang editor (default: Classic RustNotes Navy #223E62).
    #[serde(default = "default_editor_navbar_accent_color")]
    pub editor_floating_accent_color: ColorData,
}

pub fn default_editor_navbar_accent_color() -> ColorData {
    ColorData {
        r: 34,
        g: 62,
        b: 98,
        a: 255,
    }
}

fn default_false() -> bool {
    false
}

fn default_highlighter_opacity() -> f32 {
    HIGHLIGHTER_OPACITY_F32
}

#[inline]
pub fn calculate_effective_pressure(enabled: bool, min_p: f32, mult: f32, raw: f32) -> f32 {
    if !enabled {
        return 1.0;
    }
    if raw.is_nan() || raw <= 0.0 {
        return min_p.clamp(0.01, 1.0);
    }
    let mult = mult.clamp(0.1, 5.0);
    let min_p = min_p.clamp(0.01, 0.95);
    let cal = (raw * mult).clamp(0.0, 1.0);
    (min_p + (1.0 - min_p) * cal).clamp(min_p, 1.0)
}

impl AppSettings {
    #[inline]
    pub fn effective_pressure(&self, raw_pressure: f32) -> f32 {
        calculate_effective_pressure(
            self.pressure_sensitivity_enabled,
            self.pressure_min,
            self.pressure_multiplier,
            raw_pressure,
        )
    }
}

/// Aksi-aksi yang dapat dikonfigurasi pintasan keyboard-nya.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ShortcutAction {
    ToolPen,
    ToolPencil,
    ToolHighlighter,
    ToolEraser,
    ToolLasso,
    ToolText,
    ToolShape,
    ToolConnector,
    ToolStickyNote,
    ToolEquation,
    ToolLaser,
    ToolHand,
    Undo,
    Redo,
    Save,
    SelectAll,
    Copy,
    Cut,
    Paste,
    Duplicate,
    Delete,
    Search,
    ResetZoom,
    ToggleSidebar,
    ToggleZoomWindow,
    ToggleLock,
    ToggleGrid,
}

impl ShortcutAction {
    pub const ALL: [Self; 27] = [
        Self::ToolPen,
        Self::ToolPencil,
        Self::ToolHighlighter,
        Self::ToolEraser,
        Self::ToolShape,
        Self::ToolConnector,
        Self::ToolLasso,
        Self::ToolText,
        Self::ToolStickyNote,
        Self::ToolEquation,
        Self::ToolLaser,
        Self::ToolHand,
        Self::Undo,
        Self::Redo,
        Self::Save,
        Self::SelectAll,
        Self::Copy,
        Self::Cut,
        Self::Paste,
        Self::Duplicate,
        Self::Delete,
        Self::Search,
        Self::ResetZoom,
        Self::ToggleSidebar,
        Self::ToggleZoomWindow,
        Self::ToggleLock,
        Self::ToggleGrid,
    ];

    pub fn label(self, lang: AppLanguage) -> &'static str {
        match (self, lang) {
            (Self::ToolPen, AppLanguage::Indonesian) => "Alat Pena (Pen)",
            (Self::ToolPen, AppLanguage::English) => "Pen Tool",
            (Self::ToolPencil, AppLanguage::Indonesian) => "Alat Pensil (Pencil)",
            (Self::ToolPencil, AppLanguage::English) => "Pencil Tool",
            (Self::ToolHighlighter, AppLanguage::Indonesian) => "Alat Penstabilo (Highlighter)",
            (Self::ToolHighlighter, AppLanguage::English) => "Highlighter Tool",
            (Self::ToolEraser, AppLanguage::Indonesian) => "Alat Penghapus (Eraser)",
            (Self::ToolEraser, AppLanguage::English) => "Eraser Tool",
            (Self::ToolLasso, AppLanguage::Indonesian) => "Alat Lasso / Seleksi",
            (Self::ToolLasso, AppLanguage::English) => "Lasso Selection Tool",
            (Self::ToolText, AppLanguage::Indonesian) => "Alat Teks",
            (Self::ToolText, AppLanguage::English) => "Text Tool",
            (Self::ToolShape, AppLanguage::Indonesian) => "Alat Bentuk (Shape)",
            (Self::ToolShape, AppLanguage::English) => "Shape Tool",
            (Self::ToolConnector, AppLanguage::Indonesian) => "Alat Konektor Diagram",
            (Self::ToolConnector, AppLanguage::English) => "Diagram Connector Tool",
            (Self::ToolStickyNote, AppLanguage::Indonesian) => "Catatan Tempel (Sticky Note)",
            (Self::ToolStickyNote, AppLanguage::English) => "Sticky Note Tool",
            (Self::ToolEquation, AppLanguage::Indonesian) => "Formula Matematika (LaTeX)",
            (Self::ToolEquation, AppLanguage::English) => "Math Equation Tool (LaTeX)",
            (Self::ToolLaser, AppLanguage::Indonesian) => "Penunjuk Laser (Laser Pointer)",
            (Self::ToolLaser, AppLanguage::English) => "Laser Pointer Tool",
            (Self::ToolHand, AppLanguage::Indonesian) => "Mode Tangan / Geser Kanvas (Hand)",
            (Self::ToolHand, AppLanguage::English) => "Hand / Pan Mode",
            (Self::Undo, AppLanguage::Indonesian) => "Batalkan (Undo)",
            (Self::Undo, AppLanguage::English) => "Undo",
            (Self::Redo, AppLanguage::Indonesian) => "Ulangi (Redo)",
            (Self::Redo, AppLanguage::English) => "Redo",
            (Self::Save, AppLanguage::Indonesian) => "Simpan Dokumen Segera",
            (Self::Save, AppLanguage::English) => "Save Document",
            (Self::SelectAll, AppLanguage::Indonesian) => "Pilih Semua Objek",
            (Self::SelectAll, AppLanguage::English) => "Select All Objects",
            (Self::Copy, AppLanguage::Indonesian) => "Salin Objek (Copy)",
            (Self::Copy, AppLanguage::English) => "Copy Objects",
            (Self::Cut, AppLanguage::Indonesian) => "Potong Objek (Cut)",
            (Self::Cut, AppLanguage::English) => "Cut Objects",
            (Self::Paste, AppLanguage::Indonesian) => "Tempel Objek (Paste)",
            (Self::Paste, AppLanguage::English) => "Paste Objects",
            (Self::Duplicate, AppLanguage::Indonesian) => "Gandakan Objek (Duplicate)",
            (Self::Duplicate, AppLanguage::English) => "Duplicate Objects",
            (Self::Delete, AppLanguage::Indonesian) => "Hapus Objek Terpilih",
            (Self::Delete, AppLanguage::English) => "Delete Selected Objects",
            (Self::Search, AppLanguage::Indonesian) => "Cari di Dokumen (Find)",
            (Self::Search, AppLanguage::English) => "Search In Document",
            (Self::ResetZoom, AppLanguage::Indonesian) => "Reset Zoom ke 100%",
            (Self::ResetZoom, AppLanguage::English) => "Reset Zoom to 100%",
            (Self::ToggleSidebar, AppLanguage::Indonesian) => "Buka/Tutup Panel Halaman",
            (Self::ToggleSidebar, AppLanguage::English) => "Toggle Page Sidebar",
            (Self::ToggleZoomWindow, AppLanguage::Indonesian) => "Buka/Tutup Zoom Window",
            (Self::ToggleZoomWindow, AppLanguage::English) => "Toggle Zoom Window",
            (Self::ToggleLock, AppLanguage::Indonesian) => "Kunci/Buka Kunci Objek Terpilih",
            (Self::ToggleLock, AppLanguage::English) => "Lock/Unlock Selected Objects",
            (Self::ToggleGrid, AppLanguage::Indonesian) => "Nyalakan/Matikan Grid Snapping",
            (Self::ToggleGrid, AppLanguage::English) => "Toggle Grid Snapping",
        }
    }

    pub fn default_binding(self) -> KeyBinding {
        match self {
            Self::ToolPen => KeyBinding::plain("P"),
            Self::ToolPencil => KeyBinding::plain("B"),
            Self::ToolHighlighter => KeyBinding::plain("H"),
            Self::ToolEraser => KeyBinding::plain("E"),
            Self::ToolLasso => KeyBinding::plain("L"),
            Self::ToolText => KeyBinding::plain("T"),
            Self::ToolShape => KeyBinding::plain("S"),
            Self::ToolConnector => KeyBinding::plain("C"),
            Self::ToolStickyNote => KeyBinding::plain("N"),
            Self::ToolEquation => KeyBinding::alt("E"),
            Self::ToolLaser => KeyBinding::plain("R"),
            Self::ToolHand => KeyBinding::plain("Space"),
            Self::Undo => KeyBinding::ctrl("Z"),
            Self::Redo => KeyBinding::ctrl("Y"),
            Self::Save => KeyBinding::ctrl("S"),
            Self::SelectAll => KeyBinding::ctrl("A"),
            Self::Copy => KeyBinding::ctrl("C"),
            Self::Cut => KeyBinding::ctrl("X"),
            Self::Paste => KeyBinding::ctrl("V"),
            Self::Duplicate => KeyBinding::ctrl("D"),
            Self::Delete => KeyBinding::plain("Delete"),
            Self::Search => KeyBinding::ctrl("F"),
            Self::ResetZoom => KeyBinding::ctrl("0"),
            Self::ToggleSidebar => KeyBinding::plain("F6"),
            Self::ToggleZoomWindow => KeyBinding::alt("Z"),
            Self::ToggleLock => KeyBinding::ctrl("L"),
            Self::ToggleGrid => KeyBinding::alt("G"),
        }
    }
}

/// Representasi kombinasi tombol pintasan yang dapat dikonfigurasi pengguna.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyBinding {
    pub key: String,
    #[serde(default)]
    pub ctrl: bool,
    #[serde(default)]
    pub alt: bool,
    #[serde(default)]
    pub shift: bool,
}

impl KeyBinding {
    pub fn new(key: impl Into<String>, ctrl: bool, alt: bool, shift: bool) -> Self {
        Self {
            key: key.into(),
            ctrl,
            alt,
            shift,
        }
    }

    pub fn plain(key: impl Into<String>) -> Self {
        Self::new(key, false, false, false)
    }

    pub fn ctrl(key: impl Into<String>) -> Self {
        Self::new(key, true, false, false)
    }

    pub fn alt(key: impl Into<String>) -> Self {
        Self::new(key, false, true, false)
    }

    pub fn display_string(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        parts.push(&self.key);
        parts.join(" + ")
    }
}

/// Kumpulan pemetaan aksi ke pintasan tombol keyboard.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShortcutSettings {
    #[serde(default = "default_custom_bindings")]
    pub bindings: std::collections::HashMap<ShortcutAction, KeyBinding>,
}

pub fn default_custom_bindings() -> std::collections::HashMap<ShortcutAction, KeyBinding> {
    let mut map = std::collections::HashMap::new();
    for action in ShortcutAction::ALL {
        map.insert(action, action.default_binding());
    }
    map
}

impl Default for ShortcutSettings {
    fn default() -> Self {
        Self {
            bindings: default_custom_bindings(),
        }
    }
}

impl ShortcutSettings {
    pub fn get(&self, action: ShortcutAction) -> KeyBinding {
        self.bindings
            .get(&action)
            .cloned()
            .unwrap_or_else(|| action.default_binding())
    }

    pub fn set(&mut self, action: ShortcutAction, binding: KeyBinding) {
        self.bindings.insert(action, binding);
    }

    pub fn reset_all(&mut self) {
        self.bindings = default_custom_bindings();
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::Dark,
            pen_widths: default_pen_widths(),
            color_swatches: default_color_swatches(),
            zoom_window_scale: default_zoom_window_scale(),
            palm_rejection: default_palm_rejection(),
            language: AppLanguage::Indonesian,
            auto_shape_enabled: true,
            shortcuts: ShortcutSettings::default(),
            pressure_sensitivity_enabled: true,
            pressure_min: 0.1,
            pressure_multiplier: 1.0,
            highlighter_opacity: HIGHLIGHTER_OPACITY_F32,
            highlighter_pressure_enabled: false,
            laser_color: default_laser_color(),
            laser_color_mode: LaserColorMode::Solid,
            floating_tool_bar_visible: true,
            floating_tool_bar_dock: FloatingToolBarDock::Top,
            editor_navbar_accent_enabled: true,
            editor_navbar_accent_color: default_editor_navbar_accent_color(),
            editor_floating_accent_enabled: false,
            editor_floating_accent_color: default_editor_navbar_accent_color(),
        }
    }
}
