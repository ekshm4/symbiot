// One line describing an event, in the words the screen uses.
//
// Its own module because River draws the same sentence as the stream's "latest
// on this lane". Two copies would drift, and an event that read one way in the
// table and another in the river is the kind of difference someone spends an
// afternoon on.

import type { SymbiotEvent } from "../../contracts/types";

export function summarize(e: SymbiotEvent): string {
  const c = e.event.category;
  if (c === "network" && e.destination?.ip) {
    return `${e.network?.transport ?? "tcp"} → ${e.destination.ip}:${e.destination.port ?? ""}`;
  }
  if (c === "dns" && e.dns?.question?.name) return `resolved ${e.dns.question.name}`;
  if (c === "package" && e.package?.name) return `installed ${e.package.name}`;
  if (c === "process") {
    return e.event.type === "end"
      ? `exited (${e.process?.exit_code ?? 0})`
      : (e.process?.args ?? []).join(" ") || (e.process?.executable ?? "started");
  }
  return e.event.action;
}
