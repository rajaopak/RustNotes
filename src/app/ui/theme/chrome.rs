use super::{
    RADIUS_LG, RADIUS_MD, RADIUS_SM, RADIUS_XL, ROW_COMPACT, SPACE_MD, SPACE_SM, SPACE_XL,
    SPACE_XS, TYPE_BODY, TYPE_HEADING, TYPE_META, TYPE_SECONDARY, UiPalette, resolve_theme_mode,
};
use crate::model::{FONT_FAMILY_UI_MEDIUM, ThemeMode};
use eframe::egui::{
    self, Align2, CornerRadius, CursorIcon, FontFamily, FontId, Margin, RichText, Sense, Stroke,
    StrokeKind, TextStyle, Vec2, Visuals,
};

pub fn setup_rustnotes_theme(ctx: &egui::Context, theme_mode: ThemeMode) {
    let resolved = resolve_theme_mode(ctx, theme_mode);
    let p = UiPalette::from_mode(resolved);
    let mut visuals = if p.is_dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = p.bg_panel;
    visuals.window_fill = p.bg_card;
    visuals.window_stroke = Stroke::NONE;
    visuals.window_corner_radius = CornerRadius::same(RADIUS_XL as u8);
    visuals.window_shadow = p.floating_shadow();
    visuals.menu_corner_radius = CornerRadius::same(RADIUS_LG as u8);
    visuals.popup_shadow = p.floating_shadow();
    visuals.extreme_bg_color = p.bg_input;
    visuals.faint_bg_color = p.bg_raised;

    let btn_radius = CornerRadius::same(RADIUS_MD as u8);
    visuals.widgets.noninteractive.bg_fill = p.bg_card;
    visuals.widgets.noninteractive.weak_bg_fill = p.bg_raised;
    visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.noninteractive.corner_radius = btn_radius;

    visuals.widgets.inactive.bg_fill = p.btn_neutral_bg;
    visuals.widgets.inactive.weak_bg_fill = p.btn_neutral_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.btn_neutral_text);
    visuals.widgets.inactive.corner_radius = btn_radius;

    visuals.widgets.hovered.bg_fill = p.btn_neutral_hover;
    visuals.widgets.hovered.weak_bg_fill = p.btn_neutral_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.hovered.corner_radius = btn_radius;

    visuals.widgets.active.bg_fill = p.accent_soft_bg;
    visuals.widgets.active.weak_bg_fill = p.accent_soft_bg;
    visuals.widgets.active.bg_stroke = Stroke::NONE;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.active.corner_radius = btn_radius;

    visuals.widgets.open.bg_fill = p.bg_raised;
    visuals.widgets.open.weak_bg_fill = p.bg_raised;
    visuals.widgets.open.bg_stroke = Stroke::NONE;
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.open.corner_radius = btn_radius;

    visuals.selection.bg_fill = p.accent_soft_bg;
    // In egui, `selection.stroke.color` drives `fg_stroke` / `text_color()` for selected
    // `SelectableLabel` / `selectable_value` widgets (while `bg_stroke` stays borderless).
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent_text);

    let heading_family = ui_medium_family(ctx);

    ctx.style_mut(|style| {
        style.visuals = visuals;
        style.spacing.item_spacing = Vec2::new(SPACE_SM, SPACE_SM);
        style.spacing.button_padding = Vec2::new(SPACE_MD, SPACE_XS);
        style.spacing.interact_size = Vec2::new(ROW_COMPACT, ROW_COMPACT);
        style.spacing.menu_margin = Margin::same(SPACE_SM as i8);
        style.spacing.window_margin = Margin::same(SPACE_XL as i8);
        style.text_styles.insert(
            TextStyle::Small,
            FontId::new(TYPE_META, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Body,
            FontId::new(TYPE_BODY, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Button,
            FontId::new(TYPE_SECONDARY, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Heading,
            FontId::new(TYPE_HEADING, heading_family),
        );
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(TYPE_META, FontFamily::Monospace),
        );
    });
}

/// Mengembalikan `FONT_FAMILY_UI_MEDIUM` jika sudah dimuat pada `ctx`, atau fallback aman ke `Proportional`.
pub fn ui_medium_family(ctx: &egui::Context) -> FontFamily {
    let target = FontFamily::Name(FONT_FAMILY_UI_MEDIUM.into());
    if ctx.fonts(|f| f.families().contains(&target)) {
        target
    } else {
        FontFamily::Proportional
    }
}

/// Frame terpadu untuk bilah mengambang, popover, dan kartu terangkat.
pub fn floating_card_frame(palette: &UiPalette) -> egui::Frame {
    egui::Frame::new()
        .fill(palette.bg_elevated)
        .stroke(Stroke::NONE)
        .corner_radius(RADIUS_LG)
        .shadow(palette.floating_shadow())
        .inner_margin(Margin::same(SPACE_MD as i8))
}

/// Frame terpadu untuk dialog modal di seluruh aplikasi.
pub fn modal_frame(palette: &UiPalette) -> egui::Frame {
    egui::Frame::new()
        .fill(palette.bg_card)
        .stroke(Stroke::NONE)
        .corner_radius(RADIUS_XL)
        .shadow(palette.floating_shadow())
        .inner_margin(Margin::same(SPACE_XL as i8))
}

/// Teks berbobot sedang/semibold (`FONT_FAMILY_UI_MEDIUM`) untuk judul & label penting.
pub fn ui_medium(ctx: &egui::Context, text: impl Into<String>, size: f32) -> RichText {
    let fam = ui_medium_family(ctx);
    let rt = RichText::new(text).font(FontId::new(size, fam.clone()));
    if fam == FontFamily::Proportional {
        rt.strong()
    } else {
        rt
    }
}

/// Teks monospace tabular untuk penghitung, dimensi, persentase zoom, dan keycap.
pub fn ui_mono(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(FontId::new(size, FontFamily::Monospace))
}

/// Menggambar keycap pintasan keyboard taktil tanpa outline, menggunakan kontras permukaan `bg_input`.
pub fn paint_keycap(ui: &mut egui::Ui, palette: &UiPalette, key_text: &str) -> egui::Response {
    egui::Frame::new()
        .fill(palette.bg_input)
        .stroke(Stroke::NONE)
        .corner_radius(RADIUS_SM)
        .inner_margin(Margin::symmetric(SPACE_SM as i8, 3))
        .show(ui, |ui| {
            ui.label(ui_mono(key_text, TYPE_META).color(palette.text_primary));
        })
        .response
}

/// Menggambar keycap pintasan keyboard interaktif yang dapat diklik untuk rebinding.
pub fn paint_keycap_button(
    ui: &mut egui::Ui,
    palette: &UiPalette,
    key_text: &str,
) -> egui::Response {
    let font = FontId::new(TYPE_META, FontFamily::Monospace);
    let galley =
        ui.painter()
            .layout_no_wrap(key_text.to_string(), font.clone(), palette.text_primary);
    let size = Vec2::new(
        (galley.size().x + SPACE_SM * 2.0).max(40.0),
        (galley.size().y + 8.0).max(24.0),
    );
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if ui.is_rect_visible(rect) {
        let fill = if resp.hovered() {
            palette.bg_card_hover
        } else {
            palette.bg_input
        };
        ui.painter()
            .rect(rect, RADIUS_SM, fill, Stroke::NONE, StrokeKind::Inside);
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            key_text,
            font,
            palette.text_primary,
        );
    }
    resp
}

/// Tombol aksi primer (tinggi 32px, radius 8px, kontras terjamin di tema terang maupun gelap).
pub fn primary_action_button(
    ui: &mut egui::Ui,
    palette: &UiPalette,
    label: impl Into<String>,
    min_width: f32,
) -> egui::Response {
    ui.add(
        egui::Button::new(
            ui_medium(ui.ctx(), label, TYPE_SECONDARY).color(palette.text_on_primary_btn),
        )
        .fill(palette.primary_btn_bg)
        .stroke(Stroke::NONE)
        .corner_radius(RADIUS_MD)
        .min_size(Vec2::new(min_width, ROW_COMPACT)),
    )
}

/// Tombol aksi sekunder netral (tinggi 32px, radius 8px, permukaan raised tanpa outline).
pub fn secondary_action_button(
    ui: &mut egui::Ui,
    palette: &UiPalette,
    label: impl Into<String>,
    min_width: f32,
) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(label)
                .size(TYPE_SECONDARY)
                .color(palette.btn_neutral_text),
        )
        .fill(palette.btn_neutral_bg)
        .stroke(Stroke::NONE)
        .corner_radius(RADIUS_MD)
        .min_size(Vec2::new(min_width, ROW_COMPACT)),
    )
}

/// Tombol aksi destruktif (tinggi 32px, radius 8px).
pub fn danger_action_button(
    ui: &mut egui::Ui,
    palette: &UiPalette,
    label: impl Into<String>,
    min_width: f32,
) -> egui::Response {
    ui.add(
        egui::Button::new(ui_medium(ui.ctx(), label, TYPE_SECONDARY).color(palette.text_on_accent))
            .fill(palette.danger_soft_bg)
            .stroke(Stroke::NONE)
            .corner_radius(RADIUS_MD)
            .min_size(Vec2::new(min_width, ROW_COMPACT)),
    )
}
