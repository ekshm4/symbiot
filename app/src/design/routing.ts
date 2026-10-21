// Where the terminal input goes — `natural-language-routing`.
//
// One input. A command runs in the shell; plain English goes to the AI. The
// person should not have to tell the terminal which mode it is in, because
// they already said: `git status` is a command and "why did the build fail"
// is not.
//
// Local, and it must stay local (behaviour 5: under 5 ms). Asking a model
// which of the two this is would make every keystroke a network call and
// would make the hint stop working the moment no model was configured.
//
// The rule errs towards the SHELL. Routing a command to the AI wastes a
// question; routing English to the shell prints "command not found", which is
// harmless and obvious. Neither can run anything on its own — behaviour 2 of
// this spec is routing, and the AI's answer still has to be approved before
// anything executes.

export type Route = "shell" | "ai";

export interface Routed {
  route: Route;
  /** The text to act on, with any `!` or `#` prefix removed. */
  text: string;
  /** True when the person forced it with `!` or `#`. */
  forced: boolean;
}

/**
 * Shell syntax. Any of these and it is a command, whatever the words are:
 * nobody types `|` or `&&` in a question.
 */
const SHELL_SYNTAX = /[|><&;]|\$\(|\$\{|`|\\\s*$/;

/** Bash builtins — they are commands with no file on `$PATH`. */
const BUILTINS = new Set([
  "cd", "pwd", "echo", "export", "alias", "unalias", "source", ".", "exit",
  "set", "unset", "history", "jobs", "fg", "bg", "kill", "type", "command",
  "test", "read", "shift", "trap", "wait", "eval", "exec", "let", "local",
  "return", "declare", "printf", "pushd", "popd", "dirs", "umask", "ulimit",
  "hash", "help", "times", "true", "false", ":",
]);

/**
 * A first token that looks like a path — `./build.sh`, `../x`, `/usr/bin/env`,
 * `~/bin/thing`.
 */
function looksLikePath(token: string): boolean {
  return token.startsWith("./") || token.startsWith("../")
    || token.startsWith("/") || token.startsWith("~/");
}

/**
 * A token that cannot be a program name: it has a space in it already, or it
 * ends with punctuation an English sentence has and a command does not.
 */
function looksLikeWords(input: string): boolean {
  return /[?]/.test(input) || /,\s/.test(input);
}

export interface RoutingWorld {
  /** Executables on `$PATH`, lowercased names. */
  commands: ReadonlySet<string>;
  /** Shell aliases the session defined. */
  aliases: ReadonlySet<string>;
}

export const EMPTY_WORLD: RoutingWorld = {
  commands: new Set<string>(),
  aliases: new Set<string>(),
};

/**
 * Decide where input goes.
 *
 * Behaviour 1: first token on `$PATH`, a builtin, an alias or a path, or any
 * shell syntax → shell. Behaviour 3: a leading `!` forces shell and a leading
 * `#` forces AI, and the prefix is stripped from what runs.
 */
export function route(input: string, world: RoutingWorld = EMPTY_WORLD): Routed {
  const trimmed = input.trim();
  if (!trimmed) return { route: "shell", text: "", forced: false };

  // Behaviour 3 first: an explicit choice beats every guess below.
  if (trimmed.startsWith("!")) {
    return { route: "shell", text: trimmed.slice(1).trimStart(), forced: true };
  }
  if (trimmed.startsWith("#")) {
    return { route: "ai", text: trimmed.slice(1).trimStart(), forced: true };
  }

  if (SHELL_SYNTAX.test(trimmed)) return { route: "shell", text: trimmed, forced: false };

  const first = trimmed.split(/\s+/, 1)[0] ?? "";
  // `FOO=bar cmd` is a command with an environment assignment in front.
  const name = /^[A-Za-z_][A-Za-z0-9_]*=/.test(first)
    ? (trimmed.split(/\s+/)[1] ?? "")
    : first;

  if (looksLikePath(name)) return { route: "shell", text: trimmed, forced: false };
  if (BUILTINS.has(name)) return { route: "shell", text: trimmed, forced: false };
  if (world.aliases.has(name)) return { route: "shell", text: trimmed, forced: false };
  if (world.commands.has(name.toLowerCase())) {
    // A real program, but "make me a sandwich" starts with `make`. A question
    // mark or a list comma means it was a sentence that happened to open with
    // a program name.
    if (!looksLikeWords(trimmed)) return { route: "shell", text: trimmed, forced: false };
  }

  return { route: "ai", text: trimmed, forced: false };
}

/** The chip shown before Enter (behaviour 2). */
export function hint(r: Routed): string {
  return r.route === "shell" ? "→ shell" : "→ AI";
}

/**
 * What to say when English arrives with no model configured (behaviour 4).
 * Nothing is run, and the reason is the setting rather than the input.
 */
export const NO_MODEL =
  "That is not a command, and no AI model is configured to answer it. "
  + "Choose one in Settings → AI models, or start the line with ! to run it as a command.";
