// `AgentDirectory` plus the project grouping — project-switcher behaviours 2,
// 3, 4 and 5.
//
// `SECTION.md` "Provides" promises other sections one service: `AgentDirectory`
// (list, active, onChange). That interface is already in
// `app/src/contracts/types.ts`, so this file implements it and adds the project
// operations on top; other sections keep depending on the contract shape and
// never on the extras.
//
// Everything that can be quietly wrong lives here as a pure function rather
// than inside a component: which machines a selection covers, how an
// aggregated list is tagged, and which machine an action targets. A render test
// cannot tell "merged two machines" from "showed the first machine twice", so
// those answers have to be assertable without a DOM.

import type { AgentClient, AgentDirectory } from "../../contracts/types";
import type {
  ActionTarget,
  Machine,
  Project,
  ProjectUnit,
  Selection,
  Tagged,
} from "./types";

/**
 * The slice of `agents.toml` this section reads and writes
 * (project-switcher behaviour 4: projects "stored in `agents.toml`").
 */
export interface DirectoryFile {
  projects: readonly Project[];
  machines: readonly Machine[];
  /** Behaviour 5: the active selection, restored on the next start. */
  selection: Selection | null;
}

/**
 * The port to `agents.toml`.
 *
 * The webview cannot write that file — it lives beside the Agent config and
 * the Tauri side owns it. So persistence is a port with a memory
 * implementation for tests, and the real one is wired at integration. Keeping
 * it a port is also what makes behaviour 5 testable at all: "persists across
 * restarts" is only provable by building a second directory over the same
 * bytes, which no amount of clicking in one process demonstrates.
 */
export interface DirectoryStorage {
  read(): DirectoryFile | null;
  write(file: DirectoryFile): void;
}

export interface MemoryDirectoryStorage extends DirectoryStorage {
  /** Every write in order, so a test can prove a change was persisted. */
  readonly writes: readonly DirectoryFile[];
}

export function createMemoryDirectoryStorage(
  initial: DirectoryFile | null = null,
): MemoryDirectoryStorage {
  let current = initial;
  const writes: DirectoryFile[] = [];
  return {
    writes,
    read: () => current,
    write(file) {
      current = file;
      writes.push(file);
    },
  };
}

// ---------------------------------------------------------------- pure helpers

/**
 * Behaviour 1: the project summary, "`<n> nodes` or `<n> machines`".
 *
 * An "orchestrated" project reads just "orchestrated" — `SECTION.md`'s
 * "4 VPS · orchestrated" has the count in the NAME, so repeating it in the
 * summary would read "4 VPS · 4 orchestrated".
 */
export function projectSummary(unit: ProjectUnit, count: number): string {
  return unit === "orchestrated" ? "orchestrated" : `${count} ${unit}`;
}

export function machinesOf(
  machines: readonly Machine[],
  projectId: string,
): Machine[] {
  return machines.filter((m) => m.projectId === projectId);
}

/** Which machines a selection covers: one, or a whole project (behaviour 2). */
export function selectedMachines(
  file: DirectoryFile,
  selection: Selection | null,
): Machine[] {
  if (selection === null) return [];
  if (selection.kind === "machine") {
    const one = file.machines.find((m) => m.id === selection.id);
    return one ? [one] : [];
  }
  return machinesOf(file.machines, selection.id);
}

/**
 * Behaviour 2: "selecting a project with several machines enables aggregated
 * mode".
 *
 * SEVERAL, not one. A project holding a single machine behaves exactly like
 * selecting that machine, so nothing gets tagged with a machine name the user
 * has no choice about and no action ever asks "which machine?" when there is
 * only one answer.
 */
export function isAggregated(
  file: DirectoryFile,
  selection: Selection | null,
): boolean {
  return selection?.kind === "project" && machinesOf(file.machines, selection.id).length > 1;
}

/**
 * The aggregation helper the tech spec asks for: "merge + tag by agent id".
 *
 * Items arrive per machine and leave in one list, each carrying the machine it
 * came from. The tag is kept as a separate field rather than spliced into the
 * item, because the item is remote data (P5) and an item that has been
 * rewritten to carry a machine name can no longer be compared with what the
 * Agent actually sent.
 */
export function mergeTagged<T>(
  machines: readonly Machine[],
  itemsFor: (machine: Machine) => readonly T[],
): Tagged<T>[] {
  const out: Tagged<T>[] = [];
  for (const m of machines) {
    for (const item of itemsFor(m)) {
      out.push({ machineId: m.id, machineName: m.name, item });
    }
  }
  return out;
}

/**
 * Behaviour 3: "Plans always target exactly one Agent; in aggregated mode,
 * action buttons ask which machine if ambiguous."
 *
 * `onMachineId` is the machine a row is already tagged with. A row the user
 * clicked carries its own machine, so that case is NOT ambiguous even in
 * aggregated mode — asking there would be a dialog whose answer the user just
 * gave by clicking. Ambiguity is only an action with no row behind it while
 * several machines are selected.
 */
export function actionTarget(
  file: DirectoryFile,
  selection: Selection | null,
  onMachineId?: string | null,
): ActionTarget {
  if (onMachineId) return { resolved: true, machineId: onMachineId };
  const covered = selectedMachines(file, selection);
  if (covered.length === 1) return { resolved: true, machineId: covered[0].id };
  return { resolved: false, choices: covered };
}

// ---------------------------------------------------------------- the directory

/**
 * `AgentDirectory` (the contract) plus the project operations behaviour 4
 * needs. Other sections take the contract type; only this section's own views
 * take `ConnectionsDirectory`.
 */
export interface ConnectionsDirectory extends AgentDirectory {
  /**
   * Narrowed from `AgentDirectory.list(): AgentRef[]`. Other sections take the
   * contract type and see plain `AgentRef`s; this section's own views need the
   * `projectId`, and widening it here would mean casting at every call site.
   */
  list(): Machine[];
  projects(): Project[];
  /** Everything on screen, as one snapshot, so a render cannot tear. */
  snapshot(): DirectoryFile;
  selection(): Selection | null;
  /** Behaviour 2: aggregate a whole project rather than one machine. */
  setAggregated(projectId: string): void;
  createProject(name: string, unit?: ProjectUnit): Project;
  renameProject(projectId: string, name: string): void;
  moveMachine(machineId: string, toProjectId: string): void;
}

export interface CreateDirectoryOptions {
  storage: DirectoryStorage;
  /**
   * The live clients, by Agent id. The directory does not create connections —
   * `02-backend/01-agent-connections` does — so `get` is a lookup into
   * whatever integration has connected.
   */
  clients?: ReadonlyMap<string, AgentClient>;
  /** Only used for ids of projects created at runtime. Injected for tests. */
  newId?: () => string;
}

export const EMPTY_DIRECTORY: DirectoryFile = {
  projects: [],
  machines: [],
  selection: null,
};

export function createDirectory(opts: CreateDirectoryOptions): ConnectionsDirectory {
  // Behaviour 5's whole mechanism: state is READ from storage at construction.
  // An empty file must come back as the empty directory and not as fixture
  // data — a switcher that invents a project on a fresh install points the
  // whole App at a machine that does not exist.
  let file: DirectoryFile = opts.storage.read() ?? EMPTY_DIRECTORY;

  const listeners = new Set<() => void>();
  let nextId = 0;
  const newId = opts.newId ?? (() => `project-${++nextId}`);

  function commit(next: DirectoryFile): void {
    file = next;
    // Written before the listeners run: a listener that re-reads storage has to
    // see what it was just told about, or a view and the file disagree.
    opts.storage.write(next);
    for (const cb of listeners) cb();
  }

  return {
    // --- AgentDirectory (the contract) ---
    list: () => file.machines.map((m) => ({ ...m })),

    /**
     * The contract's `activeId` is a single Agent id. In aggregated mode there
     * is no single active Agent, so this returns null rather than the first
     * machine of the project: a caller that needs one Agent must ask through
     * `actionTarget`, which can say "ambiguous". Returning a plausible-looking
     * id here is how a plan ends up running on a machine nobody chose.
     */
    activeId: () => (file.selection?.kind === "machine" ? file.selection.id : null),

    setActive(id) {
      if (!file.machines.some((m) => m.id === id)) {
        throw new Error(`setActive: no machine with id "${id}"`);
      }
      commit({ ...file, selection: { kind: "machine", id } });
    },

    get: (id) => opts.clients?.get(id) ?? null,

    onChange(cb) {
      listeners.add(cb);
      return () => {
        listeners.delete(cb);
      };
    },

    // --- this section's own ---
    projects: () => file.projects.map((p) => ({ ...p })),
    snapshot: () => file,
    selection: () => file.selection,

    setAggregated(projectId) {
      if (!file.projects.some((p) => p.id === projectId)) {
        throw new Error(`setAggregated: no project with id "${projectId}"`);
      }
      commit({ ...file, selection: { kind: "project", id: projectId } });
    },

    createProject(name, unit = "nodes") {
      const project: Project = { id: newId(), name, unit };
      commit({ ...file, projects: [...file.projects, project] });
      return project;
    },

    renameProject(projectId, name) {
      commit({
        ...file,
        projects: file.projects.map((p) => (p.id === projectId ? { ...p, name } : p)),
      });
    },

    moveMachine(machineId, toProjectId) {
      if (!file.projects.some((p) => p.id === toProjectId)) {
        throw new Error(`moveMachine: no project with id "${toProjectId}"`);
      }
      commit({
        ...file,
        machines: file.machines.map((m) =>
          m.id === machineId ? { ...m, projectId: toProjectId } : m,
        ),
      });
    },
  };
}
