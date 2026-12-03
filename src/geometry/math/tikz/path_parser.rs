use super::axis_parser::parse_axis_env;
use super::style_parser::{
    parse_length_num, parse_tikz_style, split_top_level_commas, strip_outer_braces,
};
use super::types::{InlinePathNode, PathSegment, TikzCoord, TikzPicture, TikzStmt, TikzStyle};
use crate::geometry::math::ast::MathParseError;
use crate::geometry::math::expr::eval_const_expr;
use crate::geometry::math::utils::{
    extract_braced_group, extract_bracket_group, strip_latex_comments,
};

pub(super) fn split_semicolon_stmts(body: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut i = 0;
    let mut brace = 0usize;
    let mut bracket = 0usize;
    let mut paren = 0usize;
    let mut axis_depth = 0usize;

    while i < body.len() {
        if body[i..].starts_with(r"\begin{axis}") {
            let trimmed_cur = cur.trim();
            if !trimmed_cur.is_empty() && brace == 0 && paren == 0 {
                out.push(std::mem::take(&mut cur));
            }
            axis_depth += 1;
        } else if body[i..].starts_with(r"\end{axis}") {
            let len = r"\end{axis}".len();
            cur.push_str(&body[i..i + len]);
            i += len;
            axis_depth = axis_depth.saturating_sub(1);
            if axis_depth == 0 {
                out.push(std::mem::take(&mut cur));
            }
            continue;
        }
        let ch = body[i..].chars().next().unwrap();
        let ch_len = ch.len_utf8();
        match ch {
            '{' => brace += 1,
            '}' => brace = brace.saturating_sub(1),
            '[' => bracket += 1,
            ']' => bracket = bracket.saturating_sub(1),
            '(' => paren += 1,
            ')' => paren = paren.saturating_sub(1),
            ';' if brace == 0 && bracket == 0 && paren == 0 && axis_depth == 0 => {
                let t = cur.trim().to_string();
                if !t.is_empty() {
                    out.push(t);
                }
                cur.clear();
                i += 1;
                continue;
            }
            _ => {}
        }
        cur.push(ch);
        i += ch_len;
    }
    let t = cur.trim().to_string();
    if !t.is_empty() {
        out.push(t);
    }
    out
}

pub(super) fn extract_paren_group(s: &str, start: usize) -> Option<(String, usize)> {
    let rest = s.get(start..)?;
    if !rest.starts_with('(') {
        return None;
    }
    let mut depth = 0usize;
    let mut content = String::new();
    for (idx, ch) in rest.char_indices() {
        match ch {
            '(' => {
                if depth > 0 {
                    content.push(ch);
                }
                depth += 1;
            }
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some((content, idx + ch.len_utf8()));
                }
                content.push(ch);
            }
            _ => content.push(ch),
        }
    }
    None
}

fn parse_coord_str(inner: &str) -> Result<TikzCoord, MathParseError> {
    let trimmed = inner
        .trim()
        .strip_prefix("axis cs:")
        .unwrap_or(inner.trim())
        .trim();
    if let Some((a, b)) = trimmed.split_once(',') {
        let x = eval_const_expr(a.trim()).ok_or_else(|| MathParseError {
            message: format!("Koordinat X tidak valid: '{}'", a.trim()),
            position: 0,
        })?;
        let y = eval_const_expr(b.trim()).ok_or_else(|| MathParseError {
            message: format!("Koordinat Y tidak valid: '{}'", b.trim()),
            position: 0,
        })?;
        Ok(TikzCoord::Point(x, y))
    } else if let Some((deg_s, rad_s)) = trimmed.split_once(':') {
        let deg = eval_const_expr(deg_s.trim()).ok_or_else(|| MathParseError {
            message: format!("Sudut polar tidak valid: '{}'", deg_s.trim()),
            position: 0,
        })?;
        let r = parse_length_num(rad_s.trim()).ok_or_else(|| MathParseError {
            message: format!("Radius polar tidak valid: '{}'", rad_s.trim()),
            position: 0,
        })?;
        Ok(TikzCoord::Polar(deg, r))
    } else if !trimmed.is_empty() {
        Ok(TikzCoord::Named(trimmed.to_string()))
    } else {
        Err(MathParseError {
            message: "Koordinat kosong".into(),
            position: 0,
        })
    }
}

pub(super) fn skip_ws(s: &str, mut i: usize) -> usize {
    while i < s.len() {
        let ch = s[i..].chars().next().unwrap();
        if ch.is_whitespace() {
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    i
}

fn parse_node_or_coord_stmt(stmt: &str, is_coord: bool) -> Result<TikzStmt, MathParseError> {
    let mut i = if is_coord {
        r"\coordinate".len()
    } else {
        r"\node".len()
    };
    let mut style = TikzStyle::default();
    let mut name: Option<String> = None;
    let mut coord: Option<TikzCoord> = None;
    let mut label = String::new();

    while i < stmt.len() {
        i = skip_ws(stmt, i);
        if i >= stmt.len() {
            break;
        }
        let rest = &stmt[i..];
        if rest.starts_with('[') {
            if let Some((opts, adv)) = extract_bracket_group(stmt, i) {
                style = parse_tikz_style(&opts, false, false);
                i += adv;
                continue;
            }
        } else if let Some(after_at) = rest.strip_prefix("at")
            && after_at.starts_with(|c: char| c.is_whitespace() || c == '(')
        {
            i += 2;
            i = skip_ws(stmt, i);
            if let Some((c_str, adv)) = extract_paren_group(stmt, i) {
                coord = Some(parse_coord_str(&c_str)?);
                i += adv;
                continue;
            }
        } else if rest.starts_with('(') {
            if let Some((p_str, adv)) = extract_paren_group(stmt, i) {
                if p_str.contains(',') || p_str.contains(':') {
                    coord = Some(parse_coord_str(&p_str)?);
                } else {
                    name = Some(p_str.trim().to_string());
                }
                i += adv;
                continue;
            }
        } else if rest.starts_with('{')
            && let Some((lbl, adv)) = extract_braced_group(stmt, i)
        {
            label = lbl.trim().to_string();
            i += adv;
            continue;
        }
        let ch = rest.chars().next().unwrap();
        i += ch.len_utf8();
    }

    let final_coord = coord.unwrap_or(TikzCoord::Point(0.0, 0.0));
    if is_coord {
        Ok(TikzStmt::Coordinate {
            name: name.unwrap_or_else(|| "P".into()),
            coord: final_coord,
        })
    } else {
        Ok(TikzStmt::Node {
            name,
            coord: final_coord,
            style,
            label,
        })
    }
}

fn parse_draw_path_stmt(
    stmt: &str,
    default_draw: bool,
    default_fill: bool,
) -> Result<TikzStmt, MathParseError> {
    let cmd_len = if stmt.starts_with(r"\filldraw") {
        r"\filldraw".len()
    } else if stmt.starts_with(r"\draw") {
        r"\draw".len()
    } else if stmt.starts_with(r"\fill") {
        r"\fill".len()
    } else {
        r"\path".len()
    };

    let mut i = skip_ws(stmt, cmd_len);
    let mut style = if default_draw || default_fill {
        parse_tikz_style("", default_draw, default_fill)
    } else {
        TikzStyle::default()
    };

    if i < stmt.len()
        && stmt[i..].starts_with('[')
        && let Some((opts, adv)) = extract_bracket_group(stmt, i)
    {
        style = parse_tikz_style(&opts, default_draw, default_fill);
        i += adv;
    }

    let mut segments = Vec::new();
    let mut pending_line_to = false;
    let mut pending_inline_node: Option<InlinePathNode> = None;

    while i < stmt.len() {
        i = skip_ws(stmt, i);
        if i >= stmt.len() {
            break;
        }
        let rest = &stmt[i..];

        if rest.starts_with("--") {
            pending_line_to = true;
            i += 2;
            continue;
        }

        if let Some(after_kw) = rest.strip_prefix("cycle")
            && after_kw.chars().next().is_none_or(|c| !c.is_alphanumeric())
        {
            segments.push(PathSegment::Cycle);
            i += "cycle".len();
            continue;
        }

        if let Some(after_kw) = rest.strip_prefix("node")
            && after_kw
                .chars()
                .next()
                .is_none_or(|c| c.is_whitespace() || c == '[' || c == '{' || c == '(')
        {
            i += 4;
            let mut n_style = TikzStyle::default();
            let mut n_name = None;
            let mut n_label = String::new();
            loop {
                i = skip_ws(stmt, i);
                let r2 = &stmt[i..];
                if r2.starts_with('[')
                    && let Some((opts, adv)) = extract_bracket_group(stmt, i)
                {
                    n_style = parse_tikz_style(&opts, false, false);
                    i += adv;
                } else if r2.starts_with('(')
                    && let Some((nm, adv)) = extract_paren_group(stmt, i)
                {
                    n_name = Some(nm.trim().to_string());
                    i += adv;
                } else {
                    break;
                }
            }
            i = skip_ws(stmt, i);
            if i < stmt.len()
                && stmt[i..].starts_with('{')
                && let Some((lbl, adv)) = extract_braced_group(stmt, i)
            {
                n_label = lbl.trim().to_string();
                i += adv;
            }
            let inode = InlinePathNode {
                style: n_style,
                label: n_label,
                name: n_name,
            };
            if let Some(PathSegment::LineTo(_, slot)) = segments.last_mut() {
                *slot = Some(inode);
            } else {
                pending_inline_node = Some(inode);
            }
            continue;
        }

        if let Some(after_kw) = rest.strip_prefix("circle")
            && after_kw
                .chars()
                .next()
                .is_none_or(|c| c.is_whitespace() || c == '(' || c == '[')
        {
            i = skip_ws(stmt, i + "circle".len());
            if let Some((r_str, adv)) = extract_paren_group(stmt, i) {
                let r = parse_length_num(&r_str).ok_or_else(|| MathParseError {
                    message: format!("Radius lingkaran tidak valid: '{r_str}'"),
                    position: i,
                })?;
                segments.push(PathSegment::Circle(r.abs()));
                i += adv;
                continue;
            } else if let Some((opts, adv)) = extract_bracket_group(stmt, i) {
                let r = opts
                    .split('=')
                    .nth(1)
                    .and_then(parse_length_num)
                    .unwrap_or(1.0);
                segments.push(PathSegment::Circle(r.abs()));
                i += adv;
                continue;
            }
        }

        if let Some(after_kw) = rest.strip_prefix("ellipse")
            && after_kw
                .chars()
                .next()
                .is_none_or(|c| c.is_whitespace() || c == '(' || c == '[')
        {
            i = skip_ws(stmt, i + "ellipse".len());
            if let Some((r_str, adv)) = extract_paren_group(stmt, i) {
                let parts: Vec<&str> = r_str.split("and").collect();
                if parts.len() == 2
                    && let (Some(rx), Some(ry)) =
                        (parse_length_num(parts[0]), parse_length_num(parts[1]))
                {
                    segments.push(PathSegment::Ellipse(rx.abs(), ry.abs()));
                }
                i += adv;
                continue;
            } else if let Some((opts, adv)) = extract_bracket_group(stmt, i) {
                let mut rx = 1.0;
                let mut ry = 0.6;
                for p in opts.split(',') {
                    if let Some((k, v)) = p.split_once('=') {
                        if k.contains('x') {
                            rx = parse_length_num(v).unwrap_or(rx);
                        } else if k.contains('y') {
                            ry = parse_length_num(v).unwrap_or(ry);
                        }
                    }
                }
                segments.push(PathSegment::Ellipse(rx.abs(), ry.abs()));
                i += adv;
                continue;
            }
        }

        if let Some(after_kw) = rest.strip_prefix("rectangle")
            && after_kw
                .chars()
                .next()
                .is_none_or(|c| c.is_whitespace() || c == '(')
        {
            i = skip_ws(stmt, i + "rectangle".len());
            if let Some((c_str, adv)) = extract_paren_group(stmt, i) {
                let coord = parse_coord_str(&c_str)?;
                segments.push(PathSegment::Rectangle(coord));
                i += adv;
                continue;
            }
        }

        if let Some(after_kw) = rest.strip_prefix("arc")
            && after_kw
                .chars()
                .next()
                .is_none_or(|c| c.is_whitespace() || c == '(' || c == '[')
        {
            i = skip_ws(stmt, i + "arc".len());
            if let Some((arc_str, adv)) = extract_paren_group(stmt, i) {
                let parts: Vec<&str> = arc_str.split(':').collect();
                if parts.len() == 3 {
                    let start_deg = eval_const_expr(parts[0]).unwrap_or(0.0);
                    let end_deg = eval_const_expr(parts[1]).unwrap_or(90.0);
                    let (rx, ry) = if let Some((rx_s, ry_s)) = parts[2].split_once("and") {
                        (
                            parse_length_num(rx_s).unwrap_or(1.0).abs(),
                            parse_length_num(ry_s).unwrap_or(1.0).abs(),
                        )
                    } else {
                        let r = parse_length_num(parts[2]).unwrap_or(1.0).abs();
                        (r, r)
                    };
                    segments.push(PathSegment::Arc {
                        start_deg,
                        end_deg,
                        rx,
                        ry,
                    });
                }
                i += adv;
                continue;
            } else if let Some((opts, adv)) = extract_bracket_group(stmt, i) {
                let mut start_deg = 0.0;
                let mut end_deg = 90.0;
                let mut rx = 1.0;
                let mut ry = 1.0;
                for p in opts.split(',') {
                    if let Some((k, v)) = p.split_once('=') {
                        let kl = k.trim().to_ascii_lowercase();
                        if kl.contains("start") {
                            start_deg = eval_const_expr(v).unwrap_or(start_deg);
                        } else if kl.contains("end") {
                            end_deg = eval_const_expr(v).unwrap_or(end_deg);
                        } else if kl.contains("x radius") {
                            rx = parse_length_num(v).unwrap_or(rx).abs();
                        } else if kl.contains("y radius") {
                            ry = parse_length_num(v).unwrap_or(ry).abs();
                        } else if kl.contains("radius") {
                            let r = parse_length_num(v).unwrap_or(1.0).abs();
                            rx = r;
                            ry = r;
                        }
                    }
                }
                segments.push(PathSegment::Arc {
                    start_deg,
                    end_deg,
                    rx,
                    ry,
                });
                i += adv;
                continue;
            }
        }

        if let Some(after_kw) = rest.strip_prefix("grid")
            && after_kw
                .chars()
                .next()
                .is_none_or(|c| c.is_whitespace() || c == '(' || c == '[')
        {
            i = skip_ws(stmt, i + "grid".len());
            if stmt[i..].starts_with('[')
                && let Some((g_opts, adv)) = extract_bracket_group(stmt, i)
            {
                let parsed_g = parse_tikz_style(&g_opts, true, false);
                if parsed_g.step.is_some() {
                    style.step = parsed_g.step;
                }
                i = skip_ws(stmt, i + adv);
            }
            if let Some((c_str, adv)) = extract_paren_group(stmt, i) {
                let coord = parse_coord_str(&c_str)?;
                segments.push(PathSegment::Grid(coord));
                i += adv;
                continue;
            }
        }

        if let Some(after_kw) = rest.strip_prefix("plot")
            && after_kw
                .chars()
                .next()
                .is_none_or(|c| c.is_whitespace() || c == '[' || c == '(' || c == '{')
        {
            i = skip_ws(stmt, i + "plot".len());
            let mut domain = style.domain.unwrap_or((-3.0, 3.0));
            let mut samples = style.samples.unwrap_or(60);
            if stmt[i..].starts_with('[')
                && let Some((p_opts, adv)) = extract_bracket_group(stmt, i)
            {
                let ps = parse_tikz_style(&p_opts, true, false);
                if let Some(d) = ps.domain {
                    domain = d;
                }
                if let Some(sp) = ps.samples {
                    samples = sp;
                }
                i = skip_ws(stmt, i + adv);
            }
            if stmt[i..].starts_with("coordinates") {
                i = skip_ws(stmt, i + "coordinates".len());
                if let Some((coords_str, adv)) = extract_braced_group(stmt, i) {
                    let pts = parse_coordinate_pairs(&coords_str)?;
                    segments.push(PathSegment::PlotCoords(pts));
                    i += adv;
                    continue;
                }
            } else if let Some((tuple_str, adv)) = extract_paren_group(stmt, i) {
                let expr = tuple_str
                    .split_once(',')
                    .map(|(_, y)| strip_outer_braces(y.trim()).to_string())
                    .unwrap_or(tuple_str);
                segments.push(PathSegment::PlotExpr {
                    expr,
                    domain,
                    samples,
                });
                i += adv;
                continue;
            }
        }

        if rest.starts_with('(')
            && let Some((c_str, adv)) = extract_paren_group(stmt, i)
        {
            let coord = parse_coord_str(&c_str)?;
            if pending_line_to || (!segments.is_empty() && pending_inline_node.is_some()) {
                segments.push(PathSegment::LineTo(coord, pending_inline_node.take()));
                pending_line_to = false;
            } else {
                segments.push(PathSegment::MoveTo(coord));
            }
            i += adv;
            continue;
        }

        let ch = rest.chars().next().unwrap();
        i += ch.len_utf8();
    }

    Ok(TikzStmt::DrawPath { style, segments })
}

pub(super) fn parse_coordinate_pairs(raw: &str) -> Result<Vec<(f64, f64)>, MathParseError> {
    let mut pts = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        i = skip_ws(raw, i);
        if i >= raw.len() {
            break;
        }
        if raw[i..].starts_with('(')
            && let Some((inner, adv)) = extract_paren_group(raw, i)
        {
            if let Some((a, b)) = inner.split_once(',')
                && let (Some(x), Some(y)) = (eval_const_expr(a.trim()), eval_const_expr(b.trim()))
            {
                pts.push((x, y));
            }
            i += adv;
            continue;
        }
        let ch = raw[i..].chars().next().unwrap();
        i += ch.len_utf8();
    }
    Ok(pts)
}

pub(super) fn parse_coordinate_triplets(raw: &str) -> Result<Vec<(f64, f64, f64)>, MathParseError> {
    let mut pts = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        i = skip_ws(raw, i);
        if i >= raw.len() {
            break;
        }
        if raw[i..].starts_with('(')
            && let Some((inner, adv)) = extract_paren_group(raw, i)
        {
            let parts: Vec<&str> = inner.split(',').collect();
            if parts.len() >= 3
                && let (Some(x), Some(y), Some(z)) = (
                    eval_const_expr(parts[0].trim()),
                    eval_const_expr(parts[1].trim()),
                    eval_const_expr(parts[2].trim()),
                )
            {
                pts.push((x, y, z));
            }
            i += adv;
            continue;
        }
        let ch = raw[i..].chars().next().unwrap();
        i += ch.len_utf8();
    }
    Ok(pts)
}

pub(super) fn parse_view_angles(raw: &str) -> Option<(f64, f64)> {
    let normalized = raw
        .replace("}{", ",")
        .replace(['{', '}', ';'], " ")
        .trim()
        .to_string();
    let nums: Vec<f64> = normalized
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .filter_map(eval_const_expr)
        .collect();
    if nums.len() >= 2 {
        Some((nums[0], nums[1]))
    } else {
        None
    }
}

pub(super) fn parse_tikz_statements(
    stmts_raw: Vec<String>,
) -> Result<Vec<TikzStmt>, MathParseError> {
    let mut stmts = Vec::new();
    for s_raw in stmts_raw {
        let s = s_raw.trim();
        if s.is_empty() {
            continue;
        }
        if let Some(after_axis) = s.strip_prefix(r"\begin{axis}") {
            let mut rest = after_axis;
            let opts = if rest.trim_start().starts_with('[') {
                let trim_r = rest.trim_start();
                if let Some((o, adv)) = extract_bracket_group(trim_r, 0) {
                    rest = &trim_r[adv..];
                    Some(o)
                } else {
                    None
                }
            } else {
                None
            };
            let body = rest.trim_end().strip_suffix(r"\end{axis}").unwrap_or(rest);
            let ax = parse_axis_env(opts.as_deref(), body)?;
            stmts.push(TikzStmt::EmbeddedAxis(ax));
        } else if s.starts_with(r"\coordinate") {
            stmts.push(parse_node_or_coord_stmt(s, true)?);
        } else if s.starts_with(r"\node") {
            stmts.push(parse_node_or_coord_stmt(s, false)?);
        } else if s.starts_with(r"\draw") {
            stmts.push(parse_draw_path_stmt(s, true, false)?);
        } else if s.starts_with(r"\filldraw") {
            stmts.push(parse_draw_path_stmt(s, true, true)?);
        } else if s.starts_with(r"\fill") {
            stmts.push(parse_draw_path_stmt(s, false, true)?);
        } else if s.starts_with(r"\path") {
            stmts.push(parse_draw_path_stmt(s, false, false)?);
        }
    }
    Ok(stmts)
}

/// Mem-parse lingkungan `\begin{tikzpicture}[opts] ... \end{tikzpicture}`.
pub fn parse_tikzpicture_env(
    opts: Option<&str>,
    body: &str,
) -> Result<TikzPicture, MathParseError> {
    let clean = strip_latex_comments(body);
    let mut scale = 1.0_f32;
    if let Some(o_str) = opts {
        for kv in split_top_level_commas(o_str) {
            if let Some((k, v)) = kv.split_once('=')
                && k.trim().eq_ignore_ascii_case("scale")
                && let Ok(sc) = strip_outer_braces(v).trim().parse::<f32>()
            {
                scale = sc.clamp(0.25, 4.0);
            }
        }
    }
    let stmts = parse_tikz_statements(split_semicolon_stmts(&clean))?;
    Ok(TikzPicture { scale, stmts })
}
