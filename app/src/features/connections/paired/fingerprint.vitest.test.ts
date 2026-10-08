// paired-devices-ui behaviour 6 — the `stale_hint` test `tech.md` names
// (type: unit). The fingerprint grouping from behaviour 1 is here too, since it
// is the other pure helper in this spec and its boundary cases are invisible
// in a render.

import { describe, it, expect } from "vitest";
import {
  groupFingerprint,
  lastSeenHint,
  lastSeenText,
  STALE_AFTER_DAYS,
  STALE_HINT,
} from "./fingerprint";
import { NOW_MS } from "../fixtures";

const DAY = 24 * 60 * 60 * 1000;
const iso = (ms: number) => new Date(ms).toISOString();

describe("stale_hint", () => {
  it("hints once a client has not been seen for 90 days", () => {
    expect(STALE_AFTER_DAYS).toBe(90);
    expect(lastSeenHint(iso(NOW_MS - 120 * DAY), NOW_MS)).toBe(STALE_HINT);
    expect(lastSeenHint(iso(NOW_MS - 90 * DAY), NOW_MS)).toBe(STALE_HINT);
  });

  it("stays quiet for a client seen recently", () => {
    // The absence half. Without it, a helper returning the hint unconditionally
    // would pass every assertion above, and every row in the table would read
    // "not seen for 3 months" — including the device being used right now.
    expect(lastSeenHint(iso(NOW_MS), NOW_MS)).toBeNull();
    expect(lastSeenHint(iso(NOW_MS - DAY), NOW_MS)).toBeNull();
    expect(lastSeenHint(iso(NOW_MS - 89 * DAY), NOW_MS)).toBeNull();
    // One day either side of the boundary, so the comparison cannot be a
    // greater-than against the wrong unit.
    expect(lastSeenHint(iso(NOW_MS - 89.5 * DAY), NOW_MS)).toBeNull();
    expect(lastSeenHint(iso(NOW_MS - 90.5 * DAY), NOW_MS)).toBe(STALE_HINT);
  });

  it("does not claim a never-connected pairing was seen three months ago", () => {
    // A pairing created yesterday and never used is a different fact from one
    // that went quiet in July. Saying "not seen for 3 months" about a pairing
    // made this week is simply false.
    expect(lastSeenHint(null, NOW_MS)).toBeNull();
    expect(lastSeenText(null, NOW_MS)).toBe("never connected");
    expect(lastSeenText(null, NOW_MS)).not.toContain("ago");
  });

  it("says nothing rather than guessing when the timestamp is unreadable", () => {
    expect(lastSeenHint("not a date", NOW_MS)).toBeNull();
    expect(lastSeenHint("", NOW_MS)).toBeNull();
  });

  it("describes a recent last-seen in words", () => {
    expect(lastSeenText(iso(NOW_MS - 5 * 60 * 1000), NOW_MS)).toBe("5 min ago");
    expect(lastSeenText(iso(NOW_MS - 3 * DAY), NOW_MS)).toBe("3 days ago");
  });
});

describe("fingerprint grouping", () => {
  it("groups in fours", () => {
    expect(groupFingerprint("a1b2c3d4e5f60718")).toBe("a1b2 c3d4 e5f6 0718");
  });

  it("keeps a trailing partial group rather than dropping it", () => {
    // Truncating would show a fingerprint that differs from the one printed by
    // `symbiot pair` on the other machine, and comparing those two strings by
    // eye is the entire reason a fingerprint is on screen.
    expect(groupFingerprint("a1b2c3")).toBe("a1b2 c3");
    expect(groupFingerprint("a")).toBe("a");
    expect(groupFingerprint("")).toBe("");
    expect(groupFingerprint("a1b2c3d4e")).toBe("a1b2 c3d4 e");
  });

  it("changes nothing but the spacing", () => {
    // No space in the input, so stripping the spaces back out recovers it
    // exactly. Every character survives: a helper that silently dropped what it
    // did not recognise would make two different keys look identical on screen,
    // which is the one thing a fingerprint must never do.
    const hostile = '<img/src=x>"&';
    expect(groupFingerprint(hostile).replace(/ /g, "")).toBe(hostile);
    expect(groupFingerprint("A1B2c3d4").replace(/ /g, "")).toBe("A1B2c3d4");
  });
});
