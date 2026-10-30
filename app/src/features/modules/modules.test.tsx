// Modules.
//
// What it must never do: imply a switch that does not exist, or let the
// Agent's own warning about degraded capture go unseen.

import { describe, expect, it, vi } from "vitest";
import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { ModulesView } from "./ModulesView";
import { moduleRows, surprising, switchesOf } from "./modules";
import type { AgentStatus } from "../../contracts/types";

function status(over: Partial<AgentStatus> = {}): AgentStatus {
  return {
    capture: "capturing",
    latency: { net_ms: 3, proc_ms: 1 },
    modules: [],
    dropped: 0,
    kill_switch: "off",
    active_profile: "balanced",
    version: "0.1.0",
    remote_operator_enabled: false,
    cloud_sources_enabled: false,
    deep_inspection: { enabled: false, apps: 0 },
    route_probes_enabled: false,
    ...over,
  };
}

describe("switchesOf", () => {
  it("reads every switch the status reports", () => {
    const s = switchesOf(status({ cloud_sources_enabled: true }));
    expect(s.map((x) => x.id)).toEqual([
      "kill_switch", "remote_operator", "cloud_sources", "deep_inspection", "route_probes",
    ]);
    expect(s.find((x) => x.id === "cloud_sources")?.state).toBe("on");
  });

  it("marks the state that needs explaining, not simply 'on'", () => {
    // Everything that could send data away is safe OFF, so ON is what the
    // screen highlights. Colouring "off" would train people to ignore it.
    const on = switchesOf(status({ deep_inspection: { enabled: true, apps: 2 } }));
    expect(surprising(on.find((x) => x.id === "deep_inspection")!)).toBe(true);
    expect(surprising(on.find((x) => x.id === "cloud_sources")!)).toBe(false);
  });

  it("with no Agent there are no switches to report", () => {
    expect(switchesOf(null)).toEqual([]);
  });
});

describe("moduleRows", () => {
  it("names the capture modules the Agent can run", () => {
    const rows = moduleRows(status({
      modules: [{ id: "capture.process_poll", enabled: true, health: "degraded" }],
    }));
    expect(rows[0].label).toBe("/proc poller");
    expect(rows[0].what).toMatch(/misses programs that start and exit/);
  });

  it("an unknown module keeps its id rather than being hidden", () => {
    const rows = moduleRows(status({
      modules: [{ id: "capture.something_new", enabled: true, health: "ok" }],
    }));
    expect(rows[0].label).toBe("capture.something_new");
  });
});

describe("ModulesView", () => {
  it("requires an explicit unverified acknowledgement before importing a local bundle", async () => {
    const bundle = {
      schema_version: 1, kind: "ioc_feed", version: "1.0.0",
      generated_at: "2026-10-20T00:00:00Z",
      entries: [{ type: "ip", value: "203.0.113.9" }],
    };
    const call = vi.fn(async (tool: string) => {
      if (tool === "content.import") return { ok: true, output: { trust: "unverified", generation: "sha256:demo" } };
      if (tool === "content.status") return { ok: true, output: { available: true, trust: "unverified", generation: "sha256:demo", kind: "ioc_feed", version: "1.0.0", entry_count: 1 } };
      return { ok: true, output: { jobs: [] } };
    });
    render(<ModulesView status={status()} agent={{ call } as any} />);
    const file = new File([JSON.stringify(bundle)], "offline-ioc.json", { type: "application/json" });
    Object.defineProperty(file, "text", { value: async () => JSON.stringify(bundle) });
    fireEvent.change(screen.getByTestId("offline-content-file"), { target: { files: [file] } });
    await waitFor(() => expect(screen.getByText("Selected: offline-ioc.json")).toBeTruthy());
    const submit = screen.getByTestId("import-offline-content") as HTMLButtonElement;
    expect(submit.disabled).toBe(true);
    fireEvent.click(screen.getByLabelText(/not been signature-verified/));
    await waitFor(() => expect(submit.disabled).toBe(false));
    fireEvent.click(submit);
    await waitFor(() => expect(call).toHaveBeenCalledWith("content.import", {
      trust: "unverified", content: bundle,
    }, { actor: "human" }));
    expect(screen.getByTestId("active-content-generation").textContent).toContain("unverified");
  });

  it("offers configured signature verification before activating a signed bundle", async () => {
    const bundle = { schema_version: 1, kind: "ioc_feed", version: "1.0.0",
      generated_at: "2026-10-20T00:00:00Z", entries: [],
      signature: { algorithm: "ed25519", key_id: "owner", value: "signed-bytes" } };
    const call = vi.fn(async (tool: string) => tool === "content.status"
      ? { ok: true, output: { available: false, verification_available: true } }
      : tool === "content.import"
        ? { ok: true, output: { trust: "verified", signing_key_id: "owner" } }
        : { ok: true, output: { jobs: [] } });
    render(<ModulesView status={status()} agent={{ call } as any} />);
    await waitFor(() => expect(screen.getByText(/can verify bundles signed/)).toBeTruthy());
    const file = new File([JSON.stringify(bundle)], "signed.json", { type: "application/json" });
    Object.defineProperty(file, "text", { value: async () => JSON.stringify(bundle) });
    fireEvent.change(screen.getByTestId("offline-content-file"), { target: { files: [file] } });
    await waitFor(() => expect((screen.getByLabelText("Import trust") as HTMLSelectElement).value).toBe("verified"));
    const submit = screen.getByTestId("import-offline-content") as HTMLButtonElement;
    expect(submit.disabled).toBe(false);
    fireEvent.click(submit);
    await waitFor(() => expect(call).toHaveBeenCalledWith("content.import", {
      trust: "verified", content: bundle,
    }, { actor: "human" }));
  });

  it("shows IOC and vulnerability generations independently", async () => {
    const call = vi.fn(async (tool: string) => tool === "content.status"
      ? { ok: true, output: { available: true, kind: "vulnerability_feed", generations: {
          ioc_feed: { available: true, kind: "ioc_feed", version: "1.0.0", entry_count: 2, trust: "unverified", generation: "sha256:ioc" },
          vulnerability_feed: { available: true, kind: "vulnerability_feed", version: "2.0.0", entry_count: 5, trust: "unverified", generation: "sha256:vuln" },
        } } }
      : { ok: true, output: { jobs: [] } });
    render(<ModulesView status={status()} agent={{ call } as any} />);
    const generations = await screen.findByTestId("active-content-generation");
    expect(generations).toHaveTextContent("IOC feed 1.0.0");
    expect(generations).toHaveTextContent("generation sha256:ioc");
    expect(generations).toHaveTextContent("vulnerability feed 2.0.0");
    expect(generations).toHaveTextContent("generation sha256:vuln");
  });

  it("starts a human-owned inventory job and renders persisted progress", async () => {
    const job = {
      id: "scan-demo", state: "running", processed: 50, total: 120,
      source_completeness: "complete", observed_at: "2026-10-20T10:00:00Z",
    };
    const call = vi.fn(async (tool: string) => tool === "assessment.jobs.start"
      ? { ok: true, output: { job } }
      : tool === "assessment.jobs.get"
        ? { ok: true, output: { job: { ...job, processed: 100 } } }
        : { ok: true, output: { jobs: [job] } });
    render(<ModulesView status={status()} agent={{ call } as any} />);
    fireEvent.click(screen.getByTestId("start-inventory-review"));
    await waitFor(() => expect(call).toHaveBeenCalledWith("assessment.jobs.start", { kind: "process_inventory" }, { actor: "human" }));
    await waitFor(() => expect(screen.getByTestId("scan-job-scan-demo").textContent).toContain("100 of 120"));
    expect(screen.getByText(/These are observations, not security verdicts/)).toBeTruthy();
  });

  it("explains an unknown inventory admission without offering a blind retry", async () => {
    const call = vi.fn(async (tool: string) => tool === "assessment.jobs.start"
      ? { ok: false, error: { code: "TRANSPORT", message: "The Agent closed the connection.",
          retryable: false, outcome: "unknown", retry: "inspect_state" } }
      : tool === "assessment.jobs.list" ? new Promise(() => {}) : { ok: true, output: { jobs: [] } });
    render(<ModulesView status={status()} agent={{ call } as any} />);
    fireEvent.click(screen.getByTestId("start-inventory-review"));
    expect((await screen.findAllByText(/Agent may have completed it before the connection was lost/))[0]).toHaveTextContent(
      "Reconnect and check this Agent's current status and audit history before trying again.");
    expect(call.mock.calls.filter(([tool]) => tool === "assessment.jobs.start")).toHaveLength(1);
  });

  it("tells the user when an inventory request was not admitted", async () => {
    const call = vi.fn(async (tool: string) => tool === "assessment.jobs.start"
      ? { ok: false, error: { code: "TRANSPORT", message: "The Agent closed the connection.",
          retryable: false, outcome: "not_admitted", retry: "never" } }
      : tool === "assessment.jobs.list" ? new Promise(() => {}) : { ok: true, output: { jobs: [] } });
    render(<ModulesView status={status()} agent={{ call } as any} />);
    fireEvent.click(screen.getByTestId("start-inventory-review"));
    expect((await screen.findAllByText(/The request was not sent/))[0]).toHaveTextContent(
      "Reconnect before trying again.");
  });

  it("starts a package review and keeps its evidence separate from a vulnerability pass", async () => {
    const job = { id: "scan-packages", kind: "package_inventory", state: "completed",
      processed: 120, total: 120, source_completeness: "complete",
      result_completeness: "complete", observed_at: "2026-10-20T10:00:00Z" };
    const call = vi.fn(async (tool: string) => tool === "assessment.jobs.start"
      ? { ok: true, output: { job } }
      : tool === "assessment.jobs.list" ? { ok: true, output: { jobs: [job] } }
      : tool === "assessment.status" ? { ok: true, output: { status: "unknown",
          checks: [{ id: "vulnerability_check", status: "unknown", reason: "No evaluator yet." }],
          package_inventory: { job, freshness: "complete", counts_as_pass: false } } }
      : { ok: true, output: {} });
    render(<ModulesView status={status()} agent={{ call } as any} />);
    fireEvent.click(screen.getByTestId("start-package-review"));
    await waitFor(() => expect(call).toHaveBeenCalledWith("assessment.jobs.start",
      { kind: "package_inventory" }, { actor: "human" }));
    expect(await screen.findByTestId("package-inventory-status")).toHaveTextContent("120 of 120 packages recorded");
    expect(screen.getByTestId("assessment-status")).toHaveTextContent("No check is counted as passing");
    expect(screen.getByTestId("scan-job-scan-packages")).toHaveTextContent("Package inventory");
  });

  it("shows bounded configuration findings without claiming a full security score", async () => {
    const call = vi.fn(async (tool: string) => tool === "config_check.preview"
      ? { ok: true, output: { policy_id: "symbiot-linux-preview", coverage: "partial_baseline",
          passed: 1, failed: 1, unknown: 1, minimum_full_baseline_checks: 30,
          reason: "This preview covers SSH base settings, /tmp, kernel, network, and account-file settings. It does not establish a full Config Check score or passing assessment.",
          counts_as_pass: false, checks: [
            { id: "aslr", title: "Kernel address randomization", status: "passed", why: "Randomization helps." },
            { id: "dmesg", title: "Kernel messages limited", status: "failed", why: "Messages expose details.", fix: "Restrict access." },
            { id: "ptrace", title: "Process tracing restricted", status: "unknown", why: "Tracing matters.", reason: "Check source is missing" },
          ] } }
      : tool === "assessment.status" ? { ok: true, output: { status: "unknown", checks: [
          { id: "config_check", status: "unknown", reason: "No complete baseline." },
        ] } }
      : { ok: true, output: { jobs: [] } });
    render(<ModulesView status={status()} agent={{ call } as any} />);
    fireEvent.click(screen.getByTestId("preview-configuration"));
    await waitFor(() => expect(call).toHaveBeenCalledWith("config_check.preview", {}, { actor: "human" }));
    const result = screen.getByTestId("configuration-preview-result");
    expect(result).toHaveTextContent("Met: 1 · Needs review: 1 · Could not check: 1");
    expect(result).toHaveTextContent("3 settings reviewed. The full baseline and scored results are still being built.");
    expect(result).toHaveTextContent("Suggested fix: Restrict access.");
    expect(result).toHaveTextContent("Reason: Check source is missing");
    expect(result).toHaveTextContent("does not establish a full Config Check score");
    expect(screen.getByTestId("assessment-status")).toHaveTextContent("No check is counted as passing");
  });

  it("loads and saves partial configuration reviews without claiming a pass", async () => {
    const existing = { id: "config-1", observed_at: "2026-10-20T10:00:00Z", status: "partial", counts_as_pass: false,
      result: { passed: 1, failed: 0, unknown: 30, checks: [] } };
    const saved = { ...existing, id: "config-2", observed_at: "2026-10-21T10:00:00Z",
      result: { passed: 2, failed: 1, unknown: 28, checks: [] } };
    const call = vi.fn(async (tool: string) => tool === "config_check.runs.list"
      ? { ok: true, output: { runs: [existing] } }
      : tool === "config_check.runs.start" ? { ok: true, output: { run: saved } }
      : { ok: true, output: { jobs: [] } });
    render(<ModulesView status={status()} agent={{ call } as any} />);
    expect(await screen.findByTestId("saved-configuration-runs")).toHaveTextContent("1 saved configuration review");
    fireEvent.click(screen.getByTestId("save-configuration"));
    await waitFor(() => expect(call).toHaveBeenCalledWith("config_check.runs.start", {}, { actor: "human" }));
    expect(await screen.findByTestId("saved-configuration-runs")).toHaveTextContent("2 saved configuration reviews");
    expect(screen.getByTestId("configuration-preview-result")).toHaveTextContent("The full baseline and scored results are still being built");
    expect(screen.getByTestId("saved-configuration-runs")).toHaveTextContent("partial");
  });

  it("guides inspection after an uncertain saved configuration write", async () => {
    const call = vi.fn(async (tool: string) => tool === "config_check.runs.start"
      ? { ok: false, error: { code: "TRANSPORT", message: "Connection closed",
          retryable: false, outcome: "unknown", retry: "inspect_state" } }
      : { ok: true, output: { jobs: [], runs: [] } });
    render(<ModulesView status={status()} agent={{ call } as any} />);
    fireEvent.click(screen.getByTestId("save-configuration"));
    expect(await screen.findByRole("alert")).toHaveTextContent("Reconnect and check this Agent's current status and audit history before trying again");
  });

  it("ignores a late configuration preview from a previously selected Agent", async () => {
    let finishOld!: (value: any) => void;
    const oldCall = vi.fn(async (tool: string) => tool === "config_check.preview"
      ? new Promise(resolve => { finishOld = resolve; })
      : { ok: true, output: { jobs: [] } });
    const newCall = vi.fn(async (tool: string) => tool === "config_check.preview"
      ? { ok: true, output: { passed: 0, failed: 1, unknown: 0,
          minimum_full_baseline_checks: 30, checks: [{ id: "current", title: "Current Agent check", status: "failed", why: "Review.", fix: "Fix current Agent." }] } }
      : { ok: true, output: { jobs: [] } });
    const view = render(<ModulesView status={status()} agent={{ call: oldCall } as any} />);
    fireEvent.click(screen.getByTestId("preview-configuration"));
    await waitFor(() => expect(oldCall).toHaveBeenCalledWith("config_check.preview", {}, { actor: "human" }));
    view.rerender(<ModulesView status={status()} agent={{ call: newCall } as any} />);
    await waitFor(() => expect((screen.getByTestId("preview-configuration") as HTMLButtonElement).disabled).toBe(false));
    fireEvent.click(screen.getByTestId("preview-configuration"));
    await waitFor(() => expect(screen.getByTestId("configuration-preview-result")).toHaveTextContent("Current Agent check"));
    await act(async () => finishOld({ ok: true, output: { passed: 1, failed: 0, unknown: 0,
      minimum_full_baseline_checks: 30, checks: [{ id: "old", title: "Old Agent check", status: "passed", why: "Old." }] } }));
    expect(screen.getByTestId("configuration-preview-result")).not.toHaveTextContent("Old Agent check");
  });

  it("shows an apt advisory match as a bounded non-passing preview", async () => {
    const call = vi.fn(async (tool: string) => tool === "assessment.status"
      ? { ok: true, output: { status: "unknown", checks: [],
          vulnerability_content: { available: true, trust: "unverified", entry_count: 1, generation: "g" },
          package_inventory: { job: { id: "packages", processed: 1, total: 1,
            observed_at: "2026-10-20T10:00:00Z" }, freshness: "complete" } } }
      : tool === "vulnerability.preview" ? { ok: true, output: { available: true,
          trust: "unverified", generation: "g", package_job_id: "packages", coverage: "bounded_preview", comparisons: 1,
          matched_count: 1, truncated: false, package_freshness: { state: "current" },
          content_freshness: { state: "current" }, counts_as_pass: false,
          findings: [{ package: "demo", installed_version: "1.0", advisory: "TEST-1",
            severity: "high", summary: "Update demo." }] } }
      : { ok: true, output: { jobs: [] } });
    render(<ModulesView status={status()} agent={{ call } as any} />);
    const button = screen.getByTestId("preview-vulnerabilities") as HTMLButtonElement;
    await waitFor(() => expect(button.disabled).toBe(false));
    fireEvent.click(button);
    await waitFor(() => expect(call).toHaveBeenCalledWith("vulnerability.preview", {}, { actor: "human" }));
    expect(screen.getByTestId("vulnerability-preview-result")).toHaveTextContent("demo 1.0 · TEST-1 · high");
    expect(screen.getByTestId("vulnerability-preview-result")).toHaveTextContent("cannot establish a passing check");
  });

  it("shows a failed inventory review as incomplete with a new-review step", async () => {
    const job = { id: "failed-demo", state: "failed", processed: 50, total: 75,
      source_completeness: "complete", result_completeness: "incomplete",
      observed_at: "2026-10-20T10:00:00Z",
      failure: { code: "SOURCE_UNAVAILABLE", message: "Saved inventory evidence is missing or incomplete. Start a new review." } };
    const call = vi.fn(async (tool: string) => tool === "assessment.jobs.list"
      ? { ok: true, output: { jobs: [job] } }
      : tool === "assessment.status"
        ? { ok: true, output: { status: "unknown", available: false, checks: [],
            inventory: { job, freshness: "incomplete", counts_as_pass: false } } }
        : { ok: true, output: {} });
    render(<ModulesView status={status()} agent={{ call } as any} />);
    const row = await screen.findByTestId("scan-job-failed-demo");
    expect(row.textContent).toContain("50 of 75 programs recorded");
    expect(row.textContent).toContain("Start a new review");
    await waitFor(() => expect(screen.getByText((_, element) => element?.tagName === "P" && (element.textContent ?? "").replace(/\s+/g, " ").includes("Latest inventory evidence: incomplete") && (element.textContent ?? "").includes("job failed"))).toBeTruthy());
    expect(screen.getByTestId("assessment-status").textContent).toContain("No check is counted as passing");
  });

  it("labels a shortened completed inventory as incomplete evidence", async () => {
    const job = { id: "shortened-demo", state: "completed", processed: 1, total: 1,
      source_completeness: "complete", result_completeness: "incomplete",
      truncated_item_count: 1, observed_at: "2026-10-20T10:00:00Z" };
    const call = vi.fn(async (tool: string) => tool === "assessment.jobs.list"
      ? { ok: true, output: { jobs: [job] } }
      : tool === "assessment.status"
        ? { ok: true, output: { status: "unknown", available: false, checks: [],
            inventory: { job, freshness: "incomplete", counts_as_pass: false } } }
        : { ok: true, output: {} });
    render(<ModulesView status={status()} agent={{ call } as any} />);
    const row = await screen.findByTestId("scan-job-shortened-demo");
    expect(row.textContent).toContain("saved evidence incomplete");
    expect(row.textContent).toContain("1 program record was shortened");
    await waitFor(() => expect(screen.getByText((_, element) => element?.tagName === "P" && (element.textContent ?? "").replace(/\s+/g, " ").includes("Latest inventory evidence: incomplete") && (element.textContent ?? "").includes("job completed"))).toBeTruthy());
    expect(screen.getByTestId("assessment-status").textContent).toContain("No check is counted as passing");
  });

  it("shows the Agent's own note about degraded capture", () => {
    // "eBPF unavailable, using the /proc poller" is the single most important
    // sentence about what this Agent can see. It is the Agent's words, shown.
    render(<ModulesView status={status({
      modules: [{
        id: "capture.process_poll", enabled: true, health: "degraded",
        note: "/proc poller — NOT ebpf-process: it MISSES short-lived processes",
      }],
    })} />);
    expect(screen.getByTestId("module-note-capture.process_poll").textContent)
      .toContain("MISSES short-lived");
  });

  it("says the switches cannot be changed from here", () => {
    render(<ModulesView status={status()} />);
    expect(screen.getByText(/No button\s+on this screen can turn one on/)).toBeTruthy();
    expect(screen.getByTestId("switch-state-kill_switch").textContent).toBe("OFF");
  });

  it("tells no Agent apart from no modules", () => {
    const { rerender } = render(<ModulesView status={null} />);
    expect(screen.getByTestId("no-modules").textContent).toContain("No Agent is connected");
    rerender(<ModulesView status={status()} />);
    expect(screen.getByTestId("no-modules").textContent).toContain("Nothing is being recorded");
  });

  it("marks Docker event gaps for bounded local reconciliation", async () => {
    const agent:any={call:vi.fn(async(tool:string)=>tool==="docker.status"?{ok:true,output:{available:false,daemon_available:true,uncertain:true}}:tool==="assessment.status"?{ok:true,output:{available:false,status:"unknown",checks:[]}}:tool==="docker.reconcile"?{ok:true,output:{available:true,status:"reconciled_after_gap",uncertain:false,counts:{observed:2}}}:{ok:true,output:{jobs:[]}})};
    render(<ModulesView status={status()} agent={agent}/>);
    expect(await screen.findByText(/no inventory exists yet/)).toBeTruthy();
    fireEvent.click(screen.getByLabelText(/Docker events were missed/));
    fireEvent.click(screen.getByTestId("reconcile-docker"));
    await waitFor(()=>expect(agent.call).toHaveBeenCalledWith("docker.reconcile",{gap_detected:true},{actor:"human"}));
    expect(await screen.findByText(/Last inventory: 2 containers/)).toBeTruthy();
  });

  it("starts a local file baseline reconcile with explicit gap acknowledgement", async () => {
    const agent:any={call:vi.fn(async(tool:string)=>tool==="file.baseline.status"?{ok:true,output:{available:false,uncertain:true}}:tool==="assessment.status"?{ok:true,output:{available:false,status:"unknown",checks:[]}}:tool==="file.baseline.reconcile"?{ok:true,output:{generation:"sha256:test",status:"reconciled_after_gap",uncertain:false,counts:{added:1,changed:0,removed:0}}}:{ok:true,output:{jobs:[]}})};
    render(<ModulesView status={status()} agent={agent}/>);
    fireEvent.change(screen.getByLabelText("Folders to reconcile"),{target:{value:"/tmp/symbiot-test"}});
    fireEvent.click(screen.getByLabelText(/I missed file events/));
    fireEvent.click(screen.getByTestId("reconcile-file-baseline"));
    await waitFor(()=>expect(agent.call).toHaveBeenCalledWith("file.baseline.reconcile",{roots:["/tmp/symbiot-test"],gap_detected:true},{actor:"human"}));
    expect(await screen.findByText(/Generation sha256:test/)).toBeTruthy();
  });

  it("requires explicit confirmation before deleting watched local baselines", async () => {
    const confirm=vi.spyOn(window,"confirm").mockReturnValue(true);
    const agent:any={call:vi.fn(async(tool:string)=>tool==="docker.status"?{ok:true,output:{available:true,daemon_available:true,count:2,continuous_watching:true}}:tool==="file.baseline.status"?{ok:true,output:{available:true,generation:"sha256:file",root_count:1,continuous_watching:true,counts:{added:0,changed:0,removed:0}}}:tool==="assessment.status"?{ok:true,output:{available:false,status:"unknown",checks:[]}}:tool==="docker.stop_watching"||tool==="file.baseline.stop_watching"?{ok:true,output:{stopped:true}}:{ok:true,output:{jobs:[]}})};
    render(<ModulesView status={status()} agent={agent}/>);
    fireEvent.click(await screen.findByTestId("stop-file-watching"));
    fireEvent.click(await screen.findByTestId("stop-docker-watching"));
    await waitFor(()=>expect(agent.call).toHaveBeenCalledWith("file.baseline.stop_watching",{},{actor:"human"}));
    expect(agent.call).toHaveBeenCalledWith("docker.stop_watching",{},{actor:"human"});
    expect(confirm).toHaveBeenCalledTimes(2);
    confirm.mockRestore();
  });

  it("reports unsupported assessment checks as unknown, never passing", async () => {
    const agent:any={call:vi.fn(async (tool:string)=>tool==="assessment.status"?{ok:true,output:{available:false,status:"unknown",checks:[{id:"config_check",status:"unknown",reason:"No trusted assessment baseline is configured."}],vulnerability_content:{available:true,trust:"unverified",entry_count:12,consumed:false}}}:{ok:true,output:{jobs:[]}})};
    render(<ModulesView status={status()} agent={agent}/>);
    expect(await screen.findByTestId("assessment-status")).toHaveTextContent("unknown. No check is counted as passing");
    expect(await screen.findByTestId("vulnerability-content-status")).toHaveTextContent("unverified, 12 entries");
    expect(screen.getByTestId("vulnerability-content-status")).toHaveTextContent("cannot establish a passing check");
    expect(await screen.findByText(/No trusted assessment baseline/)).toBeTruthy();
  });

  it("shows stale assessment sources and asks for a new inventory review", async () => {
    const agent: any = { call: vi.fn(async (tool: string) => tool === "assessment.status"
      ? { ok: true, output: { available: false, status: "unknown", checks: [],
          vulnerability_content: { available: true, trust: "verified", entry_count: 4,
            consumed: false, freshness: { state: "stale", age_secs: 3000000 } },
          inventory: { freshness: "stale", source_age: { state: "stale" },
            counts_as_pass: false, job: { id: "old", state: "completed", observed_at: "old" } } } }
      : { ok: true, output: { jobs: [] } }) };
    render(<ModulesView status={status()} agent={agent} />);
    expect(await screen.findByTestId("vulnerability-content-status")).toHaveTextContent("source stale");
    expect(await screen.findByText(/older than 24 hours; start a new review/)).toBeTruthy();
    expect(screen.getByTestId("assessment-status")).toHaveTextContent("No check is counted as passing");
  });

  it("starts and resumes a saved vulnerability review with real Agent evidence", async () => {
    let started = false;
    const evaluation = { id: "vuln-1", state: "queued", status: "unknown",
      package_job_id: "scan-1", feed_generation: "sha256:feed", trust: "unverified",
      coverage: "pending", counts_as_pass: false };
    const completed = { ...evaluation, state: "completed", status: "findings",
      coverage: "bounded_preview", matched_count: 1,
      findings: [{ package: "demo", installed_version: "1.0", advisory: "TEST-1", severity: "high" }] };
    const call = vi.fn(async (tool: string) => {
      if (tool === "assessment.status") return { ok: true, output: {
        available: started, status: started ? "partial" : "unknown", checks: [],
        package_inventory: { freshness: "complete", job: { id: "scan-1", state: "completed", processed: 1, total: 1, observed_at: "now" } },
        vulnerability_content: { available: true, generation: "sha256:feed", trust: "unverified", entry_count: 1, consumed: started } } };
      if (tool === "vulnerability.evaluations.list") return { ok: true, output: { evaluations: started ? [evaluation] : [] } };
      if (tool === "vulnerability.evaluations.start") { started = true; return { ok: true, output: { evaluation } }; }
      if (tool === "vulnerability.evaluations.get") return { ok: true, output: { evaluation: completed } };
      return { ok: true, output: { jobs: [] } };
    });
    render(<ModulesView status={status()} agent={{ call } as any} />);
    const button = await screen.findByTestId("start-vulnerability-evaluation") as HTMLButtonElement;
    await waitFor(() => expect(button.disabled).toBe(false));
    fireEvent.click(button);
    await waitFor(() => expect(call).toHaveBeenCalledWith("vulnerability.evaluations.start", {}, { actor: "human" }));
    await waitFor(() => expect(call).toHaveBeenCalledWith("vulnerability.evaluations.get", { id: "vuln-1" }, { actor: "human" }));
    expect(await screen.findByTestId("saved-vulnerability-evaluation")).toHaveTextContent("TEST-1");
    expect(screen.getByTestId("saved-vulnerability-evaluation")).toHaveTextContent("does not count as a passing security check");
    expect(screen.getByTestId("vulnerability-content-status")).toHaveTextContent("used by the saved review");
  });

  it("names what the design has and this build does not", () => {
    render(<ModulesView status={status()} />);
    const absent = screen.getByTestId("absent-modules").textContent ?? "";
    expect(absent).not.toContain("Vuln Check");
    // Each one says what it would need, so the gap is a fact rather than a
    // promise.
    expect(absent).toContain("remaining hardening checks, saved results and scheduling");
  });
});
