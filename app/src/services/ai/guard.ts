// Privacy guard — `02-backend/02-ai-engine/privacy-guard`.
//
// P1 is local-first and P6 is "redact before write". This module is the last
// thing that touches a message before it can leave the machine, and the thing
// that refuses to let it leave at all when no cloud route is enabled.
//
// Two separate guarantees, often confused:
//
//   * `allowCloud` is PERMISSION. `requireCloudAllowed` refuses the request. A
//     refusal is not a redaction: a redacted prompt still leaves the machine.
//   * `redact` is DAMAGE LIMITATION, for the case where the user has said yes.
//     It runs on the way out, after the prompt is fully built, because a
//     redactor that runs earlier can be bypassed by anything appended later.
//
// The secret classes mirror `agent/symbiotd/src/redact.rs` deliberately, as
// `privacy-guard` behaviour 1 requires ("the same secret classes as the Agent
// plus user patterns"). They are duplicated rather than imported because that
// is a Rust crate and this is the webview-facing TypeScript; the test asserts
// the prefix table here matches the one over there, so the two cannot drift
// without a failure. If they do drift the consequence is concrete: the Agent
// redacts an `AKIA…` key out of a stored event, and the App then sends the same
// key to Anthropic because its own table had not heard of it.

import type { Redaction } from "../../contracts/types";
import type { AiRole, Locality, ModelInfo, RouteConfig } from "../../features/ai/types";
import type { PromptAuditPort } from "./ports";
import { type ContentBlock, serializeDataBlock } from "./injection";

/** The mask, byte-for-byte the Agent's `redact::MASK`. */
export const MASK = "••• redacted •••";

/**
 * The secret prefixes, in the same order as `redact.rs`'s `PREFIXES`. The test
 * reads that Rust file and asserts this table equals it.
 */
export const SECRET_PREFIXES: readonly (readonly [string, string])[] = [
  ["AKIA", "aws_access_key_id"],
  ["ASIA", "aws_access_key_id"],
  ["ghp_", "github_token"],
  ["gho_", "github_token"],
  ["ghs_", "github_token"],
  ["glpat-", "gitlab_token"],
  ["sk_live_", "stripe_live_key"],
  ["xoxb-", "slack_token"],
  ["xoxp-", "slack_token"],
];

/** Names whose assigned value is secret whatever its shape (`SECRET_NAME_PARTS`). */
export const SECRET_NAME_PARTS: readonly string[] = [
  "SECRET", "TOKEN", "PASSWORD", "PASSWD", "API_KEY", "PRIVATE", "CREDENTIAL",
];

export interface GuardSettings {
  /** `ai.cloud_mask_hosts`, behaviour 3. Default OFF. */
  cloud_mask_hosts: boolean;
  /** `ai.audit_prompts`, behaviour 4. Default OFF: metadata only. */
  audit_prompts: boolean;
  /** Behaviour 1's "plus user patterns" — literal strings, not regexes. */
  user_patterns: readonly string[];
  /** This machine's own names, for behaviour 3's masking. */
  hostname?: string;
  username?: string;
}

/**
 * The defaults. Every privacy setting that could send more data defaults to the
 * quieter value; a default that leaks is a decision nobody made.
 */
export const GUARD_DEFAULTS: GuardSettings = {
  cloud_mask_hosts: false,
  audit_prompts: false,
  user_patterns: [],
};

export interface GuardOutcome {
  /** The blocks as they may now be sent. */
  blocks: readonly ContentBlock[];
  /** Behaviour 1: counted into the activity record. */
  redactions: readonly Redaction[];
  /** Behaviour 3: how many host/user/private-ip placeholders were substituted. */
  masked: number;
}

const TOKEN_CHARS = /[A-Za-z0-9_\-/+.]/;

function isTokenChar(c: string): boolean {
  return TOKEN_CHARS.test(c);
}

/** A JWT is three base64url segments, header first — `looks_like_jwt` in Rust. */
function looksLikeJwt(s: string): boolean {
  if (!s.startsWith("eyJ")) return false;
  const segs = s.split(".");
  return segs.length === 3 && segs.every((seg) => seg.length >= 4)
    && /^[A-Za-z0-9_-]+$/.test(segs.join(""));
}

/** Every maximal run of token characters, with its start offset. */
function tokens(text: string): { at: number; value: string }[] {
  const out: { at: number; value: string }[] = [];
  let start = -1;
  for (let i = 0; i <= text.length; i += 1) {
    const c = i < text.length ? text[i]! : " ";
    if (isTokenChar(c)) {
      if (start < 0) start = i;
    } else if (start >= 0) {
      out.push({ at: start, value: text.slice(start, i) });
      start = -1;
    }
  }
  return out;
}

/**
 * Redact one string. Returns the redacted text and what was removed.
 *
 * `field` names where the text came from, so the activity record says
 * "tool:process.get" rather than "somewhere".
 */
export function redact(
  text: string, field: string, userPatterns: readonly string[] = [],
): { text: string; redactions: Redaction[] } {
  const redactions: Redaction[] = [];
  let out = text;

  // 1. User patterns first. They are literal strings the user nominated, and a
  //    user who said "never send `projectX`" means it even if `projectX` would
  //    otherwise look like an ordinary word.
  for (const p of userPatterns) {
    if (p === "" || !out.includes(p)) continue;
    out = out.split(p).join(MASK);
    redactions.push({ field, reason: "user_pattern" });
  }

  // 2. NAME=VALUE, where NAME contains a secret-ish part. This catches
  //    `AWS_SECRET_ACCESS_KEY=…` even though the value has no known shape,
  //    which is exactly the `aws_env_leak` fixture.
  out = out.replace(
    /([A-Za-z_][A-Za-z0-9_]*)\s*[=:]\s*("[^"]*"|'[^']*'|[^\s"']+)/g,
    (whole, name: string, value: string) => {
      const upper = name.toUpperCase();
      if (!SECRET_NAME_PARTS.some((part) => upper.includes(part))) return whole;
      redactions.push({ field: `${field}.${name}`, reason: "secret_name" });
      const quote = value.startsWith('"') ? '"' : value.startsWith("'") ? "'" : "";
      return `${name}=${quote}${MASK}${quote}`;
    },
  );

  // 3. Known prefixes and JWTs, by token run. Done after (2) so a prefixed key
  //    assigned to a secret-named variable is reported once, not twice.
  for (const { value } of tokens(out)) {
    if (value === MASK) continue;
    const prefix = SECRET_PREFIXES.find(([p]) => value.startsWith(p));
    if (prefix) {
      out = out.split(value).join(MASK);
      redactions.push({ field, reason: prefix[1] });
      continue;
    }
    if (looksLikeJwt(value)) {
      out = out.split(value).join(MASK);
      redactions.push({ field, reason: "jwt" });
    }
  }

  // 4. PEM private key bodies. A key block is multi-line and has no token run
  //    that looks special, so it needs its own pass.
  out = out.replace(
    /-----BEGIN [A-Z ]*PRIVATE KEY-----[\s\S]*?-----END [A-Z ]*PRIVATE KEY-----/g,
    () => {
      redactions.push({ field, reason: "private_key" });
      return MASK;
    },
  );

  return { text: out, redactions };
}

const PRIVATE_IP =
  /\b(?:10(?:\.\d{1,3}){3}|192\.168(?:\.\d{1,3}){2}|172\.(?:1[6-9]|2\d|3[01])(?:\.\d{1,3}){2}|127(?:\.\d{1,3}){3})\b/g;

/**
 * Behaviour 3. Replace this machine's identity with placeholders, so a cloud
 * provider gets "what happened" without "whose machine". Stable placeholders,
 * so the model can still reason about two mentions being the same host.
 */
export function maskHosts(
  text: string, s: Pick<GuardSettings, "hostname" | "username">,
): { text: string; masked: number } {
  let masked = 0;
  let out = text;
  const swap = (needle: string | undefined, placeholder: string) => {
    if (!needle || needle.length < 2 || !out.includes(needle)) return;
    masked += out.split(needle).length - 1;
    out = out.split(needle).join(placeholder);
  };
  swap(s.hostname, "<this-host>");
  swap(s.username, "<this-user>");
  out = out.replace(PRIVATE_IP, () => {
    masked += 1;
    return "<private-ip>";
  });
  return { text: out, masked };
}

/**
 * Run the guard over the blocks of one request.
 *
 * `locality` decides what happens: for `local` nothing is redacted and nothing
 * is masked, because nothing leaves the machine and a redacted local prompt
 * just makes the answer worse. That asymmetry is tested in both directions —
 * a guard that redacted everything unconditionally would pass a one-sided test
 * while quietly crippling the local-first default this product is built on.
 */
export function guardRequest(
  blocks: readonly ContentBlock[], locality: Locality, settings: GuardSettings,
): GuardOutcome {
  if (locality === "local") {
    return { blocks, redactions: [], masked: 0 };
  }
  const redactions: Redaction[] = [];
  let masked = 0;
  const out = blocks.map((b): ContentBlock => {
    const field = b.type === "data" ? `data:${b.source}` : "text";
    const source = b.type === "data" ? b.content : b.text;
    const r = redact(source, field, settings.user_patterns);
    redactions.push(...r.redactions);
    let text = r.text;
    if (settings.cloud_mask_hosts) {
      const m = maskHosts(text, settings);
      text = m.text;
      masked += m.masked;
    }
    return b.type === "data" ? { ...b, content: text } : { type: "text", text };
  });
  return { blocks: out, redactions, masked };
}

// --------------------------------------------------------------- permission
export class CloudNotAllowedError extends Error {
  readonly code = "CLOUD_NOT_ALLOWED" as const;
  constructor(readonly role: AiRole, readonly model: string) {
    super(
      `${model} is a cloud model and cloud use is not enabled for the ${role} role. `
      + "Nothing was sent.",
    );
    this.name = "CloudNotAllowedError";
  }
}

/**
 * The refusal. P1: `allow_cloud` defaults to false, so this throws unless the
 * user has said yes for THIS role. It is a throw rather than a boolean because
 * a boolean return gets ignored — a caller that forgets to check a boolean
 * sends the request anyway, and this is the one call site where forgetting
 * means a prompt left the machine.
 */
export function requireCloudAllowed(
  role: AiRole, model: ModelInfo, route: Pick<RouteConfig, "allow_cloud">,
): void {
  if (model.locality === "local") return;
  if (!route.allow_cloud) throw new CloudNotAllowedError(role, model.display);
}

/** Behaviour 3's one-time explanation, shown when a role's cloud use is enabled. */
export function cloudExplanation(role: AiRole, model: ModelInfo): string {
  return (
    `Turning this on sends your question for "${role}" to ${model.display} `
    + "over the internet, together with the facts Symbiot gathered to answer it: "
    + "process names and command lines, destination addresses, domain names and "
    + "alert details. Secrets are removed first. Nothing else about this machine "
    + "is sent, and local models keep working as they do now."
  );
}

/**
 * Behaviour 5. The cloud models that are actually ENABLED, which is what the
 * status bar's `LocalBadge` takes. A cloud model that is configured but whose
 * role has `allow_cloud: false` is not exposure and must not turn the badge
 * amber: a badge that is amber all the time is a badge nobody reads.
 */
export function cloudModelsInUse(
  routes: readonly RouteConfig[], models: readonly ModelInfo[],
): readonly string[] {
  const names = new Set<string>();
  for (const route of routes) {
    if (!route.allow_cloud) continue;
    for (const ref of route.models) {
      const m = models.find(
        (x) => x.provider_id === ref.provider_id && x.model === ref.model,
      );
      if (m?.locality === "cloud") names.add(m.display);
    }
  }
  return [...names].sort();
}

/** Where the badge's link goes, so the user can turn it off from there. */
export const CLOUD_BADGE_LINK = { viewId: "settings-ai", params: { section: "routes" } };

// --------------------------------------------------------------- audit
export interface PromptAuditMetadata {
  request_id: string;
  role: AiRole;
  model: string;
  locality: Locality;
  blocks: number;
  chars: number;
  redactions: number;
  masked: number;
}

/**
 * Behaviour 4. With `ai.audit_prompts` off, only metadata is kept; with it on,
 * the full prompt is stored LOCALLY through a port. There is no branch here
 * that sends anything anywhere — the audit of a prompt is for the person whose
 * machine it is.
 */
export function auditPrompt(
  meta: PromptAuditMetadata,
  blocks: readonly ContentBlock[],
  settings: GuardSettings,
  sink: PromptAuditPort | null,
): PromptAuditMetadata {
  if (settings.audit_prompts && sink) {
    sink.store(
      meta.request_id,
      blocks
        .map((b) => (b.type === "text" ? b.text : serializeDataBlock(b)))
        .join("\n\n"),
    );
  }
  return meta;
}

export function promptMetadata(
  requestId: string, role: AiRole, model: ModelInfo,
  blocks: readonly ContentBlock[], outcome: GuardOutcome,
): PromptAuditMetadata {
  return {
    request_id: requestId,
    role,
    model: model.display,
    locality: model.locality,
    blocks: blocks.length,
    chars: blocks.reduce(
      (n, b) => n + (b.type === "text" ? b.text.length : b.content.length), 0,
    ),
    redactions: outcome.redactions.length,
    masked: outcome.masked,
  };
}
