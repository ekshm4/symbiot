// The Modules screen.
//
// Three sections, in the order someone asks about them: what is capturing,
// what is switched on, and what the design has that this build does not.
//
// Nothing here is a control. No tool changes any of these, so the screen says
// where they ARE changed rather than offering a switch that would silently do
// nothing — a dead toggle on a security screen is worse than no toggle.

import { useCallback, useEffect, useRef, useState } from "react";
import type { AgentClient, ToolResult } from "../../contracts/types";
import { Page, PageHeader } from "../../ui/page";
import { Icon } from "../../ui/icons";
import { moduleRows, NOT_IN_THIS_BUILD, surprising, switchesOf } from "./modules";
import type { AgentStatus } from "../../contracts/types";

export interface ModulesViewProps {
  status: AgentStatus | null;
  agent?: AgentClient | null;
}

const HEALTH_TONE: Record<string, string> = {
  ok: "var(--ok)",
  degraded: "var(--warn)",
  failed: "var(--hot)",
  disabled: "var(--dim)",
};

function writeFailure(result: Extract<ToolResult, {ok:false}>, action: string): Error {
  const error=result.error;
  if(error.outcome==="unknown"||error.retry==="inspect_state")
    return new Error(action+". The Agent may have completed it before the connection was lost. Reconnect and check this Agent's current status and audit history before trying again.");
  if(error.outcome==="not_admitted"&&(error.code==="TRANSPORT"||error.code==="STALE_CONNECTION"))
    return new Error(action+". The request was not sent. Reconnect before trying again.");
  return new Error(error.message||action);
}

export function ModulesView({ status, agent }: ModulesViewProps) {
  const currentAgentRef = useRef(agent);
  currentAgentRef.current = agent;
  const [jobs, setJobs] = useState<any[]>([]);
  const [assessment,setAssessment]=useState<any>(null);
  const [configPreview,setConfigPreview]=useState<any>(null);
  const [configRuns,setConfigRuns]=useState<any[]>([]);
  const [configBusy,setConfigBusy]=useState(false);
  const [configError,setConfigError]=useState("");
  const [vulnerabilityPreview,setVulnerabilityPreview]=useState<any>(null);
  const [previewBusy,setPreviewBusy]=useState(false);
  const [previewError,setPreviewError]=useState("");
  const [savedEvaluation,setSavedEvaluation]=useState<any>(null);
  const [evaluationBusy,setEvaluationBusy]=useState(false);
  const [evaluationError,setEvaluationError]=useState("");
  const [fileBaseline,setFileBaseline]=useState<any>(null);
  const [fileRoots,setFileRoots]=useState("");
  const [fileGap,setFileGap]=useState(false);
  const [fileBusy,setFileBusy]=useState(false);
  const [dockerInventory,setDockerInventory]=useState<any>(null);
  const [dockerGap,setDockerGap]=useState(false);
  const [dockerBusy,setDockerBusy]=useState(false);
  const [dockerError,setDockerError]=useState("");
  const [jobError, setJobError] = useState("");
  const [starting, setStarting] = useState(false);
  const [activeContent, setActiveContent] = useState<any>({ available: false, trust: "none" });
  const [candidateContent, setCandidateContent] = useState<any | null>(null);
  const [contentFile, setContentFile] = useState("");
  const [unverifiedConfirmed, setUnverifiedConfirmed] = useState(false);
  const [importTrust, setImportTrust] = useState<"verified" | "unverified">("unverified");
  const [importing, setImporting] = useState(false);
  const refreshContent = useCallback(async () => {
    if (!agent) { setActiveContent({ available: false, trust: "none" }); return; }
    try {
      const r = await agent.call<any>("content.status", {}, { actor: "human" });
      if (!r.ok) throw new Error(r.error?.message ?? "Could not read offline content status");
      setActiveContent(r.output ?? { available: false, trust: "none" });
    } catch (e) { setJobError(e instanceof Error ? e.message : String(e)); }
  }, [agent]);
  const importContent = async () => {
    if (!agent || !candidateContent || (importTrust === "unverified" && !unverifiedConfirmed) || importing) return;
    setImporting(true);
    try {
      const r = await agent.call<any>("content.import", { trust: importTrust, content: candidateContent }, { actor: "human" });
      if (!r.ok) throw writeFailure(r, "Could not import offline content");
      setVulnerabilityPreview(null); setCandidateContent(null); setContentFile(""); setUnverifiedConfirmed(false); setImportTrust("unverified");
      await refreshContent();
    } catch (e) { setJobError(e instanceof Error ? e.message : String(e)); }
    finally { setImporting(false); }
  };
  const refreshJobs = useCallback(async () => {
    if (!agent) { setJobs([]); return; }
    try { const r = await agent.call<{jobs: any[]}>("assessment.jobs.list", {}, { actor: "human" }); if (!r.ok) throw new Error(r.error?.message ?? "Could not read scan jobs");
      const listed = r.output?.jobs ?? [];
      const progressed = await Promise.all(listed.map(async (job: any) => {
        if (job.state !== "queued" && job.state !== "running") return job;
        const next = await agent.call<{job: any}>("assessment.jobs.get", { id: job.id }, { actor: "human" });
        if (!next.ok) throw new Error(next.error?.message ?? "Could not advance the scan job");
        return next.output?.job ?? job;
      }));
      setJobs(progressed); setJobError(""); }
    catch (e) { setJobError(e instanceof Error ? e.message : String(e)); }
  }, [agent]);
  useEffect(() => { void refreshJobs(); const timer=setInterval(() => void refreshJobs(), 2500); return () => clearInterval(timer); }, [refreshJobs]);
  const refreshAssessment = useCallback(async () => {
    if (!agent) { setAssessment(null); return; }
    try { const r = await agent.call<any>("assessment.status", {}, { actor: "human" });
      if (currentAgentRef.current !== agent) return;
      if (r.ok) setAssessment(r.output); else setAssessment({ status: "unknown", available: false, checks: [] }); }
    catch { if (currentAgentRef.current === agent) setAssessment({ status: "unknown", available: false, checks: [] }); }
  }, [agent]);
  useEffect(() => { void refreshAssessment(); const timer=setInterval(() => void refreshAssessment(),10000);return()=>clearInterval(timer); },[refreshAssessment]);
  const refreshEvaluation = useCallback(async () => {
    if (!agent) { setSavedEvaluation(null); return; }
    try {
      const listed = await agent.call<{ evaluations: any[] }>("vulnerability.evaluations.list", {}, { actor: "human" });
      if (!listed.ok) throw new Error(listed.error?.message ?? "Could not read saved vulnerability reviews");
      if (currentAgentRef.current !== agent) return;
      let latest = listed.output?.evaluations?.[0] ?? null;
      if (latest && (latest.state === "queued" || latest.state === "running")) {
        const progressed = await agent.call<{ evaluation: any }>("vulnerability.evaluations.get", { id: latest.id }, { actor: "human" });
        if (!progressed.ok) throw new Error(progressed.error?.message ?? "Could not resume the vulnerability review");
        if (currentAgentRef.current !== agent) return;
        latest = progressed.output?.evaluation ?? latest;
        await refreshAssessment();
      }
      if (currentAgentRef.current === agent) { setSavedEvaluation(latest); setEvaluationError(""); }
    } catch (error) { if (currentAgentRef.current === agent) setEvaluationError(error instanceof Error ? error.message : String(error)); }
  }, [agent, refreshAssessment]);
  useEffect(() => { setSavedEvaluation(null); setEvaluationError("");void refreshEvaluation();
    const timer=setInterval(() => void refreshEvaluation(),3000);return()=>clearInterval(timer); },[refreshEvaluation]);
  useEffect(() => { let active=true; const refresh=async()=>{if(!agent){setFileBaseline(null);return;}try{const r=await agent.call<any>("file.baseline.status",{}, {actor:"human"});if(r.ok&&active)setFileBaseline(r.output);}catch{if(active)setFileBaseline({available:false,uncertain:true});}};void refresh();const timer=window.setInterval(()=>void refresh(),2000);return()=>{active=false;window.clearInterval(timer);};},[agent]);
  useEffect(() => { let active=true; const refresh=async()=>{if(!agent){setDockerInventory(null);return;}try{const r=await agent.call<any>("docker.status",{}, {actor:"human"});if(r.ok&&active)setDockerInventory(r.output);}catch{if(active)setDockerInventory({available:false,uncertain:true});}};void refresh();const timer=window.setInterval(()=>void refresh(),2000);return()=>{active=false;window.clearInterval(timer);};},[agent]);
  useEffect(() => { void refreshContent(); }, [refreshContent]);
  const stopDockerWatching = async () => { if(!agent||!window.confirm("Stop Docker event watching and delete this Agent's saved container inventory?"))return;try{const r=await agent.call<any>("docker.stop_watching",{}, {actor:"human"});if(!r.ok)throw writeFailure(r,"Could not stop Docker event watching");setDockerInventory({available:false,daemon_available:true,continuous_watching:false,uncertain:true});setDockerError("");}catch(e){setDockerError(e instanceof Error?e.message:String(e));}};
  const stopFileWatching = async () => { if(!agent||!window.confirm("Stop file watching and delete this Agent's saved file baseline?"))return;try{const r=await agent.call<any>("file.baseline.stop_watching",{}, {actor:"human"});if(!r.ok)throw writeFailure(r,"Could not stop file watching");setFileBaseline({available:false,continuous_watching:false,uncertain:true});setFileRoots("");setJobError("");}catch(e){setJobError(e instanceof Error?e.message:String(e));}};
  const reconcileDocker = async () => { if(!agent||dockerBusy)return;setDockerBusy(true);setDockerError("");try{const r=await agent.call<any>("docker.reconcile",{gap_detected:dockerGap},{actor:"human"});if(!r.ok)throw writeFailure(r,"Could not reconcile Docker inventory");setDockerInventory({...r.output,daemon_available:true,count:r.output?.counts?.observed}); }catch(e){setDockerError(e instanceof Error?e.message:String(e));setDockerInventory((v:any)=>v?{...v,uncertain:true}:{available:false,uncertain:true});}finally{setDockerBusy(false);}};
  const reconcileFiles = async () => { if(!agent||fileBusy)return;const roots=fileRoots.split("\n").map(v=>v.trim()).filter(Boolean);setFileBusy(true);try{const r=await agent.call<any>("file.baseline.reconcile",{roots,gap_detected:fileGap},{actor:"human"});if(!r.ok)throw writeFailure(r,"Could not reconcile the selected folders");setFileBaseline({...r.output,available:true,root_count:roots.length});setJobError("");}catch(e){setJobError(e instanceof Error?e.message:String(e));}finally{setFileBusy(false);}};
  const startInventory = async (kind: "process_inventory" | "package_inventory") => {
    if (!agent || starting) return; setStarting(true); setVulnerabilityPreview(null);
    try { const r = await agent.call<{job: any}>("assessment.jobs.start", { kind }, { actor: "human" }); if (!r.ok) throw writeFailure(r, "Could not start the inventory review"); await refreshJobs(); }
    catch (e) { setJobError(e instanceof Error ? e.message : String(e)); } finally { setStarting(false); }
  };
  const startVulnerabilityEvaluation = async () => {
    if (!agent || evaluationBusy) return;
    setEvaluationBusy(true); setEvaluationError("");
    try {
      const started = await agent.call<{ evaluation: any }>("vulnerability.evaluations.start", {}, { actor: "human" });
      if (!started.ok) throw writeFailure(started, "Could not start the vulnerability review");
      if (currentAgentRef.current !== agent) return;
      setSavedEvaluation(started.output?.evaluation ?? null);
      await refreshEvaluation();
    } catch (error) { setEvaluationError(error instanceof Error ? error.message : String(error)); }
    finally { setEvaluationBusy(false); }
  };
  const previewConfiguration = async () => {
    if (!agent || configBusy) return;
    setConfigBusy(true); setConfigError("");
    try {
      const response = await agent.call<any>("config_check.preview", {}, { actor: "human" });
      if (!response.ok) throw new Error(response.error?.message ?? "Could not read the configuration preview");
      if (currentAgentRef.current === agent) setConfigPreview(response.output);
    } catch (error) { if (currentAgentRef.current === agent) setConfigError(error instanceof Error ? error.message : String(error)); }
    finally { if (currentAgentRef.current === agent) setConfigBusy(false); }
  };
  const saveConfiguration = async () => {
    if (!agent || configBusy) return;
    setConfigBusy(true); setConfigError("");
    try {
      const response = await agent.call<any>("config_check.runs.start", {}, { actor: "human" });
      if (!response.ok) throw writeFailure(response, "Could not save the configuration review");
      if (currentAgentRef.current === agent) {
        const run = response.output?.run;
        if (run) { setConfigRuns(previous => [run, ...previous.filter(row => row.id !== run.id)].slice(0, 30)); setConfigPreview(run.result); }
      }
    } catch (error) { if (currentAgentRef.current === agent) setConfigError(error instanceof Error ? error.message : String(error)); }
    finally { if (currentAgentRef.current === agent) setConfigBusy(false); }
  };
  const previewVulnerabilities = async () => {
    if (!agent || previewBusy) return;
    setPreviewBusy(true); setPreviewError("");
    try {
      const response = await agent.call<any>("vulnerability.preview", {}, { actor: "human" });
      if (!response.ok) throw new Error(response.error?.message ?? "Could not compare the saved packages");
      setVulnerabilityPreview(response.output);
    } catch (error) { setPreviewError(error instanceof Error ? error.message : String(error)); }
    finally { setPreviewBusy(false); }
  };
  useEffect(() => { setVulnerabilityPreview(null); setPreviewError(""); setSavedEvaluation(null); setConfigPreview(null); setConfigRuns([]); setConfigError(""); setConfigBusy(false); }, [agent]);
  useEffect(() => {
    if (!agent) return;
    let live = true;
    void agent.call<any>("config_check.runs.list", {}, { actor: "human" }).then(response => {
      if (live && currentAgentRef.current === agent && response.ok) setConfigRuns(response.output?.runs ?? []);
    }).catch(() => {});
    return () => { live = false; };
  }, [agent]);
  const modules = moduleRows(status);
  const switches = switchesOf(status);

  const contentGenerations = ["ioc_feed", "vulnerability_feed"]
    .map(kind => activeContent.generations?.[kind] ?? (activeContent.kind === kind ? activeContent : null))
    .filter((entry): entry is any => entry?.available === true);

  return (
    <Page testId="modules-view">
      <PageHeader
        title="Modules"
        description="What is watching this machine, and what is switched on."
      />

      <h2 className="t-label" style={{ margin: "0 0 var(--sp-2)", color: "var(--dim)" }}>
        CAPTURE
      </h2>
      {modules.length === 0 ? (
        <p className="t-body" data-testid="no-modules" style={{ color: "var(--mut)" }}>
          {/* Two different facts, and a blank list reads as the harmless one. */}
          {status
            ? "The Agent reports no capture modules. Nothing is being recorded."
            : "No Agent is connected, so nothing here can be read."}
        </p>
      ) : (
        <ul style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-2)" }}>
          {modules.map((m) => (
            <li
              key={m.id}
              className="card"
              data-testid={`module-${m.id}`}
              style={{ display: "grid", gap: "var(--sp-1)", padding: "var(--sp-3)" }}
            >
              <div style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)", flexWrap: "wrap" }}>
                <span
                  aria-hidden="true"
                  style={{
                    width: 8, height: 8, borderRadius: "var(--r-round)", flex: "none",
                    background: HEALTH_TONE[m.health] ?? "var(--dim)",
                  }}
                />
                <strong className="t-body" style={{ color: "var(--ink)" }}>{m.label}</strong>
                <span
                  className="t-meta"
                  style={{
                    padding: "1px var(--sp-2)", borderRadius: "var(--r-pill)",
                    background: m.health === "ok" ? "var(--ok-bg)" : "var(--warn-bg)",
                    color: HEALTH_TONE[m.health] ?? "var(--mut)",
                  }}
                >
                  {m.health === "ok" ? "running" : m.health}
                </span>
                <code className="t-code" style={{ color: "var(--dim)" }}>{m.id}</code>
              </div>
              {m.what ? (
                <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>{m.what}</p>
              ) : null}
              {/* The Agent's own note — this is where "eBPF unavailable, using
                  the /proc poller" reaches the user, which is the single most
                  important sentence about what it can see. */}
              {m.note ? (
                <p className="t-meta" data-testid={`module-note-${m.id}`}
                   style={{ margin: 0, color: "var(--mut)" }}>
                  {m.note}
                </p>
              ) : null}
              {m.last_error ? (
                <p className="t-meta" style={{ margin: 0, color: "var(--hot)" }}>{m.last_error}</p>
              ) : null}
            </li>
          ))}
        </ul>
      )}

      <h2 className="t-label" style={{ margin: "var(--sp-5) 0 var(--sp-2)", color: "var(--dim)" }}>
        SWITCHES
      </h2>
      <ul
        data-testid="switches"
        style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-2)" }}
      >
        {switches.map((s) => (
          <li
            key={s.id}
            className="card"
            data-testid={`switch-${s.id}`}
            style={{ display: "grid", gap: "var(--sp-1)", padding: "var(--sp-3)" }}
          >
            <div style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)" }}>
              <strong className="t-body" style={{ color: "var(--ink)" }}>{s.label}</strong>
              <span
                className="t-meta"
                data-testid={`switch-state-${s.id}`}
                style={{
                  padding: "1px var(--sp-2)", borderRadius: "var(--r-pill)",
                  background: surprising(s) ? "var(--warn-bg)" : "var(--neutral-bg)",
                  color: surprising(s) ? "var(--warn)" : "var(--mut)",
                }}
              >
                {s.state === "on" ? "ON" : "OFF"}
              </span>
            </div>
            <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>{s.meaning}</p>
          </li>
        ))}
      </ul>
      {switches.length > 0 ? (
        <p className="t-meta" style={{ margin: "var(--sp-2) 0 0", color: "var(--dim)" }}>
          These are read here and changed in the Agent's own config. No button
          on this screen can turn one on.
        </p>
      ) : null}

      <section aria-label="Offline content" style={{ marginTop: "var(--sp-5)" }}>
        <h2 className="t-label" style={{ margin: "0 0 var(--sp-2)", color: "var(--dim)" }}>OFFLINE CONTENT</h2>
        {contentGenerations.length ? (
          <div data-testid="active-content-generation">
            {contentGenerations.map((entry) => (
              <p key={entry.kind} className="t-meta" style={{ color: "var(--warn)" }}>
                Active {entry.kind === "ioc_feed" ? "IOC feed" : "vulnerability feed"} {entry.version} · {entry.entry_count} entries · {entry.trust}{entry.signing_key_id ? ` (key ${entry.signing_key_id})` : ""} · generation {entry.generation}
              </p>
            ))}
          </div>
        ) : <p className="t-body" style={{ color: "var(--mut)" }}>No offline content generation is active.</p>}
        <p className="t-body" style={{ color: "var(--mut)" }}>Import a versioned IOC or vulnerability JSON bundle stored on this computer. {activeContent.verification_available ? "This Agent can verify bundles signed by an owner-configured key." : "This Agent has no signing key configured; imports need an explicit unverified acknowledgement."} Imported content is stored locally. IOC matches appear only in a read-only preview and do not create alerts.</p>
        <label className="t-body" style={{ display: "grid", gap: "var(--sp-1)", maxWidth: 640 }}>
          Choose offline JSON file
          <input type="file" accept=".json,application/json" disabled={!agent || importing} data-testid="offline-content-file"
            onChange={async (e) => {
              const file=e.currentTarget.files?.[0]; if (!file) return;
              setContentFile(file.name); setUnverifiedConfirmed(false);
              try { const parsed = JSON.parse(await file.text()); setCandidateContent(parsed); setImportTrust(parsed?.signature && activeContent.verification_available ? "verified" : "unverified"); setJobError(""); }
              catch { setCandidateContent(null); setJobError("The selected file is not valid JSON."); }
            }} />
        </label>
        {contentFile ? <p className="t-meta" style={{ color: "var(--mut)" }}>Selected: {contentFile}</p> : null}
        {candidateContent?.signature && activeContent.verification_available ? (
          <label className="t-body" style={{ display: "grid", gap: "var(--sp-1)", marginTop: "var(--sp-2)", maxWidth: 420 }}>
            Import trust
            <select aria-label="Import trust" value={importTrust} onChange={e => { setImportTrust(e.currentTarget.value as "verified" | "unverified"); setUnverifiedConfirmed(false); }} disabled={importing}>
              <option value="verified">Verify signature with this Agent's trusted key</option>
              <option value="unverified">Import without trusting the signature</option>
            </select>
          </label>
        ) : null}
        {importTrust === "unverified" ? <label className="t-body" style={{ display: "flex", gap: "var(--sp-2)", marginTop: "var(--sp-2)" }}>
          <input type="checkbox" checked={unverifiedConfirmed} onChange={(e) => setUnverifiedConfirmed(e.currentTarget.checked)} disabled={!candidateContent || importing} />
          I understand this content has not been signature-verified.
        </label> : <p className="t-meta">The Agent will check the signature before activating this bundle.</p>}
        <button onClick={() => void importContent()} disabled={!agent || !candidateContent || (importTrust === "unverified" && !unverifiedConfirmed) || importing} data-testid="import-offline-content">
          {importing ? "Validating…" : "Validate and activate"}
        </button>
        {jobError ? <p role="alert" className="t-meta" style={{ color: "var(--hot)" }}>{jobError}</p> : null}
      </section>

      <section aria-label="Inventory review jobs" style={{ marginTop: "var(--sp-5)" }}>
        <h2 className="t-label" style={{ margin: "0 0 var(--sp-2)", color: "var(--dim)" }}>INVENTORY REVIEWS</h2>
        <p className="t-body" style={{ color: "var(--mut)" }}>Save a bounded snapshot of running programs or installed operating-system packages. These are observations, not security verdicts. Package inventory currently supports Debian-family systems.</p>
        <button onClick={() => void startInventory("process_inventory")} disabled={!agent || starting} data-testid="start-inventory-review">{starting ? "Starting…" : "Review running programs"}</button>
        <button onClick={() => void startInventory("package_inventory")} disabled={!agent || starting} data-testid="start-package-review">{starting ? "Starting…" : "Review installed packages"}</button>
        {jobError ? <p role="alert" className="t-meta" style={{ color: "var(--hot)" }}>{jobError}</p> : null}
        {jobs.map((job) => <article key={job.id} className="card" data-testid={"scan-job-"+job.id} style={{ marginTop: "var(--sp-2)", padding: "var(--sp-3)" }}>
          <strong className="t-body">{job.kind === "package_inventory" ? "Package inventory" : "Process inventory"} · {job.state}</strong>
          <p className="t-meta" style={{ color: "var(--mut)" }}>{job.processed} of {job.total} {job.kind === "package_inventory" ? "packages" : "programs"} recorded · source {job.source_completeness} · saved evidence {job.result_completeness ?? "unknown"} · {job.observed_at}</p>
          {job.state === "failed" && <p role="alert" className="t-meta" style={{ color: "var(--warn)" }}>{job.failure?.message ?? "This inventory review ended before its evidence was complete. Start a new review."}</p>}
          {job.truncated_item_count > 0 && <p className="t-meta" style={{ color: "var(--warn)" }}>{job.truncated_item_count} {job.kind === "package_inventory" ? "package" : "program"} record{job.truncated_item_count === 1 ? " was" : "s were"} shortened to stay within storage limits. Saved evidence is incomplete.</p>}
          {job.source_reason && <p role="alert" className="t-meta" style={{ color: "var(--warn)" }}>{job.source_reason}. Evidence is incomplete.</p>}
          <p className="t-meta" style={{ color: "var(--dim)" }}>Inventory only. No security verdict was evaluated.</p>
        </article>)}
      </section>
      <section aria-label="Docker recovery" style={{ marginTop: "var(--sp-5)" }}><h2 className="t-label" style={{ color:"var(--dim)" }}>DOCKER INVENTORY RECOVERY</h2><p className="t-body">Reconcile running and stopped containers from the local Docker daemon. This reads container metadata only and never controls containers. After you start an inventory, Symbiot watches local Docker container events and refreshes the bounded snapshot. If event coverage is interrupted, it marks the inventory uncertain and reconciles it.</p><label className="t-body" style={{display:"flex",gap:"var(--sp-2)"}}><input type="checkbox" checked={dockerGap} onChange={e=>setDockerGap(e.target.checked)}/>Docker events were missed; reconcile current inventory.</label><button type="button" data-testid="reconcile-docker" disabled={!agent||dockerBusy} onClick={()=>void reconcileDocker()}>{dockerBusy?"Checking local Docker…":dockerGap?"Reconcile after missed Docker events":"Check Docker inventory"}</button>{dockerError&&<p role="alert">{dockerError}</p>}<p className="t-meta" data-testid="docker-status">{dockerInventory?.available&&dockerInventory?.daemon_available?`Last inventory: ${dockerInventory.count} containers · ${dockerInventory.uncertain?"uncertain":"current"} · ${dockerInventory.continuous_watching?"event watcher active":"event watcher unavailable"}${dockerInventory.watcher_error?" · "+dockerInventory.watcher_error:""} · ${dockerInventory.observed_at}`:dockerInventory?.available?`Saved baseline: ${dockerInventory.count} containers · daemon unavailable; inventory is uncertain and event watching is off.`:dockerInventory?.daemon_available?"Local Docker daemon is available; no inventory exists yet. Start one to enable event watching.":"Docker daemon unavailable or not yet checked. This is not an empty container list."}</p>{dockerInventory?.available&&<button type="button" data-testid="stop-docker-watching" onClick={()=>void stopDockerWatching()}>Stop event watching and delete inventory</button>}</section>
      <section aria-label="File baseline recovery" style={{ marginTop: "var(--sp-5)" }}><h2 className="t-label" style={{ color:"var(--dim)" }}>FILE BASELINE RECOVERY</h2><p className="t-body">Choose folders whose file metadata you want to compare. The Agent reads names, sizes, and modified times only; it does not read file contents. After the first snapshot, the Agent watches selected folders for changes and rescans within fixed limits. If the watcher loses events or cannot access a folder, the baseline is marked uncertain.</p><label className="t-body" style={{display:"grid",gap:"var(--sp-1)"}}>Folders (absolute path, one per line)<textarea aria-label="Folders to reconcile" rows={3} value={fileRoots} onChange={e=>setFileRoots(e.target.value)} placeholder="/home/you/Documents" /></label><label className="t-body" style={{display:"flex",gap:"var(--sp-2)",marginTop:"var(--sp-2)"}}><input type="checkbox" checked={fileGap} onChange={e=>setFileGap(e.target.checked)}/>I missed file events; reconcile the current state and mark this gap.</label><button type="button" data-testid="reconcile-file-baseline" disabled={!agent||fileBusy||!fileRoots.trim()} onClick={()=>void reconcileFiles()}>{fileBusy?"Scanning selected folders…":fileGap?"Reconcile after missed events":"Scan selected folders"}</button>{fileBaseline&&<p className="t-meta" data-testid="file-baseline-status">{fileBaseline.available?`Generation ${fileBaseline.generation} · observed ${fileBaseline.observed_at} · ${fileBaseline.root_count} folders · ${fileBaseline.uncertain?"uncertain":"current"} · +${fileBaseline.counts?.added??0} / ~${fileBaseline.counts?.changed??0} / -${fileBaseline.counts?.removed??0} · ${fileBaseline.continuous_watching?"watcher active":"watcher unavailable"}${fileBaseline.watcher_error?" · "+fileBaseline.watcher_error:""}`:"No file baseline exists yet. Create a snapshot to start file watching."}</p>}{fileBaseline?.available&&<button type="button" data-testid="stop-file-watching" onClick={()=>void stopFileWatching()}>Stop watching and delete baseline</button>}</section>
      <section aria-label="Configuration preview" style={{ marginTop: "var(--sp-5)" }}>
        <h2 className="t-label" style={{ color: "var(--dim)" }}>LINUX CONFIGURATION PREVIEW</h2>
        <p className="t-body" style={{ color: "var(--mut)" }}>Check selected SSH base, shared-folder, kernel, network, account-file, and sudoers-file metadata and NOPASSWD tags on this Agent. SSH Match rules and other connection contexts still need a full review. These observations do not replace the full Config Check or give this machine a passing security score.</p>
        <button type="button" data-testid="preview-configuration" disabled={!agent || configBusy} onClick={() => void previewConfiguration()}>{configBusy ? "Checking settings…" : "Check these settings"}</button>
        <button type="button" data-testid="save-configuration" disabled={!agent || configBusy} onClick={() => void saveConfiguration()} style={{ marginLeft: "var(--sp-2)" }}>Save a fresh review</button>
        <p className="t-meta">Saved reviews keep the checked settings and time on this Agent. They remain partial and never count as a passing security assessment.</p>
        {configRuns.length > 0 && <details data-testid="saved-configuration-runs"><summary>{configRuns.length} saved configuration {configRuns.length === 1 ? "review" : "reviews"}</summary>{configRuns.map((run: any) => <p key={run.id} className="t-meta">{run.observed_at} · {run.result?.passed ?? 0} met · {run.result?.failed ?? 0} need review · {run.result?.unknown ?? 0} unknown · partial</p>)}</details>}
        {configError && <p role="alert" className="t-meta" style={{ color: "var(--hot)" }}>{configError}</p>}
        {configPreview && <div data-testid="configuration-preview-result" className="t-meta">
          <p>Met: {configPreview.passed} · Needs review: {configPreview.failed} · Could not check: {configPreview.unknown}. {configPreview.checks?.length ?? 0} settings reviewed. The full baseline and scored results are still being built.</p>
          <p>{configPreview.reason ?? "This is a partial preview, not a passing security check."}</p>
          {(configPreview.checks ?? []).map((check: any) => <article key={check.id} className="card" style={{ marginTop: "var(--sp-2)", padding: "var(--sp-3)" }}>
            <strong>{check.title} · {check.status === "passed" ? "meets this check" : check.status === "failed" ? "needs review" : "could not be checked"}</strong>
            <p style={{ margin: "var(--sp-1) 0" }}>{check.why}</p>
            {check.status === "failed" && <p style={{ margin: 0 }}>Suggested fix: {check.fix}</p>}
            {check.status === "unknown" && check.reason && <p style={{ margin: 0 }}>Reason: {check.reason}</p>}
          </article>)}
        </div>}
      </section>
      <section aria-label="Assessment coverage" style={{ marginTop: "var(--sp-5)" }}>
        <h2 className="t-label" style={{ color: "var(--dim)" }}>ASSESSMENTS</h2>
        <p className="t-body" data-testid="assessment-status">
          {assessment?.status === "partial"
            ? "A vulnerability review is recorded. Config Check remains unknown. No check is counted as passing."
            : assessment?.status === "unknown"
              ? "Assessment status: unknown. No check is counted as passing."
              : "Loading assessment coverage…"}
        </p>
        {assessment?.checks?.map((check:any) => <p key={check.id} className="t-meta">
          {check.id}: {check.status} · {check.reason}
        </p>)}
        {assessment?.vulnerability_content?.available && <p className="t-meta" data-testid="vulnerability-content-status">
          Imported vulnerability feed ({assessment.vulnerability_content.trust}, {assessment.vulnerability_content.entry_count} entries)
          · source {assessment.vulnerability_content.freshness?.state ?? "unknown"}
          · {assessment.vulnerability_content.consumed ? "used by the saved review" : "not yet used by a saved review"}; it cannot establish a passing check.
        </p>}
        {assessment?.inventory?.job?.id && <p className="t-meta">
          Latest inventory evidence: {assessment.inventory.freshness ?? "unknown"}
          {assessment.inventory.source_age?.state === "stale" ? " · older than 24 hours; start a new review" : assessment.inventory.source_age?.state === "clock_skew" ? " · clock mismatch; check system time" : ""}
          · job {assessment.inventory.job.state} · observed {assessment.inventory.job.observed_at}. Inventory does not establish a passing assessment.
        </p>}
        {assessment?.package_inventory?.job?.id && <p className="t-meta" data-testid="package-inventory-status">
          Installed-package evidence: {assessment.package_inventory.freshness ?? "unknown"}
          · {assessment.package_inventory.job.processed} of {assessment.package_inventory.job.total} packages recorded
          · observed {assessment.package_inventory.job.observed_at}. Use a saved review or bounded preview to compare this snapshot with the feed.
          Inventory alone cannot establish a passing check.
        </p>}
      </section>
      <section aria-label="Saved vulnerability review" style={{ marginTop: "var(--sp-5)" }}>
        <h2 className="t-label" style={{ color: "var(--dim)" }}>KNOWN VULNERABILITY REVIEW</h2>
        <p className="t-body">Save a review of installed Debian-family packages against the active offline feed. It can resume after an interruption and keeps its package and feed identity.</p>
        <button type="button" data-testid="start-vulnerability-evaluation"
          disabled={!agent || evaluationBusy || assessment?.package_inventory?.freshness !== "complete" || !assessment?.vulnerability_content?.available}
          onClick={() => void startVulnerabilityEvaluation()}>
          {evaluationBusy ? "Starting…" : "Save vulnerability review"}
        </button>
        {evaluationError && <p role="alert" className="t-meta">{evaluationError}</p>}
        {savedEvaluation && <div className="t-meta" data-testid="saved-vulnerability-evaluation">
          <p>Review {savedEvaluation.id} · {savedEvaluation.state} · {savedEvaluation.status}
            · feed trust {savedEvaluation.trust} · coverage {savedEvaluation.coverage}.</p>
          <p>{savedEvaluation.matched_count ?? 0} matching advisories. This review does not count as a passing security check.</p>
          {savedEvaluation.state !== "queued" && savedEvaluation.state !== "running" &&
            assessment?.vulnerability_evaluation?.latest?.id === savedEvaluation.id &&
            assessment.vulnerability_evaluation.current === false &&
            <p>This saved review uses older or missing evidence. Start a new review.</p>}
          {savedEvaluation.reason && <p>{savedEvaluation.reason}</p>}
          {(savedEvaluation.findings ?? []).map((finding:any, index:number) => <p key={index}>
            {finding.package} {finding.installed_version} · {finding.advisory} · {finding.severity}
            {finding.summary ? " · " + finding.summary : ""}
          </p>)}
        </div>}
      </section>
      <section aria-label="Vulnerability preview" style={{ marginTop: "var(--sp-5)" }}>
        <h2 className="t-label" style={{ color: "var(--dim)" }}>KNOWN VULNERABILITY PREVIEW</h2>
        <p className="t-body">Compare saved Debian-family package versions with the imported offline feed. Findings are evidence to review; an empty preview is not a safety pass.</p>
        <button type="button" data-testid="preview-vulnerabilities" disabled={!agent || previewBusy || !assessment?.package_inventory?.job?.id || !assessment?.vulnerability_content?.available} onClick={() => void previewVulnerabilities()}>{previewBusy ? "Comparing…" : "Compare packages with feed"}</button>
        {previewError && <p role="alert" className="t-meta">{previewError}</p>}
        {vulnerabilityPreview && vulnerabilityPreview.generation === assessment?.vulnerability_content?.generation && vulnerabilityPreview.package_job_id === assessment?.package_inventory?.job?.id && <div data-testid="vulnerability-preview-result" className="t-meta">
          {vulnerabilityPreview.available ? <>
            <p>Feed trust: {vulnerabilityPreview.trust} · coverage: {vulnerabilityPreview.coverage} · {vulnerabilityPreview.comparisons} version comparisons · {vulnerabilityPreview.matched_count} matching advisories. {vulnerabilityPreview.truncated ? "The preview hit a limit; some matches may be missing." : ""}</p>
            <p>Package source: {vulnerabilityPreview.package_freshness?.state ?? "unknown"} · feed source: {vulnerabilityPreview.content_freshness?.state ?? "unknown"}. This preview cannot establish a passing check.</p>
            {(vulnerabilityPreview.findings ?? []).map((finding:any, index:number) => <p key={index}>{finding.package} {finding.installed_version} · {finding.advisory} · {finding.severity}{finding.summary ? " · " + finding.summary : ""}</p>)}
            {vulnerabilityPreview.matched_count === 0 && <p>No matches in this bounded preview; this is not a passing check.</p>}
          </> : <p>{vulnerabilityPreview.reason ?? "A complete package inventory and imported feed are required."}</p>}
        </div>}
      </section>
      <h2 className="t-label" style={{ margin: "var(--sp-5) 0 var(--sp-2)", color: "var(--dim)" }}>
        NOT IN THIS BUILD
      </h2>
      <ul
        data-testid="absent-modules"
        style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-1)" }}
      >
        {NOT_IN_THIS_BUILD.map(([name, needs]) => (
          <li
            key={name}
            className="t-body"
            style={{ display: "flex", gap: "var(--sp-2)", color: "var(--dim)", alignItems: "baseline" }}
          >
            <Icon name="Minus" size={13} />
            <span><strong style={{ color: "var(--mut)" }}>{name}</strong> — needs {needs}.</span>
          </li>
        ))}
      </ul>
    </Page>
  );
}
