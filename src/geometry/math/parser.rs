use super::ast::{MathNode, MathParseError, MathToken};
use super::symbols::{is_standard_function_name, latex_command_to_char};
use super::utils::{extract_braced_group, extract_bracket_group, strip_latex_comments};
use super::{table, tikz};

/// Tokenizer untuk ekspresi LaTeX matematika serta blok `\begin{...}...\end{...}` (tabel, grafik, geometri).
pub fn tokenize_latex(input: &str) -> Vec<MathToken> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }

        match c {
            '\\' => {
                i += 1;
                if i >= chars.len() {
                    break;
                }
                let next_c = chars[i];
                if next_c.is_alphabetic() {
                    let mut cmd = String::new();
                    while i < chars.len() && chars[i].is_alphabetic() {
                        cmd.push(chars[i]);
                        i += 1;
                    }
                    if cmd == "text" || cmd == "mathrm" || cmd == "mathbf" || cmd == "textbf" {
                        tokens.push(MathToken::Command(cmd));
                        while i < chars.len() && chars[i].is_whitespace() {
                            i += 1;
                        }
                        if i < chars.len() && chars[i] == '{' {
                            tokens.push(MathToken::GroupOpen);
                            i += 1;
                            let mut text_content = String::new();
                            let mut depth = 1;
                            while i < chars.len() && depth > 0 {
                                if chars[i] == '{' {
                                    depth += 1;
                                    text_content.push('{');
                                } else if chars[i] == '}' {
                                    depth -= 1;
                                    if depth > 0 {
                                        text_content.push('}');
                                    }
                                } else {
                                    text_content.push(chars[i]);
                                }
                                i += 1;
                            }
                            tokens.push(MathToken::Command(format!("__raw_text:{}", text_content)));
                            tokens.push(MathToken::GroupClose);
                        }
                        continue;
                    }
                    tokens.push(MathToken::Command(cmd));
                } else {
                    match next_c {
                        '{' => tokens.push(MathToken::Char('{')),
                        '}' => tokens.push(MathToken::Char('}')),
                        ',' => tokens.push(MathToken::Command("thinspace".into())),
                        ';' => tokens.push(MathToken::Command("thickspace".into())),
                        ' ' => tokens.push(MathToken::Command("space".into())),
                        _ => tokens.push(MathToken::Char(next_c)),
                    }
                    i += 1;
                }
            }
            '^' => {
                tokens.push(MathToken::Superscript);
                i += 1;
            }
            '_' => {
                tokens.push(MathToken::Subscript);
                i += 1;
            }
            '{' => {
                tokens.push(MathToken::GroupOpen);
                i += 1;
            }
            '}' => {
                tokens.push(MathToken::GroupClose);
                i += 1;
            }
            '[' => {
                tokens.push(MathToken::BracketOpen);
                i += 1;
            }
            ']' => {
                tokens.push(MathToken::BracketClose);
                i += 1;
            }
            '(' => {
                tokens.push(MathToken::ParenOpen);
                i += 1;
            }
            ')' => {
                tokens.push(MathToken::ParenClose);
                i += 1;
            }
            _ => {
                tokens.push(MathToken::Char(c));
                i += 1;
            }
        }
    }

    tokens
}

fn find_matching_end_env(input: &str, env_name: &str, body_start: usize) -> Option<(usize, usize)> {
    let begin_marker = format!(r"\begin{{{env_name}}}");
    let end_marker = format!(r"\end{{{env_name}}}");
    let mut depth = 1usize;
    let mut pos = body_start;
    while pos < input.len() {
        let rem = &input[pos..];
        if rem.starts_with(&begin_marker) {
            depth += 1;
            pos += begin_marker.len();
        } else if rem.starts_with(&end_marker) {
            depth -= 1;
            if depth == 0 {
                return Some((pos, pos + end_marker.len()));
            }
            pos += end_marker.len();
        } else {
            let ch = rem.chars().next()?;
            pos += ch.len_utf8();
        }
    }
    None
}

fn is_allowed_preamble_command(cmd: &str) -> bool {
    matches!(
        cmd,
        "documentclass"
            | "usepackage"
            | "RequirePackage"
            | "pgfplotsset"
            | "usetikzlibrary"
            | "usepgfplotslibrary"
            | "tikzset"
            | "definecolor"
            | "title"
            | "author"
            | "date"
            | "pagestyle"
            | "thispagestyle"
            | "setlength"
            | "newcommand"
            | "renewcommand"
            | "geometry"
            | "graphicspath"
    )
}

fn consume_preamble_directive(s: &str, cmd_backslash_pos: usize) -> Option<usize> {
    let after_bs = s.get(cmd_backslash_pos + 1..)?;
    let cmd_len: usize = after_bs
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .map(char::len_utf8)
        .sum();
    if cmd_len == 0 {
        return None;
    }
    let cmd = &after_bs[..cmd_len];
    if !is_allowed_preamble_command(cmd) {
        return None;
    }
    let mut pos = cmd_backslash_pos + 1 + cmd_len;
    if s[pos..].starts_with('*') {
        pos += 1;
    }
    loop {
        while pos < s.len() && s[pos..].chars().next().is_some_and(char::is_whitespace) {
            pos += s[pos..].chars().next().unwrap().len_utf8();
        }
        if pos >= s.len() {
            break;
        }
        if s[pos..].starts_with('[') {
            if let Some((_, adv)) = extract_bracket_group(s, pos) {
                pos += adv;
                continue;
            }
            break;
        }
        if s[pos..].starts_with('{') {
            if let Some((_, adv)) = extract_braced_group(s, pos) {
                pos += adv;
                continue;
            }
            break;
        }
        break;
    }
    Some(pos)
}

fn validate_preamble(preamble: &str) -> Result<(), MathParseError> {
    let mut i = 0usize;
    while i < preamble.len() {
        let ch = preamble[i..].chars().next().unwrap();
        if ch.is_whitespace() {
            i += ch.len_utf8();
            continue;
        }
        if ch == '\\' {
            if let Some(next_i) = consume_preamble_directive(preamble, i) {
                i = next_i;
                continue;
            }
            let cmd: String = preamble[i + 1..]
                .chars()
                .take_while(|c| c.is_ascii_alphabetic())
                .collect();
            return Err(MathParseError {
                message: format!("Perintah LaTeX tidak didukung: '\\{cmd}'"),
                position: i,
            });
        }
        return Err(MathParseError {
            message: "Teks tidak valid pada preambul sebelum \\begin{document}".into(),
            position: i,
        });
    }
    Ok(())
}

fn unwrap_trivial_containers(input: &str) -> Result<String, MathParseError> {
    let mut s = strip_latex_comments(input).trim().to_string();

    if let Some(doc_start) = s.find(r"\begin{document}") {
        validate_preamble(s[..doc_start].trim())?;
        let mut body_start = doc_start + r"\begin{document}".len();
        while body_start < s.len()
            && s[body_start..]
                .chars()
                .next()
                .is_some_and(char::is_whitespace)
        {
            body_start += s[body_start..].chars().next().unwrap().len_utf8();
        }
        let (end_start, end_after) =
            find_matching_end_env(&s, "document", body_start).ok_or_else(|| MathParseError {
                message: r"\begin{document} tidak memiliki \end{document}".into(),
                position: doc_start,
            })?;
        let trailing = s[end_after..].trim();
        if !trailing.is_empty() {
            return Err(MathParseError {
                message: "Konten tidak valid setelah \\end{document}".into(),
                position: end_after,
            });
        }
        s = s[body_start..end_start].trim().to_string();
    }

    // Kupas direktif konfigurasi/preambul opsional yang berada sebelum konten utama (baik di luar maupun awal document)
    let mut cursor = 0usize;
    while cursor < s.len() {
        let trimmed_off = s.len() - s[cursor..].trim_start().len();
        cursor = trimmed_off;
        if s[cursor..].starts_with('\\')
            && let Some(next_c) = consume_preamble_directive(&s, cursor)
        {
            cursor = next_c;
        } else {
            break;
        }
    }
    if cursor > 0 {
        s = s[cursor..].trim().to_string();
    }

    loop {
        let mut unwrapped = false;
        for env in ["center", "table", "figure"] {
            let prefix = format!(r"\begin{{{env}}}");
            if s.starts_with(&prefix) {
                let mut body_start = prefix.len();
                if s[body_start..].trim_start().starts_with('[') {
                    let trim_l = s.len() - s[body_start..].trim_start().len();
                    if let Some((_, adv)) = extract_bracket_group(&s, trim_l) {
                        body_start = trim_l + adv;
                    }
                }
                if let Some((end_start, end_after)) = find_matching_end_env(&s, env, body_start)
                    && s[end_after..].trim().is_empty()
                {
                    s = s[body_start..end_start].trim().to_string();
                    unwrapped = true;
                    break;
                }
            }
        }
        if !unwrapped {
            break;
        }
    }
    s = s.replace(r"\centering", "").replace(r"\maketitle", "");
    Ok(s.trim().to_string())
}

fn parse_env_block(env_name: &str, rest: &str) -> Result<(MathNode, usize), MathParseError> {
    let mut cursor = 0usize;
    while cursor < rest.len() && rest[cursor..].chars().next().unwrap().is_whitespace() {
        cursor += 1;
    }

    // Parameter wajib atau opsional sesuai jenis lingkungan
    let (col_spec_opt, bracket_opts_opt) = if matches!(env_name, "tabular" | "tabular*" | "array") {
        let mut opt_col = None;
        if env_name == "tabular*"
            && rest[cursor..].starts_with('{')
            && let Some((_, adv)) = extract_braced_group(rest, cursor)
        {
            cursor += adv;
            while cursor < rest.len() && rest[cursor..].chars().next().unwrap().is_whitespace() {
                cursor += 1;
            }
        }
        if rest[cursor..].starts_with('[')
            && let Some((_, adv)) = extract_bracket_group(rest, cursor)
        {
            cursor += adv;
            while cursor < rest.len() && rest[cursor..].chars().next().unwrap().is_whitespace() {
                cursor += 1;
            }
        }
        if rest[cursor..].starts_with('{')
            && let Some((cs, adv)) = extract_braced_group(rest, cursor)
        {
            cursor += adv;
            opt_col = Some(cs);
        }
        (opt_col, None)
    } else {
        let mut b_opt = None;
        if rest[cursor..].starts_with('[')
            && let Some((o, adv)) = extract_bracket_group(rest, cursor)
        {
            cursor += adv;
            b_opt = Some(o);
        }
        (None, b_opt)
    };

    let (body_end, total_end) =
        find_matching_end_env(rest, env_name, cursor).ok_or_else(|| MathParseError {
            message: format!("\\begin{{{env_name}}} tidak memiliki \\end{{{env_name}}}"),
            position: cursor,
        })?;
    let body = &rest[cursor..body_end];

    let node = if table::TableEnvKind::from_env_name(env_name).is_some() {
        MathNode::Table(table::parse_table_env(
            env_name,
            col_spec_opt.as_deref(),
            body,
        )?)
    } else if env_name == "tikzpicture" {
        MathNode::Diagram(tikz::DiagramSpec::Tikz(tikz::parse_tikzpicture_env(
            bracket_opts_opt.as_deref(),
            body,
        )?))
    } else if env_name == "axis" {
        MathNode::Diagram(tikz::DiagramSpec::Axis(Box::new(tikz::parse_axis_env(
            bracket_opts_opt.as_deref(),
            body,
        )?)))
    } else {
        return Err(MathParseError {
            message: format!("Lingkungan LaTeX tidak didukung: '\\begin{{{env_name}}}'"),
            position: 0,
        });
    };

    Ok((node, total_end))
}

/// Parser untuk mengubah input LaTeX (rumus matematika, tabel/matriks, grafik, maupun geometri) menjadi AST `MathNode`.
pub fn parse_latex_math(input: &str) -> Result<Vec<MathNode>, MathParseError> {
    let cleaned = unwrap_trivial_containers(input)?;
    if !cleaned.contains(r"\begin{") {
        return parse_inline_math_segment(&cleaned);
    }

    let mut nodes = Vec::new();
    let mut i = 0usize;
    while i < cleaned.len() {
        if let Some(rel_idx) = cleaned[i..].find(r"\begin{") {
            let prefix = cleaned[i..i + rel_idx].trim();
            if !prefix.is_empty() {
                nodes.extend(parse_inline_math_segment(prefix)?);
            }
            let brace_start = i + rel_idx + r"\begin".len();
            let (env_name, adv) =
                extract_braced_group(&cleaned, brace_start).ok_or_else(|| MathParseError {
                    message: "Sintaks \\begin{...} tidak lengkap".into(),
                    position: brace_start,
                })?;
            let after_env_header = brace_start + adv;
            let (env_node, consumed) =
                parse_env_block(env_name.trim(), &cleaned[after_env_header..])?;
            nodes.push(env_node);
            i = after_env_header + consumed;
        } else {
            let tail = cleaned[i..].trim();
            if !tail.is_empty() {
                nodes.extend(parse_inline_math_segment(tail)?);
            }
            break;
        }
    }

    Ok(nodes)
}

fn parse_inline_math_segment(input: &str) -> Result<Vec<MathNode>, MathParseError> {
    let clean = input.trim().trim_matches('$');
    let tokens = tokenize_latex(clean);
    let mut cursor = 0;
    let mut nodes = Vec::new();

    while cursor < tokens.len() {
        let node = parse_single_item(&tokens, &mut cursor)?;
        nodes.push(node);
    }

    // Gabungkan subscript dan superscript yang menempel pada node sebelumnya
    let mut consolidated = Vec::new();
    let mut i = 0;
    while i < nodes.len() {
        let cur = nodes[i].clone();
        if i + 1 < nodes.len()
            && let MathNode::SubSup {
                base: None,
                sub,
                sup,
            } = &nodes[i + 1]
        {
            let combined = MathNode::SubSup {
                base: Some(Box::new(cur)),
                sub: sub.clone(),
                sup: sup.clone(),
            };
            consolidated.push(combined);
            i += 2;
            continue;
        }
        consolidated.push(cur);
        i += 1;
    }

    Ok(consolidated)
}

fn parse_single_item(tokens: &[MathToken], cursor: &mut usize) -> Result<MathNode, MathParseError> {
    if *cursor >= tokens.len() {
        return Err(MathParseError {
            message: "Akhir ekspresi tidak terduga".into(),
            position: *cursor,
        });
    }

    match &tokens[*cursor] {
        MathToken::Command(cmd) => {
            let cmd_name = cmd.as_str();
            *cursor += 1;
            match cmd_name {
                "frac" | "dfrac" => {
                    let num = parse_group(tokens, cursor)?;
                    let den = parse_group(tokens, cursor)?;
                    Ok(MathNode::Frac { num, den })
                }
                "sqrt" => {
                    let index =
                        if *cursor < tokens.len() && tokens[*cursor] == MathToken::BracketOpen {
                            *cursor += 1;
                            let idx_nodes = parse_until_bracket_close(tokens, cursor)?;
                            Some(idx_nodes)
                        } else {
                            None
                        };
                    let radicand = parse_group(tokens, cursor)?;
                    Ok(MathNode::Radical { index, radicand })
                }
                "sum" => Ok(MathNode::LargeOp {
                    op: '∑',
                    sub: None,
                    sup: None,
                }),
                "prod" => Ok(MathNode::LargeOp {
                    op: '∏',
                    sub: None,
                    sup: None,
                }),
                "int" => Ok(MathNode::LargeOp {
                    op: '∫',
                    sub: None,
                    sup: None,
                }),
                "iint" => Ok(MathNode::LargeOp {
                    op: '∬',
                    sub: None,
                    sup: None,
                }),
                "oint" => Ok(MathNode::LargeOp {
                    op: '∮',
                    sub: None,
                    sup: None,
                }),
                "left" => {
                    if *cursor >= tokens.len() {
                        return Err(MathParseError {
                            message: "\\left tanpa kurung penutup".into(),
                            position: *cursor,
                        });
                    }
                    let open_char = match &tokens[*cursor] {
                        MathToken::ParenOpen => '(',
                        MathToken::BracketOpen => '[',
                        MathToken::Char(c) => *c,
                        _ => '(',
                    };
                    *cursor += 1;
                    let content = parse_until_right(tokens, cursor)?;
                    let close_char = if *cursor < tokens.len() {
                        let c = match &tokens[*cursor] {
                            MathToken::ParenClose => ')',
                            MathToken::BracketClose => ']',
                            MathToken::Char(c) => *c,
                            _ => ')',
                        };
                        *cursor += 1;
                        c
                    } else {
                        ')'
                    };
                    Ok(MathNode::Delimited {
                        open: open_char,
                        close: close_char,
                        content,
                    })
                }
                "right" => Err(MathParseError {
                    message: "\\right tanpa pasangan \\left".into(),
                    position: *cursor,
                }),
                "text" | "mathrm" | "mathbf" | "textbf" => {
                    let inner = parse_group(tokens, cursor)?;
                    let mut s = String::new();
                    for n in inner {
                        match n {
                            MathNode::Text(t) => {
                                if let Some(raw) = t.strip_prefix("__raw_text:") {
                                    s.push_str(raw);
                                } else {
                                    s.push_str(&t);
                                }
                            }
                            MathNode::Symbol(c) => s.push(c),
                            _ => {}
                        }
                    }
                    Ok(MathNode::Text(s))
                }
                "quad" => Ok(MathNode::Space(1.0)),
                "qquad" => Ok(MathNode::Space(2.0)),
                "thinspace" => Ok(MathNode::Space(0.3)),
                "thickspace" => Ok(MathNode::Space(0.6)),
                "space" => Ok(MathNode::Space(0.4)),
                cmd if cmd.starts_with("__raw_text:") => Ok(MathNode::Text(cmd.to_string())),
                _ => {
                    if let Some(ch) = latex_command_to_char(cmd_name) {
                        Ok(MathNode::Symbol(ch))
                    } else if is_standard_function_name(cmd_name) {
                        Ok(MathNode::Text(cmd_name.to_string()))
                    } else {
                        Err(MathParseError {
                            message: format!("Perintah LaTeX tidak didukung: '\\{}'", cmd_name),
                            position: *cursor,
                        })
                    }
                }
            }
        }
        MathToken::Superscript => {
            *cursor += 1;
            let sup = parse_group(tokens, cursor)?;
            Ok(MathNode::SubSup {
                base: None,
                sub: None,
                sup: Some(sup),
            })
        }
        MathToken::Subscript => {
            *cursor += 1;
            let sub = parse_group(tokens, cursor)?;
            let sup = if *cursor < tokens.len() && tokens[*cursor] == MathToken::Superscript {
                *cursor += 1;
                Some(parse_group(tokens, cursor)?)
            } else {
                None
            };
            Ok(MathNode::SubSup {
                base: None,
                sub: Some(sub),
                sup,
            })
        }
        MathToken::GroupOpen => {
            *cursor += 1;
            let nodes = parse_until_group_close(tokens, cursor)?;
            Ok(MathNode::Delimited {
                open: '\0',
                close: '\0',
                content: nodes,
            })
        }
        MathToken::GroupClose => Err(MathParseError {
            message: "Tutup kurung kurawal '}' tanpa pasangan".into(),
            position: *cursor,
        }),
        MathToken::ParenOpen => {
            *cursor += 1;
            let content = parse_until_paren_close(tokens, cursor)?;
            Ok(MathNode::Delimited {
                open: '(',
                close: ')',
                content,
            })
        }
        MathToken::ParenClose => {
            *cursor += 1;
            Ok(MathNode::Symbol(')'))
        }
        MathToken::BracketOpen => {
            *cursor += 1;
            let content = parse_until_bracket_close(tokens, cursor)?;
            Ok(MathNode::Delimited {
                open: '[',
                close: ']',
                content,
            })
        }
        MathToken::BracketClose => {
            *cursor += 1;
            Ok(MathNode::Symbol(']'))
        }
        MathToken::Char(c) => {
            let ch = *c;
            *cursor += 1;
            Ok(MathNode::Symbol(ch))
        }
    }
}

fn parse_group(tokens: &[MathToken], cursor: &mut usize) -> Result<Vec<MathNode>, MathParseError> {
    if *cursor >= tokens.len() {
        return Err(MathParseError {
            message: "Diperlukan argumen atau grup '{...}'".into(),
            position: *cursor,
        });
    }

    if tokens[*cursor] == MathToken::GroupOpen {
        *cursor += 1;
        parse_until_group_close(tokens, cursor)
    } else {
        let single = parse_single_item(tokens, cursor)?;
        Ok(vec![single])
    }
}

fn parse_until_group_close(
    tokens: &[MathToken],
    cursor: &mut usize,
) -> Result<Vec<MathNode>, MathParseError> {
    let mut nodes = Vec::new();
    while *cursor < tokens.len() {
        if tokens[*cursor] == MathToken::GroupClose {
            *cursor += 1;
            return Ok(nodes);
        }
        let node = parse_single_item(tokens, cursor)?;
        nodes.push(node);
    }
    Err(MathParseError {
        message: "Kurung kurawal '{' tidak memiliki pasangan penutup '}'".into(),
        position: *cursor,
    })
}

fn parse_until_paren_close(
    tokens: &[MathToken],
    cursor: &mut usize,
) -> Result<Vec<MathNode>, MathParseError> {
    let mut nodes = Vec::new();
    while *cursor < tokens.len() {
        if tokens[*cursor] == MathToken::ParenClose {
            *cursor += 1;
            return Ok(nodes);
        }
        let node = parse_single_item(tokens, cursor)?;
        nodes.push(node);
    }
    Ok(nodes)
}

fn parse_until_bracket_close(
    tokens: &[MathToken],
    cursor: &mut usize,
) -> Result<Vec<MathNode>, MathParseError> {
    let mut nodes = Vec::new();
    while *cursor < tokens.len() {
        if tokens[*cursor] == MathToken::BracketClose {
            *cursor += 1;
            return Ok(nodes);
        }
        let node = parse_single_item(tokens, cursor)?;
        nodes.push(node);
    }
    Ok(nodes)
}

fn parse_until_right(
    tokens: &[MathToken],
    cursor: &mut usize,
) -> Result<Vec<MathNode>, MathParseError> {
    let mut nodes = Vec::new();
    while *cursor < tokens.len() {
        if let MathToken::Command(cmd) = &tokens[*cursor]
            && cmd == "right"
        {
            *cursor += 1;
            return Ok(nodes);
        }
        let node = parse_single_item(tokens, cursor)?;
        nodes.push(node);
    }
    Err(MathParseError {
        message: "\\left tidak memiliki pasangan \\right".into(),
        position: *cursor,
    })
}
