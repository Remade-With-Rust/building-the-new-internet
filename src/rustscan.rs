//! A small Rust lexer: enough to find `unsafe` blocks and attributes in real
//! code while ignoring comments, strings and char literals, and to check the
//! comment above each one. Not a parser; it does not need to be.

/// A token-level occurrence in a source file (1-based line).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub line: usize,
    pub what: String,
}

/// Replace comments, string and char literals with spaces, keeping newlines,
/// so byte offsets and line numbers still match the original.
pub fn strip_comments_and_strings(src: &str) -> String {
    let b = src.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    let blank = |c: u8| if c == b'\n' { b'\n' } else { b' ' };
    while i < b.len() {
        let c = b[i];
        // line comment
        if c == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' {
                out.push(b' ');
                i += 1;
            }
            continue;
        }
        // block comment (nested)
        if c == b'/' && b.get(i + 1) == Some(&b'*') {
            let mut depth = 0;
            while i < b.len() {
                if b[i] == b'/' && b.get(i + 1) == Some(&b'*') {
                    depth += 1;
                    out.extend_from_slice(b"  ");
                    i += 2;
                } else if b[i] == b'*' && b.get(i + 1) == Some(&b'/') {
                    depth -= 1;
                    out.extend_from_slice(b"  ");
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    out.push(blank(b[i]));
                    i += 1;
                }
            }
            continue;
        }
        // raw strings r"..." r#"..."# (and br/cr variants)
        if (c == b'r' || ((c == b'b' || c == b'c') && b.get(i + 1) == Some(&b'r')))
            && !prev_is_ident(b, i)
        {
            let start = i;
            let mut j = if c == b'r' { i + 1 } else { i + 2 };
            let mut hashes = 0;
            while b.get(j) == Some(&b'#') {
                hashes += 1;
                j += 1;
            }
            if b.get(j) == Some(&b'"') {
                j += 1;
                loop {
                    if j >= b.len() {
                        break;
                    }
                    if b[j] == b'"' && (0..hashes).all(|k| b.get(j + 1 + k) == Some(&b'#')) {
                        j += 1 + hashes;
                        break;
                    }
                    j += 1;
                }
                for &ch in &b[start..j.min(b.len())] {
                    out.push(blank(ch));
                }
                i = j;
                continue;
            }
        }
        // normal strings (and b"..", c"..")
        if c == b'"' {
            out.push(b' ');
            i += 1;
            while i < b.len() {
                if b[i] == b'\\' {
                    out.push(b' ');
                    if let Some(&n) = b.get(i + 1) {
                        out.push(blank(n));
                    }
                    i += 2;
                    continue;
                }
                if b[i] == b'"' {
                    out.push(b' ');
                    i += 1;
                    break;
                }
                out.push(blank(b[i]));
                i += 1;
            }
            continue;
        }
        // char literal vs lifetime: 'a' / '\n' / '\u{..}' are chars; 'a is a lifetime
        if c == b'\'' {
            if b.get(i + 1) == Some(&b'\\') {
                let mut j = i + 2;
                while j < b.len() && b[j] != b'\'' && b[j] != b'\n' {
                    j += 1;
                }
                if b.get(j) == Some(&b'\'') {
                    for &ch in &b[i..=j] {
                        out.push(blank(ch));
                    }
                    i = j + 1;
                    continue;
                }
            } else if let Some(len) = utf8_char_len(b, i + 1)
                && b.get(i + 1 + len) == Some(&b'\'')
            {
                out.resize(out.len() + len + 2, b' ');
                i += len + 2;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_default()
}

fn utf8_char_len(b: &[u8], i: usize) -> Option<usize> {
    let c = *b.get(i)?;
    let len = match c {
        0x00..=0x7f => 1,
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf7 => 4,
        _ => return None,
    };
    (i + len <= b.len()).then_some(len)
}

fn prev_is_ident(b: &[u8], i: usize) -> bool {
    i > 0 && (b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_')
}

fn is_word_at(code: &[u8], i: usize, word: &[u8]) -> bool {
    code[i..].starts_with(word)
        && !prev_is_ident(code, i)
        && code
            .get(i + word.len())
            .is_none_or(|c| !(c.is_ascii_alphanumeric() || *c == b'_'))
}

/// Every `unsafe` keyword that opens a block or an `unsafe impl` (not `unsafe fn`
/// declarations or `unsafe extern` items, which document safety in a `# Safety`
/// doc section instead), with the line it is on.
pub fn unsafe_sites(src: &str) -> Vec<Hit> {
    let code = strip_comments_and_strings(src);
    let b = code.as_bytes();
    let mut hits = Vec::new();
    let mut line = 1;
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\n' {
            line += 1;
        } else if is_word_at(b, i, b"unsafe") {
            let mut j = i + 6;
            while j < b.len() && b[j].is_ascii_whitespace() {
                j += 1;
            }
            let what = if b.get(j) == Some(&b'{') {
                Some("unsafe block")
            } else if is_word_at(b, j, b"impl") {
                Some("unsafe impl")
            } else {
                None
            };
            if let Some(w) = what {
                hits.push(Hit {
                    line,
                    what: w.to_string(),
                });
            }
            i += 6;
            continue;
        }
        i += 1;
    }
    hits
}

/// Does a `SAFETY:` comment sit on the same line or in the comment run just
/// above `line` (1-based)? Attributes and blank lines between are allowed;
/// a statement line that merely opens the expression (`let x =`) is too.
pub fn has_safety_comment(src: &str, line: usize) -> bool {
    let lines: Vec<&str> = src.lines().collect();
    if line == 0 || line > lines.len() {
        return false;
    }
    if lines[line - 1].contains("SAFETY:") {
        return true;
    }
    let mut k = line - 1;
    let mut code_lines_skipped = 0;
    while k > 0 {
        k -= 1;
        let l = lines[k].trim();
        if l.contains("SAFETY:") {
            return true;
        }
        if l.is_empty()
            || l.starts_with("#[")
            || l.starts_with("//")
            || l.starts_with("/*")
            || l.starts_with('*')
        {
            continue;
        }
        // allow one continuation line of code above (e.g. `let v =` split
        // before the block); a finished statement ends the search
        let continues = l.ends_with('=') || l.ends_with('(') || l.ends_with(',');
        code_lines_skipped += 1;
        if !continues || code_lines_skipped > 1 {
            return false;
        }
    }
    false
}

/// Lines holding a real (non-comment, non-string) `#[global_allocator]`.
pub fn global_allocator_lines(src: &str) -> Vec<usize> {
    let code = strip_comments_and_strings(src);
    code.lines()
        .enumerate()
        .filter(|(_, l)| l.replace(' ', "").contains("#[global_allocator]"))
        .map(|(i, _)| i + 1)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_and_comments_hide_unsafe() {
        let src = r##"
// unsafe { in a comment }
let s = "unsafe { in a string }";
let r = r#"unsafe { raw }"#;
/* unsafe { block comment } */
let c = '{';
fn f<'a>(x: &'a u8) {}
"##;
        assert!(unsafe_sites(src).is_empty());
    }

    #[test]
    fn finds_blocks_and_impls_not_fns() {
        let src = "unsafe fn f() {}\nfn g() { unsafe { f() } }\nunsafe impl Send for X {}\n";
        let hits = unsafe_sites(src);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].line, 2);
        assert_eq!(hits[1].what, "unsafe impl");
    }

    #[test]
    fn safety_comment_above_or_same_line() {
        let src = "fn g() {\n    // SAFETY: f has no preconditions\n    unsafe { f() }\n    unsafe { f() } // SAFETY: same\n    let x = 1;\n    unsafe { f() }\n}\n";
        assert!(has_safety_comment(src, 3));
        assert!(has_safety_comment(src, 4));
        assert!(!has_safety_comment(src, 6));
    }

    #[test]
    fn global_allocator_ignores_comments() {
        let src = "// #[global_allocator]\n#[global_allocator]\nstatic A: X = X;\n";
        assert_eq!(global_allocator_lines(src), vec![2]);
    }
}
