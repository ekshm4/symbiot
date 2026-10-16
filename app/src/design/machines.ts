// The machines this App watches, and where their sockets are.
//
// The file is `~/.config/symbiot/agents.toml` and the native side owns it
// (`src-tauri/src/machines.rs`): the window is granted no filesystem
// permission at all, and a record of which machines you trust does not belong
// in a webview store that any page bug can rewrite and any "clear site data"
// can silently empty.

import { invoke } from "@tauri-apps/api/core";

/** How a machine is reached — and therefore what its Agent can enforce. */
export type Reach = "local" | "tunnel";

export interface Machine {
  id: string;
  name: string;
  reach: Reach;
  /** Unix socket. Only the local machine may leave it out. */
  socket?: string;
  /** The user's own note — usually the ssh command. Never parsed or run. */
  note?: string;
  /**
   * Whether this App will send AI actions to this machine.
   *
   * Off by default for anything that is not local (P12). Over a tunnel the
   * far Agent cannot enforce this itself, so it is the App declining to
   * send — stated as a preference everywhere it appears.
   */
  aiActions?: boolean;
}

export interface Agents {
  machines: Machine[];
  active?: string;
}

const EMPTY: Agents = { machines: [], active: undefined };

/**
 * The local machine, as the native side reports it when there is no file.
 *
 * Mirrored here so a browser dev session (no Tauri, no file) still has a
 * fleet of one rather than an empty switcher.
 */
export const LOCAL: Machine = {
  id: "local",
  name: "this machine",
  reach: "local",
};

export async function readMachines(): Promise<Agents> {
  try {
    const file = await invoke<Agents>("machines_list");
    return { ...file, machines: file.machines ?? [] };
  } catch {
    // No native side (a browser dev session), or a damaged file the native
    // side refused to guess at. One machine is the honest fallback; it is
    // what an App with no file has always watched.
    return { ...EMPTY, machines: [LOCAL] };
  }
}

export async function writeMachines(file: Agents): Promise<void> {
  await invoke("machines_save", { file });
}

/** Whether anything in the fleet is somewhere other than this machine. */
export function hasRemote(machines: readonly Machine[]): boolean {
  return machines.some((m) => m.reach !== "local");
}

/**
 * The line under a machine's name in the switcher.
 *
 * It names the REACH, not just the state, because "connected" means something
 * different for a tunnel: the far Agent granted owner rights to an SSH login
 * and cannot have limited them.
 */
export function machineSub(m: Machine, state: "connecting" | "connected" | "offline"): string {
  const where = m.reach === "local" ? "this machine" : "over an SSH tunnel · owner rights";
  if (state === "connected") return where;
  if (state === "connecting") return `${where} · connecting`;
  return `${where} · offline`;
}
