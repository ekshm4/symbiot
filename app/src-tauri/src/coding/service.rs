//! The coding agent, reachable from the window.
//!
//! The AI engine beside this one spent its whole life complete, tested and
//! unreachable — 2,650 lines with no `#[tauri::command]` anywhere, while the
//! screen talked to a model by itself with none of its rules. That is the
//! mistake this file exists to not repeat: the workspace, the sandbox, the
//! tools, the checkpoint and the apply are wired the moment they work, so
//! there is never a version of the agent that does the same job with weaker
//! rules because the strong ones were not plugged in.
//!
//! Everything here is App-side and runs as the desktop user (D-020). None of
//! it can reach the Agent's tool API, so none of it can change the machine's
//! security settings; what it can reach is one workspace, and the workspace
//! refuses before it starts.

use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::State;

use super::apply as applier;
use super::exec;
use super::checkpoint;
use super::tools;
use super::types::{ChangeSet, FileEdit};
use crate::workspace::Workspace;

/// One open workspace and the change sets proposed against it.
#[derive(Default)]
pub struct CodingState {
    inner: Mutex<Option<Open>>,
}

struct Open {
    id: String,
    ws: Workspace,
    store: PathBuf,
    changes: Vec<ChangeSet>,
    /// Monotonic, so two change sets in one session cannot share an id.
    next: u64,
}

impl CodingState {
    fn with<T>(&self, f: impl FnOnce(&mut Open) -> Result<T, String>) -> Result<T, String> {
        let mut guard = self.inner.lock().map_err(|e| e.to_string())?;
        let open = guard.as_mut().ok_or(NO_WORKSPACE)?;
        f(open)
    }
}

const NO_WORKSPACE: &str = "Open a folder first — the agent works in one workspace at a time.";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceInfo {
    pub id: String,
    pub root: String,
    pub name: String,
    pub is_git: bool,
    /// Whether a command could be sandboxed here, and why not when it cannot.
    pub sandbox_ready: bool,
    pub sandbox_note: String,
}

/// Open a folder as the workspace.
#[tauri::command]
pub fn coding_open(state: State<'_, CodingState>, path: String) -> Result<WorkspaceInfo, String> {
    let root = PathBuf::from(&path)
        .canonicalize()
        .map_err(|e| format!("{path}: {e}"))?;
    if !root.is_dir() {
        return Err(format!("{path} is not a folder."));
    }
    let home = std::env::var("HOME").map(PathBuf::from).unwrap_or_default();
    if root == home || root == PathBuf::from("/") {
        // The same refusal the sandbox makes, made earlier and in words: a
        // workspace this wide would make every rule below meaningless.
        return Err(format!(
            "{} is too broad to be a workspace. Open a project folder.",
            root.display()
        ));
    }

    let id = format!(
        "ws-{}",
        checkpoint::sha256_of(root.display().to_string().as_bytes())
            .chars()
            .take(16)
            .collect::<String>()
    );
    let name = root
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| id.clone());
    let is_git = root.join(".git").exists();

    let (sandbox_ready, sandbox_note) = match crate::sandbox::usable() {
        Ok(()) => (true, String::new()),
        Err(why) => (false, why),
    };

    let ws = Workspace::new(&root);
    let store = checkpoint::default_store()?;
    let info = WorkspaceInfo {
        id: id.clone(),
        root: root.display().to_string(),
        name,
        is_git,
        sandbox_ready,
        sandbox_note,
    };
    *state.inner.lock().map_err(|e| e.to_string())? = Some(Open {
        id,
        ws,
        store,
        changes: Vec::new(),
        next: 1,
    });
    Ok(info)
}

#[tauri::command]
pub fn coding_read_file(state: State<'_, CodingState>, path: String) -> Result<String, String> {
    state.with(|o| tools::read_file(&o.ws, &path))
}

#[tauri::command]
pub fn coding_search(state: State<'_, CodingState>, needle: String) -> Result<Vec<Value>, String> {
    state.with(|o| {
        Ok(tools::search(&o.ws, &needle)?
            .into_iter()
            .map(|m| json!({"path": m.path, "line": m.line, "text": m.text}))
            .collect())
    })
}

#[tauri::command]
pub fn coding_list_dir(state: State<'_, CodingState>, path: String) -> Result<Vec<String>, String> {
    state.with(|o| tools::list_dir(&o.ws, &path))
}

#[tauri::command]
pub fn coding_git_status(state: State<'_, CodingState>) -> Result<String, String> {
    state.with(|o| tools::git_status(&o.ws))
}

#[tauri::command]
pub fn coding_git_diff(
    state: State<'_, CodingState>,
    paths: Option<Vec<String>>,
) -> Result<String, String> {
    state.with(|o| tools::git_diff(&o.ws, &paths.unwrap_or_default()))
}

/// Run a command for the agent.
///
/// `host` means a person confirmed THIS command on the host, which is
/// behaviour 3's way out when no sandbox can be built. The confirmation is
/// the caller's; what this does is believe it and say so in the result, so a
/// block that ran unsandboxed is labelled as one.
#[tauri::command]
pub fn coding_run_command(
    state: State<'_, CodingState>,
    command: String,
    host: Option<bool>,
    network: Option<bool>,
) -> Result<exec::CommandResult, String> {
    state.with(|o| {
        Ok(exec::run_command(
            &o.ws,
            &command,
            host.unwrap_or(false),
            network.unwrap_or(true),
            exec::DEFAULT_TIMEOUT,
        ))
    })
}

/// Run this project's tests, whatever they are.
#[tauri::command]
pub fn coding_run_tests(
    state: State<'_, CodingState>,
    host: Option<bool>,
) -> Result<exec::CommandResult, String> {
    state.with(|o| {
        let cmd = exec::test_command(&o.ws)?;
        Ok(exec::run_command(
            &o.ws,
            &cmd,
            host.unwrap_or(false),
            // Tests get the network: a test suite that fetches is a test
            // suite, and the sandbox is what makes that acceptable.
            true,
            exec::DEFAULT_TIMEOUT,
        ))
    })
}

/// What `run_tests` would run here, so the UI can say it before it runs.
#[tauri::command]
pub fn coding_test_command(state: State<'_, CodingState>) -> Result<String, String> {
    state.with(|o| exec::test_command(&o.ws))
}

/// Propose a change set. Nothing is written — this is what the person reads.
#[tauri::command]
pub fn coding_propose(
    state: State<'_, CodingState>,
    task_id: String,
    edits: Vec<FileEdit>,
) -> Result<ChangeSet, String> {
    state.with(|o| {
        let id = format!("cs-{}", o.next);
        o.next += 1;
        let cs = tools::propose_edit(&o.ws, &id, &task_id, edits)?;
        o.changes.push(cs.clone());
        Ok(cs)
    })
}

/// Apply one, after the person has approved it.
///
/// The approval belongs to the caller: this is the part that moves bytes,
/// and it takes the checkpoint first.
#[tauri::command]
pub fn coding_apply(state: State<'_, CodingState>, change_set_id: String) -> Result<Value, String> {
    state.with(|o| {
        let id = o.id.clone();
        let store = o.store.clone();
        let cp_id = format!("{}-before", change_set_id);
        let now = now_rfc3339();
        let ws = Workspace { root: o.ws.root.clone(), ..Workspace::new(&o.ws.root) };
        let cs = o
            .changes
            .iter_mut()
            .find(|c| c.id == change_set_id)
            .ok_or_else(|| format!("no change set {change_set_id}"))?;
        let written = applier::apply(&store, &ws, &id, cs, &cp_id, &now)?;
        Ok(json!({"applied": written, "checkpoint": cs.checkpoint_id, "state": cs.state}))
    })
}

/// Put it back. The caller confirms first and shows `coding_undo_warning`.
#[tauri::command]
pub fn coding_undo(state: State<'_, CodingState>, change_set_id: String) -> Result<Value, String> {
    state.with(|o| {
        let id = o.id.clone();
        let store = o.store.clone();
        let ws = Workspace::new(&o.ws.root);
        let cs = o
            .changes
            .iter_mut()
            .find(|c| c.id == change_set_id)
            .ok_or_else(|| format!("no change set {change_set_id}"))?;
        let restored = applier::undo(&store, &ws, &id, cs)?;
        Ok(json!({"restored": restored, "state": cs.state}))
    })
}

/// The sentence to show before an undo, or empty when there is none.
#[tauri::command]
pub fn coding_undo_warning(
    state: State<'_, CodingState>,
    change_set_id: String,
) -> Result<String, String> {
    state.with(|o| {
        let cs = o
            .changes
            .iter()
            .find(|c| c.id == change_set_id)
            .ok_or_else(|| format!("no change set {change_set_id}"))?;
        applier::warn_changed_since(&o.store, &o.ws, &o.id, cs)
    })
}

fn now_rfc3339() -> String {
    // Seconds since the epoch is enough for an id and a sort, and avoids a
    // date dependency for a field nobody parses.
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("@{secs}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_works_until_a_folder_is_open() {
        // And the message says what to do rather than naming a null.
        let s = CodingState::default();
        let e = s.with(|_| Ok(())).unwrap_err();
        assert!(e.contains("Open a folder first"), "{e}");
    }

    #[test]
    fn the_workspace_the_agent_gets_refuses_before_the_sandbox_does() {
        // `coding_open` needs a Tauri `State`, which cannot be built in a
        // unit test — so the rule it enforces is asserted where it actually
        // lives, in the sandbox, and this test exists to say that the one in
        // `coding_open` is a nicer message for the same refusal rather than
        // a second rule that could drift.
        let home = std::env::temp_dir().join(format!("symbiot-home-{}", std::process::id()));
        std::fs::create_dir_all(&home).unwrap();
        let mut p = crate::sandbox::Policy::new(&home, &home);
        p.network = false;
        let e = crate::sandbox::args(&p, &home).unwrap_err();
        assert!(e.contains("too broad"), "{e}");
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn a_workspace_id_is_stable_for_a_path() {
        // The checkpoint store is keyed on it: a different id each session
        // would orphan every checkpoint taken in the last one.
        let a = checkpoint::sha256_of(b"/home/ek/project");
        let b = checkpoint::sha256_of(b"/home/ek/project");
        assert_eq!(a, b);
        assert_ne!(a, checkpoint::sha256_of(b"/home/ek/other"));
    }
}
