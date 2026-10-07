// The `SettingsStore` service — `app-feature-interface.md` §1 lists it as owned
// by `01-frontend/01-ui-shell`. It is the App's `~/.config/symbiot/app.toml`
// (`config-schema.md` §2) as far as the webview is concerned.
//
// Keys are the dotted TOML paths, not invented names, so that what a screen
// reads and what a user can edit by hand are the same thing.

export interface SettingsStore {
  get<T>(key: string): T | undefined;
  set<T>(key: string, value: T): void;
  onChange(cb: (key: string) => void): () => void;
}

/** The keys this section owns. Spelled once so a typo cannot drift. */
export const SETTING = {
  theme: "ui.theme",
  viewMode: "ui.view_mode",
  motion: "ui.motion",
  closeToTray: "ui.close_to_tray",
  assistantShortcut: "ui.assistant.shortcut",
  assistantWidthPx: "ui.assistant.width_px",
} as const;

/**
 * Defaults from `config-schema.md` §2 and the specs' Settings tables. A missing
 * key must resolve to the documented default rather than to undefined: a screen
 * that renders differently on a fresh install than after the first save is a
 * bug nobody reproduces.
 */
export const SETTING_DEFAULTS: Readonly<Record<string, unknown>> = {
  [SETTING.theme]: "dark",
  [SETTING.viewMode]: "simple",
  [SETTING.motion]: true,
  [SETTING.closeToTray]: true,
  [SETTING.assistantShortcut]: "Ctrl+J",
  [SETTING.assistantWidthPx]: 420,
};

export function settingOr<T>(settings: SettingsStore, key: string): T {
  const stored = settings.get<T>(key);
  return stored === undefined ? (SETTING_DEFAULTS[key] as T) : stored;
}

export interface MemorySettings extends SettingsStore {
  /** Every write in order, for tests that must prove a setting was persisted. */
  readonly writes: readonly { key: string; value: unknown }[];
}

/** An in-memory store for tests and for browser dev with no Tauri side. */
export function createMemorySettings(
  initial: Record<string, unknown> = {},
): MemorySettings {
  const values = new Map<string, unknown>(Object.entries(initial));
  const writes: { key: string; value: unknown }[] = [];
  const listeners = new Set<(key: string) => void>();

  return {
    writes,
    get<T>(key: string) {
      return values.has(key) ? (values.get(key) as T) : undefined;
    },
    set<T>(key: string, value: T) {
      values.set(key, value);
      writes.push({ key, value });
      for (const cb of listeners) cb(key);
    },
    onChange(cb) {
      listeners.add(cb);
      return () => listeners.delete(cb);
    },
  };
}
