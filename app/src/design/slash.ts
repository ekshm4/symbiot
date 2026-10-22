// Slash commands: the terminal's own verbs, typed rather than clicked.
//
// Everything here already existed as a button or a dropdown somewhere in the
// composer — "Work in <folder>", the mode `<select>`, the Model settings
// link. A TUI puts them behind `/`, which is what Claude Code, Codex and
// every shell-adjacent tool trained people to expect.
//
// Pure on purpose: a list and a filter, no state and no side effects. What a
// command DOES is a callback the model supplies, so this file cannot reach
// the Agent, the workspace or the model by accident.

export interface SlashCommand {
  name: string;
  /** One line, shown in the menu. */
  does: string;
  /** Shown dim beside the name when the command takes something. */
  takes?: string;
}

/**
 * Every command, in the order the menu shows them.
 *
 * `/help` first because it is the one someone reaches for when lost, and
 * last-resort discoverability is the whole reason the statusline names it.
 */
export const COMMANDS: SlashCommand[] = [
  { name: "help", does: "show these commands and the keys" },
  { name: "clear", does: "clear the transcript (nothing is deleted on disk)" },
  { name: "work", does: "open this folder as the workspace", takes: "[path]" },
  { name: "mode", does: "how changes are applied", takes: "[ask|edits|sandboxed]" },
  { name: "model", does: "choose the AI model" },
  { name: "diff", does: "show the full diff of the last proposal" },
  { name: "stop", does: "stop working in this folder" },
];

/**
 * Is this line a slash command rather than something to run or ask?
 *
 * Only a leading `/`, and only when it is the first character — `grep /etc`
 * is a command about a path, and `cd /` is not a request for a menu.
 */
export function isSlash(line: string): boolean {
  return line.startsWith("/");
}

/** `/mode edits` → `{ name: "mode", rest: "edits" }`. */
export function parse(line: string): { name: string; rest: string } | null {
  if (!isSlash(line)) return null;
  const m = line.slice(1).match(/^([a-z]*)\s*(.*)$/i);
  if (!m) return null;
  return { name: m[1].toLowerCase(), rest: m[2].trim() };
}

/**
 * The commands to offer for what has been typed so far.
 *
 * A prefix match, not a fuzzy one: `/m` should offer `mode` and `model` in
 * that order and nothing else, because a menu that reorders under you as you
 * type is a menu you cannot learn.
 */
export function suggest(line: string): SlashCommand[] {
  const p = parse(line);
  if (!p) return [];
  if (p.rest) return COMMANDS.filter((c) => c.name === p.name);
  return COMMANDS.filter((c) => c.name.startsWith(p.name));
}

/** Whether the line names a real command, arguments and all. */
export function known(line: string): boolean {
  const p = parse(line);
  return !!p && COMMANDS.some((c) => c.name === p.name);
}

/** The key hints shown by `/help`, and in the statusline in short form. */
export const KEYS: [string, string][] = [
  ["⏎", "run or ask"],
  ["⇧⏎", "add a line"],
  ["↑ ↓", "previous commands"],
  ["!", "force a shell command"],
  ["#", "force a question to the AI"],
  ["Esc", "interrupt what is running"],
  ["/", "commands"],
];
