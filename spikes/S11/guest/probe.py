#!/usr/bin/env python3
"""S11 — a traceroute-style route prober, in the three socket flavours.

Throwaway spike code. See ../RESULT.md.

The point of having three modes is the capability question. S1 recorded that
`03-agent/01-runtime/process-and-privileges` behaviour 3's keep-set does **not**
contain `CAP_NET_RAW`, while `hop-path-routes` needs to send TTL-stepped probes —
and called that "a real gap [that] still needs a decision". The spec's behaviour 3
says the probe sends **UDP** (ICMP only when `routes.method = icmp`), and a UDP
probe can read its own ICMP errors through `IP_RECVERR` with no capability at all.
So the gap may not exist. These three modes settle it by measurement:

  udp-recverr  SOCK_DGRAM + IP_RECVERR          — expected to need NO capability
  icmp-dgram   SOCK_DGRAM + IPPROTO_ICMP        — needs net.ipv4.ping_group_range
  raw          SOCK_RAW                          — needs CAP_NET_RAW

Usage:
  probe.py --mode udp-recverr --targets a,b,c [--max-ttl 30] [--per-min 0]
           [--timeout-ms 300] [--audit FILE] [--json]
"""
import argparse
import json
import os
import socket
import struct
import sys
import time

IP_RECVERR = 11
IP_TTL = 2
SO_EE_ORIGIN_ICMP = 2
ICMP_TIME_EXCEEDED = 11
ICMP_DEST_UNREACH = 3
ICMP_ECHO = 8


def parse_errqueue(anc):
    """Pull the offending router address out of an IP_RECVERR ancillary message.

    struct sock_extended_err is 16 bytes (errno, origin, type, code, pad, info,
    data) and is followed by the offender's sockaddr_in.
    """
    for level, ctype, data in anc:
        if level != socket.IPPROTO_IP or ctype != IP_RECVERR:
            continue
        if len(data) < 16:
            continue
        ee_errno, ee_origin, ee_type, ee_code, _pad, _info, _data = struct.unpack_from("IBBBBII", data, 0)
        addr = None
        if len(data) >= 16 + 8:
            # sockaddr_in.sin_family is HOST byte order; sin_port is network
            # order. Unpacking the family big-endian reads AF_INET (2) as 512,
            # so the address is silently discarded and every hop looks silent —
            # which is what the first two runs of this spike reported while the
            # raw-socket mode resolved the same hops correctly.
            fam = struct.unpack_from("H", data, 16)[0]
            if fam == socket.AF_INET:
                raw = struct.unpack_from("4s", data, 20)[0]
                addr = socket.inet_ntoa(raw)
        return {"errno": ee_errno, "origin": ee_origin, "type": ee_type, "code": ee_code, "addr": addr}
    return None


def probe_hop_udp(target, ttl, timeout, port_base=33434):
    """One UDP probe at one TTL. Returns (addr|None, final, err)."""
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    try:
        s.setsockopt(socket.IPPROTO_IP, IP_RECVERR, 1)
        s.setsockopt(socket.IPPROTO_IP, IP_TTL, ttl)
        s.settimeout(timeout)
        # A high, almost-certainly-closed port, as traceroute does: the final
        # host answers with ICMP port-unreachable, which is how we know we
        # arrived.
        # connect() first, then send(). On an UNCONNECTED UDP socket Linux does
        # not match the returned ICMP error to the socket, so the error queue
        # stays empty and every hop looks silent — which is exactly what the
        # first run of this spike reported while the raw-socket mode resolved
        # the same hops correctly. This is what `traceroute -U` does too.
        s.connect((target, port_base + ttl))
        s.send(b"symbiot-s11")
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            try:
                _data, anc, _flags, _addr = s.recvmsg(512, 1024, socket.MSG_ERRQUEUE)
            except (BlockingIOError, socket.timeout):
                time.sleep(0.002)
                continue
            except OSError as e:
                return None, False, f"recvmsg: {e.errno} {e.strerror}"
            info = parse_errqueue(anc)
            if not info:
                continue
            final = info["type"] == ICMP_DEST_UNREACH
            return info["addr"], final, None
        return None, False, None  # silent hop
    finally:
        s.close()


def probe_hop_icmp_dgram(target, ttl, timeout, ident):
    # Creating the socket is itself the capability test: a ping socket is only
    # permitted when the caller's gid is inside net.ipv4.ping_group_range.
    # Report that like the raw mode does instead of crashing, so the run still
    # produces a result row.
    try:
        s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM, socket.IPPROTO_ICMP)
    except OSError as e:
        return None, False, f"socket: {e.errno} {e.strerror}"
    try:
        s.setsockopt(socket.IPPROTO_IP, IP_RECVERR, 1)
        s.setsockopt(socket.IPPROTO_IP, IP_TTL, ttl)
        s.settimeout(timeout)
        # The kernel rewrites id/checksum for ping sockets; a minimal echo is fine.
        pkt = struct.pack("!BBHHH", ICMP_ECHO, 0, 0, ident & 0xFFFF, ttl)
        s.sendto(pkt, (target, 0))
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            try:
                data, anc, _flags, addr = s.recvmsg(512, 1024)
                # An echo reply means we reached the target.
                if data:
                    return addr[0], True, None
            except socket.timeout:
                pass
            except OSError as e:
                return None, False, f"recv: {e.errno} {e.strerror}"
            try:
                _d, anc, _f, _a = s.recvmsg(512, 1024, socket.MSG_ERRQUEUE)
                info = parse_errqueue(anc)
                if info:
                    return info["addr"], info["type"] != ICMP_TIME_EXCEEDED, None
            except (BlockingIOError, socket.timeout):
                time.sleep(0.002)
            except OSError:
                pass
        return None, False, None
    finally:
        s.close()


def probe_hop_raw(target, ttl, timeout, ident):
    try:
        send = socket.socket(socket.AF_INET, socket.SOCK_RAW, socket.IPPROTO_ICMP)
    except OSError as e:
        return None, False, f"socket: {e.errno} {e.strerror}"
    try:
        send.setsockopt(socket.IPPROTO_IP, IP_TTL, ttl)
        send.settimeout(timeout)
        body = struct.pack("!BBHHH", ICMP_ECHO, 0, 0, ident & 0xFFFF, ttl)
        chk = checksum(body)
        pkt = struct.pack("!BBHHH", ICMP_ECHO, 0, chk, ident & 0xFFFF, ttl)
        send.sendto(pkt, (target, 0))
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            try:
                data, addr = send.recvfrom(1024)
            except socket.timeout:
                break
            if len(data) < 28:
                continue
            icmp_type = data[20]
            if icmp_type == ICMP_TIME_EXCEEDED:
                return addr[0], False, None
            if icmp_type == 0:  # echo reply
                return addr[0], True, None
            if icmp_type == ICMP_DEST_UNREACH:
                return addr[0], True, None
        return None, False, None
    finally:
        send.close()


def checksum(b):
    if len(b) % 2:
        b += b"\0"
    s = sum(struct.unpack("!%dH" % (len(b) // 2), b))
    s = (s >> 16) + (s & 0xFFFF)
    s += s >> 16
    return ~s & 0xFFFF


def trace(target, mode, max_ttl, timeout, ident):
    """One full route. Returns (hops, elapsed_s, error)."""
    hops = []
    t0 = time.monotonic()
    for ttl in range(1, max_ttl + 1):
        if mode == "udp-recverr":
            addr, final, err = probe_hop_udp(target, ttl, timeout)
        elif mode == "icmp-dgram":
            addr, final, err = probe_hop_icmp_dgram(target, ttl, timeout, ident)
        else:
            addr, final, err = probe_hop_raw(target, ttl, timeout, ident)
        if err:
            return hops, time.monotonic() - t0, err
        # behaviour 4: a silent hop is stored as "*", not dropped.
        hops.append(addr if addr else "*")
        if final:
            break
    return hops, time.monotonic() - t0, None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--mode", default="udp-recverr",
                    choices=["udp-recverr", "icmp-dgram", "raw"])
    ap.add_argument("--targets", required=True)
    ap.add_argument("--max-ttl", type=int, default=30)
    ap.add_argument("--timeout-ms", type=int, default=300)
    ap.add_argument("--per-min", type=int, default=0,
                    help="routes.max_probes_per_min for the whole machine; 0 = unlimited")
    ap.add_argument("--audit", default="")
    ap.add_argument("--json", action="store_true")
    a = ap.parse_args()

    targets = [t for t in a.targets.split(",") if t]
    timeout = a.timeout_ms / 1000.0
    results = []
    audit = open(a.audit, "a") if a.audit else None
    # behaviour 3's machine-wide rate limit, applied to whole probes.
    interval = 60.0 / a.per_min if a.per_min > 0 else 0.0
    next_allowed = time.monotonic()
    t_all = time.monotonic()

    for i, tgt in enumerate(targets):
        if interval:
            wait = next_allowed - time.monotonic()
            if wait > 0:
                time.sleep(wait)
            next_allowed = time.monotonic() + interval
        hops, elapsed, err = trace(tgt, a.mode, a.max_ttl, timeout, os.getpid() + i)
        rec = {
            "target": tgt, "mode": a.mode, "hops": hops, "hop_count": len(hops),
            "silent": hops.count("*"), "elapsed_s": round(elapsed, 4), "error": err,
        }
        results.append(rec)
        if audit:
            # behaviour 7 wants probes in the audit log; one record per probe,
            # labelled as Symbiot's own traffic (behaviour 3's `symbiot_self`).
            audit.write(json.dumps({
                "ts": time.time(), "action": "routes.probe", "target": tgt,
                "mode": a.mode, "hops": len(hops), "silent": hops.count("*"),
                "elapsed_s": round(elapsed, 4), "labels": ["symbiot_self"],
                "error": err,
            }) + "\n")
    if audit:
        audit.close()

    total = time.monotonic() - t_all
    ok = [r for r in results if not r["error"]]
    times = sorted(r["elapsed_s"] for r in ok)

    def pct(p):
        if not times:
            return None
        return times[min(len(times) - 1, int(round((len(times) - 1) * p)))]

    out = {
        "mode": a.mode,
        "euid": os.geteuid(),
        "targets": len(targets),
        "ok": len(ok),
        "failed": len(results) - len(ok),
        "first_error": next((r["error"] for r in results if r["error"]), None),
        "per_min_limit": a.per_min,
        "total_s": round(total, 3),
        "p50_s": pct(0.50), "p95_s": pct(0.95),
        "max_s": times[-1] if times else None,
        "mean_hops": round(sum(r["hop_count"] for r in ok) / len(ok), 2) if ok else None,
        "total_silent_hops": sum(r["silent"] for r in ok),
    }
    print("S11_PROBE " + json.dumps(out))
    if a.json:
        for r in results:
            print("S11_ROUTE " + json.dumps(r))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
