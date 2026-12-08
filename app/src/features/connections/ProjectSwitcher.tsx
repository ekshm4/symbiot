// The CONNECTED PROJECTS switcher — project-switcher behaviours 1, 2, 3 and 4.
//
// `app/src/ui/primitives.tsx` already has a `ProjectSwitcher`: a <select> of
// flat project names with one state word. That is the status-bar's compact
// affordance and it cannot express what this spec asks for — projects with
// per-project summaries, the machines INSIDE each project each with their own
// state dot, and a project that can be selected as a whole to aggregate. So
// this is the section's own view, built from the same design-system components
// and tokens, not a second design language.
//
// Every machine and project name below arrives from `agents.toml`, which is
// written from what remote peers report (P5). They are rendered as text
// children only. Nothing here interpolates a name into markup, a URL or a
// command.

import { useCallback, useState, useSyncExternalStore } from "react";
import type { ReactNode } from "react";
import { Button, EmptyState, Pill, type Tone } from "../../ui/components";
import { Panel } from "../../ui/primitives";
import {
  actionTarget,
  isAggregated,
  machinesOf,
  mergeTagged,
  projectSummary,
  type ConnectionsDirectory,
} from "./directory";
import type { Machine, Selection, Tagged } from "./types";

/** A machine's link state as a dot tone. Offline is neutral, not alarming red:
 *  a machine that is deliberately off is not a security finding. */
const STATE_TONE: Record<Machine["state"], Tone> = {
  connected: "ok",
  connecting: "warn",
  offline: "neutral",
};

/** Subscribe to the directory. The snapshot is a frozen object that changes
 *  identity only on commit, so this re-renders exactly when it should. */
export function useDirectory(directory: ConnectionsDirectory) {
  const subscribe = useCallback(
    (cb: () => void) => directory.onChange(cb),
    [directory],
  );
  const getSnapshot = useCallback(() => directory.snapshot(), [directory]);
  return useSyncExternalStore(subscribe, getSnapshot, getSnapshot);
}

function sameSelection(a: Selection | null, b: Selection): boolean {
  return a !== null && a.kind === b.kind && a.id === b.id;
}

export interface ProjectSwitcherProps {
  directory: ConnectionsDirectory;
  /** Behaviour 4's controls. Hidden when absent, so a read-only embed of the
   *  switcher cannot grow edit affordances by accident. */
  editable?: boolean;
}

export function ProjectSwitcher({ directory, editable }: ProjectSwitcherProps) {
  const file = useDirectory(directory);
  const [newName, setNewName] = useState("");
  const [renaming, setRenaming] = useState<string | null>(null);
  const [renameTo, setRenameTo] = useState("");
  const [moving, setMoving] = useState<string | null>(null);

  if (file.projects.length === 0) {
    // An honest empty state. The alternative — rendering the frame with no rows
    // — looks identical to a switcher whose data failed to load.
    return (
      <Panel title="CONNECTED PROJECTS">
        <EmptyState title="No projects yet">
          <p className="t-body" style={{ margin: 0 }}>
            Add a machine to create your first project.
          </p>
        </EmptyState>
        {editable ? <NewProject value={newName} onChange={setNewName}
                                onCreate={(n) => { directory.createProject(n); setNewName(""); }} /> : null}
      </Panel>
    );
  }

  return (
    <Panel title="CONNECTED PROJECTS">
      <ul data-testid="project-list"
          style={{ listStyle: "none", margin: 0, padding: 0,
                   display: "grid", gap: "var(--sp-3)" }}>
        {file.projects.map((p) => {
          const members = machinesOf(file.machines, p.id);
          const aggregatable = members.length > 1;
          const projectSelected = sameSelection(file.selection, { kind: "project", id: p.id });
          return (
            <li key={p.id} data-testid={`project-${p.id}`}>
              <div style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)" }}>
                {/* Behaviour 2: selecting the PROJECT is what turns aggregated
                    mode on, so it is its own control. A project with one
                    machine has nothing to aggregate, so there is no button at
                    all rather than a button that does nothing. */}
                {aggregatable ? (
                  <Button onClick={() => directory.setAggregated(p.id)}
                          variant={projectSelected ? "filled" : "ghost"}
                          tone={projectSelected ? "ok" : "neutral"}>
                    {p.name}
                  </Button>
                ) : (
                  <span className="t-h3" style={{ color: "var(--ink)" }}>{p.name}</span>
                )}
                <span className="t-label" data-testid={`summary-${p.id}`}
                      style={{ color: "var(--mut)" }}>
                  {projectSummary(p.unit, members.length)}
                </span>
                {projectSelected ? (
                  <span className="t-label" style={{ color: "var(--ok)" }}>AGGREGATED</span>
                ) : null}
                {editable ? (
                  <Button onClick={() => { setRenaming(p.id); setRenameTo(p.name); }}>
                    Rename {p.name}
                  </Button>
                ) : null}
              </div>

              {renaming === p.id ? (
                <form
                  onSubmit={(e) => {
                    e.preventDefault();
                    directory.renameProject(p.id, renameTo);
                    setRenaming(null);
                  }}
                  style={{ display: "flex", gap: "var(--sp-2)", marginTop: "var(--sp-2)" }}
                >
                  <input aria-label="New project name" className="t-body"
                         value={renameTo} onChange={(e) => setRenameTo(e.target.value)}
                         style={{ minHeight: "var(--hit-min)", background: "transparent",
                                  color: "var(--ink)", border: "1px solid var(--ln)",
                                  borderRadius: "var(--r-md)", padding: "0 var(--sp-2)" }} />
                  <Button type="submit">Save name</Button>
                </form>
              ) : null}

              <ul style={{ listStyle: "none", margin: "var(--sp-2) 0 0",
                           padding: "0 0 0 var(--sp-4)",
                           display: "grid", gap: "var(--sp-1)" }}>
                {members.map((m) => (
                  <li key={m.id} data-testid={`machine-${m.id}`}>
                    <div style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)" }}>
                      {/* Behaviour 1's state dot. The dot carries an accessible
                          label because a colour is not information to everyone. */}
                      <span data-testid={`dot-${m.id}`} data-state={m.state}>
                        <Pill tone={STATE_TONE[m.state]} label={`${m.name} is ${m.state}`}>
                          {m.state.toUpperCase()}
                        </Pill>
                      </span>
                      <Button
                        onClick={() => directory.setActive(m.id)}
                        variant={directory.activeId() === m.id ? "filled" : "ghost"}
                        tone={directory.activeId() === m.id ? "ok" : "neutral"}
                      >
                        {m.name}
                      </Button>
                      {directory.activeId() === m.id ? (
                        <span className="t-label" style={{ color: "var(--ok)" }}>ACTIVE</span>
                      ) : null}
                      {editable ? (
                        <Button onClick={() => setMoving(m.id)}>Move {m.name}</Button>
                      ) : null}
                    </div>
                    {moving === m.id ? (
                      <div style={{ display: "flex", gap: "var(--sp-2)", marginTop: "var(--sp-1)" }}>
                        {file.projects
                          .filter((other) => other.id !== m.projectId)
                          .map((other) => (
                            <Button key={other.id}
                                    onClick={() => { directory.moveMachine(m.id, other.id); setMoving(null); }}>
                              Move to {other.name}
                            </Button>
                          ))}
                      </div>
                    ) : null}
                  </li>
                ))}
              </ul>
            </li>
          );
        })}
      </ul>
      {editable ? <NewProject value={newName} onChange={setNewName}
                              onCreate={(n) => { directory.createProject(n); setNewName(""); }} /> : null}
    </Panel>
  );
}

function NewProject({ value, onChange, onCreate }: {
  value: string;
  onChange: (v: string) => void;
  onCreate: (name: string) => void;
}) {
  return (
    <form
      onSubmit={(e) => { e.preventDefault(); if (value.trim() !== "") onCreate(value.trim()); }}
      style={{ display: "flex", gap: "var(--sp-2)", marginTop: "var(--sp-3)" }}
    >
      <input aria-label="Project name" className="t-body" value={value}
             onChange={(e) => onChange(e.target.value)}
             style={{ minHeight: "var(--hit-min)", background: "transparent",
                      color: "var(--ink)", border: "1px solid var(--ln)",
                      borderRadius: "var(--r-md)", padding: "0 var(--sp-2)" }} />
      <Button type="submit">Create project</Button>
    </form>
  );
}

// ---------------------------------------------------------------- AggregatedList

export interface AggregatedListProps<T> {
  directory: ConnectionsDirectory;
  /** The items one machine contributes. Called per selected machine. */
  itemsFor: (machine: Machine) => readonly T[];
  rowKey: (tagged: Tagged<T>) => string;
  renderItem: (item: T) => ReactNode;
  caption: string;
}

/**
 * Behaviour 2's second half: "in aggregated mode lists merge items tagged by
 * machine".
 *
 * In single-machine mode the list shows that machine's items with NO tag — a
 * tag on every row of a single-machine list is noise, and worse, it trains the
 * user to ignore the tag that matters when they do aggregate.
 */
export function AggregatedList<T>({
  directory, itemsFor, rowKey, renderItem, caption,
}: AggregatedListProps<T>) {
  const file = useDirectory(directory);
  const aggregated = isAggregated(file, file.selection);
  const machines = aggregated
    ? machinesOf(file.machines, file.selection?.id ?? "")
    : file.machines.filter((m) => m.id === directory.activeId());
  const rows = mergeTagged(machines, itemsFor);

  if (rows.length === 0) {
    return <EmptyState title={`Nothing in ${caption} yet`} />;
  }

  return (
    <ul aria-label={caption} data-aggregated={aggregated ? "true" : "false"}
        style={{ listStyle: "none", margin: 0, padding: 0, display: "grid",
                 gap: "var(--sp-1)" }}>
      {rows.map((row) => (
        <li key={rowKey(row)} style={{ display: "flex", alignItems: "center",
                                       gap: "var(--sp-2)" }}>
          {aggregated ? (
            <span className="t-label" data-testid={`tag-${rowKey(row)}`}
                  style={{ color: "var(--mut)" }}>
              {row.machineName}
            </span>
          ) : null}
          <span className="t-body" style={{ color: "var(--ink)" }}>
            {renderItem(row.item)}
          </span>
        </li>
      ))}
    </ul>
  );
}

// ---------------------------------------------------------------- ActionTargetButton

export interface ActionTargetButtonProps {
  directory: ConnectionsDirectory;
  label: string;
  /** The machine the clicked row belongs to, if the action came from a row. */
  onMachineId?: string | null;
  /** Called with exactly one Agent id. Never called with a list. */
  onTarget: (machineId: string) => void;
}

/**
 * Behaviour 3: "Plans always target exactly one Agent; in aggregated mode,
 * action buttons ask which machine if ambiguous."
 *
 * `onTarget` takes a single id, by type. That is the enforcement: a caller
 * cannot accidentally fan a plan out across a project, because there is no
 * shape in which to hand it more than one machine. When the target is
 * ambiguous this renders a chooser and calls nothing until the user picks.
 */
export function ActionTargetButton({
  directory, label, onMachineId, onTarget,
}: ActionTargetButtonProps) {
  const file = useDirectory(directory);
  const [asking, setAsking] = useState<readonly Machine[] | null>(null);

  return (
    <div>
      <Button
        onClick={() => {
          const target = actionTarget(file, file.selection, onMachineId);
          if (target.resolved) {
            onTarget(target.machineId);
            return;
          }
          setAsking(target.choices);
        }}
      >
        {label}
      </Button>
      {asking ? (
        <div role="group" aria-label="Which machine?"
             style={{ display: "grid", gap: "var(--sp-2)", marginTop: "var(--sp-2)" }}>
          <p className="t-body" style={{ margin: 0, color: "var(--ink)" }}>
            Which machine should this run on?
          </p>
          {asking.map((m) => (
            <Button key={m.id} onClick={() => { setAsking(null); onTarget(m.id); }}>
              {m.name}
            </Button>
          ))}
        </div>
      ) : null}
    </div>
  );
}
