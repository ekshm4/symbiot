// The buffering and display-rate rules behind `event-stream-view` behaviours
// 1, 4 and 5. Kept out of the component because they are the part that can be
// wrong in ways a render test would not notice.

import type { SymbiotEvent } from "../../contracts/types";

/** Behaviour 4: "keeps buffering (up to 10,000)". */
export const BUFFER_MAX = 10_000;

export interface StreamBufferState {
  /** Rows currently rendered, newest first. */
  visible: SymbiotEvent[];
  /** Held back while paused, newest first. */
  held: SymbiotEvent[];
  paused: boolean;
  /**
   * Behaviour 5: dropped counts come FROM THE SUBSCRIPTION — these are events
   * the Agent never delivered, shown as "<n> events skipped for display".
   * Distinct from `overflowed`.
   */
  droppedBySubscription: number;
  /**
   * Events discarded because the 10,000 buffer was full while paused. The spec
   * caps the buffer but does not say what happens at the cap; dropping the
   * OLDEST held events and counting them is the choice made here, because the
   * alternative — dropping the newest — hides what just happened, which is the
   * reason someone paused.
   */
  overflowed: number;
  /** Cap on rendered rows, so the DOM cannot grow without bound. */
  visibleMax: number;
}

export function createBuffer(visibleMax = 500): StreamBufferState {
  return {
    visible: [], held: [], paused: false,
    droppedBySubscription: 0, overflowed: 0, visibleMax,
  };
}

/** A batch from the subscription, with the subscription's own dropped count. */
export function receive(
  s: StreamBufferState,
  batch: SymbiotEvent[],
  dropped: number,
): StreamBufferState {
  const next: StreamBufferState = { ...s, droppedBySubscription: dropped };
  const incoming = [...batch].reverse(); // newest first

  if (s.paused) {
    const held = [...incoming, ...s.held];
    const overflow = Math.max(0, held.length - BUFFER_MAX);
    return {
      ...next,
      held: overflow > 0 ? held.slice(0, BUFFER_MAX) : held,
      overflowed: s.overflowed + overflow,
    };
  }
  const visible = [...incoming, ...s.visible].slice(0, s.visibleMax);
  return { ...next, visible };
}

/** Behaviour 4: pausing freezes rendering but keeps buffering. */
export function pause(s: StreamBufferState): StreamBufferState {
  return { ...s, paused: true };
}

/** Behaviour 4's "<n> new" button: flush what was held into view. */
export function resume(s: StreamBufferState): StreamBufferState {
  const visible = [...s.held, ...s.visible].slice(0, s.visibleMax);
  return { ...s, paused: false, held: [], visible, overflowed: 0 };
}

export function newCount(s: StreamBufferState): number {
  return s.held.length;
}

/**
 * Behaviour 1: "visually adding at most one row per `ui.event_rate_sec` while
 * the table view shows everything."
 *
 * So there are two readers of one stream: a human-paced one and a complete one.
 * This returns how many of the newest rows the paced view may show, given how
 * long it has been since it last added one. The table uses `visible` directly.
 */
export function pacedSlice(
  s: StreamBufferState,
  elapsedMs: number,
  eventRateSec: number,
): SymbiotEvent[] {
  if (eventRateSec <= 0) return s.visible;
  const allowance = Math.floor(elapsedMs / (eventRateSec * 1000));
  return s.visible.slice(0, Math.max(1, allowance));
}
