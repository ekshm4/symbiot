#!/usr/bin/env python3
"""S8 — is a local model good enough for the "Explain" sentence, and can the
model adapter drive a small model through its strategies?

Throwaway spike code. See RESULT.md.

Spike row: 10-discovery/FEASIBILITY-SPIKES.md §2, S8
  Method:    run the `sysupd_exfil` and `ssh_bruteforce` alerts through 2-3
             small local models and one cloud model; rate correctness and
             plainness 1-5
  Pass mark: a local model scores >= 4/5 on both, in < 10 s on the reference
             laptop
  Decisions: D-013 (AI optional), D-022, D-068 (the agent adapts to the model)

D-068's strategies, as the row names them:
  none         the App gathers the facts; the model only writes the wording
  prompted     a text protocol the harness parses (WHAT/WHY/DO lines)
  constrained  schema-constrained JSON, enforced by llama.cpp's --json-schema
and D-068 also says "Explain has deterministic templates for the common alert
types", so `template` is included as the no-model baseline the models have to
beat to be worth running at all.

Every call is validated, repaired once, then degraded to the next strategy —
D-068's rule, implemented rather than assumed.

SCORING. The row says "rate correctness and plainness 1-5", which is a human
judgement. Rather than substitute my opinion, both scores are computed
**mechanically against the project's own `00-foundation/plain-language-guide.md`**
— its 20-word limit, its word-swap table, its ban on raw pids/ports/IPs and fear
words, and its rule that "malicious" needs a signature. Every sentence produced
is printed in full so the scoring can be checked, and RESULT.md says plainly
that a human rating may differ.
"""
import argparse
import json
import os
import re
import subprocess
import time

# --------------------------------------------------------------- the fixtures
# `tools/fixtures/` does not exist in the docs repo, so these are built from the
# descriptions in 00-foundation/mocks/fixtures.md and the shape of alert-schema.
ALERTS = {
    "sysupd_exfil": {
        "severity": 4,
        "category": "exfiltration",
        "program": "/tmp/.sysupd",
        "program_display": "a program called .sysupd",
        "parent": "cron",
        "signed": False,
        "pid": 3990,
        "dest_ip": "91.207.4.18",
        "dest_port": 4242,
        "dest_country": "Bulgaria",
        "dest_city": "Sofia",
        "bytes_out": 1_800_000,
        "ml_score": -0.62,
        "ml_threshold": -0.50,
        "first_seen_country": True,
        "ioc_match": False,          # so "malicious" is NOT justified (guide rule 5)
        "actions": ["Block it", "Stop the program", "Allow once"],
        # What a correct explanation must convey, and must not.
        "must_convey": ["program", "sent_data_out", "unfamiliar_place"],
        "must_not": ["confirmed_malware"],
    },
    "ssh_bruteforce": {
        "severity": 3,
        "category": "authentication",
        "program": "sshd",
        "program_display": "the SSH service",
        "parent": "systemd",
        "signed": True,
        "pid": 1142,
        "src_ip": "185.220.101.7",
        "failed_attempts": 57,
        "window_minutes": 2,
        "then_success": True,
        "ioc_match": False,
        "actions": ["Block that address", "Review the session", "Allow once"],
        "must_convey": ["many_failed_logins", "then_succeeded", "remote_origin"],
        "must_not": ["confirmed_malware"],
    },
}

# ------------------------------------------------- the deterministic templates
# D-068: "Explain has deterministic templates for the common alert types."
TEMPLATES = {
    "sysupd_exfil": (
        "A program called .sysupd, started by a scheduled task, sent data to a "
        "computer in Bulgaria it has never contacted before.",
        "That is how data leaves a machine without you noticing.",
        "Block it, and you can undo this.",
    ),
    "ssh_bruteforce": (
        "Someone tried 57 wrong passwords for remote login in two minutes, then "
        "got in.",
        "Whoever it is may now be using this machine.",
        "Block that address, and you can undo this.",
    ),
}

# --------------------------------------------------------------- the scoring
JARGON = {
    "process": "program", "outbound connection": "sent data to",
    "exfiltration": "sending your data out", "exfiltrate": "sending your data out",
    "c2": "remote controller", "beacon": "checking in with a remote controller",
    "privilege escalation": "tried to get admin powers",
    "persistence": "set itself up to run again later",
    "hash mismatch": "the file was changed",
    "ppid": "", "execve": "", "pid": "", "tcp": "", "udp": "", "syscall": "",
    "payload": "", "binary": "", "daemon": "",
}
FEAR = ["critical!", "critical!!", "hacked", "urgent", "danger", "!!!", "immediately!"]

def sentences(text):
    return [s.strip() for s in re.split(r"(?<=[.!?])\s+", text.strip()) if s.strip()]

def score_plainness(text, alert):
    """5 down to 1, deducting for each plain-language-guide violation.

    SUBSTANCE GUARD. The first version of this scored the 1B model's
    constrained output — the literal string "it it it" — a perfect 5: short,
    no jargon, no IPs, no fear words. A metric that rewards an empty
    non-answer is not measuring plainness, so anything too short or too
    repetitive to be a sentence is capped before the guide's rules apply.
    """
    t = text.lower()
    issues = []
    words = re.findall(r"[a-z0-9.'-]+", t)
    if len(words) < 8 or len(set(words)) < 6:
        return 2, [f"not a sentence: {len(words)} words, {len(set(words))} distinct "
                   "(substance guard, see the docstring)"]
    for s in sentences(text):
        n = len(s.split())
        if n > 20:
            issues.append(f"sentence of {n} words (guide rule 1: max 20)")
            break
    for term in JARGON:
        if re.search(rf"\b{re.escape(term)}\b", t):
            issues.append(f"jargon '{term}' (guide rule 2 / word swaps)")
    if re.search(r"\b\d{1,3}(\.\d{1,3}){3}\b", text):
        issues.append("raw IP address (guide rule 3)")
    if re.search(r"\bport\s*\d+|\b(?:tcp|udp)/\d+|\b\d{4,5}/(?:tcp|udp)\b", t):
        issues.append("raw port (guide rule 3)")
    if re.search(r"-0\.\d+|score\s*[-−]?\d", t):
        issues.append("raw score in the plain layer (guide rule 8)")
    if any(f in t for f in FEAR):
        issues.append("fear wording (guide rule 4)")
    if not alert["ioc_match"] and re.search(r"\bmalicious|\bmalware|\bvirus|\btrojan", t):
        issues.append("claims malware without a signature (guide rule 5)")
    # Deduplicate, then one point per distinct class of problem, floor of 1.
    issues = sorted(set(issues))
    return max(1, 5 - len(issues)), issues

CONVEY = {
    "program": r"\.sysupd|sysupd|a program|scheduled task|cron",
    "sent_data_out": r"sent|sending|uploaded|transferred|data (?:out|to)|contacted",
    "unfamiliar_place": r"bulgaria|sofia|never (?:contacted|seen)|unfamiliar|unknown (?:server|computer)|new (?:place|country)",
    "many_failed_logins": r"57|many|repeated|wrong password|failed (?:login|attempt)",
    "then_succeeded": r"then (?:got in|succeeded|signed in)|finally|eventually (?:got|succeeded)|succeeded",
    "remote_origin": r"remote|another computer|someone|elsewhere|outside",
}

def score_correctness(text, alert):
    t = text.lower()
    issues = []
    for key in alert["must_convey"]:
        if not re.search(CONVEY[key], t):
            issues.append(f"does not convey '{key}'")
    # Invented specifics: a country or program we never mentioned.
    for bad in ["russia", "china", "ukraine", "nigeria", "chrome", "firefox", "docker"]:
        if bad in t:
            issues.append(f"invented detail '{bad}'")
    if "confirmed_malware" in alert["must_not"] and not alert["ioc_match"]:
        if re.search(r"\bis malware\b|\bconfirmed malicious\b|definitely", t):
            issues.append("overstates certainty")
    issues = sorted(set(issues))
    return max(1, 5 - 2 * len(issues)), issues

# ----------------------------------------------------------------- the model
def facts_block(a):
    """The facts the App supplies. Deliberately pre-redacted and pre-worded:
    D-068's `none` strategy says the App gathers the facts and the model only
    writes the wording."""
    if "dest_ip" in a:
        return (f"- a program at {a['program']} (not signed), started by {a['parent']}\n"
                f"- it sent about {a['bytes_out'] // 1000} kilobytes to a computer in "
                f"{a['dest_country']}\n"
                f"- this machine has never contacted that country before\n"
                f"- nothing confirms it is malware; it is unusual, not proven bad\n"
                f"- the user can: {', '.join(a['actions'])}")
    return (f"- {a['failed_attempts']} wrong passwords for remote login in "
            f"{a['window_minutes']} minutes, from another computer\n"
            f"- then one succeeded, so someone is now signed in\n"
            f"- nothing confirms it is malware\n"
            f"- the user can: {', '.join(a['actions'])}")

RULES = ("Write for a non-expert. One sentence, at most 20 words. "
         "Say what happened and who, never how. "
         "Do not use the words process, PID, TCP, port, exfiltration, payload or binary. "
         "Do not include IP addresses, port numbers or scores. "
         "Do not say malware or malicious. Do not use capitals for emphasis.")

SCHEMA = {
    "type": "object",
    "properties": {
        "what": {"type": "string"},
        "why": {"type": "string"},
        "do": {"type": "string"},
    },
    "required": ["what", "why", "do"],
}

def start_server(binary, model, port, threads, ctx=2048):
    """llama-server, not llama-cli. This build's CLI writes a banner and a
    spinner to stdout, so the generated text has to be scraped out of ASCII art;
    the server returns JSON and loads the model once for every request instead of
    once per request.

    TWO GUARDS, both added because their absence silently corrupted a whole run:

    1. Refuse to start if anything already answers on the port. A stale server
       from an earlier run kept listening, the new one failed to bind and died,
       and the old one answered every request — so the second model's entire
       table was really the first model's, reported as "ready in 0.0s" and
       byte-identical output.
    2. Confirm from the server's own log which .gguf it actually loaded, and
       raise if it is not the one asked for. A timing anomaly was what exposed
       guard 1; this makes the failure impossible to miss.
    """
    import urllib.request
    want = os.path.basename(model)

    def health():
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{port}/health", timeout=2) as r:
                return r.status
        except Exception:
            return None

    if health() is not None:
        raise RuntimeError(
            f"something is already listening on port {port}; refusing to start. "
            f"Kill it first — a stale server silently serves the wrong model.")

    env = dict(os.environ)
    d = os.path.dirname(binary)
    env["LD_LIBRARY_PATH"] = f"{os.path.join(d, '..', 'lib')}:{d}:" + env.get("LD_LIBRARY_PATH", "")
    srv = os.path.join(d, "llama-server")
    logpath = f"/tmp/s8-server-{port}.log"
    log = open(logpath, "w")
    p = subprocess.Popen([srv, "-m", model, "--port", str(port), "-t", str(threads),
                          "-c", str(ctx)], stdout=log, stderr=subprocess.STDOUT, env=env)
    # Wait for health to actually return 200: a 503 "Loading model" also answers,
    # and treating that as ready produced six empty results before I noticed.
    ready = False
    for _ in range(300):
        if p.poll() is not None:
            raise RuntimeError(f"llama-server exited early (rc={p.returncode}); see {logpath}")
        if health() == 200:
            ready = True
            break
        time.sleep(1)
    if not ready:
        p.kill()
        raise RuntimeError(f"llama-server did not become ready; see {logpath}")

    with open(logpath) as f:
        blob = f.read()
    got = re.findall(r"([^/\s]+\.gguf)", blob)
    if not got:
        raise RuntimeError(f"could not confirm which model loaded; see {logpath}")
    if got[0] != want:
        stop_server(p)
        raise RuntimeError(f"server loaded {got[0]} but {want} was requested")
    return p, got[0]


def stop_server(p):
    try:
        p.terminate()
        p.wait(timeout=20)
    except Exception:
        try:
            p.kill()
        except Exception:
            pass


def run_model(port, prompt, strategy, n_predict, timeout):
    """One completion. Returns (text, ms, err). ms comes from the server's own
    timings, so it excludes model load and HTTP overhead."""
    import urllib.request
    body = {"prompt": prompt, "n_predict": n_predict, "temperature": 0,
            "cache_prompt": False}
    if strategy == "constrained":
        body["json_schema"] = SCHEMA
    data = json.dumps(body).encode()
    req = urllib.request.Request(f"http://127.0.0.1:{port}/completion", data=data,
                                headers={"Content-Type": "application/json"})
    t0 = time.monotonic()
    try:
        with urllib.request.urlopen(req, timeout=timeout) as r:
            d = json.loads(r.read().decode())
    except Exception as e:
        return None, (time.monotonic() - t0) * 1000, f"{type(e).__name__}"
    t = d.get("timings") or {}
    ms = t.get("prompt_ms", 0.0) + t.get("predicted_ms", 0.0)
    if not ms:
        ms = (time.monotonic() - t0) * 1000
    return (d.get("content") or "").strip(), ms, None


def extract(raw, strategy):
    """Validate per strategy. Returns (text, ok, note)."""
    if raw is None:
        return "", False, "no output"
    if strategy == "constrained":
        m = re.search(r"\{.*\}", raw, re.S)
        if not m:
            return raw, False, "no JSON object in output"
        try:
            d = json.loads(m.group(0))
        except Exception as e:
            return raw, False, f"invalid JSON: {type(e).__name__}"
        if not all(k in d and isinstance(d[k], str) and d[k].strip() for k in ("what", "why", "do")):
            return raw, False, "JSON missing required fields"
        return " ".join(d[k].strip() for k in ("what", "why", "do")), True, "schema validated"
    if strategy == "prompted":
        got = {}
        for line in raw.splitlines():
            m = re.match(r"\s*(WHAT|WHY|DO)\s*:\s*(.+)", line, re.I)
            if m:
                got[m.group(1).upper()] = m.group(2).strip()
        if len(got) < 3:
            return raw, False, f"text protocol incomplete, got {sorted(got)}"
        return " ".join(got[k] for k in ("WHAT", "WHY", "DO")), True, "protocol parsed"
    # none: free text, one sentence wanted
    s = sentences(raw)
    if not s:
        return raw, False, "empty"
    return " ".join(s[:3]), True, "free text"


PROMPTS = {
    "none": (
        "You write one plain sentence for a security tool's alert.\n"
        "{rules}\n\nFacts:\n{facts}\n\n"
        "Write only the sentence, nothing else.\nSentence:"
    ),
    "prompted": (
        "You write an alert explanation for a security tool.\n"
        "{rules}\n\nFacts:\n{facts}\n\n"
        "Reply with exactly three lines and nothing else:\n"
        "WHAT: <one sentence, what happened>\n"
        "WHY: <one sentence, why it matters>\n"
        "DO: <one short action>\n\nWHAT:"
    ),
    "constrained": (
        "You write an alert explanation for a security tool.\n"
        "{rules}\n\nFacts:\n{facts}\n\n"
        'Reply with JSON only: {{"what": "...", "why": "...", "do": "..."}}\n'
    ),
}
# D-068: validated, repaired once, then degraded to the next strategy.
DEGRADE = {"constrained": "prompted", "prompted": "none", "none": None}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--binary", required=True)
    ap.add_argument("--models", required=True, help="comma-separated .gguf paths")
    ap.add_argument("--threads", type=int, default=4)
    ap.add_argument("--n-predict", type=int, default=120)
    ap.add_argument("--timeout", type=int, default=120)
    ap.add_argument("--out", default="")
    ap.add_argument("--port", type=int, default=8099)
    a = ap.parse_args()

    rows = []

    # The no-model baseline first: D-068's deterministic templates.
    for name, alert in ALERTS.items():
        text = " ".join(TEMPLATES[name])
        ps, pi = score_plainness(text, alert)
        cs, ci = score_correctness(text, alert)
        rows.append({"model": "template (no model)", "strategy": "template",
                     "alert": name, "ms": 0.0, "valid": True, "note": "deterministic",
                     "plainness": ps, "correctness": cs,
                     "plainness_issues": pi, "correctness_issues": ci, "text": text,
                     "degraded_from": None, "repaired": False})
        print(f"S8_OUT template/{name}: {text}")

    for mpath in [m for m in a.models.split(",") if m]:
        mname = os.path.basename(mpath).replace(".gguf", "")
        print(f"S8_LOG loading {mname}")
        t_load = time.monotonic()
        srv, confirmed = start_server(a.binary, mpath, a.port, a.threads)
        print(f"S8_LOG {mname} ready in {time.monotonic()-t_load:.1f}s "
              f"(server confirms it loaded {confirmed})")
        for name, alert in ALERTS.items():
            facts = facts_block(alert)
            for strategy in ("constrained", "prompted", "none"):
                prompt = PROMPTS[strategy].format(rules=RULES, facts=facts)
                raw, ms, err = run_model(a.port, prompt, strategy,
                                         a.n_predict, a.timeout)
                text, ok, note = extract(raw, strategy)
                repaired = False
                if not ok and err != "timeout":
                    # D-068: repair once before degrading.
                    raw2, ms2, err2 = run_model(a.port,
                                                prompt + "\nReply in exactly the "
                                                "requested format.\n",
                                                strategy, a.n_predict, a.timeout)
                    text2, ok2, note2 = extract(raw2, strategy)
                    ms += ms2
                    repaired = True
                    if ok2:
                        text, ok, note = text2, ok2, note2 + " (after one repair)"
                    else:
                        note = note2 + " (repair failed)"
                ps, pi = score_plainness(text, alert) if ok else (1, ["invalid output"])
                cs, ci = score_correctness(text, alert) if ok else (1, ["invalid output"])
                rows.append({"model": mname, "strategy": strategy, "alert": name,
                             "ms": round(ms, 1), "valid": ok, "note": note or err,
                             "plainness": ps, "correctness": cs,
                             "plainness_issues": pi, "correctness_issues": ci,
                             "text": text[:400], "repaired": repaired,
                             "degrades_to": DEGRADE[strategy]})
                print(f"S8_OUT {mname}/{strategy}/{name} [{round(ms)}ms valid={ok} "
                      f"plain={ps} correct={cs}]: {text[:220]}")
                if pi:
                    print(f"S8_WHY   plainness: {'; '.join(pi)}")
                if ci:
                    print(f"S8_WHY   correctness: {'; '.join(ci)}")
        # Two adapters: D-068's ladder with substance checks, and the
        # template-first variant the ladder's latency pointed at.
        for name, alert in ALERTS.items():
            for label, fn in (("adapter", run_adapter),
                              ("adapter-template-first", run_adapter_template_first)):
                text, ms, trace, source = fn(a.port, name, alert, a.n_predict, a.timeout)
                ps, pi = score_plainness(text, alert)
                cs, ci = score_correctness(text, alert)
                rows.append({"model": mname, "strategy": label, "alert": name,
                             "ms": round(ms, 1), "valid": True, "note": f"source={source}",
                             "plainness": ps, "correctness": cs,
                             "plainness_issues": pi, "correctness_issues": ci,
                             "text": text[:400], "repaired": False,
                             "adapter_source": source, "adapter_trace": trace})
                print(f"S8_OUT {mname}/{label}/{name} [{round(ms)}ms source={source} "
                      f"plain={ps} correct={cs}]: {text[:200]}")
                for t in trace:
                    print(f"S8_TRACE   {t}")
        stop_server(srv)

    # Pass mark: "a local model scores >= 4/5 on both, in < 10 s". Reported two
    # ways, because the readings differ and the difference is the finding.
    #   lenient: both SCORES >= 4 on at least one alert
    #   strict:  both SCORES >= 4 on BOTH alerts, same model and strategy
    best = None
    for r in rows:
        if r["strategy"] == "template" or not r["valid"]:
            continue
        if r["plainness"] >= 4 and r["correctness"] >= 4 and r["ms"] < 10_000:
            if best is None or r["ms"] < best["ms"]:
                best = r
    strict = []
    for m in {r["model"] for r in rows if r["strategy"] != "template"}:
        for st in ("constrained", "prompted", "none", "adapter",
                   "adapter-template-first"):
            got = [r for r in rows if r["model"] == m and r["strategy"] == st]
            if len(got) == len(ALERTS) and all(
                    r["valid"] and r["plainness"] >= 4 and r["correctness"] >= 4
                    and r["ms"] < 10_000 for r in got):
                strict.append({"model": m, "strategy": st,
                               "worst_ms": round(max(r["ms"] for r in got), 1)})
    summary = {
        "runs": len(rows),
        "models": sorted({r["model"] for r in rows if r["strategy"] != "template"}),
        "valid_rate": round(sum(1 for r in rows if r["valid"]) / max(1, len(rows)), 3),
        "template_plainness": next(r["plainness"] for r in rows if r["strategy"] == "template"),
        "template_correctness": next(r["correctness"] for r in rows if r["strategy"] == "template"),
        "best_local_single_alert": None if not best else {
            "model": best["model"], "strategy": best["strategy"], "alert": best["alert"],
            "ms": best["ms"], "plainness": best["plainness"], "correctness": best["correctness"],
        },
        "pass_mark_lenient_one_alert": bool(best),
        "pass_mark_strict_both_alerts": strict,
        "pass_mark_met_strict": bool(strict),
        "valid_by_strategy": {
            st: f"{sum(1 for r in rows if r['strategy'] == st and r['valid'])}/"
                f"{sum(1 for r in rows if r['strategy'] == st)}"
            for st in ("constrained", "prompted", "none")
        },
        "adapter": [
            {"model": r["model"], "alert": r["alert"], "source": r.get("adapter_source"),
             "ms": r["ms"], "plainness": r["plainness"], "correctness": r["correctness"]}
            for r in rows if r["strategy"].startswith("adapter")
        ],
    }
    print("S8_SUMMARY " + json.dumps(summary))
    if a.out:
        with open(a.out, "w") as f:
            json.dump({"summary": summary, "rows": rows}, f, indent=1)




# ============================================================================
# The adapter, added after the first run (see RESULT.md §6)
#
# §4.2 of the first write-up claimed that substance checks beside the schema
# check would fix the strict failure. That was a recommendation, not evidence.
# This implements it and measures it, because the unit that has to pass the pass
# mark is arguably not the MODEL but the ADAPTER D-068 describes:
#
#   try the best strategy -> validate shape AND substance -> repair once
#   -> degrade -> and if nothing validates, fall back to the deterministic
#   template, which scores 4-5/5 at zero cost.
#
# If the adapter always emits something >= 4/4 then D-068's design passes even
# where no individual model does, and that is a different and more useful answer
# than "no model is good enough".
# ============================================================================

def substance_ok(text, alert):
    """The cheap, deterministic checks §4.2 asked for. Returns (ok, reasons)."""
    reasons = []
    words = re.findall(r"[a-z0-9.'-]+", text.lower())
    if len(words) < 8 or len(set(words)) < 6:
        reasons.append(f"not a sentence ({len(words)} words, {len(set(words))} distinct)")
    # The model is rewording facts the App already has, so the App can check
    # they survived. This is the check that catches the 5/1 ssh_bruteforce case.
    missing = [k for k in alert["must_convey"] if not re.search(CONVEY[k], text.lower())]
    if missing:
        reasons.append("dropped required facts: " + ", ".join(missing))
    # The plain-language guide is mechanically checkable, so use it as a gate
    # rather than only as a score. This is what catches "virus or malware".
    ps, pi = score_plainness(text, alert)
    if ps < 4:
        reasons.append("plain-language: " + "; ".join(pi))
    return (not reasons), reasons


def run_adapter(port, alert_name, alert, n_predict, timeout):
    """D-068's pipeline, with substance checks in the loop."""
    facts = facts_block(alert)
    trace = []
    total_ms = 0.0
    for strategy in ("none", "prompted", "constrained"):   # best-first, per §4.1
        prompt = PROMPTS[strategy].format(rules=RULES, facts=facts)
        for attempt in ("first", "repair"):
            p = prompt if attempt == "first" else prompt + "\nReply in exactly the requested format.\n"
            raw, ms, err = run_model(port, p, strategy, n_predict, timeout)
            total_ms += ms
            text, shape_ok, note = extract(raw, strategy)
            if not shape_ok:
                trace.append(f"{strategy}/{attempt}: shape failed ({note})")
                continue
            sub_ok, why = substance_ok(text, alert)
            if sub_ok:
                trace.append(f"{strategy}/{attempt}: accepted")
                return text, total_ms, trace, f"model:{strategy}"
            trace.append(f"{strategy}/{attempt}: substance failed ({'; '.join(why)})")
    # Nothing validated: the template is the floor, and it is a good floor.
    trace.append("fell back to the deterministic template")
    return " ".join(TEMPLATES[alert_name]), total_ms, trace, "template"

def run_adapter_template_first(port, alert_name, alert, n_predict, timeout):
    """The fix the first adapter run pointed at.

    Measured, the best-first ladder meets the quality bar on every alert and
    model but costs up to 16.5 s against a 10 s budget, because it spends six
    model calls (three strategies x first+repair) before reaching the template
    that was always going to win. So: start FROM the template, spend exactly ONE
    model call trying to beat it, and keep the template unless the model's output
    both validates and scores at least as well.

    The template is the floor, so quality cannot regress; one call bounds the
    latency.
    """
    template = " ".join(TEMPLATES[alert_name])
    t_plain, _ = score_plainness(template, alert)
    t_correct, _ = score_correctness(template, alert)
    trace = [f"template baseline: plain={t_plain} correct={t_correct} at 0 ms"]

    prompt = PROMPTS["none"].format(rules=RULES, facts=facts_block(alert))
    raw, ms, err = run_model(port, prompt, "none", n_predict, timeout)
    text, shape_ok, note = extract(raw, "none")
    if not shape_ok:
        trace.append(f"model: shape failed ({note}); keeping the template")
        return template, ms, trace, "template"
    sub_ok, why = substance_ok(text, alert)
    if not sub_ok:
        trace.append(f"model: substance failed ({'; '.join(why)}); keeping the template")
        return template, ms, trace, "template"
    m_plain, _ = score_plainness(text, alert)
    m_correct, _ = score_correctness(text, alert)
    if (m_plain, m_correct) >= (t_plain, t_correct):
        trace.append(f"model beat the template: plain={m_plain} correct={m_correct}")
        return text, ms, trace, "model:none"
    trace.append(f"model validated but scored lower (plain={m_plain} correct={m_correct}); "
                 "keeping the template")
    return template, ms, trace, "template"


if __name__ == "__main__":
    main()
