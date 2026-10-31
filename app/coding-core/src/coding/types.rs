//! The shapes the coding agent works in — `workspace-schema.md` §§2–4.
//!
//! Every one of them exists so a change can be looked at before it happens.
//! A `ChangeSet` is a proposal with a checkpoint attached; a `CodingTask` is
//! a plan the person can read while it runs. Nothing here applies anything —
//! applying is `apply.rs`, and it takes a checkpoint first.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EditKind {
    Create,
    Modify,
    Delete,
    Rename,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEdit {
    /// Relative to the workspace root. Always relative: an absolute path here
    /// would be a change set that means something different depending on
    /// which machine opened it.
    pub path: String,
    pub kind: EditKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_path: Option<String>,
    /// Unified diff, for a modify.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diff: Option<String>,
    /// Whole contents, for a create.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// One sentence, in plain language. Shown above the diff.
    ///
    /// Required by the contract, and it earns that: a diff with no sentence
    /// is a diff people approve by scrolling past it.
    pub explanation: String,
}

impl FileEdit {
    /// What this edit will do, for the confirm dialog and the audit record.
    pub fn summary(&self) -> String {
        match self.kind {
            EditKind::Create => format!("create {}", self.path),
            EditKind::Modify => format!("change {}", self.path),
            EditKind::Delete => format!("delete {}", self.path),
            EditKind::Rename => format!(
                "rename {} to {}",
                self.path,
                self.new_path.as_deref().unwrap_or("?")
            ),
        }
    }

    /// Whether this edit removes something that cannot be reconstructed from
    /// the change set alone. Those are the ones the checkpoint is FOR.
    pub fn destroys_content(&self) -> bool {
        matches!(self.kind, EditKind::Delete | EditKind::Modify | EditKind::Rename)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChangeState {
    Proposed,
    Applied,
    Rejected,
    Reverted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeSet {
    pub id: String,
    pub task_id: String,
    pub edits: Vec<FileEdit>,
    pub state: ChangeState,
    /// The checkpoint taken BEFORE applying. Empty while proposed — there is
    /// nothing to go back to until something has happened.
    #[serde(default)]
    pub checkpoint_id: String,
}

impl ChangeSet {
    pub fn proposed(id: impl Into<String>, task_id: impl Into<String>, edits: Vec<FileEdit>) -> Self {
        Self {
            id: id.into(),
            task_id: task_id.into(),
            edits,
            state: ChangeState::Proposed,
            checkpoint_id: String::new(),
        }
    }

    /// Every path this change set touches, including both ends of a rename.
    pub fn paths(&self) -> Vec<String> {
        let mut out = Vec::new();
        for e in &self.edits {
            out.push(e.path.clone());
            if let Some(n) = &e.new_path {
                out.push(n.clone());
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// The sentence the confirm dialog leads with.
    pub fn headline(&self) -> String {
        match self.edits.len() {
            0 => "No changes.".into(),
            1 => format!("{}.", capitalise(&self.edits[0].summary())),
            n => format!("{n} files change."),
        }
    }
}

fn capitalise(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckpointReason {
    BeforeApply,
    Manual,
    BeforeCommand,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointFile {
    pub path: String,
    pub sha256: String,
    /// Where the bytes are, under the checkpoint directory.
    pub blob_ref: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checkpoint {
    pub id: String,
    pub workspace_id: String,
    pub created: String,
    pub reason: CheckpointReason,
    /// Only the files that were about to be touched. A whole-tree snapshot
    /// would make every change set cost the size of the repository.
    pub files: Vec<CheckpointFile>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    Planning,
    Editing,
    Testing,
    AwaitingConfirm,
    Done,
    Failed,
    Cancelled,
}

impl TaskState {
    /// What the person sees next to the task.
    pub fn plain(self) -> &'static str {
        match self {
            TaskState::Planning => "Working out what to do",
            TaskState::Editing => "Making changes",
            TaskState::Testing => "Checking the changes",
            TaskState::AwaitingConfirm => "Waiting for you",
            TaskState::Done => "Done",
            TaskState::Failed => "Stopped — something went wrong",
            TaskState::Cancelled => "Cancelled",
        }
    }

    pub fn finished(self) -> bool {
        matches!(self, TaskState::Done | TaskState::Failed | TaskState::Cancelled)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodingTask {
    pub id: String,
    pub workspace_id: String,
    /// The person's own words, kept as they typed them. The agent's
    /// restatement goes in `plan`, where it can be disagreed with.
    pub goal: String,
    pub state: TaskState,
    /// Three to seven plain steps, shown before editing starts.
    pub plan: Vec<String>,
    pub change_sets: Vec<String>,
    /// Terminal block ids, so the commands it ran are the same blocks the
    /// person sees in their own feed.
    pub commands: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
}

impl CodingTask {
    pub fn new(id: impl Into<String>, workspace_id: impl Into<String>, goal: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            workspace_id: workspace_id.into(),
            goal: goal.into(),
            state: TaskState::Planning,
            plan: Vec::new(),
            change_sets: Vec::new(),
            commands: Vec::new(),
            summary: None,
        }
    }
}

/// `coding-tools` behaviour 2: a plan is three to seven plain steps.
///
/// Bounded at both ends on purpose. One step is not a plan, and a model given
/// no limit writes twenty, which nobody reads — and an unread plan is the
/// same as no plan while looking like diligence.
pub const PLAN_MIN: usize = 3;
pub const PLAN_MAX: usize = 7;

pub fn check_plan(steps: &[String]) -> Result<(), String> {
    if steps.len() < PLAN_MIN {
        return Err(format!("a plan needs at least {PLAN_MIN} steps"));
    }
    if steps.len() > PLAN_MAX {
        return Err(format!(
            "a plan of {} steps is too long to read; {PLAN_MAX} at most",
            steps.len()
        ));
    }
    if let Some(empty) = steps.iter().position(|s| s.trim().is_empty()) {
        return Err(format!("step {} is empty", empty + 1));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edit(path: &str, kind: EditKind) -> FileEdit {
        FileEdit {
            path: path.into(),
            kind,
            new_path: None,
            diff: None,
            content: None,
            explanation: "because".into(),
        }
    }

    #[test]
    fn a_change_set_starts_proposed_with_nothing_to_go_back_to() {
        // The checkpoint id is empty until something is about to happen:
        // there is no previous state to restore before the first apply.
        let cs = ChangeSet::proposed("cs1", "t1", vec![edit("src/a.rs", EditKind::Modify)]);
        assert_eq!(cs.state, ChangeState::Proposed);
        assert!(cs.checkpoint_id.is_empty());
    }

    #[test]
    fn the_headline_counts_rather_than_lists() {
        let one = ChangeSet::proposed("c", "t", vec![edit("src/a.rs", EditKind::Create)]);
        assert_eq!(one.headline(), "Create src/a.rs.");
        let many = ChangeSet::proposed("c", "t", vec![
            edit("a", EditKind::Modify), edit("b", EditKind::Modify), edit("c", EditKind::Delete),
        ]);
        assert_eq!(many.headline(), "3 files change.");
        assert_eq!(ChangeSet::proposed("c", "t", vec![]).headline(), "No changes.");
    }

    #[test]
    fn a_rename_counts_both_ends() {
        // The checkpoint has to cover the destination too: a rename onto an
        // existing file destroys it.
        let mut e = edit("old.rs", EditKind::Rename);
        e.new_path = Some("new.rs".into());
        let cs = ChangeSet::proposed("c", "t", vec![e]);
        assert_eq!(cs.paths(), vec!["new.rs".to_string(), "old.rs".to_string()]);
    }

    #[test]
    fn creating_destroys_nothing_and_everything_else_might() {
        assert!(!edit("new.rs", EditKind::Create).destroys_content());
        for k in [EditKind::Modify, EditKind::Delete, EditKind::Rename] {
            assert!(edit("x", k).destroys_content(), "{k:?}");
        }
    }

    #[test]
    fn a_plan_is_short_enough_to_read_and_long_enough_to_be_one() {
        let steps = |n: usize| (0..n).map(|i| format!("step {i}")).collect::<Vec<_>>();
        assert!(check_plan(&steps(3)).is_ok());
        assert!(check_plan(&steps(7)).is_ok());
        assert!(check_plan(&steps(2)).is_err(), "two steps is not a plan");
        // Twenty steps is not diligence, it is a wall nobody reads.
        assert!(check_plan(&steps(20)).unwrap_err().contains("too long to read"));
        assert!(check_plan(&["a".into(), "".into(), "c".into()]).unwrap_err().contains("step 2"));
    }

    #[test]
    fn every_task_state_says_something_a_person_can_read() {
        for s in [TaskState::Planning, TaskState::Editing, TaskState::Testing,
                  TaskState::AwaitingConfirm, TaskState::Done, TaskState::Failed,
                  TaskState::Cancelled] {
            assert!(!s.plain().is_empty());
            assert!(s.plain().chars().next().unwrap().is_uppercase(), "{s:?}");
        }
        assert!(TaskState::AwaitingConfirm.plain().contains("you"));
        assert!(!TaskState::Editing.finished());
        assert!(TaskState::Cancelled.finished());
    }

    #[test]
    fn the_shapes_round_trip_as_the_contract_spells_them() {
        // The field names ARE the contract: a change set written by one
        // version and read by another has to mean the same thing.
        let mut e = edit("src/a.rs", EditKind::Modify);
        e.diff = Some("@@ -1 +1 @@".into());
        let cs = ChangeSet::proposed("cs1", "t1", vec![e]);
        let json = serde_json::to_value(&cs).unwrap();
        assert_eq!(json["state"], "proposed");
        assert_eq!(json["edits"][0]["kind"], "modify");
        assert_eq!(json["edits"][0]["explanation"], "because");
        assert!(json["edits"][0].get("content").is_none(), "absent, not null");
        assert_eq!(serde_json::from_value::<ChangeSet>(json).unwrap(), cs);

        let t = CodingTask::new("t1", "ws1", "make the tests pass");
        let json = serde_json::to_value(&t).unwrap();
        assert_eq!(json["state"], "planning");
        assert_eq!(json["goal"], "make the tests pass");
    }
}
