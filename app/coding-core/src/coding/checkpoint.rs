//! Checkpoints — `workspace-schema.md` §3, `diff-and-checkpoints` behaviour 3.
//!
//! "A checkpoint of all touched files is saved before apply; the change set
//! records its id." The checkpoint is what makes approving a change
//! reversible, so it is taken BEFORE anything is written and the apply
//! refuses to start without one. An undo that only sometimes works is worse
//! than no undo: people rely on it exactly once, at the moment it matters.
//!
//! Only the touched files, not the tree. A whole-tree snapshot would make
//! every change set cost the size of the repository, and the files nobody
//! edited are still there to be read.

use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::types::{Checkpoint, CheckpointFile, CheckpointReason};
use crate::workspace::Workspace;

/// Where checkpoints live by default — `~/.local/share/symbiot/checkpoints`,
/// as the contract says.
///
/// Read once by the caller and passed in from there. Every function below
/// takes the store as an argument rather than reading the environment itself:
/// a module that reads a process-global cannot be tested in parallel without
/// the tests fighting over it, and the one that loses writes somebody else's
/// files.
pub fn default_store() -> Result<PathBuf, String> {
    let base = std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .map_err(|_| "no HOME, so there is nowhere to keep checkpoints".to_string())?;
    Ok(base.join("symbiot/checkpoints"))
}

/// This workspace's corner of the store.
pub fn workspace_dir(store: &Path, workspace_id: &str) -> PathBuf {
    store.join(sanitise(workspace_id))
}

/// A workspace id becomes a directory name, so it may not contain a path.
fn sanitise(id: &str) -> String {
    id.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect()
}

pub fn sha256_of(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Copy every named file that exists into a new checkpoint.
///
/// A path that does not exist yet is RECORDED AS ABSENT rather than skipped:
/// undoing a change set that created a file has to delete it again, and a
/// checkpoint that simply omitted it could not say so.
pub fn take(
    store: &Path,
    ws: &Workspace,
    workspace_id: &str,
    reason: CheckpointReason,
    paths: &[String],
    id: &str,
    now: &str,
) -> Result<Checkpoint, String> {
    let dir = workspace_dir(store, workspace_id).join(sanitise(id));
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;

    let mut files = Vec::new();
    for path in paths {
        let rel = ws
            .may_read(Path::new(path))
            .map_err(|r| r.plain(Path::new(path)))?;
        let full = ws.root.join(&rel);
        if !full.exists() {
            // The absent marker: an empty blob_ref means "there was nothing
            // here", and restoring it removes whatever is there now.
            files.push(CheckpointFile {
                path: rel.to_string_lossy().to_string(),
                sha256: String::new(),
                blob_ref: String::new(),
            });
            continue;
        }
        if full.is_dir() {
            continue;
        }
        let bytes = std::fs::read(&full).map_err(|e| format!("{path}: {e}"))?;
        let sha = sha256_of(&bytes);
        // Named by content, so two checkpoints of an unchanged file share
        // one blob and an unchanged file costs nothing the second time.
        let blob = format!("{sha}.blob");
        let blob_path = dir.join(&blob);
        if !blob_path.exists() {
            write_atomic(&blob_path, &bytes)?;
        }
        files.push(CheckpointFile {
            path: rel.to_string_lossy().to_string(),
            sha256: sha,
            blob_ref: blob,
        });
    }

    let cp = Checkpoint {
        id: id.to_string(),
        workspace_id: workspace_id.to_string(),
        created: now.to_string(),
        reason,
        files,
    };
    let manifest = serde_json::to_vec_pretty(&cp).map_err(|e| e.to_string())?;
    write_atomic(&dir.join("checkpoint.json"), &manifest)?;
    Ok(cp)
}

/// Load one back.
pub fn load(store: &Path, workspace_id: &str, id: &str) -> Result<Checkpoint, String> {
    let p = workspace_dir(store, workspace_id).join(sanitise(id)).join("checkpoint.json");
    let text = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_slice(&text).map_err(|e| format!("{}: {e}", p.display()))
}

/// Which of a checkpoint's files the PERSON has changed since it was taken.
///
/// `diff-and-checkpoints` behaviour 4: "files changed since by the user
/// trigger a warning listing them". Restoring would throw that work away, so
/// the warning names the files rather than counting them.
pub fn changed_since(ws: &Workspace, cp: &Checkpoint) -> Vec<String> {
    let mut out = Vec::new();
    for f in &cp.files {
        let full = ws.root.join(&f.path);
        let now = match std::fs::read(&full) {
            Ok(b) => sha256_of(&b),
            Err(_) => String::new(),
        };
        if now != f.sha256 {
            out.push(f.path.clone());
        }
    }
    out
}

/// Put the files back.
///
/// "Restoring a checkpoint is itself a confirmed action" — the confirmation
/// belongs to the caller; this is the part that moves bytes. It is written
/// atomically per file, so an interrupted restore leaves whole files rather
/// than half of one.
pub fn restore(
    store: &Path,
    ws: &Workspace,
    workspace_id: &str,
    cp: &Checkpoint,
) -> Result<Vec<String>, String> {
    let dir = workspace_dir(store, workspace_id).join(sanitise(&cp.id));
    let mut restored = Vec::new();
    for f in &cp.files {
        let full = ws.root.join(&f.path);
        if f.blob_ref.is_empty() {
            // It did not exist when the checkpoint was taken, so going back
            // means removing it.
            if full.exists() {
                std::fs::remove_file(&full).map_err(|e| format!("{}: {e}", f.path))?;
                restored.push(f.path.clone());
            }
            continue;
        }
        let bytes = std::fs::read(dir.join(&f.blob_ref))
            .map_err(|e| format!("{}: the saved copy is missing ({e})", f.path))?;
        // The blob is named by its own hash, so a corrupted store is caught
        // here rather than by the person noticing their file is wrong.
        if sha256_of(&bytes) != f.sha256 {
            return Err(format!("{}: the saved copy does not match its checksum", f.path));
        }
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        write_atomic(&full, &bytes)?;
        restored.push(f.path.clone());
    }
    Ok(restored)
}

/// Write via a temp file in the same directory, then rename.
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

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture {
        ws: Workspace,
        id: String,
        root: PathBuf,
        /// This test's own store. No environment variable is touched, so
        /// these run in parallel without fighting over one.
        store: PathBuf,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
            let _ = std::fs::remove_dir_all(&self.store);
        }
    }

    fn fixture(name: &str) -> Fixture {
        let root = std::env::temp_dir()
            .join(format!("symbiot-cp-{name}-{}", std::process::id()));
        let store = std::env::temp_dir()
            .join(format!("symbiot-cp-store-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&store);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::create_dir_all(&store).unwrap();
        std::fs::write(root.join("src/main.rs"), "original\n").unwrap();
        Fixture { ws: Workspace::new(&root), id: format!("ws-{name}"), root, store }
    }

    #[test]
    fn it_saves_only_the_files_it_was_given() {
        // A whole-tree snapshot would make every change set cost the size of
        // the repository.
        let f = fixture("touched");
        std::fs::write(f.root.join("src/other.rs"), "untouched\n").unwrap();
        let cp = take(&f.store, &f.ws, &f.id, CheckpointReason::BeforeApply,
                      &["src/main.rs".into()], "cp1", "2026-10-21T12:00:00Z").unwrap();
        assert_eq!(cp.files.len(), 1);
        assert_eq!(cp.files[0].path, "src/main.rs");
    }

    #[test]
    fn a_file_that_does_not_exist_yet_is_recorded_as_absent() {
        // Undoing a change set that CREATED a file has to delete it again,
        // and a checkpoint that skipped the path could not say so.
        let f = fixture("absent");
        let cp = take(&f.store, &f.ws, &f.id, CheckpointReason::BeforeApply,
                      &["src/new.rs".into()], "cp1", "now").unwrap();
        assert_eq!(cp.files[0].sha256, "");
        assert!(cp.files[0].blob_ref.is_empty());

        std::fs::write(f.root.join("src/new.rs"), "created by the agent\n").unwrap();
        let removed = restore(&f.store, &f.ws, &f.id, &cp).unwrap();
        assert_eq!(removed, vec!["src/new.rs".to_string()]);
        assert!(!f.root.join("src/new.rs").exists(), "undo removes what was created");
    }

    #[test]
    fn restoring_puts_the_bytes_back() {
        let f = fixture("restore");
        let cp = take(&f.store, &f.ws, &f.id, CheckpointReason::BeforeApply,
                      &["src/main.rs".into()], "cp1", "now").unwrap();
        std::fs::write(f.root.join("src/main.rs"), "changed by the agent\n").unwrap();

        restore(&f.store, &f.ws, &f.id, &cp).unwrap();
        assert_eq!(std::fs::read_to_string(f.root.join("src/main.rs")).unwrap(), "original\n");
    }

    #[test]
    fn it_names_the_files_the_person_changed_since() {
        // Behaviour 4: restoring would throw that work away, so the warning
        // names the files rather than counting them.
        let f = fixture("since");
        std::fs::write(f.root.join("src/b.rs"), "b\n").unwrap();
        let cp = take(&f.store, &f.ws, &f.id, CheckpointReason::BeforeApply,
                      &["src/main.rs".into(), "src/b.rs".into()], "cp1", "now").unwrap();
        assert!(changed_since(&f.ws, &cp).is_empty(), "nothing has changed yet");

        std::fs::write(f.root.join("src/b.rs"), "edited by hand\n").unwrap();
        assert_eq!(changed_since(&f.ws, &cp), vec!["src/b.rs".to_string()]);
    }

    #[test]
    fn a_corrupted_copy_is_caught_rather_than_restored() {
        // The blob is named by its own hash, so this is cheap — and the
        // alternative is the person noticing their file is wrong later.
        let f = fixture("corrupt");
        let cp = take(&f.store, &f.ws, &f.id, CheckpointReason::BeforeApply,
                      &["src/main.rs".into()], "cp1", "now").unwrap();
        let blob = workspace_dir(&f.store, &f.id).join("cp1").join(&cp.files[0].blob_ref);
        std::fs::write(&blob, "tampered").unwrap();

        let e = restore(&f.store, &f.ws, &f.id, &cp).unwrap_err();
        assert!(e.contains("does not match its checksum"), "{e}");
        assert_eq!(std::fs::read_to_string(f.root.join("src/main.rs")).unwrap(), "original\n");
    }

    #[test]
    fn it_round_trips_through_the_store() {
        let f = fixture("load");
        let cp = take(&f.store, &f.ws, &f.id, CheckpointReason::BeforeApply,
                      &["src/main.rs".into()], "cp1", "2026-10-21T12:00:00Z").unwrap();
        assert_eq!(load(&f.store, &f.id, "cp1").unwrap(), cp);
    }

    #[test]
    fn two_checkpoints_of_an_unchanged_file_share_one_copy() {
        let f = fixture("share");
        let a = take(&f.store, &f.ws, &f.id, CheckpointReason::Manual,
                     &["src/main.rs".into()], "cp1", "now").unwrap();
        let b = take(&f.store, &f.ws, &f.id, CheckpointReason::Manual,
                     &["src/main.rs".into()], "cp1", "later").unwrap();
        assert_eq!(a.files[0].blob_ref, b.files[0].blob_ref, "named by content");
    }

    #[test]
    fn a_protected_path_cannot_be_checkpointed() {
        // Copying `.env` into the checkpoint store would put the secret in a
        // second place, which is the opposite of what the deny list is for.
        let f = fixture("denied");
        std::fs::write(f.root.join(".env"), "API_KEY=sk-secret\n").unwrap();
        let e = take(&f.store, &f.ws, &f.id, CheckpointReason::BeforeApply,
                     &[".env".into()], "cp1", "now").unwrap_err();
        assert!(e.contains("protected"), "{e}");
    }

    #[test]
    fn a_workspace_id_cannot_climb_out_of_the_store() {
        assert_eq!(sanitise("../../etc"), "______etc");
        assert_eq!(sanitise("ws-01HQ_x"), "ws-01HQ_x");
    }
}
