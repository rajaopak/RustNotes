use super::ast::{MathLineDash, MathNode, MathParseError};
use super::parser::parse_latex_math;
use super::{table, tikz};
use eframe::egui::{Color32, Pos2};

/// Item elemen visual hasil perhitungan tata letak 2D formula, tabel, grafik, atau geometri LaTeX
#[derive(Clone, Debug, PartialEq)]
pub enum MathLayoutItem {
    Glyph {
        text: String,
        font_size: f32,
        is_italic: bool,
        pos: Pos2,
    },
    ColoredGlyph {
        text: String,
        font_size: f32,
        is_italic: bool,
        is_bold: bool,
        pos: Pos2,
        color: Option<Color32>,
    },
    Line {
        start: Pos2,
        end: Pos2,
        stroke_width: f32,
    },
    StyledLine {
        start: Pos2,
        end: Pos2,
        stroke_width: f32,
        color: Option<Color32>,
        dash: MathLineDash,
        arrow_start: bool,
        arrow_end: bool,
    },
    Polyline {
        points: Vec<Pos2>,
        stroke_width: f32,
        color: Option<Color32>,
        dash: MathLineDash,
        arrow_start: bool,
        arrow_end: bool,
    },
    Polygon {
        points: Vec<Pos2>,
        fill: Option<Color32>,
        stroke_color: Option<Color32>,
        stroke_width: f32,
    },
    Ellipse {
        center: Pos2,
        rx: f32,
        ry: f32,
        fill: Option<Color32>,
        stroke_color: Option<Color32>,
        stroke_width: f32,
    },
}

/// Tata letak 2D lengkap untuk formula matematika, tabel, grafik, dan geometri LaTeX
#[derive(Clone, Debug, PartialEq)]
pub struct MathLayout {
    pub width: f32,
    pub height: f32,
    pub ascent: f32,
    pub descent: f32,
    pub items: Vec<MathLayoutItem>,
}

fn compute_items_vertical_bounds(items: &[MathLayoutItem]) -> Option<(f32, f32)> {
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for it in items {
        match it {
            MathLayoutItem::Glyph { font_size, pos, .. }
            | MathLayoutItem::ColoredGlyph { font_size, pos, .. } => {
                min_y = min_y.min(pos.y);
                max_y = max_y.max(pos.y + font_size * 1.25);
            }
            MathLayoutItem::Line { start, end, .. }
            | MathLayoutItem::StyledLine { start, end, .. } => {
                min_y = min_y.min(start.y).min(end.y);
                max_y = max_y.max(start.y).max(end.y);
            }
            MathLayoutItem::Polyline { points, .. } | MathLayoutItem::Polygon { points, .. } => {
                for p in points {
                    min_y = min_y.min(p.y);
                    max_y = max_y.max(p.y);
                }
            }
            MathLayoutItem::Ellipse { center, ry, .. } => {
                min_y = min_y.min(center.y - ry);
                max_y = max_y.max(center.y + ry);
            }
        }
    }
    (min_y.is_finite() && max_y.is_finite()).then_some((min_y, max_y))
}

impl MathLayout {
    /// Menghitung tata letak 2D langsung dari string LaTeX
    pub fn compute_from_str(latex: &str, font_size: f32) -> Self {
        let nodes = parse_latex_math(latex).unwrap_or_default();
        Self::compute(&nodes, font_size)
    }

    /// Menghitung tata letak 2D pada ukuran font dasar lalu menskalakan seluruh geometri secara linier eksak.
    pub fn compute_scaled(latex: &str, font_size: f32, scale: f32) -> Self {
        let mut layout = Self::compute_from_str(latex, font_size);
        layout.scale_uniform(scale);
        layout
    }

    /// Versi ter-cache LRU (maks 64 entri thread-local) untuk render dan hit-test per-frame.
    pub fn compute_scaled_cached(latex: &str, font_size: f32, scale: f32) -> std::sync::Arc<Self> {
        use std::cell::RefCell;
        use std::collections::HashMap;
        use std::sync::Arc;

        const MAX_MATH_CACHE_ENTRIES: usize = 64;

        struct CachedLayoutEntry {
            layout: Arc<MathLayout>,
            last_used: u64,
        }

        struct MathLayoutLruCache {
            entries: HashMap<(String, u32, u32), CachedLayoutEntry>,
            tick: u64,
        }

        thread_local! {
            static MATH_CACHE: RefCell<MathLayoutLruCache> = RefCell::new(MathLayoutLruCache {
                entries: HashMap::new(),
                tick: 0,
            });
        }

        let eff_scale = if scale.is_finite() && scale > 1e-4 {
            scale
        } else {
            1.0
        };
        let key = (latex.to_string(), font_size.to_bits(), eff_scale.to_bits());
        MATH_CACHE.with(|cell| {
            let mut cache = cell.borrow_mut();
            cache.tick = cache.tick.wrapping_add(1);
            let tick = cache.tick;
            if let Some(entry) = cache.entries.get_mut(&key) {
                entry.last_used = tick;
                return Arc::clone(&entry.layout);
            }
            let built = Arc::new(Self::compute_scaled(latex, font_size, eff_scale));
            while cache.entries.len() >= MAX_MATH_CACHE_ENTRIES {
                if let Some(oldest_key) = cache
                    .entries
                    .iter()
                    .min_by_key(|(_, e)| e.last_used)
                    .map(|(k, _)| k.clone())
                {
                    cache.entries.remove(&oldest_key);
                } else {
                    break;
                }
            }
            cache.entries.insert(
                key,
                CachedLayoutEntry {
                    layout: Arc::clone(&built),
                    last_used: tick,
                },
            );
            built
        })
    }

    /// Menskalakan seluruh dimensi dan primitif item tata letak secara proporsional seragam terhadap `(0, 0)`.
    pub fn scale_uniform(&mut self, scale: f32) {
        let s = if scale.is_finite() && scale > 1e-4 {
            scale
        } else {
            1.0
        };
        if (s - 1.0).abs() < 1e-6 {
            return;
        }
        self.width *= s;
        self.height *= s;
        self.ascent *= s;
        self.descent *= s;
        for item in &mut self.items {
            match item {
                MathLayoutItem::Glyph { font_size, pos, .. }
                | MathLayoutItem::ColoredGlyph { font_size, pos, .. } => {
                    *font_size *= s;
                    pos.x *= s;
                    pos.y *= s;
                }
                MathLayoutItem::Line {
                    start,
                    end,
                    stroke_width,
                }
                | MathLayoutItem::StyledLine {
                    start,
                    end,
                    stroke_width,
                    ..
                } => {
                    start.x *= s;
                    start.y *= s;
                    end.x *= s;
                    end.y *= s;
                    *stroke_width *= s;
                }
                MathLayoutItem::Polyline {
                    points,
                    stroke_width,
                    ..
                }
                | MathLayoutItem::Polygon {
                    points,
                    stroke_width,
                    ..
                } => {
                    for p in points {
                        p.x *= s;
                        p.y *= s;
                    }
                    *stroke_width *= s;
                }
                MathLayoutItem::Ellipse {
                    center,
                    rx,
                    ry,
                    stroke_width,
                    ..
                } => {
                    center.x *= s;
                    center.y *= s;
                    *rx *= s;
                    *ry *= s;
                    *stroke_width *= s;
                }
            }
        }
    }

    /// Menghitung tata letak 2D langsung dari string LaTeX dengan validasi syntax penuh
    pub fn compute_from_str_checked(latex: &str, font_size: f32) -> Result<Self, MathParseError> {
        let nodes = parse_latex_math(latex)?;
        Ok(Self::compute(&nodes, font_size))
    }

    /// Menghitung tata letak 2D dari daftar MathNode pada ukuran font tertentu
    pub fn compute(nodes: &[MathNode], font_size: f32) -> Self {
        let mut items = Vec::new();
        let mut cur_x = 0.0_f32;
        let base_ascent = font_size * 0.8;
        let base_descent = font_size * 0.25;
        let mut has_block_node = false;
        let mut block_max_h = 0.0_f32;

        for node in nodes {
            match node {
                MathNode::Text(t) => {
                    let w = t.chars().count() as f32 * font_size * 0.58;
                    items.push(MathLayoutItem::Glyph {
                        text: t.clone(),
                        font_size,
                        is_italic: false,
                        pos: Pos2::new(cur_x, 0.0),
                    });
                    cur_x += w;
                }
                MathNode::Symbol(c) => {
                    let s = c.to_string();
                    let is_alpha = c.is_ascii_alphabetic();
                    let w = if is_alpha {
                        font_size * 0.55
                    } else if "+-=<>±≤≥≠≈→←".contains(*c) {
                        font_size * 0.85
                    } else {
                        font_size * 0.65
                    };
                    items.push(MathLayoutItem::Glyph {
                        text: s,
                        font_size,
                        is_italic: is_alpha,
                        pos: Pos2::new(cur_x, 0.0),
                    });
                    cur_x += w;
                }
                MathNode::Frac { num, den } => {
                    let sub_font = font_size * 0.85;
                    let num_layout = MathLayout::compute(num, sub_font);
                    let den_layout = MathLayout::compute(den, sub_font);

                    let frac_w = num_layout.width.max(den_layout.width) + 8.0;
                    let bar_y = font_size * 0.35;
                    let bar_thickness = (font_size * 0.07).clamp(1.2, 3.5);

                    let num_x = cur_x + (frac_w - num_layout.width) * 0.5;
                    let num_y = bar_y - num_layout.height - 2.0;
                    for mut it in num_layout.items {
                        table::shift_item(&mut it, num_x, num_y);
                        items.push(it);
                    }

                    items.push(MathLayoutItem::Line {
                        start: Pos2::new(cur_x + 1.0, bar_y),
                        end: Pos2::new(cur_x + frac_w - 1.0, bar_y),
                        stroke_width: bar_thickness,
                    });

                    let den_x = cur_x + (frac_w - den_layout.width) * 0.5;
                    let den_y = bar_y + 4.0;
                    for mut it in den_layout.items {
                        table::shift_item(&mut it, den_x, den_y);
                        items.push(it);
                    }

                    cur_x += frac_w + 3.0;
                }
                MathNode::SubSup { base, sub, sup } => {
                    let base_w = if let Some(b) = base {
                        let b_layout = MathLayout::compute(&[*b.clone()], font_size);
                        let w = b_layout.width;
                        for mut it in b_layout.items {
                            table::shift_item(&mut it, cur_x, 0.0);
                            items.push(it);
                        }
                        w
                    } else {
                        0.0
                    };

                    let script_size = font_size * 0.7;
                    let mut script_w = 0.0_f32;

                    if let Some(sp) = sup {
                        let sup_layout = MathLayout::compute(sp, script_size);
                        script_w = script_w.max(sup_layout.width);
                        let sup_x = cur_x + base_w + 1.0;
                        let sup_y = -font_size * 0.45;
                        for mut it in sup_layout.items {
                            table::shift_item(&mut it, sup_x, sup_y);
                            items.push(it);
                        }
                    }

                    if let Some(sb) = sub {
                        let sub_layout = MathLayout::compute(sb, script_size);
                        script_w = script_w.max(sub_layout.width);
                        let sub_x = cur_x + base_w + 1.0;
                        let sub_y = font_size * 0.45;
                        for mut it in sub_layout.items {
                            table::shift_item(&mut it, sub_x, sub_y);
                            items.push(it);
                        }
                    }

                    cur_x += base_w + script_w + 2.0;
                }
                MathNode::Radical { index: _, radicand } => {
                    let rad_layout = MathLayout::compute(radicand, font_size);
                    let bar_thickness = (font_size * 0.07).clamp(1.2, 3.0);
                    let rad_w = rad_layout.width + 12.0;

                    let sym_x = cur_x;
                    items.push(MathLayoutItem::Glyph {
                        text: "√".into(),
                        font_size: font_size * 1.15,
                        is_italic: false,
                        pos: Pos2::new(sym_x, -1.0),
                    });

                    let line_y = -font_size * 0.15;
                    items.push(MathLayoutItem::Line {
                        start: Pos2::new(sym_x + font_size * 0.55, line_y),
                        end: Pos2::new(sym_x + rad_w, line_y),
                        stroke_width: bar_thickness,
                    });

                    let cont_x = sym_x + font_size * 0.55 + 2.0;
                    for mut it in rad_layout.items {
                        table::shift_item(&mut it, cont_x, 0.0);
                        items.push(it);
                    }

                    cur_x += rad_w + 3.0;
                }
                MathNode::LargeOp { op, sub: _, sup: _ } => {
                    let op_size = font_size * 1.35;
                    let op_w = op_size * 0.75;
                    items.push(MathLayoutItem::Glyph {
                        text: op.to_string(),
                        font_size: op_size,
                        is_italic: false,
                        pos: Pos2::new(cur_x, -font_size * 0.1),
                    });
                    cur_x += op_w + 2.0;
                }
                MathNode::Delimited {
                    open,
                    close,
                    content,
                } => {
                    let inner_layout = MathLayout::compute(content, font_size);
                    if *open != '\0' {
                        items.push(MathLayoutItem::Glyph {
                            text: open.to_string(),
                            font_size,
                            is_italic: false,
                            pos: Pos2::new(cur_x, 0.0),
                        });
                        cur_x += font_size * 0.45;
                    }

                    let off_x = cur_x;
                    for mut it in inner_layout.items {
                        table::shift_item(&mut it, off_x, 0.0);
                        items.push(it);
                    }
                    cur_x += inner_layout.width;

                    if *close != '\0' {
                        items.push(MathLayoutItem::Glyph {
                            text: close.to_string(),
                            font_size,
                            is_italic: false,
                            pos: Pos2::new(cur_x, 0.0),
                        });
                        cur_x += font_size * 0.45;
                    }
                }
                MathNode::Space(factor) => {
                    cur_x += font_size * 0.5 * factor;
                }
                MathNode::Table(spec) => {
                    has_block_node = true;
                    let (t_items, tw, th) = table::layout_table(spec, font_size);
                    let off_y = if items.is_empty() {
                        0.0
                    } else {
                        -(th - font_size) * 0.45
                    };
                    for mut it in t_items {
                        table::shift_item(&mut it, cur_x, off_y);
                        items.push(it);
                    }
                    cur_x += tw + 4.0;
                    block_max_h = block_max_h.max(th);
                }
                MathNode::Diagram(spec) => {
                    has_block_node = true;
                    let (d_items, dw, dh) = tikz::layout_diagram(spec, font_size);
                    for mut it in d_items {
                        table::shift_item(&mut it, cur_x, 0.0);
                        items.push(it);
                    }
                    cur_x += dw + 4.0;
                    block_max_h = block_max_h.max(dh);
                }
            }
        }

        if has_block_node && let Some((min_y, max_y)) = compute_items_vertical_bounds(&items) {
            if min_y < 0.0 {
                let shift_y = -min_y + 2.0;
                for it in &mut items {
                    table::shift_item(it, 0.0, shift_y);
                }
                block_max_h = block_max_h.max(max_y - min_y + 4.0);
            } else {
                block_max_h = block_max_h.max(max_y + 2.0);
            }
        }

        let total_w = cur_x.max(font_size * 0.5);
        let total_h = if has_block_node {
            block_max_h.max(font_size * 1.3)
        } else {
            font_size * 1.3
        };

        Self {
            width: total_w,
            height: total_h,
            ascent: base_ascent,
            descent: base_descent,
            items,
        }
    }
}
