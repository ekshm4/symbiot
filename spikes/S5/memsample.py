#!/usr/bin/env python3
"""Sample the memory of one process tree until it exits.

Written because the first attempt at this summed `ps -eo rss,comm` by command
name, which quietly included three unrelated GNOME `gjs` processes and some
stale mock agents, and reported ~900 MB for a canvas page. Two corrections:

  * only the given PID and its descendants are counted, and
  * PSS is reported next to RSS.

PSS is the honest figure for a multi-process browser. WebKitGTK runs the UI,
web and network processes separately and they share a large amount of mapped
memory, so summing RSS across them counts the same pages several times. PSS
divides each shared page by the number of sharers, so the tree's PSS is close
to what the App actually costs the machine. The `< 300 MB` mark in the S5 row
does not say which it means; both are reported so it can be judged either way.

Usage: memsample.py <root-pid> <out.tsv> [interval_s]
"""
import os
import sys
import time


def children_map():
    """pid -> [child pids], from /proc/*/stat field 4."""
    kids = {}
    for name in os.listdir("/proc"):
        if not name.isdigit():
            continue
        try:
            with open(f"/proc/{name}/stat", "rb") as f:
                data = f.read()
            # comm may contain spaces and parens; ppid is the 2nd field after it
            close = data.rfind(b")")
            ppid = int(data[close + 2:].split()[1])
        except (OSError, ValueError, IndexError):
            continue
        kids.setdefault(ppid, []).append(int(name))
    return kids


def tree(root):
    kids = children_map()
    out, stack = [], [root]
    while stack:
        p = stack.pop()
        out.append(p)
        stack.extend(kids.get(p, []))
    return out


def mem_kb(pid):
    """(rss_kb, pss_kb) for one pid. PSS needs smaps_rollup, which may be
    unreadable for a process we do not own — then PSS is reported as 0 and the
    caller can see it did not contribute."""
    rss = pss = 0
    try:
        with open(f"/proc/{pid}/statm") as f:
            rss = int(f.read().split()[1]) * (os.sysconf("SC_PAGE_SIZE") // 1024)
    except (OSError, ValueError, IndexError):
        return 0, 0
    try:
        with open(f"/proc/{pid}/smaps_rollup") as f:
            for line in f:
                if line.startswith("Pss:"):
                    pss = int(line.split()[1])
                    break
    except (OSError, ValueError, IndexError):
        pss = 0
    return rss, pss


def main():
    if len(sys.argv) < 3:
        print(__doc__)
        return 2
    root = int(sys.argv[1])
    out = sys.argv[2]
    interval = float(sys.argv[3]) if len(sys.argv) > 3 else 0.5

    with open(out, "w") as f:
        f.write("t\tnprocs\trss_kb\tpss_kb\tcomms\n")
        t0 = time.time()
        while True:
            pids = tree(root)
            if not os.path.exists(f"/proc/{root}"):
                break
            rss = pss = 0
            comms = []
            for p in pids:
                r, s = mem_kb(p)
                rss += r
                pss += s
                try:
                    with open(f"/proc/{p}/comm") as cf:
                        comms.append(cf.read().strip())
                except OSError:
                    pass
            f.write(f"{time.time() - t0:.1f}\t{len(pids)}\t{rss}\t{pss}\t{','.join(sorted(set(comms)))}\n")
            f.flush()
            time.sleep(interval)
    return 0


if __name__ == "__main__":
    sys.exit(main())
