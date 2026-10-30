# Contract: Terminal Protocol (Blocks)

**Version:** 1.0.0 · **Status:** Draft-frozen
**Used by:** 01-frontend/06 terminal-blocks, natural-language-routing; 02-backend/03 coding-tools; 01-frontend/01 (tabs)

The terminal is Warp-style: every command and its output form one **block**.
PTYs live in the App's Rust side (D-021), exposed to the UI through Tauri
commands/events below.

## 1. Session

```ts
interface TerminalSession {
  id: string; shell: string;           // default $SHELL
  cwd: string; cols: number; rows: number;
  workspace_id?: string;
  sandbox: "none" | "bubblewrap";      // user shells: none; coding agent: bubblewrap by default
  owner: "human" | "coding_agent";
}
```

## 2. Block

```ts
interface Block {
  id: string; session_id: string;
  input: string;                        // exactly what ran
  input_kind: "command" | "natural_language";
  routed_to?: "shell" | "ai";
  started: string; ended?: string;
  duration_ms?: number;
  exit_code?: number;
  output_kind: "text" | "table" | "json";   // detected; table for ls-like output
  output_ref: string;                    // stream/buffer id
  redactions: { line: number; field: string; reason: string }[];
  actor: "human" | "coding_agent";
  plan_step?: { plan_id: string; step_id: string };
}
```

UI header per block (prototype): `20:01:12 · table · exit 0 · 88 ms`.

## 3. Tauri commands (UI → App core)

| Command | Args | Returns |
|---------|------|---------|
| `term_open` | `{cwd?, workspace_id?, owner, sandbox}` | `TerminalSession` |
| `term_input` | `{session_id, data}` | — (raw keystrokes) |
| `term_run` | `{session_id, input}` | `Block` (starts a block) |
| `term_resize` | `{session_id, cols, rows}` | — |
| `term_close` | `{session_id}` | — |
| `term_block_output` | `{block_id, from_line, limit}` | lines |

## 4. Tauri events (App core → UI)

`term:output {session_id, block_id, chunk}` ·
`term:block_end {block_id, exit_code, duration_ms}` ·
`term:exit {session_id, code}`

## 5. Rules

1. Output is passed through the redactor before display and storage
   (prototype: AWS keys shown as `••••` with "REDACTED BEFORE WRITE").
2. Block boundaries use shell integration (OSC 133 prompt markers) with a
   fallback of prompt detection.
3. Input starting with a known command/binary/path, or containing shell
   syntax, is a command. Otherwise the router asks the classifier
   (natural-language-routing spec). A leading `#` forces AI; a leading `!`
   forces shell.
4. Coding-agent commands always run as blocks with `plan_step` set.
