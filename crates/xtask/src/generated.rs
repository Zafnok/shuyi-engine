//! A block of generated text between two marker lines, read, replaced and
//! compared the same way everywhere (tickets 3513, 3516): CRLF read as LF,
//! the file's own line endings kept when it is written.

/// The text between `begin` and `end`, or `None` without both, `end`
/// after `begin`.
pub fn block<'a>(text: &'a str, begin: &str, end: &str) -> Option<&'a str> {
    let start = text.find(begin)? + begin.len();
    let stop = start + text[start..].find(end)?;
    Some(&text[start..stop])
}

/// `text` with the block between the markers made `body`, the text around
/// it kept byte for byte and the file's line endings kept.
pub fn replace_block(text: &str, begin: &str, end: &str, body: &str) -> Result<String, String> {
    let missing = || format!("no `{begin}` line followed by a `{end}` line");
    let start = text.find(begin).ok_or_else(missing)? + begin.len();
    let stop = start + text[start..].find(end).ok_or_else(missing)?;
    let body = if text.contains("\r\n") {
        body.replace("\r\n", "\n").replace('\n', "\r\n")
    } else {
        body.to_owned()
    };
    Ok(format!("{}{body}{}", &text[..start], &text[stop..]))
}

/// An error naming `path` and `command` when the block in `text` isn't
/// `body` (CRLF read as LF), or its markers are missing.
pub fn check_block(
    text: &str,
    markers: (&str, &str),
    body: &str,
    path: &str,
    command: &str,
) -> Option<String> {
    let (begin, end) = markers;
    match block(text, begin, end) {
        None => Some(format!(
            "{path}: no `{begin}` line followed by a `{end}` line; run `{command}`"
        )),
        Some(found) if same(found, body) => None,
        Some(_) => Some(format!(
            "{path}: the generated block is stale; run `{command}`"
        )),
    }
}

/// Whether two texts are equal with CRLF read as LF.
pub fn same(a: &str, b: &str) -> bool {
    a.replace("\r\n", "\n") == b.replace("\r\n", "\n")
}

/// The lines of `text`, counted from 1, from `begin`'s to `end`'s, for
/// each such block.
pub fn block_lines(text: &str, begin: &str, end: &str) -> Vec<std::ops::RangeInclusive<usize>> {
    let line = |at: usize| text[..at].matches('\n').count() + 1;
    let mut ranges = Vec::new();
    let mut from = 0;
    while let Some(start) = text[from..].find(begin).map(|at| from + at) {
        let Some(stop) = text[start..].find(end).map(|at| start + at) else {
            break;
        };
        ranges.push(line(start)..=line(stop));
        from = stop + end.len();
    }
    ranges
}

#[cfg(test)]
mod tests {
    use super::*;

    const B: &str = "<!-- b -->";
    const E: &str = "<!-- /b -->";

    #[test]
    fn a_block_is_found_and_replaced_keeping_the_line_endings() {
        let lf = format!("a\n{B}\nold\n{E}\nz\n");
        assert_eq!(block(&lf, B, E), Some("\nold\n"));
        let new = replace_block(&lf, B, E, "\nnew\n").unwrap();
        assert_eq!(new, format!("a\n{B}\nnew\n{E}\nz\n"));
        let crlf = lf.replace('\n', "\r\n");
        let new = replace_block(&crlf, B, E, "\nnew\n").unwrap();
        assert_eq!(new, format!("a\r\n{B}\r\nnew\r\n{E}\r\nz\r\n"));
    }

    #[test]
    fn a_missing_or_reversed_marker_is_no_block() {
        assert_eq!(block("a\nb\n", B, E), None);
        assert_eq!(block(&format!("{E}\n{B}\n"), B, E), None);
        assert!(replace_block(&format!("{E}\n{B}\n"), B, E, "x").is_err());
    }

    #[test]
    fn check_passes_an_equal_block_and_names_the_command_otherwise() {
        let text = format!("{B}\r\nx\r\n{E}\r\n");
        assert_eq!(check_block(&text, (B, E), "\nx\n", "f.md", "run"), None);
        let stale = check_block(&text, (B, E), "\ny\n", "f.md", "run").unwrap();
        assert!(stale.contains("f.md") && stale.contains("`run`"), "{stale}");
        assert!(check_block("none", (B, E), "", "f.md", "run").is_some());
    }

    #[test]
    fn block_lines_lists_each_block() {
        let text = format!("a\n{B}\nx\n{E}\nb\n{B}\n{E}\n");
        assert_eq!(block_lines(&text, B, E), vec![2..=4, 6..=7]);
    }
}
