#!/usr/bin/env python3
"""Sum the kernel's per-program BPF run time for the S2 probes."""
import json, sys

# bpftool truncates names to 15 chars (BPF_OBJ_NAME_LEN), so both sched
# tracepoints appear as "sched_process_ex". Match on that truncation.
FULL = ["sched_process_exec", "sched_process_exit", "tcp_connect", "udp_sendmsg"]
WANT = {n[:15] for n in FULL} | set(FULL)
try:
    progs = json.load(sys.stdin)
except Exception as e:
    print("BPFTOOL_JSON_FAIL", e)
    sys.exit(1)

tot_ns = tot_cnt = 0
for p in progs:
    if p.get("name") in WANT:
        ns = p.get("run_time_ns", 0)
        c = p.get("run_cnt", 0)
        tot_ns += ns
        tot_cnt += c
        per = (ns / c) if c else 0
        name = p.get("name", "?")
        typ = p.get("type", "?")
        print("%-22s %-12s run_cnt=%-9d run_time_ns=%-13d per_event_ns=%.0f" % (name, typ, c, ns, per))
per = (tot_ns / tot_cnt) if tot_cnt else 0
print("%-22s %-12s run_cnt=%-9d run_time_ns=%-13d per_event_ns=%.0f" % ("TOTAL", "", tot_cnt, tot_ns, per))
print("BPF_CORE_SECONDS=%.4f" % (tot_ns / 1e9))
