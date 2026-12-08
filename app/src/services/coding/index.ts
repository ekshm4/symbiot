// The coding agent, from the window's side.
//
// A thin facade over the Rust commands: the rules live there, where they are
// next to the files they govern and cannot be skipped by calling something
// else. Nothing here decides whether an edit is allowed — it asks, and
// renders the refusal, which is always a sentence meant for a person.

import { invoke } from "@tauri-apps/api/core";

let remoteConnectionId: string | null = null;
/** Bind coding calls to the selected, verified Agent connection generation. */
export function selectConnection(id: string | null): void { remoteConnectionId = id; }
function call<T>(local: string, remote: string, args: Record<string, unknown> = {}, scope?: string | null): Promise<T> {
  const connectionId = scope === undefined ? remoteConnectionId : scope;
  return connectionId
    ? invoke<T>("remote_coding_call", { connectionId, op: remote, args })
    : invoke<T>(local, args);
}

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
export const open = (path: string, scope?: string | null): Promise<WorkspaceInfo> =>
  call<WorkspaceInfo>("coding_open", "open", { path }, scope);

export const readFile = (path: string, scope?: string | null): Promise<string> =>
  call<string>("coding_read_file", "read_file", { path }, scope);

export const search = (needle: string, scope?: string | null): Promise<SearchHit[]> =>
  call<SearchHit[]>("coding_search", "search", { needle }, scope);

export const listDir = (path = ".", scope?: string | null): Promise<string[]> =>
  call<string[]>("coding_list_dir", "list_dir", { path }, scope);

export const gitStatus = (scope?: string | null): Promise<string> => call<string>("coding_git_status", "git_status", {}, scope);

export const gitDiff = (paths: string[] = [], scope?: string | null): Promise<string> =>
  call<string>("coding_git_diff", "git_diff", { paths }, scope);

/** Propose a change set. Nothing is written; this is what the person reads. */
export const propose = (taskId: string, edits: FileEdit[], scope?: string | null): Promise<ChangeSet> =>
  call<ChangeSet>("coding_propose", "propose", { taskId, edits }, scope);

/**
 * Apply one, after the person approved it.
 *
 * A checkpoint is taken first, on the Rust side, and the change set comes
 * back carrying its id — so the undo exists before the change does.
 */
export const apply = (changeSetId: string, scope?: string | null): Promise<{
  applied: string[];
  checkpoint: string;
  state: ChangeState;
}> => call("coding_apply", "apply", { changeSetId }, scope);

export const undo = (changeSetId: string, scope?: string | null): Promise<{
  restored: string[];
  state: ChangeState;
}> => call("coding_undo", "undo", { changeSetId }, scope);

/** The sentence to show before an undo, or "" when there is nothing to warn. */
export const undoWarning = (changeSetId: string, scope?: string | null): Promise<string> =>
  call<string>("coding_undo_warning", "undo_warning", { changeSetId }, scope);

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
  { name: "run_command", takes: "command", does: "run one program in the sandbox (no shell: no |, &&, ; or $())" },
  { name: "run_tests", takes: "", does: "run this project's tests in the sandbox" },
] as const;

/**
 * Anything not built yet, so the model can be told rather than discovering it
 * by failing. Empty now that the two command tools exist — kept because the
 * loop prints it, and the next missing tool belongs here rather than in a
 * model's wasted turn.
 */
export const NOT_YET: Record<string, string> = {};

export interface CommandResult {
  command: string;
  exitCode: number | null;
  output: string;
  timedOut: boolean;
  truncated: boolean;
  durationMs: number;
  /** False when a person confirmed it on the host instead. */
  sandboxed: boolean;
  /** Set when it did not run at all, and says why in a sentence. */
  refused: string | null;
}

/** Run one program. `host` means a person confirmed this one outside the sandbox. */
export const runCommand = (command: string, host = false, network = true, scope?: string | null): Promise<CommandResult> =>
  call<CommandResult>("coding_run_command", "run_command", { command, host, network }, scope);

export const runTests = (host = false, scope?: string | null): Promise<CommandResult> =>
  call<CommandResult>("coding_run_tests", "run_tests", { host }, scope);

/** What `runTests` would run here — shown before it runs, not after. */
export const testCommand = (scope?: string | null): Promise<string> => call<string>("coding_test_command", "test_command", {}, scope);
