// The coding agent, from the window's side.
//
// A thin facade over the Rust commands: the rules live there, where they are
// next to the files they govern and cannot be skipped by calling something
// else. Nothing here decides whether an edit is allowed — it asks, and
// renders the refusal, which is always a sentence meant for a person.

import { invoke } from "@tauri-apps/api/core";

export type EditKind = "create" | "modify" | "delete" | "rename";

export interface FileEdit {
  path: string;
  kind: EditKind;
  new_path?: string;
  /** Unified diff, for a modify. */
  diff?: string;
  /** Whole contents, for a create. */
  content?: string;
  /** One sentence, shown above the diff. Required. */
  explanation: string;
}

export type ChangeState = "proposed" | "applied" | "rejected" | "reverted";

export interface ChangeSet {
  id: string;
  task_id: string;
  edits: FileEdit[];
  state: ChangeState;
  /** Empty until it is applied — there is nothing to go back to before that. */
  checkpoint_id: string;
}

export interface WorkspaceInfo {
  id: string;
  root: string;
  name: string;
  isGit: boolean;
  /** Whether a command could be sandboxed here. */
  sandboxReady: boolean;
  /** Why not, when it cannot. A sentence with the fix in it. */
  sandboxNote: string;
}

export interface SearchHit {
  path: string;
  line: number;
  text: string;
}

/** Open a folder as the workspace. One at a time. */
export const open = (path: string): Promise<WorkspaceInfo> =>
  invoke<WorkspaceInfo>("coding_open", { path });

export const readFile = (path: string): Promise<string> =>
  invoke<string>("coding_read_file", { path });

export const search = (needle: string): Promise<SearchHit[]> =>
  invoke<SearchHit[]>("coding_search", { needle });

export const listDir = (path = "."): Promise<string[]> =>
  invoke<string[]>("coding_list_dir", { path });

export const gitStatus = (): Promise<string> => invoke<string>("coding_git_status");

export const gitDiff = (paths: string[] = []): Promise<string> =>
  invoke<string>("coding_git_diff", { paths });

/** Propose a change set. Nothing is written; this is what the person reads. */
export const propose = (taskId: string, edits: FileEdit[]): Promise<ChangeSet> =>
  invoke<ChangeSet>("coding_propose", { taskId, edits });

/**
 * Apply one, after the person approved it.
 *
 * A checkpoint is taken first, on the Rust side, and the change set comes
 * back carrying its id — so the undo exists before the change does.
 */
export const apply = (changeSetId: string): Promise<{
  applied: string[];
  checkpoint: string;
  state: ChangeState;
}> => invoke("coding_apply", { changeSetId });

export const undo = (changeSetId: string): Promise<{
  restored: string[];
  state: ChangeState;
}> => invoke("coding_undo", { changeSetId });

/** The sentence to show before an undo, or "" when there is nothing to warn. */
export const undoWarning = (changeSetId: string): Promise<string> =>
  invoke<string>("coding_undo_warning", { changeSetId });

/**
 * The tools the model is offered, as the engine describes them.
 *
 * Kept here rather than in the prompt so the list the model is told about and
 * the list that exists are one thing. A tool in the prompt and not in the
 * code is a model asking for something that silently fails.
 */
export const TOOLS = [
  { name: "read_file", takes: "path", does: "read one file into context" },
  { name: "search", takes: "needle", does: "find a string across the workspace" },
  { name: "list_dir", takes: "path", does: "list one directory" },
  { name: "propose_edit", takes: "edits", does: "propose changes for approval" },
  { name: "git_status", takes: "", does: "what has changed in the working tree" },
  { name: "git_diff", takes: "paths", does: "the unstaged diff" },
] as const;

/**
 * The two that are not here yet, and why — so the model can be told rather
 * than discovering it by failing.
 */
export const NOT_YET = {
  run_command: "runs a command in the sandbox",
  run_tests: "runs the project's tests in the sandbox",
} as const;
