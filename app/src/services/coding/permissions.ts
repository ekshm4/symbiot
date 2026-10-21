// What the agent may do without asking — and what it may never do at all.
//
// Two kinds of action, and only one of them is ours to relax:
//
//   WORKSPACE actions — edit a file in the workspace, run a command in the
//   sandbox, run the tests. These run as the desktop user inside bubblewrap
//   (D-019, D-020), and the modes below decide how often they interrupt you.
//
//   SYMBIOT actions — block an address, change a profile, pause capture,
//   revoke a device. These go through the Agent's plan → confirm → execute,
//   always, and NO mode here can touch them. That is not this module being
//   careful: `plan.rs` computes the gate as a max over profile, effect and
//   actor "precisely so that no single one can loosen it", it maps
//   `coding_agent` to Confirm, `shell_exec` is not in AUTO_ALLOWED so no
//   profile can make it auto, and only a human may confirm. The Agent
//   refuses whatever this file says.
//
// So the modes are honest about their reach: they are a setting about your
// own code, not about your machine's security.

export type Mode =
  /** Every edit and every command asks. The default (P12). */
  | "ask"
  /** Edits inside the workspace apply without asking; commands still ask. */
  | "acceptEdits"
  /** Edits apply, and sandboxed commands run. Anything on the host asks. */
  | "acceptSandboxed";

export const MODES: { id: Mode; label: string; note: string }[] = [
  { id: "ask", label: "Ask every time",
    note: "Nothing changes and nothing runs until you say so." },
  { id: "acceptEdits", label: "Apply edits in this folder",
    note: "Changes inside the workspace apply as they are made. Commands still ask. A checkpoint is still taken before each change." },
  { id: "acceptSandboxed", label: "Apply edits and run sandboxed commands",
    note: "The agent can also run commands inside the sandbox — no access to your keys, your home directory or Symbiot's socket. Anything on the host still asks." },
];

/** What the agent is asking to do. */
export type Action =
  | { kind: "edit"; paths: string[] }
  | { kind: "command"; command: string; sandboxed: boolean }
  | { kind: "symbiot"; tool: string };

export type Verdict = "allow" | "ask" | "deny";

export interface Decision {
  verdict: Verdict;
  /** Why, in the words the person would be shown. */
  reason: string;
  /** Which rule decided, so a surprising answer can be traced to a setting. */
  rule: "symbiot" | "deny-list" | "allow-list" | "mode" | "host" | "default";
}

export interface Rules {
  /** Command prefixes that never need asking, e.g. "git status", "ls". */
  allow: string[];
  /** Command prefixes that are always refused, whatever the mode. */
  deny: string[];
}

export const DEFAULT_RULES: Rules = {
  allow: [],
  // Not a security boundary — the sandbox is. These are the commands whose
  // damage lands outside the sandbox or cannot be undone by a checkpoint:
  // the ones where "it was in a sandbox" is not a comfort.
  deny: [
    "rm -rf /",
    "git push",
    "git reset --hard",
    "npm publish",
    "cargo publish",
    "sudo",
    "shutdown",
    "reboot",
    "mkfs",
    "dd if=",
    ":(){",
  ],
};

/** Does `command` start with this rule, at a word boundary? */
function startsWithRule(command: string, rule: string): boolean {
  const c = command.trim().toLowerCase();
  const r = rule.trim().toLowerCase();
  if (!c.startsWith(r)) return false;
  // "git pushover" must not match the rule "git push".
  const next = c.charAt(r.length);
  return next === "" || next === " " || next === ";" || next === "|" || next === "&";
}

/**
 * Decide one action.
 *
 * Order matters and is the whole design: Symbiot's own controls first, then
 * the deny list, then the allow list, then the mode. Nothing later can
 * loosen something earlier.
 */
export function decide(action: Action, mode: Mode, rules: Rules = DEFAULT_RULES): Decision {
  // 1. Symbiot's own controls. No mode, no rule, no setting.
  if (action.kind === "symbiot") {
    return {
      verdict: "ask",
      rule: "symbiot",
      reason:
        `${action.tool} changes how this machine is protected, so it goes through a plan `
        + "you confirm. No setting can make that automatic.",
    };
  }

  if (action.kind === "command") {
    // 2. The deny list, whatever the mode.
    const denied = rules.deny.find((r) => startsWithRule(action.command, r));
    if (denied) {
      return {
        verdict: "deny",
        rule: "deny-list",
        reason:
          `\`${denied}\` is on the refused list — its effects reach outside the sandbox `
          + "or cannot be undone by a checkpoint. Run it yourself if you mean it.",
      };
    }

    // 3. Anything on the host asks, in every mode. The sandbox is what the
    //    modes are relaxing against; without it there is nothing to relax.
    if (!action.sandboxed) {
      return {
        verdict: "ask",
        rule: "host",
        reason: "This would run on the host, outside the sandbox, so it always asks.",
      };
    }

    // 4. The allow list.
    const allowed = rules.allow.find((r) => startsWithRule(action.command, r));
    if (allowed) {
      return {
        verdict: "allow",
        rule: "allow-list",
        reason: `\`${allowed}\` is on your allowed list.`,
      };
    }

    // 5. The mode.
    return mode === "acceptSandboxed"
      ? { verdict: "allow", rule: "mode",
          reason: "Sandboxed commands run without asking in this mode." }
      : { verdict: "ask", rule: "mode",
          reason: "Commands ask in this mode." };
  }

  // An edit. The workspace already refused anything outside it or on the
  // protected list before this was ever proposed.
  return mode === "ask"
    ? { verdict: "ask", rule: "mode", reason: "Changes are approved one at a time in this mode." }
    : {
        verdict: "allow",
        rule: "mode",
        reason: "Changes inside this folder apply as they are made. A checkpoint is taken first.",
      };
}

/**
 * The sentence shown beside the mode selector.
 *
 * It names what the mode does NOT cover, because a mode called "apply edits
 * and run commands" invites the belief that it covers everything.
 */
export function modeCaveat(mode: Mode): string {
  const always =
    "Symbiot's own settings — blocking an address, changing a profile, pausing capture — "
    + "always go through a plan you confirm, in every mode.";
  if (mode === "ask") return always;
  return `Commands on the host still ask. ${always}`;
}
