// Motion the stylesheet cannot do on its own: keeping a surface mounted long
// enough to leave.
//
// CSS can animate an exit, but React unmounts the element the instant the
// state says it is gone, so the exit keyframes never get a frame. This is the
// small amount of state that buys them one — nothing more. There is no
// animation library here and no spring: a dialog dismissal is a state change,
// not a gesture, and §4's springs are for things a finger is on.

import { useCallback, useEffect, useRef, useState } from "react";

/**
 * Must equal `--dur-exit` in ui/tokens.css (the design's release duration).
 *
 * They are one value in two languages. If the timer is shorter the surface
 * vanishes mid-animation (a flicker that looks like a render bug and cannot be
 * debugged from either file alone); if it is longer the user waits on nothing.
 * `motion_ms_matches_the_stylesheet` reads both and fails on drift.
 */
export const EXIT_MS = 200;

/**
 * Whether motion is on, reading BOTH switches the App honours: its own
 * `ui.motion` setting (written to `data-motion` on the root by ThemeService)
 * and the OS preference. Either one off means off — a user who asked for calm
 * in either place asked once.
 */
export function motionEnabled(): boolean {
  if (typeof document === "undefined") return false;
  if (document.documentElement.getAttribute("data-motion") === "off") return false;
  try {
    return !window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  } catch {
    // jsdom without matchMedia, and any browser that throws on an unknown
    // feature query. Motion is the default, not the error case.
    return true;
  }
}

/**
 * §7: let a surface leave the way it came.
 *
 * Returns `leaving` — put `dematerialize` on the element while it is true —
 * and `dismiss`, which starts the exit and calls `onDone` once it has played.
 *
 * `onDone` fires from a TIMER, not from `animationend`. tokens.css kills
 * animation outright under reduced motion (`animation: none !important`), and
 * an animation that never runs never ends: an `animationend` listener would
 * leave the dialog on screen forever for exactly the users least able to work
 * around it. With motion off `dismiss` therefore closes immediately, which is
 * also what that user asked for.
 */
export function useDismiss(onDone: () => void): {
  leaving: boolean;
  dismiss: () => void;
} {
  const [leaving, setLeaving] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const done = useRef(onDone);
  done.current = onDone;

  // A timer that outlives the component calls `onDone` for a surface that is
  // already gone — which, for a confirm dialog, means a second close against
  // a screen the user has moved on from.
  useEffect(
    () => () => {
      if (timer.current) clearTimeout(timer.current);
    },
    [],
  );

  const dismiss = useCallback(() => {
    if (!motionEnabled()) {
      done.current();
      return;
    }
    // Guard against a double click on Close starting two exits: the second
    // timer would fire after the first already closed.
    if (timer.current) return;
    setLeaving(true);
    timer.current = setTimeout(() => done.current(), EXIT_MS);
  }, []);

  return { leaving, dismiss };
}
