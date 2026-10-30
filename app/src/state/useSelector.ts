// Typed selector hook — `ui-state-architecture` behaviour 4.
//
// Components subscribe through a selector, so a slice they do not read cannot
// re-render them. `useSyncExternalStore` with a memoised selector result is what
// makes that true; subscribing to the whole root state would not.

import { useCallback, useDebugValue, useRef, useSyncExternalStore } from "react";
import type { RootState, Store } from "./store";

export function makeUseSelector(store: Store) {
  return function useSelector<T>(
    select: (s: RootState) => T,
    isEqual: (a: T, b: T) => boolean = Object.is,
  ): T {
    const last = useRef<{ value: T } | null>(null);

    const getSnapshot = useCallback(() => {
      const next = select(store.getState());
      if (last.current && isEqual(last.current.value, next)) {
        // Returning the identical reference is what stops the re-render.
        return last.current.value;
      }
      last.current = { value: next };
      return next;
    }, [select, isEqual]);

    const value = useSyncExternalStore(
      useCallback((cb: () => void) => store.subscribe(cb), []),
      getSnapshot,
      getSnapshot,
    );
    useDebugValue(value);
    return value;
  };
}

/** Read a slice's registered selector by `<slice>.<name>` path. */
export function makeUseSliceSelector(store: Store) {
  const useSelector = makeUseSelector(store);
  return function useSliceSelector<T>(path: string): T {
    const fn = store.selector<T>(path);
    return useSelector(fn);
  };
}
