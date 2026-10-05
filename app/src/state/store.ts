// Root store and slice mounting — `01-frontend/01-ui-shell/ui-state-architecture`.
//
// Zustand with the slice pattern (its tech spec). Feature modules each export a
// `SliceDef`; the store mounts each under its `name` and exposes nothing else.
//
// Behaviour 1: duplicate slice names fail AT STARTUP, naming both feature ids.
// Behaviour 2/3: other code reads a slice only through its exported selectors,
//   so renaming an internal field touches one feature folder.
// Behaviour 4: components subscribe with selectors, so an unrelated slice
//   update causes no re-render.
// Behaviour 5: in development builds each slice is visible in Redux DevTools.

import { createStore, type StoreApi } from "zustand/vanilla";
import { devtools } from "zustand/middleware";

/** What a feature module contributes to the store. */
export interface SliceDef<S = unknown> {
  /** Mount point in the root state. Must be unique across features. */
  name: string;
  /** The feature that owns it, used in the duplicate-name error. */
  feature: string;
  /** Initial state for this slice. */
  initial: S;
  /**
   * The only sanctioned way to read this slice from elsewhere. Keys are
   * selector names, values take the slice's own state.
   */
  selectors?: Record<string, (s: S) => unknown>;
}

export type RootState = Record<string, unknown>;

export interface SliceHandle<S> {
  name: string;
  get(): S;
  set(patch: Partial<S> | ((s: S) => Partial<S>)): void;
  /** Replace wholesale; used by reducers that rebuild their own state. */
  replace(next: S): void;
}

export class DuplicateSliceError extends Error {
  constructor(
    readonly sliceName: string,
    readonly firstFeature: string,
    readonly secondFeature: string,
  ) {
    super(
      `two features both mount a slice named "${sliceName}": ` +
        `"${firstFeature}" and "${secondFeature}". Slice names must be unique.`,
    );
    this.name = "DuplicateSliceError";
  }
}

export interface Store {
  readonly api: StoreApi<RootState>;
  /** Mount a slice. Throws DuplicateSliceError on a repeated name. */
  mount<S>(def: SliceDef<S>): SliceHandle<S>;
  /** Which feature owns a mounted slice. */
  ownerOf(name: string): string | undefined;
  mountedNames(): string[];
  getState(): RootState;
  subscribe(listener: (s: RootState, prev: RootState) => void): () => void;
  /** Selectors registered by a slice, namespaced `<slice>.<selector>`. */
  selector<T = unknown>(path: string): (root: RootState) => T;
}

export interface CreateStoreOptions {
  /** Defaults to import.meta.env?.DEV; devtools attach only in development. */
  dev?: boolean;
  name?: string;
}

export function createAppStore(opts: CreateStoreOptions = {}): Store {
  const dev =
    opts.dev ??
    // Vite sets this; in Node tests it is undefined, so default to false and
    // let tests ask for devtools explicitly.
    Boolean((import.meta as { env?: { DEV?: boolean } }).env?.DEV);

  const init = () => ({}) as RootState;
  const api: StoreApi<RootState> = dev
    ? (createStore(devtools(init, { name: opts.name ?? "symbiot" })) as StoreApi<RootState>)
    : createStore(init);

  const owners = new Map<string, string>();
  const selectors = new Map<string, (root: RootState) => unknown>();

  const store: Store = {
    api,

    mount<S>(def: SliceDef<S>): SliceHandle<S> {
      const existing = owners.get(def.name);
      if (existing !== undefined) {
        // Behaviour 1: fail at startup, and name BOTH features — an error that
        // says only "duplicate slice" leaves you grepping for the other one.
        throw new DuplicateSliceError(def.name, existing, def.feature);
      }
      owners.set(def.name, def.feature);
      api.setState((s) => ({ ...s, [def.name]: def.initial }), false);

      for (const [key, fn] of Object.entries(def.selectors ?? {})) {
        selectors.set(`${def.name}.${key}`, (root: RootState) =>
          fn(root[def.name] as S),
        );
      }

      const get = () => api.getState()[def.name] as S;
      return {
        name: def.name,
        get,
        set(patch) {
          const cur = get();
          const next =
            typeof patch === "function"
              ? (patch as (s: S) => Partial<S>)(cur)
              : patch;
          api.setState(
            (s) => ({ ...s, [def.name]: { ...(cur as object), ...(next as object) } }),
            false,
          );
        },
        replace(next) {
          api.setState((s) => ({ ...s, [def.name]: next }), false);
        },
      };
    },

    ownerOf: (name) => owners.get(name),
    mountedNames: () => [...owners.keys()],
    getState: () => api.getState(),
    subscribe: (listener) => api.subscribe(listener),

    selector<T>(path: string) {
      const fn = selectors.get(path);
      if (!fn) {
        // Behaviour 2: reads go through registered selectors. Asking for one
        // that does not exist is a programming error, not an empty result.
        throw new Error(
          `no selector "${path}". Registered: ${[...selectors.keys()].join(", ") || "none"}`,
        );
      }
      return fn as (root: RootState) => T;
    },
  };

  return store;
}
