"""End-to-end: the real symbiotd over a real Unix socket.

Run from the repo root, after:
  cargo build --offline --release --manifest-path agent/symbiotd/Cargo.toml
  python3 agent/symbiotd/tests/end-to-end.py

Needs no root: --dev puts the socket, store and lock under /tmp and allows the
running uid to connect (group "symbiot" does not exist on a dev machine).

28 checks covering local-socket-server 1-5 and 7, tool-registry 1-2,
event-subscriptions 1-3 and 6, health-and-metrics 1, normalization 2 and 7,
and process-and-privileges 4, 5 and 8.
"""
import json, socket, subprocess, time, os, sys
SOCK="/tmp/symbiot-dev/symbiotd.sock"
os.system("rm -rf /tmp/symbiot-dev; mkdir -p /tmp/symbiot-dev")
p = subprocess.Popen(["./agent/symbiotd/target/release/symbiotd","--dev"],
                     stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
ready = p.stdout.readline()
assert ready.startswith("SYMBIOTD_READY"), ready
print("ready:", json.loads(ready.split(" ",1)[1])["stages"])

ok, fail = [], []
def check(n, c, d=""):
    (ok if c else fail).append(n); print(("  ok   " if c else "  FAIL ")+n+(f" — {d}" if d else ""))

s = socket.socket(socket.AF_UNIX); s.connect(SOCK); f = s.makefile("r")
def rpc(m, params=None, rid=1):
    msg={"jsonrpc":"2.0","id":rid,"method":m}
    if params is not None: msg["params"]=params
    s.sendall((json.dumps(msg)+"\n").encode())
    while True:
        line=f.readline()
        if not line: return None
        v=json.loads(line)
        if v.get("id")==rid: return v

r=rpc("system.status",rid=1)
check("refuses methods before hello", r["error"]["data"]["code"]=="NOT_AUTHENTICATED")
r=rpc("system.hello",{"client":"t","client_version":"0.1.0","protocol":"2.0"},2)
check("rejects protocol 2.x", r["error"]["data"]["code"]=="PROTOCOL_VERSION")
r=rpc("system.hello",{"client":"t","client_version":"0.1.0","protocol":"1.0"},3)
check("hello returns agent identity", r["result"]["protocol"]=="1.0" and r["result"]["agent"]["hostname"])
r=rpc("system.status",rid=4); st=r["result"]
check("status has the behaviour-1 fields",
      all(k in st for k in ("capture","latency","events_per_sec","drops_last_5m",
                            "queue_depth","cpu_pct","rss_mb","modules","version")))
check("capture is capturing", st["capture"]=="capturing", st["capture"])
check("the poller module is declared, and labelled not-ebpf",
      "process_poll" in json.dumps(st["modules"]) and "NOT ebpf-process" in json.dumps(st["modules"]))
r=rpc("tools.list",rid=5)
check("tools.list serves 4, sorted", [t["name"] for t in r["result"]["tools"]]==
      ["capture.pause","capture.resume","config.get","system.modules"])
r=rpc("tools.call",{"tool":"system.modules","args":{}},6)
check("a read tool goes through", r.get("result") is not None, json.dumps(r)[:80])
r=rpc("tools.call",{"tool":"capture.pause","args":{}},7)
check("a write tool without a plan is NEEDS_PLAN", r["error"]["data"]["code"]=="NEEDS_PLAN")
r=rpc("tools.call",{"tool":"config.get","args":{"section":123}},8)
check("bad args are INVALID_ARGS with a pointer",
      r["error"]["data"]["code"]=="INVALID_ARGS", r["error"]["message"][:60])
r=rpc("events.query",{"limit":5000},9)
check("limit over 1000 refused", r["error"]["data"]["code"]=="INVALID_ARGS")

# The poller scans /proc every 250 ms, so it can only see a process that is
# ALIVE during a scan. Start something that lives ~2 s.
longlived = [subprocess.Popen(["/bin/sleep","2"]) for _ in range(3)]
# And some that live microseconds, which a poller CANNOT see. S3 established
# exactly this: /proc is too late, which is why the real capture is in-kernel.
for _ in range(10):
    subprocess.run(["/bin/true"])
time.sleep(3.5)
for q in longlived: q.wait()

r=rpc("events.query",{"limit":50},10); items=r["result"]["items"]
check("events.query returns stored events", len(items)>0, f"{len(items)} events")
if items:
    e=items[0]
    check("stored events carry the full envelope",
          all(k in e for k in ("schema","@timestamp","event","agent","host","symbiot")))
    check("the normalizer assigned a 26-char ULID", len(e["event"]["id"])==26, e["event"]["id"])
    check("sequence is assigned", e["event"]["sequence"]>=1)
    cats={i["event"]["category"] for i in items}
    check("agent/start was emitted (behaviour 8)", "agent" in cats, str(cats))
    check("the poller captured processes that lived long enough",
          "process" in cats, str(cats))
    names = {i.get("process",{}).get("name") for i in items}
    check("it saw the long-lived ones", "sleep" in names, str(sorted(n for n in names if n)))
    # The documented limitation, asserted rather than hoped for: /bin/true
    # lives microseconds and a 250 ms poller misses it. This is capture.rs's
    # header and S3's finding, and it is why ebpf-process is a separate spec.
    check("and MISSED the microsecond-lived ones (S3's finding, not a bug)",
          "true" not in names, str(sorted(n for n in names if n)))

r=rpc("events.subscribe",{},11); sub=r["result"]["subscription"]
check("subscribe returns an id", bool(sub), sub)
for _ in range(8): subprocess.run(["/bin/true"])
s.settimeout(12); got=[]
t0=time.time()
while time.time()-t0 < 10 and not got:
    line=f.readline()
    if not line: break
    v=json.loads(line)
    if v.get("method")=="events.push":
        got.append(v); 
check("events.push delivered live", len(got)>0, f"{len(got)} pushes")
if got:
    pr=got[0]["params"]
    check("push carries subscription/items/dropped",
          all(k in pr for k in ("subscription","items","dropped")))
    check("push is for our subscription", pr["subscription"]==sub)
    check("batch is at most 200", len(pr["items"])<=200, str(len(pr["items"])))

r=rpc("events.unsubscribe",{"subscription":sub},12)
check("unsubscribe works", r["result"]["ok"] is True)
r=rpc("events.unsubscribe",{"subscription":"nope"},13)
check("unknown subscription is NOT_FOUND", r["error"]["data"]["code"]=="NOT_FOUND")

# process-and-privileges behaviour 5: SIGTERM exits 0 within 5 s.
s.close()
t0 = time.time(); p.terminate()
try:
    rc = p.wait(timeout=6)
except subprocess.TimeoutExpired:
    p.kill(); rc = None
took = time.time() - t0
check("SIGTERM exits within 5 s", rc is not None and took < 5.0, f"rc={rc} after {took:.1f}s")
check("and exits 0, not 5 (which means a component hung)", rc == 0, f"rc={rc}")
print(f"\n{len(ok)} passed, {len(fail)} failed")
sys.exit(1 if fail else 0)
