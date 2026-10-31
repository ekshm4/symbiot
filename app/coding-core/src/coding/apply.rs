//! Applying a change set — `diff-and-checkpoints` behaviours 1 and 3.
//!
//! "Edits are only ever proposed as ChangeSets; applying follows
//! diff-and-checkpoints rules." Two of those rules are enforced here and are
//! the reason this is a separate file from the tools that propose:
//!
//!   * a checkpoint is taken FIRST, of every file the change set names, and
//!     the change set records its id. Nothing is written before that
//!     succeeds, so there is never a moment where a change has happened and
//!     the way back has not been saved;
//!   * a hunk whose context does not match is a REFUSAL, never a guess. The
//!     file moved under the agent — the person edited it, or another change
//!     set landed first — and a patch applied to the wrong lines is a
//!     corruption nobody looks for until much later.
//!
//! Applying is all-or-nothing. A half-applied change set is the state nobody
//! has a mental model of: the diff on screen no longer describes the files,
//! and undo is the only way out of a place the person did not agree to be.

use std::path::Path;

use super::checkpoint;
use super::types::{ChangeSet, ChangeState, CheckpointReason, EditKind, FileEdit};
use crate::workspace::Workspace;

/// Apply every edit, or none of them.
pub fn apply(
    store: &Path,
    ws: &Workspace,
    workspace_id: &str,
    cs: &mut ChangeSet,
    checkpoint_id: &str,
    now: &str,
) -> Result<Vec<String>, String> {
    if cs.state != ChangeState::Proposed {
        return Err(format!("this change set is already {:?}", cs.state).to_lowercase());
    }
    if cs.edits.is_empty() {
        return Err("there is nothing to apply".into());
    }

    // Every path is re-checked at APPLY time, not only at propose time. The
    // rules can have changed, and so can the files.
    for e in &cs.edits {
        ws.may_write(Path::new(&e.path)).map_err(|r| r.plain(Path::new(&e.path)))?;
        if let Some(n) = &e.new_path {
            ws.may_write(Path::new(n)).map_err(|r| r.plain(Path::new(n)))?;
        }
    }

    // Compute every new file's contents BEFORE writing any of them, so a
    // hunk that does not match stops the whole change set with the workspace
    // untouched.
    let mut planned: Vec<(String, Option<String>)> = Vec::new();
    for e in &cs.edits {
        planned.push((e.path.clone(), next_contents(ws, e)?));
        if e.kind == EditKind::Rename {
            let to = e.new_path.clone().ok_or("a rename needs its new name")?;
            let from = ws.root.join(&e.path);
            let text = std::fs::read_to_string(&from)
                .map_err(|err| format!("{}: {err}", e.path))?;
            // The source entry above has `None` contents, which removes it;
            // this writes the destination. Both halves of the rename are in
            // the same all-or-nothing list.
            planned.push((to, Some(text)));
        }
    }

    // The checkpoint, before a byte is written.
    let cp = checkpoint::take(
        store, ws, workspace_id, CheckpointReason::BeforeApply, &cs.paths(),
        checkpoint_id, now,
    )?;

    let mut written = Vec::new();
    for (path, contents) in planned {
        let full = ws.root.join(&path);
        match contents {
            Some(text) => {
                if let Some(parent) = full.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("{}: {e}", parent.display()))?;
                }
                write_atomic(&full, text.as_bytes())?;
            }
            None => {
                if full.exists() {
                    std::fs::remove_file(&full).map_err(|e| format!("{path}: {e}"))?;
                }
            }
        }
        written.push(path);
    }

    cs.state = ChangeState::Applied;
    cs.checkpoint_id = cp.id;
    written.sort();
    written.dedup();
    Ok(written)
}

/// What a file should contain after this edit — `None` means remove it.
fn next_contents(ws: &Workspace, e: &FileEdit) -> Result<Option<String>, String> {
    let full = ws.root.join(&e.path);
    match e.kind {
        EditKind::Create => {
            if full.exists() {
                return Err(format!(
                    "{} already exists; propose a change to it rather than creating it",
                    e.path
                ));
            }
            Ok(Some(e.content.clone().ok_or("a create needs its contents")?))
        }
        EditKind::Delete => Ok(None),
        EditKind::Rename => Ok(None),
        EditKind::Modify => {
            let before = std::fs::read_to_string(&full)
                .map_err(|err| format!("{}: {err}", e.path))?;
            let diff = e.diff.as_deref().ok_or("a change needs its diff")?;
            Ok(Some(super::patch::apply_unified(&before, diff).map_err(|err| {
                format!("{}: {err}", e.path)
            })?))
        }
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let tmp = path.with_extension("tmp-symbiot");
    {
        let mut f = std::fs::File::create(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
        f.write_all(bytes)
            .and_then(|_| f.sync_all())
            .map_err(|e| format!("{}: {e}", tmp.display()))?;
    }
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Undo — `diff-and-checkpoints` behaviour 4.
///
/// The caller confirms it first ("Restoring a checkpoint is itself a
/// confirmed action") and shows `warn_changed_since` before asking.
pub fn undo(
    store: &Path,
    ws: &Workspace,
    workspace_id: &str,
    cs: &mut ChangeSet,
) -> Result<Vec<String>, String> {
    if cs.state != ChangeState::Applied {
        return Err("only an applied change set can be undone".into());
    }
    let cp = checkpoint::load(store, workspace_id, &cs.checkpoint_id)?;
    let restored = checkpoint::restore(store, ws, workspace_id, &cp)?;
    cs.state = ChangeState::Reverted;
    Ok(restored)
}

/// The sentence shown before an undo, when the person has edited the files
/// since. Empty when there is nothing to warn about.
pub fn warn_changed_since(
    store: &Path,
    ws: &Workspace,
    workspace_id: &str,
    cs: &ChangeSet,
) -> Result<String, String> {
    let cp = checkpoint::load(store, workspace_id, &cs.checkpoint_id)?;
    let changed = checkpoint::changed_since(ws, &cp);
    // Every file a change set touched differs from the checkpoint by
    // definition — that is what applying did. What matters is anything the
    // person changed ON TOP, which is a file that differs and is not ours.
    let ours: Vec<String> = cs.paths();
    let theirs: Vec<String> = changed.into_iter().filter(|p| !ours.contains(p)).collect();
    if theirs.is_empty() {
        return Ok(String::new());
    }
    Ok(format!(
        "You have changed {} since this was applied, and undoing will put {} back as well: {}",
        if theirs.len() == 1 { "a file" } else { "files" },
        if theirs.len() == 1 { "it" } else { "them" },
        theirs.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::types::ChangeSet;
    use std::path::PathBuf;

    struct Fixture {
        ws: Workspace,
        id: String,
        root: PathBuf,
        store: PathBuf,
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
            let _ = std::fs::remove_dir_all(&self.store);
        }
    }

    fn fixture(name: &str) -> Fixture {
        let root = std::env::temp_dir().join(format!("symbiot-ap-{name}-{}", std::process::id()));
        let store = std::env::temp_dir().join(format!("symbiot-ap-s-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&store);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::create_dir_all(&store).unwrap();
        std::fs::write(root.join("src/main.rs"), "one\ntwo\nthree\n").unwrap();
        Fixture { ws: Workspace::new(&root), id: format!("ws-{name}"), root, store }
    }

    fn modify(path: &str, diff: &str) -> FileEdit {
        FileEdit {
            path: path.into(), kind: EditKind::Modify, new_path: None,
            diff: Some(diff.into()), content: None, explanation: "because".into(),
        }
    }

    const CHANGE_TWO: &str = "@@ -1,3 +1,3 @@\n one\n-two\n+TWO\n three\n";

    #[test]
    fn applying_takes_the_checkpoint_first_and_records_it() {
        let f = fixture("apply");
        let mut cs = ChangeSet::proposed("cs1", "t1", vec![modify("src/main.rs", CHANGE_TWO)]);
        let written = apply(&f.store, &f.ws, &f.id, &mut cs, "cp1", "now").unwrap();

        assert_eq!(written, vec!["src/main.rs".to_string()]);
        assert_eq!(std::fs::read_to_string(f.root.join("src/main.rs")).unwrap(), "one\nTWO\nthree\n");
        assert_eq!(cs.state, ChangeState::Applied);
        assert_eq!(cs.checkpoint_id, "cp1", "the change set records the way back");
        assert!(checkpoint::load(&f.store, &f.id, "cp1").is_ok());
    }

    #[test]
    fn a_hunk_that_does_not_match_refuses_and_changes_nothing() {
        // The file moved under the agent. A patch applied to the wrong lines
        // is a corruption nobody looks for until much later.
        let f = fixture("stale");
        std::fs::write(f.root.join("src/main.rs"), "completely\ndifferent\n").unwrap();
        let mut cs = ChangeSet::proposed("cs1", "t1", vec![modify("src/main.rs", CHANGE_TWO)]);

        let e = apply(&f.store, &f.ws, &f.id, &mut cs, "cp1", "now").unwrap_err();
        assert!(e.contains("does not match"), "{e}");
        assert_eq!(std::fs::read_to_string(f.root.join("src/main.rs")).unwrap(),
                   "completely\ndifferent\n");
        assert_eq!(cs.state, ChangeState::Proposed, "still proposed, not half-done");
    }

    #[test]
    fn one_bad_edit_stops_the_whole_change_set() {
        // A half-applied change set is the state nobody has a mental model
        // of: the diff on screen no longer describes the files.
        let f = fixture("allornothing");
        std::fs::write(f.root.join("src/other.rs"), "x\n").unwrap();
        let good = FileEdit {
            path: "src/new.rs".into(), kind: EditKind::Create, new_path: None,
            diff: None, content: Some("created\n".into()), explanation: "new".into(),
        };
        let bad = modify("src/other.rs", "@@ -1,1 +1,1 @@\n-nothing like it\n+x\n");
        let mut cs = ChangeSet::proposed("cs1", "t1", vec![good, bad]);

        assert!(apply(&f.store, &f.ws, &f.id, &mut cs, "cp1", "now").is_err());
        assert!(!f.root.join("src/new.rs").exists(), "the good edit must not land either");
    }

    #[test]
    fn undo_puts_it_back() {
        let f = fixture("undo");
        let mut cs = ChangeSet::proposed("cs1", "t1", vec![modify("src/main.rs", CHANGE_TWO)]);
        apply(&f.store, &f.ws, &f.id, &mut cs, "cp1", "now").unwrap();

        undo(&f.store, &f.ws, &f.id, &mut cs).unwrap();
        assert_eq!(std::fs::read_to_string(f.root.join("src/main.rs")).unwrap(), "one\ntwo\nthree\n");
        assert_eq!(cs.state, ChangeState::Reverted);
        assert!(undo(&f.store, &f.ws, &f.id, &mut cs).is_err(), "only once");
    }

    #[test]
    fn a_created_file_is_removed_by_undo() {
        let f = fixture("undocreate");
        let e = FileEdit {
            path: "src/new.rs".into(), kind: EditKind::Create, new_path: None,
            diff: None, content: Some("created\n".into()), explanation: "new".into(),
        };
        let mut cs = ChangeSet::proposed("cs1", "t1", vec![e]);
        apply(&f.store, &f.ws, &f.id, &mut cs, "cp1", "now").unwrap();
        assert!(f.root.join("src/new.rs").exists());

        undo(&f.store, &f.ws, &f.id, &mut cs).unwrap();
        assert!(!f.root.join("src/new.rs").exists());
    }

    #[test]
    fn creating_over_an_existing_file_is_refused() {
        // "create" that silently overwrote would be a delete nobody reviewed.
        let f = fixture("overwrite");
        let e = FileEdit {
            path: "src/main.rs".into(), kind: EditKind::Create, new_path: None,
            diff: None, content: Some("replaced\n".into()), explanation: "new".into(),
        };
        let mut cs = ChangeSet::proposed("cs1", "t1", vec![e]);
        let err = apply(&f.store, &f.ws, &f.id, &mut cs, "cp1", "now").unwrap_err();
        assert!(err.contains("already exists"), "{err}");
    }

    #[test]
    fn the_undo_warning_names_only_what_the_person_changed() {
        // Every file the change set touched differs from the checkpoint by
        // definition. Warning about those would cry wolf on every undo.
        let f = fixture("warn");
        std::fs::write(f.root.join("src/other.rs"), "theirs\n").unwrap();
        let mut cs = ChangeSet::proposed("cs1", "t1", vec![modify("src/main.rs", CHANGE_TWO)]);
        apply(&f.store, &f.ws, &f.id, &mut cs, "cp1", "now").unwrap();
        assert_eq!(warn_changed_since(&f.store, &f.ws, &f.id, &cs).unwrap(), "",
                   "our own change is not a warning");
    }

    #[test]
    fn an_applied_change_set_cannot_be_applied_twice() {
        let f = fixture("twice");
        let mut cs = ChangeSet::proposed("cs1", "t1", vec![modify("src/main.rs", CHANGE_TWO)]);
        apply(&f.store, &f.ws, &f.id, &mut cs, "cp1", "now").unwrap();
        assert!(apply(&f.store, &f.ws, &f.id, &mut cs, "cp2", "now").is_err());
    }
}
