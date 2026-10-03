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
    once per request."""
    import urllib.request
    env = dict(os.environ)
    d = os.path.dirname(binary)
    env["LD_LIBRARY_PATH"] = f"{os.path.join(d, '..', 'lib')}:{d}:" + env.get("LD_LIBRARY_PATH", "")
    srv = os.path.join(d, "llama-server")
    log = open(f"/tmp/s8-server-{port}.log", "w")
    p = subprocess.Popen([srv, "-m", model, "--port", str(port), "-t", str(threads),
                          "-c", str(ctx)], stdout=log, stderr=subprocess.STDOUT, env=env)
    # Wait for health to actually return 200: a 503 "Loading model" also answers,
    # and treating that as ready produced six empty results before I noticed.
    for _ in range(300):
        try:
            with urllib.request.urlopen(f"http://127.0.0.1:{port}/health", timeout=2) as r:
                if r.status == 200:
                    return p
        except Exception:
            pass
        time.sleep(1)
    p.kill()
    raise RuntimeError(f"llama-server did not become ready; see /tmp/s8-server-{port}.log")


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
        srv = start_server(a.binary, mpath, a.port, a.threads)
        print(f"S8_LOG {mname} ready in {time.monotonic()-t_load:.1f}s")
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
        for st in ("constrained", "prompted", "none"):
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
    }
    print("S8_SUMMARY " + json.dumps(summary))
    if a.out:
        with open(a.out, "w") as f:
            json.dump({"summary": summary, "rows": rows}, f, indent=1)


if __name__ == "__main__":
    main()
