#!/usr/bin/env python3
"""Contract tests for mock-agent against app-agent-protocol.md v1.

Run from the repo root, after `cargo build --release --offline` in
tools/mocks/mock-agent:

    python3 tools/mocks/mock-agent/test-contract.py

Needs no root, no network and no real Agent. Exit 0 = every check passed.
"""
import json, socket, subprocess, sys, time, os

SOCK = "/tmp/symbiot-mock-test.sock"
BIN = "tools/mocks/mock-agent/target/release/mock-agent"
passed, failed = [], []

def check(name, cond, detail=""):
    (passed if cond else failed).append(name)
    print(("  ok   " if cond else "  FAIL ") + name + (f" — {detail}" if detail else ""))

def rpc(f, sock, method, params=None, rid=1):
    msg = {"jsonrpc":"2.0","id":rid,"method":method}
    if params is not None: msg["params"] = params
    sock.sendall((json.dumps(msg)+"\n").encode())
    return json.loads(f.readline())

try: os.remove(SOCK)
except OSError: pass

p = subprocess.Popen([BIN,"--socket",SOCK,"--fixtures","tools/fixtures",
                      "--scenario","quiet_day","--speed","100"],
                     stdout=subprocess.PIPE, text=True)
ready = p.stdout.readline()
check("prints MOCK_AGENT_READY", ready.startswith("MOCK_AGENT_READY"), ready.strip()[:80])
meta = json.loads(ready.split(" ",1)[1])
check("starts in < 1 s (mock-agent.md Tech)", meta["startup_ms"] < 1000, f"{meta['startup_ms']} ms")
check("loaded the scenario", meta["events"] == 255, f"{meta['events']} events")
check("loaded the tool registry", meta["tools"] == 4, f"{meta['tools']} tools")

s = socket.socket(socket.AF_UNIX); s.connect(SOCK); f = s.makefile("r")

# §4: no other method is accepted before system.hello
r = rpc(f,s,"system.status",rid=1)
check("refuses methods before hello", r.get("error",{}).get("data",{}).get("code")=="NOT_AUTHENTICATED", json.dumps(r)[:90])

r = rpc(f,s,"system.hello",{"client":"test","client_version":"0.1.0","protocol":"1.0","features":["subscriptions"]},2)
res = r.get("result",{})
check("hello returns protocol/agent/role", res.get("protocol")=="1.0" and "agent" in res and res.get("role")=="owner")
check("hello agent has id+hostname+version", all(k in res.get("agent",{}) for k in ("id","hostname","version")))

r = rpc(f,s,"system.status",rid=3); res = r.get("result",{})
check("status has capture+latency+modules+version",
      all(k in res for k in ("capture","latency","modules","version","dropped")))

r = rpc(f,s,"tools.list",rid=4)
names = sorted(t["name"] for t in r["result"]["tools"])
check("tools.list serves the registry", names==["capture.pause","capture.resume","config.get","system.modules"], str(names))

r = rpc(f,s,"events.query",{"limit":10},5); res=r["result"]
check("events.query honours limit", len(res["items"])==10, str(len(res["items"])))
check("events.query strips _t_ms", all("_t_ms" not in i for i in res["items"]))
check("events.query reports total", res["total"]==255, str(res.get("total")))

# tool-api.md §3: limit <= 1000
r = rpc(f,s,"events.query",{"limit":5000},6)
check("events.query rejects limit > 1000", r.get("error",{}).get("data",{}).get("code")=="INVALID_ARGS", json.dumps(r)[:90])

# unknown method must be an error, not a fake success
r = rpc(f,s,"tools.call",{"tool":"capture.pause","args":{}},7)
check("unimplemented method errors (no fake success)", "error" in r and r["error"]["data"]["code"]=="NOT_FOUND", json.dumps(r)[:90])

# protocol version mismatch
s2 = socket.socket(socket.AF_UNIX); s2.connect(SOCK); f2 = s2.makefile("r")
r = rpc(f2,s2,"system.hello",{"client":"t","client_version":"0","protocol":"2.0"},1)
check("rejects protocol 2.0 with PROTOCOL_VERSION", r.get("error",{}).get("data",{}).get("code")=="PROTOCOL_VERSION", json.dumps(r)[:90])
s2.close()

# subscription pushes events.push notifications
r = rpc(f,s,"events.subscribe",{},8)
sub = r["result"]["subscription"]
check("subscribe returns a subscription id", bool(sub), str(sub))
s.settimeout(15)
got, seqs = 0, []
deadline = time.time()+12
while time.time() < deadline and got < 2:
    line = f.readline()
    if not line: break
    m = json.loads(line)
    if m.get("method")=="events.push":
        got += 1
        seqs += [i["event"]["sequence"] for i in m["params"]["items"]]
        check(f"events.push #{got} is a notification (no id)", "id" not in m)
        check(f"events.push #{got} carries subscription+items+dropped",
              all(k in m["params"] for k in ("subscription","items","dropped")))
check("received at least 2 pushes", got>=2, f"{got}")
check("pushed sequences are monotonic", seqs==sorted(seqs), str(seqs[:6]))

r = rpc(f,s,"events.unsubscribe",{"subscription":sub},9)
check("unsubscribe succeeds", r.get("result",{}).get("ok") is True, json.dumps(r)[:80])
r = rpc(f,s,"events.unsubscribe",{"subscription":"nope"},10)
check("unsubscribe of unknown id is NOT_FOUND", r.get("error",{}).get("data",{}).get("code")=="NOT_FOUND")

s.close(); p.terminate()
try: os.remove(SOCK)
except OSError: pass

# ---------------------------------------------------------------- flags
def boot(*extra_args, scenario="quiet_day", fixtures="tools/fixtures"):
    sk = f"/tmp/symbiot-mock-{abs(hash(extra_args))%99999}.sock"
    try: os.remove(sk)
    except OSError: pass
    pr = subprocess.Popen([BIN,"--socket",sk,"--fixtures",fixtures,
                           "--scenario",scenario,*extra_args],
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    first = pr.stdout.readline()
    return pr, sk, first

def hello(sk, **kw):
    so = socket.socket(socket.AF_UNIX); so.connect(sk); fi = so.makefile("r")
    r = rpc(fi, so, "system.hello",
            {"client":"test","client_version":"0.1.0","protocol":"1.0"}, 1)
    return so, fi, r

# --role viewer
pr, sk, _ = boot("--role","viewer")
so, fi, r = hello(sk)
check("--role viewer is reported by hello", r["result"]["role"]=="viewer", r["result"].get("role"))
so.close(); pr.terminate()

# --latency adds delay to every response
pr, sk, _ = boot("--latency","150")
so, fi, _ = hello(sk)
t0 = time.time(); rpc(fi, so, "system.ping", rid=2); dt = (time.time()-t0)*1000
check("--latency 150 delays a response", dt >= 140, f"{dt:.0f} ms")
so.close(); pr.terminate()

# --drop-after closes the connection, so the App must reconnect
pr, sk, _ = boot("--drop-after","1")
so, fi, _ = hello(sk)
time.sleep(1.3)
so.sendall(b'{"jsonrpc":"2.0","id":9,"method":"system.ping"}\n')
check("--drop-after closes the connection", fi.readline()=="" )
so.close(); pr.terminate()

# --once serves a single connection and exits.
# NB: makefile() dups the fd, so BOTH handles must close or the connection
# stays open and the agent is correctly still serving it.
pr, sk, _ = boot("--once")
so, fi, _ = hello(sk)
fi.close(); so.close()
try:
    rc = pr.wait(timeout=5)
    check("--once exits after one connection", rc == 0, f"rc={rc}")
except subprocess.TimeoutExpired:
    pr.kill()
    check("--once exits after one connection", False, "still running after 5 s")

# a fixture whose event.sequence is not monotonic in delivery order is REFUSED
bad = "/tmp/symbiot-badfix"
os.makedirs(f"{bad}/scenarios/broken", exist_ok=True)
os.makedirs(f"{bad}/tools", exist_ok=True)
with open(f"{bad}/scenarios/broken/events.jsonl","w") as fh:
    fh.write(json.dumps({"event":{"sequence":5},"agent":{"id":"a"},"host":{"hostname":"h"},"_t_ms":0})+"\n")
    fh.write(json.dumps({"event":{"sequence":9},"agent":{"id":"a"},"host":{"hostname":"h"},"_t_ms":1})+"\n")
pr = subprocess.Popen([BIN,"--socket","/tmp/symbiot-bad.sock","--fixtures",bad,
                       "--scenario","broken"], stdout=subprocess.PIPE,
                      stderr=subprocess.PIPE, text=True)
rc = pr.wait(timeout=10); msg = pr.stderr.read()
check("refuses a fixture with non-monotonic event.sequence", rc==2 and "monotonic" in msg, msg.strip()[:90])

# a fixture line with no _t_ms is refused too
with open(f"{bad}/scenarios/broken/events.jsonl","w") as fh:
    fh.write(json.dumps({"event":{"sequence":1},"agent":{"id":"a"},"host":{"hostname":"h"}})+"\n")
pr = subprocess.Popen([BIN,"--socket","/tmp/symbiot-bad.sock","--fixtures",bad,
                       "--scenario","broken"], stdout=subprocess.PIPE,
                      stderr=subprocess.PIPE, text=True)
rc = pr.wait(timeout=10); msg = pr.stderr.read()
check("refuses a fixture line with no _t_ms", rc==2 and "_t_ms" in msg, msg.strip()[:90])
import shutil; shutil.rmtree(bad, ignore_errors=True)

print(f"\n{len(passed)} passed, {len(failed)} failed")
if failed: print("failed:", failed); sys.exit(1)
