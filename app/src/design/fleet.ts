// The fleet: one Agent per machine, one of them on screen.
//
// `AppRuntime` already is "everything about one Agent" — its own snapshot,
// connection, poll timer, backoff, event cursor and subscriptions. So a fleet
// is N of those and a pointer at the active one, not a runtime rewritten to
// hold N connections. Every screen keeps reading ONE snapshot, which is why
// "scope every screen to the selected machine" costs nothing here.
//
// D-005: many Agents, no manager. Nothing in this file tells one Agent about
// another; the list is the App's, and each Agent knows only itself.

import { AppRuntime, type Connection } from "./runtime";
import { LOCAL, machineSub, readMachines, writeMachines, type Agents, type Machine } from "./machines";

/** The machine on screen is worth a fast clock; the rest are not. */
export const FOREGROUND_MS = 3000;
export const BACKGROUND_MS = 15000;

export interface FleetEntry {
  machine: Machine;
  runtime: AppRuntime;
}

/**
 * How long a restored non-local machine gets to answer before the App opens
 * on this machine instead. Long enough for a slow tunnel, short enough that
 * nobody stares at a dead window wondering.
 */
const GRACE_MS = 8000;

export class Fleet {
  private entries = new Map<string, FleetEntry>();
  private order: string[] = [];
  private activeIdValue = LOCAL.id;
  private listeners = new Set<() => void>();
  private file: Agents = { machines: [LOCAL] };

  constructor(
    private make: (m: Machine) => AppRuntime,
    readonly native: boolean,
  ) {}

  /** Load `agents.toml`, start every machine, and open on the saved one. */
  static async open(
    make: (m: Machine) => AppRuntime,
    native: boolean,
  ): Promise<Fleet> {
    const fleet = new Fleet(make, native);
    const file = await readMachines();
    fleet.file = file;
    for (const m of file.machines.length ? file.machines : [LOCAL]) fleet.spawn(m);
    const saved = file.active;
    fleet.activeIdValue = saved && fleet.entries.has(saved) ? saved : LOCAL.id;
    for (const [id, e] of fleet.entries) {
      e.runtime.setPollInterval(id === fleet.activeIdValue ? FOREGROUND_MS : BACKGROUND_MS);
      e.runtime.start();
    }
    // A saved active machine that is not THIS machine may simply be gone —
    // a tunnel that is down, or an Agent someone was testing with. Opening on
    // it and staying there makes the whole window unusable: every screen sits
    // at "Loading…", the terminal input is disabled because there is no Agent,
    // and the only way out is a machine switcher on a screen that never
    // loads. So the restore is provisional until it connects.
    if (fleet.activeIdValue !== LOCAL.id) fleet.watchRestoredActive(fleet.activeIdValue);
    return fleet;
  }

  /**
   * Why the App is not showing the machine that was saved.
   *
   * Empty when nothing fell back. Shown once, next to the machine name, so a
   * silent fallback cannot look like the saved choice being ignored.
   */
  fellBackFrom = "";

  /**
   * Give a restored non-local machine a window to connect in, then come home.
   *
   * `GRACE_MS` rather than a single attempt because a tunnel is often a second
   * or two behind the App, and switching away from a machine that was about to
   * answer would be its own bug.
   */
  private watchRestoredActive(id: string) {
    const entry = this.entries.get(id);
    if (!entry) return;
    setTimeout(() => {
      // Only act if nothing has changed under us: the person may have
      // switched machines themselves, or it may have connected.
      if (this.activeIdValue !== id) return;
      if (entry.runtime.snapshot.connection === "connected") return;
      const why = entry.runtime.snapshot.error;
      this.fellBackFrom =
        `Opened on this machine instead of \`${entry.machine.name}\`, which did not answer.` +
        (why ? ` ${why}` : "");
      this.setActive(LOCAL.id);
      this.publish();
    }, GRACE_MS);
  }

  private spawn(m: Machine): FleetEntry {
    const runtime = this.make(m);
    // What the App will not send, and the name it says when it declines.
    runtime.aiActionsAllowed = m.reach === "local" || m.aiActions === true;
    runtime.machineName = m.name;
    const entry = { machine: m, runtime };
    this.entries.set(m.id, entry);
    if (!this.order.includes(m.id)) this.order.push(m.id);
    return entry;
  }

  onChange = (fn: () => void) => {
    this.listeners.add(fn);
    return () => {
      this.listeners.delete(fn);
    };
  };
  private publish() {
    for (const fn of this.listeners) fn();
  }

  list(): Machine[] {
    return this.order.map((id) => this.entries.get(id)!.machine);
  }
  activeId(): string {
    return this.activeIdValue;
  }
  active(): AppRuntime {
    return (this.entries.get(this.activeIdValue) ?? this.entries.get(LOCAL.id)!).runtime;
  }
  runtimeOf(id: string): AppRuntime | undefined {
    return this.entries.get(id)?.runtime;
  }

  /** What the switcher shows under each name. */
  subFor(id: string): string {
    const e = this.entries.get(id);
    if (!e) return "";
    return machineSub(e.machine, e.runtime.snapshot.connection);
  }

  /**
   * Put another machine on screen.
   *
   * The runtimes keep running either way — a machine you switch away from
   * stays connected, just read less often, so its alert badge is still true
   * when you come back to it.
   */
  setActive(id: string) {
    if (!this.entries.has(id) || id === this.activeIdValue) return;
    this.activeIdValue = id;
    for (const [key, e] of this.entries) {
      e.runtime.setPollInterval(key === id ? FOREGROUND_MS : BACKGROUND_MS);
    }
    void this.persist();
    this.publish();
  }

  async add(m: Machine): Promise<void> {
    if (this.entries.has(m.id)) throw new Error(`There is already a machine called ${m.id}.`);
    if (m.reach !== "local" && !m.socket?.trim()) {
      // Without a path the connection falls back to the local search and the
      // new machine would quietly show this machine's data.
      throw new Error("A machine reached over a tunnel needs its socket path.");
    }
    const entry = this.spawn(m);
    entry.runtime.setPollInterval(BACKGROUND_MS);
    entry.runtime.start();
    await this.persist();
    this.publish();
  }

  async remove(id: string): Promise<void> {
    if (id === LOCAL.id) throw new Error("This machine cannot be removed.");
    const entry = this.entries.get(id);
    if (!entry) return;
    // `stop` disposes the connection, and disposing is what frees the far
    // Agent's subscriptions and closes its socket.
    entry.runtime.stop();
    this.entries.delete(id);
    this.order = this.order.filter((x) => x !== id);
    if (this.activeIdValue === id) this.activeIdValue = LOCAL.id;
    await this.persist();
    this.publish();
  }

  /** Turn this App's AI actions on or off for one machine. */
  async setAiActions(id: string, on: boolean): Promise<void> {
    const entry = this.entries.get(id);
    if (!entry) return;
    entry.machine = { ...entry.machine, aiActions: on };
    entry.runtime.aiActionsAllowed = entry.machine.reach === "local" || on;
    await this.persist();
    this.publish();
  }

  private async persist(): Promise<void> {
    this.file = {
      machines: this.list().filter((m) => m.id !== LOCAL.id),
      active: this.activeIdValue,
    };
    try {
      await writeMachines(this.file);
    } catch {
      // A failed write must not take the window down: the fleet is correct
      // for this session and the next start falls back to the file as it
      // was. The Machines screen reports the failure.
    }
  }

  stop() {
    for (const e of this.entries.values()) e.runtime.stop();
  }
}

/** The default factory: one runtime per machine, over the native transport. */
export function makeRuntime(connectFor: (m: Machine) => () => Promise<Connection | null>, native: boolean) {
  return (m: Machine) => new AppRuntime(connectFor(m), native);
}
