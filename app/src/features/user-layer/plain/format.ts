// `01-frontend/03-user-layer/plain-summaries`, behaviours 1-5.
//
// Behaviour 5 says these are PURE functions. That is why `relativeTime` takes
// `nowMs` as an argument instead of reading the clock: a helper that consults
// `Date.now()` can only be tested for its boundaries by faking global time,
// and a test that fakes global time passes or fails for reasons that have
// nothing to do with the helper. The cost is that every caller must thread a
// clock down; that cost is the point.
//
// These are the `formatPlain` helpers `SECTION.md` promises to other sections,
// so their names and return shapes are part of this section's surface.

import type { AlertCategory } from "../types";
import { ALERT_CATEGORIES } from "../types";

/**
 * What rule-format.md §5 leaves in a summary when a template field was
 * missing: "Missing template fields render as `unknown` — never as blank."
 * Behaviour 4 is about turning that token into a sentence.
 */
export const UNKNOWN_TOKEN = "unknown";

/** `03-agent/02-capture-core/redaction`'s mask, as it reaches the webview. */
export const REDACTION_MASK = "••• redacted •••";

// ---------------------------------------------------------------- behaviour 4

/**
 * Behaviour 4: "an unknown <thing>" rather than a bare "unknown". Always "an",
 * because the article attaches to "unknown", which begins with a vowel sound
 * whatever the noun after it is.
 */
export function unknownThing(thing: string): string {
  return `an unknown ${thing}`;
}

/**
 * A value, or behaviour 4's wording when there is no value. The `unknown`
 * token is treated as absence, because that is what rule-format.md §5 means by
 * it — rendering it verbatim would show a non-coder the word the template
 * failed on.
 */
export function orUnknown(
  value: string | null | undefined,
  thing: string,
): string {
  const v = value?.trim();
  if (!v || v === UNKNOWN_TOKEN) return unknownThing(thing);
  return v;
}

function escapeForRegExp(s: string): string {
  return s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

/**
 * Behaviour 4 applied to a whole sentence: the Agent fills `summary.what` from
 * a template, so the token arrives mid-sentence ("unknown sent data to a
 * server in Bulgaria.") and has to come out grammatical.
 *
 * Three cases are handled, and getting any of them wrong produces text a user
 * will read: an already-spelled-out "an unknown program" must not be doubled;
 * "unknown program" must not become "an unknown program program"; and a token
 * at the start of a sentence must be capitalised, because "an unknown program
 * sent data" mid-paragraph is fine and at a sentence start it is not.
 */
export function fillUnknowns(text: string, thing = "program"): string {
  const token = /(^|[^A-Za-z0-9_])unknown(?![A-Za-z0-9_])/g;
  const nounAhead = new RegExp(`^\\s+${escapeForRegExp(thing)}\\b`, "i");

  const filled = text.replace(token, (whole: string, before: string, offset: number) => {
    const head = text.slice(0, offset + before.length);
    // Already written out by the rule author: leave their wording alone.
    if (/\b(an|a|the)\s+$/i.test(head)) return whole;
    const tail = text.slice(offset + whole.length);
    const noun = nounAhead.test(tail) ? "" : ` ${thing}`;
    return `${before}an unknown${noun}`;
  });

  // Only sentence-initial "an unknown" is touched; a blanket capitaliser would
  // also "fix" words the Agent deliberately lower-cased, such as a file name.
  return filled.replace(
    /(^|[.!?]\s+)an unknown/g,
    (_m, lead: string) => `${lead}An unknown`,
  );
}

// ---------------------------------------------------------------- behaviour 1

/**
 * Behaviour 1's map: `.desktop` `Exec` basename -> `Name`. Built on the Rust
 * side (`src-tauri/src/desktop_entries.rs` in the tech spec) and passed in, so
 * these helpers stay pure and the webview never reads the filesystem (P1).
 */
export type AppNameMap = Readonly<Record<string, string>>;

/**
 * Behaviour 1: a friendly app name when one is known, the raw name otherwise.
 *
 * It deliberately does NOT prettify an unknown name. ".sysupd" title-cased to
 * ".Sysupd" would read as a product someone installed, which is the opposite
 * of what an alert about a hidden program needs to convey.
 */
export function friendlyProcessName(
  name: string | undefined | null,
  apps: AppNameMap = {},
): string {
  const raw = name?.trim();
  if (!raw || raw === UNKNOWN_TOKEN) return unknownThing("program");
  return apps[raw] ?? apps[basename(raw)] ?? raw;
}

function basename(path: string): string {
  const cut = path.lastIndexOf("/");
  return cut === -1 ? path : path.slice(cut + 1);
}

/** The Pro / technical-line form: the real name and pid, exactly (guide §9). */
export function technicalProcess(process?: {
  name?: string;
  executable?: string;
  pid?: number;
}): string {
  if (!process) return "";
  const who = process.executable ?? process.name ?? UNKNOWN_TOKEN;
  return process.pid === undefined ? who : `${who} (pid ${process.pid})`;
}

// ---------------------------------------------------------------- behaviour 2

export interface DestinationLike {
  ip?: string;
  port?: number;
  domain?: string;
  geo?: { country_iso_code?: string; city_name?: string };
}

/**
 * ISO 3166-1 alpha-2 -> English country name, via the runtime's own ICU data.
 * The locale is pinned to "en" so the helper stays deterministic: taking the
 * user's locale here would make the same alert read differently on two
 * machines and make this function untestable.
 */
const REGION_NAMES = (() => {
  try {
    return new Intl.DisplayNames(["en"], { type: "region" });
  } catch {
    // A runtime built without region data is not a reason to crash a card.
    return null;
  }
})();

function countryName(iso: string | undefined): string | null {
  const code = iso?.trim().toUpperCase();
  if (!code || code.length !== 2) return null;
  const name = REGION_NAMES?.of(code) ?? code;
  // For a code it does not know, `of()` either echoes the code back or returns
  // CLDR's "Unknown Region" placeholder. Both must be treated as absent:
  // "a server in ZZ" reads like a country, and "a server in Unknown Region"
  // reads like a bug. Behaviour 2's own fallback is the honest answer.
  if (name === code || /^unknown/i.test(name)) return null;
  return name;
}

/**
 * Behaviour 2: "a server in <city>, <country>" when geo exists, else "an
 * unknown server". The IP never appears here — it belongs in the technical
 * line (guide rule 3).
 */
export function friendlyDestination(dest?: DestinationLike): string {
  const city = dest?.geo?.city_name?.trim();
  const country = countryName(dest?.geo?.country_iso_code);
  if (city && country) return `a server in ${city}, ${country}`;
  if (country) return `a server in ${country}`;
  if (city) return `a server in ${city}`;
  return unknownThing("server");
}

/** Behaviour 2's technical line: the precise address, nothing softened. */
export function technicalDestination(dest?: DestinationLike): string {
  if (!dest) return "";
  const host = dest.ip ?? dest.domain;
  if (!host) return "";
  return dest.port === undefined ? host : `${host}:${dest.port}`;
}

// ---------------------------------------------------------------- behaviour 3

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

/**
 * Behaviour 3: relative time. `nowMs` is required — see the file header.
 *
 * A timestamp in the future reads as "just now" rather than "in 3 minutes":
 * clock skew between the Agent's monotonic ULID clock and the webview's wall
 * clock is normal, and "in 3 minutes" would make a user doubt the whole view.
 */
export function relativeTime(iso: string, nowMs: number): string {
  const t = Date.parse(iso);
  if (Number.isNaN(t)) return unknownThing("time");

  const ago = nowMs - t;
  if (ago < 45_000) return "just now";
  if (ago < 90_000) return "1 min ago";
  if (ago < HOUR) return `${Math.round(ago / MINUTE)} min ago`;
  if (ago < 2 * HOUR) return "1 hour ago";
  if (ago < DAY) return `${Math.floor(ago / HOUR)} hours ago`;
  if (ago < 2 * DAY) return "yesterday";
  return `${Math.floor(ago / DAY)} days ago`;
}

/**
 * Behaviour 3's "exact time on hover/Pro". Rendered in UTC, as the event
 * carries it, and labelled UTC: silently converting to the browser's zone
 * would make the App's timestamps disagree with the Agent's logs and with
 * `symbiot events tail`.
 */
export function exactTime(iso: string): string {
  const t = Date.parse(iso);
  if (Number.isNaN(t)) return unknownThing("time");
  return `${new Date(t).toISOString().slice(0, 19).replace("T", " ")} UTC`;
}

// ---------------------------------------------------------------- behaviour 5

/**
 * The word-swap table in `plain-language-guide.md`, one entry per alert
 * category. Typed as a total `Record`, so adding a category to
 * `ALERT_CATEGORIES` without wording for it does not compile.
 */
const CATEGORY_PLAIN: Record<AlertCategory, string> = {
  malware: "a program known to be harmful",
  exfiltration: "sending your data out",
  c2: "checking in with a remote controller",
  persistence: "set itself up to run again later",
  privilege: "tried to get admin powers",
  credential_exposure: "a password or key that others can read",
  vulnerability: "a known security hole",
  misconfiguration: "a setting that leaves this machine open",
  integrity: "a file that was changed",
  privacy: "something watching or listening",
  device: "a device that was plugged in or switched on",
  anomaly: "something this machine does not normally do",
  policy: "a rule you set being broken",
  other: "something worth a look",
};

/**
 * Behaviour 5 with the guide's word swaps: never show a non-coder the raw
 * category word. "exfiltration" is the exact jargon the guide forbids.
 *
 * It THROWS on a category it has no wording for rather than echoing the raw
 * value. alert-schema freezes the list, so an unmapped category is a contract
 * violation; echoing it would ship the jargon to the person this whole spec
 * exists to protect, and nothing would notice.
 */
export function plainCategory(category: string): string {
  const plain = (CATEGORY_PLAIN as Record<string, string | undefined>)[category];
  if (plain === undefined) {
    throw new Error(
      `no plain wording for alert category "${category}"; add it to ` +
        `CATEGORY_PLAIN in features/user-layer/plain/format.ts. Known: ` +
        ALERT_CATEGORIES.join(", "),
    );
  }
  return plain;
}
