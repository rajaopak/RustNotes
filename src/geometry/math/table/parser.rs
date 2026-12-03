use crate::geometry::math::ast::MathParseError;
use crate::geometry::math::utils::{
    extract_braced_group, extract_bracket_group, strip_latex_comments,
};

pub(super) const MAX_TABLE_ROWS: usize = 100;
pub(super) const MAX_TABLE_COLS: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableColAlign {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableBorder {
    None,
    Single,
    Double,
}

#[derive(Clone, Debug, PartialEq)]
pub enum HLineSpec {
    Full { thickness_mult: f32, double: bool },
    Partial { start_col: usize, end_col: usize },
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableCell {
    pub span: usize,
    pub align: Option<TableColAlign>,
    pub right_border: TableBorder,
    pub content: String,
    pub is_bold: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableRow {
    pub cells: Vec<TableCell>,
    pub bottom_hlines: Vec<HLineSpec>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableEnvKind {
    Tabular,
    Array,
    Matrix,
    PMatrix,
    BMatrix,
    BracesMatrix,
    VMatrix,
    DoubleVMatrix,
    Cases,
}

impl TableEnvKind {
    pub fn from_env_name(name: &str) -> Option<Self> {
        match name {
            "tabular" | "tabular*" => Some(Self::Tabular),
            "array" => Some(Self::Array),
            "matrix" => Some(Self::Matrix),
            "pmatrix" => Some(Self::PMatrix),
            "bmatrix" => Some(Self::BMatrix),
            "Bmatrix" => Some(Self::BracesMatrix),
            "vmatrix" => Some(Self::VMatrix),
            "Vmatrix" => Some(Self::DoubleVMatrix),
            "cases" => Some(Self::Cases),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TableSpec {
    pub kind: TableEnvKind,
    pub col_aligns: Vec<TableColAlign>,
    /// Panjangnya `col_aligns.len() + 1` (batas vertikal kiri tiap kolom & kanan kolom terakhir).
    pub col_borders: Vec<TableBorder>,
    pub top_hlines: Vec<HLineSpec>,
    pub rows: Vec<TableRow>,
}

fn parse_col_spec(spec: &str) -> Result<(Vec<TableColAlign>, Vec<TableBorder>), MathParseError> {
    let mut aligns = Vec::new();
    let mut borders = vec![TableBorder::None];
    let chars: Vec<char> = spec.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '|' => {
                if let Some(last) = borders.last_mut() {
                    *last = match *last {
                        TableBorder::None => TableBorder::Single,
                        TableBorder::Single | TableBorder::Double => TableBorder::Double,
                    };
                }
                i += 1;
            }
            'l' | 'p' | 'm' | 'b' => {
                aligns.push(TableColAlign::Left);
                borders.push(TableBorder::None);
                i += 1;
                if matches!(c, 'p' | 'm' | 'b') && chars.get(i) == Some(&'{') {
                    let rest: String = chars[i..].iter().collect();
                    if let Some((_, adv)) = extract_braced_group(&rest, 0) {
                        i += adv;
                    }
                }
            }
            'c' => {
                aligns.push(TableColAlign::Center);
                borders.push(TableBorder::None);
                i += 1;
            }
            'r' => {
                aligns.push(TableColAlign::Right);
                borders.push(TableBorder::None);
                i += 1;
            }
            '@' | '!' => {
                i += 1;
                let rest: String = chars[i..].iter().collect();
                if let Some((_, adv)) = extract_braced_group(&rest, 0) {
                    i += adv;
                }
            }
            '*' => {
                i += 1;
                let rest: String = chars[i..].iter().collect();
                if let Some((cnt_s, adv1)) = extract_braced_group(&rest, 0) {
                    i += adv1;
                    let rest2: String = chars[i..].iter().collect();
                    if let Some((sub_spec, adv2)) = extract_braced_group(&rest2, 0) {
                        i += adv2;
                        let n = cnt_s
                            .trim()
                            .parse::<usize>()
                            .unwrap_or(1)
                            .min(MAX_TABLE_COLS);
                        let (sub_a, sub_b) = parse_col_spec(&sub_spec)?;
                        for _ in 0..n {
                            for (idx, a) in sub_a.iter().enumerate() {
                                if aligns.len() >= MAX_TABLE_COLS {
                                    break;
                                }
                                if idx == 0
                                    && let Some(lb) = borders.last_mut()
                                    && *lb == TableBorder::None
                                {
                                    *lb = sub_b[0];
                                }
                                aligns.push(*a);
                                borders.push(sub_b[idx + 1]);
                            }
                        }
                    }
                }
            }
            _ => {
                i += 1;
            }
        }
        if aligns.len() > MAX_TABLE_COLS {
            return Err(MathParseError {
                message: "Jumlah kolom tabel melebihi batas maksimum".into(),
                position: i,
            });
        }
    }
    Ok((aligns, borders))
}

fn split_top_level_rows(body: &str) -> Vec<String> {
    let mut rows = Vec::new();
    let mut cur = String::new();
    let bytes = body.as_bytes();
    let mut i = 0;
    let mut brace_depth = 0usize;
    let mut env_depth = 0usize;

    while i < bytes.len() {
        let ch = body[i..].chars().next().unwrap();
        let ch_len = ch.len_utf8();
        if ch == '\\' {
            if body[i..].starts_with(r"\\") && brace_depth == 0 && env_depth == 0 {
                rows.push(std::mem::take(&mut cur));
                i += 2;
                // Lewati jarak baris opsional seperti \\[4pt]
                while i < bytes.len() && body[i..].starts_with(' ') {
                    i += 1;
                }
                if i < bytes.len()
                    && body.as_bytes()[i] == b'['
                    && let Some((_, adv)) = extract_bracket_group(body, i)
                {
                    i += adv;
                }
                continue;
            }
            if body[i..].starts_with(r"\begin") {
                env_depth += 1;
            } else if body[i..].starts_with(r"\end") {
                env_depth = env_depth.saturating_sub(1);
            }
        } else if ch == '{' {
            brace_depth += 1;
        } else if ch == '}' {
            brace_depth = brace_depth.saturating_sub(1);
        }
        cur.push(ch);
        i += ch_len;
    }
    if !cur.trim().is_empty() {
        rows.push(cur);
    }
    rows
}

fn split_cells(row_str: &str) -> Vec<String> {
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut brace_depth = 0usize;
    let mut env_depth = 0usize;
    let mut i = 0;

    while i < row_str.len() {
        let ch = row_str[i..].chars().next().unwrap();
        let ch_len = ch.len_utf8();
        if ch == '\\' {
            if row_str[i..].starts_with(r"\&") {
                cur.push('&');
                i += 2;
                continue;
            }
            if row_str[i..].starts_with(r"\begin") {
                env_depth += 1;
            } else if row_str[i..].starts_with(r"\end") {
                env_depth = env_depth.saturating_sub(1);
            }
        } else if ch == '{' {
            brace_depth += 1;
        } else if ch == '}' {
            brace_depth = brace_depth.saturating_sub(1);
        } else if ch == '&' && brace_depth == 0 && env_depth == 0 {
            cells.push(std::mem::take(&mut cur));
            i += 1;
            continue;
        }
        cur.push(ch);
        i += ch_len;
    }
    cells.push(cur);
    cells
}

fn extract_leading_rules(mut s: &str) -> (Vec<HLineSpec>, &str) {
    let mut rules = Vec::new();
    loop {
        s = s.trim_start();
        if let Some(rest) = s.strip_prefix(r"\hline") {
            if let Some(HLineSpec::Full { double, .. }) = rules.last_mut()
                && !*double
            {
                *double = true;
            } else {
                rules.push(HLineSpec::Full {
                    thickness_mult: 1.0,
                    double: false,
                });
            }
            s = rest;
        } else if let Some(rest) = s.strip_prefix(r"\toprule") {
            rules.push(HLineSpec::Full {
                thickness_mult: 1.6,
                double: false,
            });
            s = rest;
        } else if let Some(rest) = s.strip_prefix(r"\midrule") {
            rules.push(HLineSpec::Full {
                thickness_mult: 1.0,
                double: false,
            });
            s = rest;
        } else if let Some(rest) = s.strip_prefix(r"\bottomrule") {
            rules.push(HLineSpec::Full {
                thickness_mult: 1.6,
                double: false,
            });
            s = rest;
        } else if let Some(rest) = s.strip_prefix(r"\cline") {
            if let Some((range_str, adv)) = extract_braced_group(rest, 0) {
                let parts: Vec<&str> = range_str.split('-').collect();
                if parts.len() == 2
                    && let (Ok(a), Ok(b)) = (
                        parts[0].trim().parse::<usize>(),
                        parts[1].trim().parse::<usize>(),
                    )
                    && a >= 1
                    && b >= a
                {
                    rules.push(HLineSpec::Partial {
                        start_col: a - 1,
                        end_col: b - 1,
                    });
                }
                s = &rest[adv..];
            } else {
                break;
            }
        } else {
            break;
        }
    }
    (rules, s)
}

fn strip_trailing_rules(mut s: &str) -> (&str, Vec<HLineSpec>) {
    let mut trailing = Vec::new();
    loop {
        let trimmed = s.trim_end();
        if let Some(idx) = trimmed.rfind(r"\hline")
            && trimmed[idx + 6..].trim().is_empty()
        {
            trailing.push(HLineSpec::Full {
                thickness_mult: 1.0,
                double: false,
            });
            s = &trimmed[..idx];
            continue;
        }
        if let Some(idx) = trimmed.rfind(r"\bottomrule")
            && trimmed[idx + 11..].trim().is_empty()
        {
            trailing.push(HLineSpec::Full {
                thickness_mult: 1.6,
                double: false,
            });
            s = &trimmed[..idx];
            continue;
        }
        if let Some(idx) = trimmed.rfind(r"\midrule")
            && trimmed[idx + 8..].trim().is_empty()
        {
            trailing.push(HLineSpec::Full {
                thickness_mult: 1.0,
                double: false,
            });
            s = &trimmed[..idx];
            continue;
        }
        s = trimmed;
        break;
    }
    trailing.reverse();
    (s, trailing)
}

fn parse_single_cell(raw: &str) -> TableCell {
    let mut s = raw.trim().to_string();
    let mut span = 1usize;
    let mut align = None;
    let mut right_border = TableBorder::None;
    let mut is_bold = false;

    if let Some(after_mc) = s.strip_prefix(r"\multicolumn")
        && let Some((span_str, adv1)) = extract_braced_group(after_mc, 0)
        && let Some((spec_str, adv2)) = extract_braced_group(&after_mc[adv1..], 0)
        && let Some((inner, _)) = extract_braced_group(&after_mc[adv1 + adv2..], 0)
    {
        span = span_str.trim().parse::<usize>().unwrap_or(1).max(1);
        if spec_str.contains('r') {
            align = Some(TableColAlign::Right);
        } else if spec_str.contains('c') {
            align = Some(TableColAlign::Center);
        } else if spec_str.contains('l') {
            align = Some(TableColAlign::Left);
        }
        let pipe_cnt = spec_str.chars().filter(|&c| c == '|').count();
        if pipe_cnt >= 2 {
            right_border = TableBorder::Double;
        } else if pipe_cnt == 1 && !spec_str.trim().starts_with('|') {
            right_border = TableBorder::Single;
        }
        s = inner.trim().to_string();
    }

    if let Some(after_bf) = s
        .strip_prefix(r"\textbf")
        .or_else(|| s.strip_prefix(r"\mathbf"))
        && let Some((inner, adv)) = extract_braced_group(after_bf, 0)
        && after_bf[adv..].trim().is_empty()
    {
        is_bold = true;
        s = inner.trim().to_string();
    }

    TableCell {
        span,
        align,
        right_border,
        content: s,
        is_bold,
    }
}

/// Mem-parse lingkungan tabel / matriks LaTeX (`tabular`, `array`, `pmatrix`, `cases`, dll.).
pub fn parse_table_env(
    env_name: &str,
    col_spec_opt: Option<&str>,
    body: &str,
) -> Result<TableSpec, MathParseError> {
    let kind = TableEnvKind::from_env_name(env_name).ok_or_else(|| MathParseError {
        message: format!("Lingkungan tabel tidak dikenal: '{env_name}'"),
        position: 0,
    })?;

    let clean_body = strip_latex_comments(body);
    let raw_rows = split_top_level_rows(&clean_body);
    if raw_rows.len() > MAX_TABLE_ROWS {
        return Err(MathParseError {
            message: "Jumlah baris tabel melebihi batas maksimum".into(),
            position: 0,
        });
    }

    let (mut col_aligns, mut col_borders) = if let Some(cs) = col_spec_opt {
        parse_col_spec(cs)?
    } else {
        (Vec::new(), Vec::new())
    };

    let mut top_hlines = Vec::new();
    let mut rows: Vec<TableRow> = Vec::new();

    for raw in raw_rows {
        let (leading_rules, rest_after_lead) = extract_leading_rules(&raw);
        let (cell_part, trailing_rules) = strip_trailing_rules(rest_after_lead);

        if !leading_rules.is_empty() {
            if let Some(prev) = rows.last_mut() {
                prev.bottom_hlines.extend(leading_rules);
            } else {
                top_hlines.extend(leading_rules);
            }
        }

        if !cell_part.trim().is_empty() {
            let parsed_cells: Vec<TableCell> = split_cells(cell_part)
                .into_iter()
                .map(|c| parse_single_cell(&c))
                .collect();
            rows.push(TableRow {
                cells: parsed_cells,
                bottom_hlines: trailing_rules,
            });
        } else if !trailing_rules.is_empty() {
            if let Some(prev) = rows.last_mut() {
                prev.bottom_hlines.extend(trailing_rules);
            } else {
                top_hlines.extend(trailing_rules);
            }
        }
    }

    let max_cols = rows
        .iter()
        .map(|r| r.cells.iter().map(|c| c.span).sum::<usize>())
        .max()
        .unwrap_or(1)
        .clamp(1, MAX_TABLE_COLS);

    let default_align = if kind == TableEnvKind::Cases {
        TableColAlign::Left
    } else {
        TableColAlign::Center
    };
    while col_aligns.len() < max_cols {
        col_aligns.push(default_align);
    }
    while col_borders.len() < col_aligns.len() + 1 {
        col_borders.push(TableBorder::None);
    }

    Ok(TableSpec {
        kind,
        col_aligns,
        col_borders,
        top_hlines,
        rows,
    })
}
