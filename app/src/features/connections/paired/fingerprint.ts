// Fingerprint grouping and the staleness hint — paired-devices-ui behaviours 1
// and 6.
//
// Both are pure, and behaviour 6's test is a unit test, because "not seen for
// 90 days" is the kind of boundary a render test cannot see. A view showing the
// hint on every row looks identical to a view showing it on the right ones.

import { relativeTime } from "../../user-layer/plain/format";

/** Behaviour 1: "fingerprint in groups of four". */
export const FINGERPRINT_GROUP = 4;

/**
 * Groups a fingerprint for reading.
 *
 * The input is REMOTE (P5) and is NOT validated into hex or truncated here.
 * Dropping characters the App did not expect would show the user a fingerprint
 * that differs from the one `symbiot pair` printed on the other machine, and
 * comparing those two strings by eye is the entire security value of showing a
 * fingerprint at all. So every character survives; only spaces are added.
 */
export function groupFingerprint(fingerprint: string): string {
  const groups: string[] = [];
  for (let i = 0; i < fingerprint.length; i += FINGERPRINT_GROUP) {
    groups.push(fingerprint.slice(i, i + FINGERPRINT_GROUP));
  }
  return groups.join(" ");
}

/** Behaviour 6: "Clients not seen for 90 days". */
export const STALE_AFTER_DAYS = 90;
const DAY_MS = 24 * 60 * 60 * 1000;

/** Behaviour 6's exact wording. */
export const STALE_HINT = "not seen for 3 months";

/**
 * Behaviour 6's hint, or null when there is nothing to hint at.
 *
 * null for a client that has NEVER connected, deliberately. "not seen for 3
 * months" implies it was seen once; a pairing created yesterday that has never
 * been used is a different fact, and the view says so in the last-seen column
 * instead. Returning the hint for a null `lastSeenAt` would also make the hint
 * fire on a brand-new pairing, which is the opposite of what it is for.
 */
export function lastSeenHint(lastSeenAt: string | null, nowMs: number): string | null {
  if (lastSeenAt === null) return null;
  const t = Date.parse(lastSeenAt);
  if (Number.isNaN(t)) return null;
  return nowMs - t >= STALE_AFTER_DAYS * DAY_MS ? STALE_HINT : null;
}

/** The last-seen column's text. Separate from the hint: see `lastSeenHint`. */
export function lastSeenText(lastSeenAt: string | null, nowMs: number): string {
  if (lastSeenAt === null) return "never connected";
  return relativeTime(lastSeenAt, nowMs);
}
