//! The tools the model is given — `coding-tools` behaviour 1.
//!
//! Six of the eight are here: `read_file`, `search`, `list_dir`,
//! `propose_edit`, `git_status` and `git_diff`. `run_command` and `run_tests`
//! live with the sandbox, because they are the two that execute something.
//!
//! Every one of them goes through `Workspace::may_read` or `may_write`
//! first, and that is the whole design: the refusal lives in ONE place, so a
//! tool added later cannot forget it. A tool that checked for itself would
//! be a tool that eventually checked differently.
//!
//! Each returns text for a model to read. What comes back is file contents
//! and command output — P5 data, which the caller wraps before it reaches a
//! prompt.

use std::path::Path;

use crate::workspace::{Refusal, Workspace};

use super::types::{ChangeSet, EditKind, FileEdit};

/// A file read is bounded: a model's context is finite, and a 40 MB log read
/// into it crowds out everything that mattered.
pub const MAX_FILE_BYTES: usize = 256 * 1024;
/// Search results, likewise. Fifty matches that point at the right place beat
/// five thousand that cannot be read.
pub const MAX_MATCHES: usize = 50;
pub const MAX_ENTRIES: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    pub path: String,
    pub line: usize,
    pub text: String,
}

fn refuse(r: Refusal, path: &Path) -> String {
    r.plain(path)
}

/// Read a file into the model's context.
pub fn read_file(ws: &Workspace, path: &str) -> Result<String, String> {
    let rel = ws.may_read(Path::new(path)).map_err(|r| refuse(r, Path::new(path)))?;
    let full = ws.root.join(&rel);
    let meta = std::fs::metadata(&full).map_err(|e| format!("{path}: {e}"))?;
    if meta.is_dir() {
        return Err(format!("{path} is a directory; use list_dir."));
    }
    if meta.len() as usize > MAX_FILE_BYTES {
        return Err(format!(
            "{path} is {} KB, larger than the {} KB a tool will read. \
             Search it instead, or open it yourself.",
            meta.len() / 1024,
            MAX_FILE_BYTES / 1024
        ));
    }
    let bytes = std::fs::read(&full).map_err(|e| format!("{path}: {e}"))?;
    // A binary file read as text is noise that looks like content.
    if bytes.contains(&0) {
        return Err(format!("{path} is not text."));
    }
    Ok(String::from_utf8_lossy(&bytes).to_string())
}

/// Plain substring search across the workspace.
///
/// Substring rather than regex on purpose, for now: a pattern from a model is
/// input, and a catastrophically backtracking regex over a large tree is a
/// hang that looks like thinking. The Agent's own `regex` crate has no
/// backtracking and is the way to add this properly later.
pub fn search(ws: &Workspace, needle: &str) -> Result<Vec<Match>, String> {
    if needle.trim().is_empty() {
        return Err("search for something".into());
    }
    let mut out = Vec::new();
    walk(ws, &ws.root.clone(), &mut |rel, full| {
        if out.len() >= MAX_MATCHES {
            return;
        }
        let Ok(bytes) = std::fs::read(full) else { return };
        if bytes.contains(&0) || bytes.len() > MAX_FILE_BYTES {
            return;
        }
        for (i, line) in String::from_utf8_lossy(&bytes).lines().enumerate() {
            if line.contains(needle) {
                out.push(Match {
                    path: rel.to_string(),
                    line: i + 1,
                    // A single matching line can still be a whole minified
                    // bundle.
                    text: line.chars().take(400).collect(),
                });
                if out.len() >= MAX_MATCHES {
                    return;
                }
            }
        }
    });
    Ok(out)
}

/// What is in a directory, one level deep.
pub fn list_dir(ws: &Workspace, path: &str) -> Result<Vec<String>, String> {
    let p = if path.trim().is_empty() { "." } else { path };
    let rel = ws.may_read(Path::new(p)).map_err(|r| refuse(r, Path::new(p)))?;
    let full = ws.root.join(&rel);
    let mut out = Vec::new();
    for e in std::fs::read_dir(&full).map_err(|e| format!("{p}: {e}"))? {
        let Ok(e) = e else { continue };
        let name = e.file_name().to_string_lossy().to_string();
        let child = rel.join(&name);
        // The same refusals apply to a listing: a denied path should not even
        // be visible as a name, or the model asks for it next.
        if ws.may_read(&child).is_err() {
            continue;
        }
        let dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
        out.push(if dir { format!("{name}/") } else { name });
        if out.len() >= MAX_ENTRIES {
            out.push(format!("… more than {MAX_ENTRIES} entries"));
            break;
        }
    }
    out.sort();
    Ok(out)
}

/// Turn a model's proposed edits into a change set.
///
/// Every edit is checked for writability HERE, before the person is shown
/// anything: a confirm dialog listing a change that would be refused on apply
/// asks someone to approve a thing that cannot happen.
pub fn propose_edit(
    ws: &Workspace,
    id: &str,
    task_id: &str,
    edits: Vec<FileEdit>,
) -> Result<ChangeSet, String> {
    if edits.is_empty() {
        return Err("no edits to propose".into());
    }
    for e in &edits {
        if e.explanation.trim().is_empty() {
            return Err(format!("{}: every edit needs its one sentence", e.path));
        }
        ws.may_write(Path::new(&e.path))
            .map_err(|r| refuse(r, Path::new(&e.path)))?;
        if let Some(n) = &e.new_path {
            ws.may_write(Path::new(n)).map_err(|r| refuse(r, Path::new(n)))?;
        }
        match e.kind {
            EditKind::Create if e.content.is_none() => {
                return Err(format!("{}: a create needs its contents", e.path))
            }
            EditKind::Modify if e.diff.is_none() => {
                return Err(format!("{}: a change needs its diff", e.path))
            }
            EditKind::Rename if e.new_path.is_none() => {
                return Err(format!("{}: a rename needs its new name", e.path))
            }
            _ => {}
        }
    }
    Ok(ChangeSet::proposed(id, task_id, edits))
}

/// `git status --porcelain`, read-only.
pub fn git_status(ws: &Workspace) -> Result<String, String> {
    git(ws, &["status", "--porcelain=v1", "--branch"])
}

/// `git diff`, read-only. With no paths, everything unstaged.
pub fn git_diff(ws: &Workspace, paths: &[String]) -> Result<String, String> {
    let mut args = vec!["diff", "--no-color"];
    for p in paths {
        // A path argument is still a path: `git diff ../../etc` would read
        // outside the workspace.
        ws.may_read(Path::new(p)).map_err(|r| refuse(r, Path::new(p)))?;
        args.push(p);
    }
    git(ws, &args)
}

/// Run git in the workspace and return its output.
///
/// Not sandboxed, and that is a deliberate exception with a narrow shape:
/// the argument list is built here and never contains anything a model wrote
/// except paths the workspace already allowed. It reads; it never commits.
fn git(ws: &Workspace, args: &[&str]) -> Result<String, String> {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(&ws.root)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        if err.contains("not a git repository") {
            return Err("This workspace is not a git repository.".into());
        }
        return Err(format!("git {}: {}", args[0], err.trim()));
    }
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    if text.len() > MAX_FILE_BYTES {
        text.truncate(MAX_FILE_BYTES);
        text.push_str("\n… diff truncated");
    }
    Ok(text)
}

/// Walk the workspace, skipping everything the rules refuse.
fn walk(ws: &Workspace, dir: &Path, f: &mut impl FnMut(&str, &Path)) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let full = e.path();
        let Ok(rel) = full.strip_prefix(&ws.root) else { continue };
        let rel_s = rel.to_string_lossy().to_string();
        match ws.may_read(&full) {
            Ok(_) => {}
            // A refused directory is not descended into, which is what keeps
            // `node_modules` from costing a minute.
            Err(_) => continue,
        }
        if full.is_dir() {
            walk(ws, &full, f);
        } else {
            f(&rel_s, &full);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn ws(name: &str) -> (Workspace, Fixture) {
        let root = std::env::temp_dir()
            .join(format!("symbiot-tools-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::create_dir_all(root.join("node_modules/dep")).unwrap();
        std::fs::write(root.join("src/main.rs"), "fn main() {\n    todo!()\n}\n").unwrap();
        std::fs::write(root.join("README.md"), "A project.\n").unwrap();
        std::fs::write(root.join(".env"), "API_KEY=sk-live-secret\n").unwrap();
        std::fs::write(root.join("node_modules/dep/index.js"), "todo!()\n").unwrap();
        (Workspace::new(&root), Fixture(root))
    }

    fn edit(path: &str, kind: EditKind) -> FileEdit {
        FileEdit {
            path: path.into(), kind, new_path: None, diff: None,
            content: None, explanation: "one sentence".into(),
        }
    }

    #[test]
    fn it_reads_source_and_refuses_secrets_with_a_sentence() {
        let (w, _f) = ws("read");
        assert!(read_file(&w, "src/main.rs").unwrap().contains("fn main"));

        let e = read_file(&w, ".env").unwrap_err();
        assert!(e.contains("protected"), "{e}");
        assert!(e.contains("open it yourself"), "the person can still do it: {e}");
        assert!(!e.contains("sk-live-secret"), "the refusal must not quote the file");
    }

    #[test]
    fn a_secret_cannot_be_reached_by_climbing_out_and_back() {
        let (w, _f) = ws("climb");
        for p in ["../../etc/passwd", "src/../.env", "./src/../.env"] {
            assert!(read_file(&w, p).is_err(), "{p} was readable");
        }
    }

    #[test]
    fn search_skips_what_it_may_not_read() {
        // The point of searching is to find the code. A hit inside `.env` or
        // `node_modules` is either a secret or noise.
        let (w, _f) = ws("search");
        let hits = search(&w, "todo!()").unwrap();
        assert_eq!(hits.len(), 1, "{hits:?}");
        assert_eq!(hits[0].path, "src/main.rs");
        assert_eq!(hits[0].line, 2);

        assert!(search(&w, "sk-live-secret").unwrap().is_empty(), "never from .env");
    }

    #[test]
    fn a_listing_does_not_even_name_a_denied_path() {
        // If the model can see `.env` in a listing it will ask for it next,
        // and the refusal becomes a conversation instead of a non-event.
        let (w, _f) = ws("list");
        let entries = list_dir(&w, ".").unwrap();
        assert!(entries.contains(&"src/".to_string()));
        assert!(entries.contains(&"README.md".to_string()));
        assert!(!entries.iter().any(|e| e.contains(".env")), "{entries:?}");
        assert!(!entries.iter().any(|e| e.contains("node_modules")), "{entries:?}");
    }

    #[test]
    fn an_edit_outside_the_rules_is_refused_before_anyone_is_asked() {
        // A confirm dialog listing a change that would be refused on apply
        // asks someone to approve something that cannot happen.
        let (w, _f) = ws("propose");
        let mut e = edit(".env", EditKind::Modify);
        e.diff = Some("@@".into());
        assert!(propose_edit(&w, "c", "t", vec![e]).unwrap_err().contains("protected"));

        let mut outside = edit("../escape.rs", EditKind::Create);
        outside.content = Some("x".into());
        assert!(propose_edit(&w, "c", "t", vec![outside]).unwrap_err().contains("outside"));
    }

    #[test]
    fn an_edit_without_its_sentence_is_refused() {
        // The explanation is what makes the diff reviewable. Without it the
        // dialog is a wall of green and red that people approve by scrolling.
        let (w, _f) = ws("explain");
        let mut e = edit("src/main.rs", EditKind::Modify);
        e.diff = Some("@@".into());
        e.explanation = "   ".into();
        assert!(propose_edit(&w, "c", "t", vec![e]).unwrap_err().contains("one sentence"));
    }

    #[test]
    fn an_edit_missing_its_substance_is_refused() {
        let (w, _f) = ws("substance");
        assert!(propose_edit(&w, "c", "t", vec![edit("src/new.rs", EditKind::Create)])
            .unwrap_err().contains("contents"));
        assert!(propose_edit(&w, "c", "t", vec![edit("src/main.rs", EditKind::Modify)])
            .unwrap_err().contains("diff"));
        assert!(propose_edit(&w, "c", "t", vec![edit("src/main.rs", EditKind::Rename)])
            .unwrap_err().contains("new name"));
    }

    #[test]
    fn a_good_edit_becomes_a_proposed_change_set() {
        let (w, _f) = ws("good");
        let mut e = edit("src/main.rs", EditKind::Modify);
        e.diff = Some("@@ -1 +1 @@".into());
        let cs = propose_edit(&w, "cs1", "t1", vec![e]).unwrap();
        assert_eq!(cs.state, super::super::types::ChangeState::Proposed);
        assert!(cs.checkpoint_id.is_empty(), "nothing has happened yet");
    }

    #[test]
    fn a_file_too_large_to_read_says_how_large_and_what_to_do() {
        let (w, _f) = ws("big");
        std::fs::write(w.root.join("src/huge.log"), "x".repeat(MAX_FILE_BYTES + 1)).unwrap();
        let e = read_file(&w, "src/huge.log").unwrap_err();
        assert!(e.contains("KB"), "{e}");
        assert!(e.contains("Search it instead"), "{e}");
    }

    #[test]
    fn git_says_plainly_when_there_is_no_repository() {
        let (w, _f) = ws("git");
        match git_status(&w) {
            Err(e) => assert!(e.contains("not a git repository"), "{e}"),
            // A temp dir inside a repo checkout: then it must have worked.
            Ok(out) => assert!(out.contains("##") || out.is_empty(), "{out}"),
        }
    }

    #[test]
    fn git_diff_will_not_take_a_path_outside_the_workspace() {
        let (w, _f) = ws("gitdiff");
        let e = git_diff(&w, &["../../etc/passwd".into()]).unwrap_err();
        assert!(e.contains("outside"), "{e}");
    }
}
