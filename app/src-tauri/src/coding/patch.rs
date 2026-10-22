//! Applying a unified diff — the half of `propose_edit` that touches a file.
//!
//! Written rather than taken from a crate because the behaviour that matters
//! is the REFUSAL, and refusal is where patch libraries differ most: most of
//! them search nearby lines for a place the hunk fits, which is right for a
//! human applying someone's patch and wrong for an agent applying its own.
//! If the file is not what the model read, the model's reasoning was about a
//! different file, and the fix is to look again rather than to find somewhere
//! the lines happen to slot in.
//!
//! So: context must match exactly, at the line the hunk names, or nothing
//! happens. No fuzz, no offset search.

/// Apply `diff` to `before`, or say why not.
pub fn apply_unified(before: &str, diff: &str) -> Result<String, String> {
    let hunks = parse(diff)?;
    if hunks.is_empty() {
        return Err("the diff has no hunks".into());
    }
    let src: Vec<&str> = before.split_inclusive('\n').collect();
    let mut out: Vec<String> = Vec::new();
    // Lines of `src` already consumed.
    let mut at = 0usize;

    for h in &hunks {
        let start = h.old_start.saturating_sub(1);
        if start < at {
            return Err("the diff's hunks overlap or are out of order".into());
        }
        if start > src.len() {
            return Err(format!(
                "the diff expects at least {} lines and the file has {}",
                h.old_start,
                src.len()
            ));
        }
        // Everything before the hunk is carried over untouched.
        for line in &src[at..start] {
            out.push((*line).to_string());
        }
        at = start;

        for line in &h.lines {
            match line.kind {
                LineKind::Context | LineKind::Remove => {
                    let actual = src.get(at).map(|s| strip_newline(s)).unwrap_or("");
                    if at >= src.len() || actual != line.text {
                        return Err(format!(
                            "the file does not match the diff at line {}: expected {:?}, found {:?}. \
                             It has changed since the agent read it — ask it to look again.",
                            at + 1,
                            line.text,
                            actual
                        ));
                    }
                    if line.kind == LineKind::Context {
                        out.push((*src.get(at).unwrap()).to_string());
                    }
                    at += 1;
                }
                LineKind::Add => out.push(format!("{}\n", line.text)),
            }
        }
    }

    for line in &src[at..] {
        out.push((*line).to_string());
    }

    let mut text = out.concat();
    // A file that did not end with a newline keeps not ending with one.
    if !before.ends_with('\n') && text.ends_with('\n') {
        text.pop();
    }
    Ok(text)
}

fn strip_newline(s: &str) -> &str {
    s.strip_suffix('\n').map(|t| t.strip_suffix('\r').unwrap_or(t)).unwrap_or(s)
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum LineKind {
    Context,
    Add,
    Remove,
}

#[derive(Debug)]
struct Line {
    kind: LineKind,
    text: String,
}

#[derive(Debug)]
struct Hunk {
    old_start: usize,
    lines: Vec<Line>,
}

/// Parse `@@ -a,b +c,d @@` hunks. `---`/`+++` headers are skipped; anything
/// else before the first hunk is ignored, so a diff with a preamble works.
fn parse(diff: &str) -> Result<Vec<Hunk>, String> {
    let mut hunks: Vec<Hunk> = Vec::new();
    for raw in diff.lines() {
        if raw.starts_with("@@") {
            hunks.push(Hunk { old_start: parse_header(raw)?, lines: Vec::new() });
            continue;
        }
        let Some(h) = hunks.last_mut() else { continue };
        if raw.starts_with("--- ") || raw.starts_with("+++ ") {
            continue;
        }
        // "\ No newline at end of file" is a note, not a line.
        if raw.starts_with('\\') {
            continue;
        }
        let (kind, text) = match raw.chars().next() {
            Some('+') => (LineKind::Add, &raw[1..]),
            Some('-') => (LineKind::Remove, &raw[1..]),
            Some(' ') => (LineKind::Context, &raw[1..]),
            // An empty line in a diff is a context line whose content is
            // empty: diff tools routinely drop the trailing space.
            None => (LineKind::Context, ""),
            Some(_) => return Err(format!("the diff has a line that is not a change: {raw:?}")),
        };
        h.lines.push(Line { kind, text: text.to_string() });
    }
    Ok(hunks)
}

fn parse_header(line: &str) -> Result<usize, String> {
    let old = line
        .split_whitespace()
        .find(|t| t.starts_with('-'))
        .ok_or_else(|| format!("the hunk header has no old range: {line:?}"))?;
    let num = old.trim_start_matches('-').split(',').next().unwrap_or("");
    num.parse::<usize>()
        .map_err(|_| format!("the hunk header has no line number: {line:?}"))
        .map(|n| n.max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "one\ntwo\nthree\nfour\n";

    #[test]
    fn it_changes_the_line_the_hunk_names() {
        let out = apply_unified(FILE, "@@ -1,3 +1,3 @@\n one\n-two\n+TWO\n three\n").unwrap();
        assert_eq!(out, "one\nTWO\nthree\nfour\n");
    }

    #[test]
    fn it_adds_and_removes() {
        let added = apply_unified(FILE, "@@ -2,1 +2,2 @@\n two\n+two and a half\n").unwrap();
        assert_eq!(added, "one\ntwo\ntwo and a half\nthree\nfour\n");

        let removed = apply_unified(FILE, "@@ -2,2 +2,1 @@\n two\n-three\n").unwrap();
        assert_eq!(removed, "one\ntwo\nfour\n");
    }

    #[test]
    fn two_hunks_both_land() {
        let out = apply_unified(
            FILE,
            "@@ -1,1 +1,1 @@\n-one\n+ONE\n@@ -4,1 +4,1 @@\n-four\n+FOUR\n",
        )
        .unwrap();
        assert_eq!(out, "ONE\ntwo\nthree\nFOUR\n");
    }

    #[test]
    fn context_that_does_not_match_is_a_refusal_not_a_search() {
        // The behaviour this module exists for. A patch tool would look
        // nearby and find somewhere the lines fit; if the file is not what
        // the model read, the model was reasoning about a different file.
        let e = apply_unified(FILE, "@@ -1,3 +1,3 @@\n one\n-TWO\n+two\n three\n").unwrap_err();
        assert!(e.contains("does not match the diff at line 2"), "{e}");
        assert!(e.contains("ask it to look again"), "{e}");
    }

    #[test]
    fn a_hunk_past_the_end_of_the_file_is_refused() {
        let e = apply_unified(FILE, "@@ -99,1 +99,1 @@\n-x\n+y\n").unwrap_err();
        assert!(e.contains("expects at least 99 lines"), "{e}");
    }

    #[test]
    fn overlapping_hunks_are_refused() {
        let e = apply_unified(FILE, "@@ -2,2 +2,2 @@\n two\n three\n@@ -1,1 +1,1 @@\n one\n")
            .unwrap_err();
        assert!(e.contains("out of order"), "{e}");
    }

    #[test]
    fn a_file_with_no_trailing_newline_keeps_none() {
        let out = apply_unified("a\nb", "@@ -1,2 +1,2 @@\n-a\n+A\n b\n").unwrap();
        assert_eq!(out, "A\nb");
    }

    #[test]
    fn a_preamble_and_a_no_newline_note_are_ignored() {
        let diff = "--- a/src/main.rs\n+++ b/src/main.rs\n@@ -1,1 +1,1 @@\n-one\n+ONE\n\\ No newline at end of file\n";
        assert_eq!(apply_unified(FILE, diff).unwrap(), "ONE\ntwo\nthree\nfour\n");
    }

    #[test]
    fn an_empty_diff_is_refused_rather_than_a_no_op() {
        // Silently doing nothing would show the person an approved change
        // that did not happen.
        assert!(apply_unified(FILE, "").unwrap_err().contains("no hunks"));
        assert!(apply_unified(FILE, "just some prose\n").unwrap_err().contains("no hunks"));
    }

    #[test]
    fn a_blank_context_line_is_a_context_line() {
        // Diff tools routinely drop the trailing space on an empty context
        // line, and refusing those would reject most real diffs.
        let file = "a\n\nb\n";
        let out = apply_unified(file, "@@ -1,3 +1,3 @@\n a\n\n-b\n+B\n").unwrap();
        assert_eq!(out, "a\n\nB\n");
    }
}
