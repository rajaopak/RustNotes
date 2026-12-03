pub(super) fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Menghapus komentar baris `% ...` (kecuali `\%`) dari kode LaTeX.
pub(crate) fn strip_latex_comments(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for line in input.lines() {
        let mut escaped = false;
        let mut cut = line.len();
        for (idx, ch) in line.char_indices() {
            if ch == '\\' {
                escaped = !escaped;
                continue;
            }
            if ch == '%' && !escaped {
                cut = idx;
                break;
            }
            escaped = false;
        }
        out.push_str(&line[..cut]);
        out.push('\n');
    }
    out
}

/// Mengambil isi grup kurung kurawal `{...}` mulai pada indeks `start`, mengembalikan `(isi, panjang_konsumsi)`.
pub(crate) fn extract_braced_group(s: &str, start: usize) -> Option<(String, usize)> {
    let rest = s.get(start..)?;
    if !rest.starts_with('{') {
        return None;
    }
    let mut depth = 0usize;
    let mut inner = String::new();
    for (idx, ch) in rest.char_indices() {
        match ch {
            '{' => {
                if depth > 0 {
                    inner.push(ch);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some((inner, idx + ch.len_utf8()));
                }
                inner.push(ch);
            }
            _ => inner.push(ch),
        }
    }
    None
}

/// Mengambil isi grup kurung siku `[...]` mulai pada indeks `start`, mengembalikan `(isi, panjang_konsumsi)`.
pub(crate) fn extract_bracket_group(s: &str, start: usize) -> Option<(String, usize)> {
    let rest = s.get(start..)?;
    if !rest.starts_with('[') {
        return None;
    }
    let mut depth = 0usize;
    let mut inner = String::new();
    for (idx, ch) in rest.char_indices() {
        match ch {
            '[' => {
                if depth > 0 {
                    inner.push(ch);
                }
                depth += 1;
            }
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some((inner, idx + ch.len_utf8()));
                }
                inner.push(ch);
            }
            _ => inner.push(ch),
        }
    }
    None
}
