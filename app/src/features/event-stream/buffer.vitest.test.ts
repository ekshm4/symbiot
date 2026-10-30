// event-stream-view behaviours 1, 4 and 5 — the buffer rules.

import { describe, it, expect } from "vitest";
import {
  BUFFER_MAX, createBuffer, newCount, pacedSlice, pause, receive, resume,
} from "./buffer";
import type { SymbiotEvent } from "../../contracts/types";

function ev(seq: number): SymbiotEvent {
  return {
    schema: { version: "1.0" },
    "@timestamp": "2026-10-05T08:00:00.000000Z",
    event: {
      id: `id-${seq}`, ingested: "2026-10-05T08:00:00.002000Z", kind: "event",
      category: "process", type: "start", action: "exec", outcome: "success",
      module: "capture.process", sequence: seq,
    },
    agent: { id: "a", version: "0.1.0" },
    host: { hostname: "h" },
    symbiot: { redactions: [] },
  };
}
const batch = (from: number, n: number) =>
  Array.from({ length: n }, (_, i) => ev(from + i));

describe("receive", () => {
  it("puts the newest event first", () => {
    const s = receive(createBuffer(), batch(1, 3), 0);
    expect(s.visible.map((e) => e.event.sequence)).toEqual([3, 2, 1]);
  });

  it("caps rendered rows so the DOM cannot grow without bound", () => {
    const s = receive(createBuffer(10), batch(1, 50), 0);
    expect(s.visible).toHaveLength(10);
    expect(s.visible[0].event.sequence).toBe(50);
  });

  it("records the subscription's dropped count (behaviour 5)", () => {
    const s = receive(createBuffer(), batch(1, 2), 17);
    expect(s.droppedBySubscription).toBe(17);
  });
});

describe("pause and resume (behaviour 4)", () => {
  it("freezes rendering but keeps buffering", () => {
    let s = receive(createBuffer(), batch(1, 2), 0);
    s = pause(s);
    s = receive(s, batch(3, 5), 0);
    expect(s.visible.map((e) => e.event.sequence)).toEqual([2, 1]);
    expect(newCount(s)).toBe(5);
  });

  it("flushes held events, newest first, on resume", () => {
    let s = pause(receive(createBuffer(), batch(1, 1), 0));
    s = receive(s, batch(2, 3), 0);
    s = resume(s);
    expect(s.paused).toBe(false);
    expect(newCount(s)).toBe(0);
    expect(s.visible.map((e) => e.event.sequence)).toEqual([4, 3, 2, 1]);
  });

  it("buffers up to 10,000 and no further", () => {
    let s = pause(createBuffer());
    s = receive(s, batch(1, BUFFER_MAX + 250), 0);
    expect(newCount(s)).toBe(BUFFER_MAX);
    expect(s.overflowed).toBe(250);
  });

  it("discards the OLDEST held events at the cap, not the newest", () => {
    // The newest are why someone paused; dropping those would hide the thing
    // they stopped to look at.
    let s = pause(createBuffer());
    s = receive(s, batch(1, BUFFER_MAX + 10), 0);
    const seqs = s.held.map((e) => e.event.sequence);
    expect(seqs[0]).toBe(BUFFER_MAX + 10);         // newest kept
    expect(Math.min(...seqs)).toBe(11);            // oldest ten gone
  });

  it("clears the overflow note once resumed", () => {
    let s = pause(createBuffer());
    s = receive(s, batch(1, BUFFER_MAX + 5), 0);
    expect(s.overflowed).toBe(5);
    expect(resume(s).overflowed).toBe(0);
  });
});

describe("pacedSlice (behaviour 1)", () => {
  it("adds at most one row per ui.event_rate_sec", () => {
    const s = receive(createBuffer(), batch(1, 100), 0);
    expect(pacedSlice(s, 0, 1)).toHaveLength(1);
    expect(pacedSlice(s, 3000, 1)).toHaveLength(3);
    expect(pacedSlice(s, 3000, 3)).toHaveLength(1);
  });

  it("shows everything when pacing is off", () => {
    const s = receive(createBuffer(), batch(1, 100), 0);
    expect(pacedSlice(s, 0, 0)).toHaveLength(100);
  });
});
