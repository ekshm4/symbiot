# Contract: Workspace Schema

**Version:** 1.0.0 · **Status:** Draft-frozen
**Used by:** 01-frontend/06-terminal-and-coding-ui and 02-backend/03-coding-runtime

A workspace is a folder the Coding Agent may work in.

## 1. Workspace

```ts
interface Workspace {
  id: string;                    // ULID
  name: string;                  // default: folder name
  root: string;                  // absolute path
  git?: { is_repo: boolean; branch?: string; remote_urls?: string[]; dirty?: boolean };
  allow_paths: string[];         // relative globs the agent may write, default ["**"]
  deny_paths: string[];          // always includes: ".git/**" (write), ".env*", "**/*.pem", "**/*.key", "**/id_*"
  ignore: string[];              // from .gitignore + defaults (node_modules, target, .venv, dist)
  sandbox: { mode: "bubblewrap" | "host"; network: boolean };
  created: string; last_opened: string;
}
```

Deny paths are never read into model context and never written by the agent.
The user can still open them manually.

## 2. Edits

```ts
interface FileEdit {
  path: string;                  // relative to root
  kind: "create" | "modify" | "delete" | "rename";
  new_path?: string;
  diff?: string;                 // unified diff for modify
  content?: string;              // for create
  explanation: string;           // plain language, one sentence
}

interface ChangeSet {
  id: string; task_id: string;
  edits: FileEdit[];
  state: "proposed" | "applied" | "rejected" | "reverted";
  checkpoint_id: string;         // checkpoint taken before apply
}
```

## 3. Checkpoints

```ts
interface Checkpoint {
  id: string; workspace_id: string; created: string;
  reason: "before_apply" | "manual" | "before_command";
  files: { path: string; sha256: string; blob_ref: string }[];  // only touched files
}
```

Stored under `~/.local/share/symbiot/checkpoints/<workspace_id>/`. Restoring
a checkpoint is itself a confirmed action.

## 4. Task

```ts
interface CodingTask {
  id: string; workspace_id: string;
  goal: string;                  // user's words
  state: "planning" | "editing" | "testing" | "awaiting_confirm" | "done" | "failed" | "cancelled";
  plan: string[];                // plain steps
  change_sets: string[];
  commands: string[];            // terminal block ids run for this task
  summary?: string;              // plain: what changed and why
}
```
