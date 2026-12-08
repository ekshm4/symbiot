// The `Navigator` service — `01-frontend/01-ui-shell/navigation-and-tabs`,
// behaviour 5: "`Navigator.go(viewId, params)` navigates and records history;
// `Alt+←/→` goes back/forward."
//
// A plain object rather than React state, because `app-feature-interface.md` §1
// hands `Navigator` to every feature module through `AppContext`. A feature
// cannot reach into the shell's hooks, so the history has to live somewhere a
// non-React caller can use.

export interface NavTarget {
  viewId: string;
  /** Deep-link parameters, e.g. `{ ip: "185.220.101.4" }`. */
  params?: Readonly<Record<string, string>>;
}

export interface Navigator {
  go(viewId: string, params?: Record<string, string>): void;
  /** No-ops at the ends of the history rather than throwing. */
  back(): void;
  forward(): void;
  canBack(): boolean;
  canForward(): boolean;
  current(): NavTarget;
  /** Oldest first, including the current entry. */
  entries(): readonly NavTarget[];
  onChange(cb: (t: NavTarget) => void): () => void;
}

export interface NavigatorOptions {
  /** Where the App opens. */
  initial: NavTarget;
  /**
   * Cap on remembered entries. A session left open for a week should not grow
   * an unbounded list; 100 is far more than anyone walks back through.
   */
  limit?: number;
}

export function createNavigator({ initial, limit = 100 }: NavigatorOptions): Navigator {
  let stack: NavTarget[] = [initial];
  let index = 0;
  const listeners = new Set<(t: NavTarget) => void>();

  const announce = () => {
    const now = stack[index]!;
    for (const cb of listeners) cb(now);
  };

  return {
    go(viewId, params) {
      const next: NavTarget = params ? { viewId, params: { ...params } } : { viewId };
      // Navigating after going back DISCARDS the forward entries, the way a
      // browser does. Keeping them would offer a "forward" that jumps to a
      // screen the user never came from, which reads as a bug.
      stack = [...stack.slice(0, index + 1), next];
      if (stack.length > limit) stack = stack.slice(stack.length - limit);
      index = stack.length - 1;
      announce();
    },

    back() {
      if (index === 0) return;
      index -= 1;
      announce();
    },

    forward() {
      if (index >= stack.length - 1) return;
      index += 1;
      announce();
    },

    canBack: () => index > 0,
    canForward: () => index < stack.length - 1,
    current: () => stack[index]!,
    entries: () => [...stack],

    onChange(cb) {
      listeners.add(cb);
      return () => listeners.delete(cb);
    },
  };
}

/**
 * The view the window should open on, from `#view=<id>`.
 *
 * A deep link is what makes a screen referenceable — in a bug report, in a
 * note to yourself, in a command palette result. The hash rather than the
 * path because the App is a file:// bundle inside Tauri, where a path means
 * nothing.
 *
 * An unknown id is not rejected here: the shell already falls back to its
 * first view when the active id matches nothing, and duplicating that
 * decision in two places is how the two come to disagree.
 */
export function initialView(fallback = "home", hash?: string): string {
  const h = hash ?? (typeof location === "undefined" ? "" : location.hash);
  const m = /[#&]view=([A-Za-z0-9_-]+)/.exec(h);
  return m ? m[1] : fallback;
}
