#!/usr/bin/env python3
"""S7 — a TLS-intercepting HTTP CONNECT proxy, for measuring whether per-app
TLS inspection is workable.

Throwaway spike code. See ../RESULT.md.

Spike row: 10-discovery/FEASIBILITY-SPIKES.md §2, S7
  Method:    local proxy + generated CA; try Firefox, Chrome, curl, a pinned app
  Pass mark: works for browsers and curl; pinned apps fail visibly

What this does, which is the whole question: terminates the client's TLS using a
leaf certificate **minted on demand** and signed by a locally generated CA, then
re-originates TLS to the real origin. If the client trusts the CA the connection
succeeds and the proxy sees plaintext; if the client pins a key it must fail.

Explicit CONNECT proxying is used rather than transparent nftables redirection.
The TLS and trust-store mechanics — which is what this spike is about — are
identical; what differs is how traffic arrives. RESULT.md says so rather than
implying the transparent case was tested.

Leaf minting is timed, because a first connection to a new host pays for it and
that is the user-visible cost of interception.
"""
import json
import os
import select
import socket
import ssl
import subprocess
import sys
import threading
import time

CA_CRT = "/etc/symbiot-s7/ca.crt"
CA_KEY = "/etc/symbiot-s7/ca.key"
LEAF_DIR = "/etc/symbiot-s7/leaves"
ORIGIN_CA = "/etc/symbiot-s7/origin-ca.crt"
STATS = "/tmp/s7-proxy-stats.json"

mint_times_ms = []
observed = []          # plaintext first-lines the proxy saw, i.e. the inspection
alpn_seen = {}
errors = []
conn_count = 0
lock = threading.Lock()


def mint_leaf(host):
    """Create a leaf cert for `host` signed by our CA. Cached on disk."""
    os.makedirs(LEAF_DIR, exist_ok=True)
    crt = f"{LEAF_DIR}/{host}.crt"
    key = f"{LEAF_DIR}/{host}.key"
    if os.path.exists(crt) and os.path.exists(key):
        return crt, key, 0.0
    t0 = time.monotonic()
    cnf = f"{LEAF_DIR}/{host}.cnf"
    with open(cnf, "w") as f:
        f.write(
            "[req]\ndistinguished_name=dn\nreq_extensions=v3\nprompt=no\n"
            f"[dn]\nCN={host}\n"
            "[v3]\nbasicConstraints=CA:FALSE\n"
            "keyUsage=digitalSignature,keyEncipherment\n"
            "extendedKeyUsage=serverAuth\n"
            f"subjectAltName=DNS:{host}\n"
        )
    subprocess.run(["openssl", "req", "-new", "-newkey", "rsa:2048", "-nodes",
                    "-keyout", key, "-out", f"{LEAF_DIR}/{host}.csr", "-config", cnf],
                   check=True, capture_output=True)
    subprocess.run(["openssl", "x509", "-req", "-in", f"{LEAF_DIR}/{host}.csr",
                    "-CA", CA_CRT, "-CAkey", CA_KEY, "-CAcreateserial",
                    "-out", crt, "-days", "30", "-sha256",
                    "-extfile", cnf, "-extensions", "v3"],
                   check=True, capture_output=True)
    ms = (time.monotonic() - t0) * 1000
    with lock:
        mint_times_ms.append(round(ms, 2))
    return crt, key, ms


def relay(a, b, note):
    """Pump bytes both ways, capturing the first plaintext line once."""
    first = True
    socks = [a, b]
    try:
        while True:
            r, _, x = select.select(socks, [], socks, 30)
            if x or not r:
                break
            for s in r:
                other = b if s is a else a
                try:
                    data = s.recv(65536)
                except (ssl.SSLError, OSError):
                    return
                if not data:
                    return
                if first and s is a:
                    first = False
                    line = data.split(b"\r\n", 1)[0][:120].decode("latin-1", "replace")
                    with lock:
                        observed.append({"host": note, "first_line": line, "bytes": len(data)})
                try:
                    other.sendall(data)
                except OSError:
                    return
    finally:
        for s in socks:
            try:
                s.close()
            except OSError:
                pass


def handle(client):
    global conn_count
    host = "?"
    try:
        client.settimeout(20)
        req = b""
        while b"\r\n\r\n" not in req:
            chunk = client.recv(4096)
            if not chunk:
                return
            req += chunk
        line = req.split(b"\r\n", 1)[0].decode("latin-1", "replace")
        if not line.upper().startswith("CONNECT"):
            client.sendall(b"HTTP/1.1 405 Only CONNECT\r\n\r\n")
            return
        target = line.split()[1]
        host, _, port = target.partition(":")
        port = int(port or 443)
        with lock:
            conn_count += 1

        # ORDER MATTERS, and getting it wrong is a real defect rather than a
        # style point. The first version of this wrapped the CLIENT first,
        # offering both h2 and http/1.1, then connected upstream — which
        # negotiated http/1.1. curl happily spoke h2 to us and we relayed HTTP/2
        # frames to an HTTP/1.1 server, so every request failed with an empty
        # reply while the proxy logged "PRI * HTTP/2.0". An intercepting proxy
        # must never advertise a protocol it has not already secured upstream.
        #
        # So: upstream first, learn what it agreed to, then offer the client
        # exactly that.
        uctx = ssl.create_default_context(cafile=ORIGIN_CA)
        try:
            uctx.set_alpn_protocols(["h2", "http/1.1"])
        except NotImplementedError:
            pass
        try:
            raw = socket.create_connection((host, port), timeout=15)
            tls_up = uctx.wrap_socket(raw, server_hostname=host)
        except Exception as e:  # noqa: BLE001
            with lock:
                errors.append({"host": host, "stage": "upstream", "err": f"{type(e).__name__}: {str(e)[:140]}"})
            try:
                client.sendall(b"HTTP/1.1 502 Upstream failed\r\n\r\n")
            except OSError:
                pass
            return
        up_alpn = tls_up.selected_alpn_protocol()

        crt, key, _ms = mint_leaf(host)
        client.sendall(b"HTTP/1.1 200 Connection established\r\n\r\n")

        sctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        sctx.load_cert_chain(crt, key)
        if up_alpn:
            try:
                sctx.set_alpn_protocols([up_alpn])
            except NotImplementedError:
                pass
        try:
            tls_client = sctx.wrap_socket(client, server_side=True)
        except ssl.SSLError as e:
            # A pinning client rejects our leaf here. That is the pass mark's
            # "pinned apps fail visibly" and it is a success, not a bug.
            with lock:
                errors.append({"host": host, "stage": "client_handshake", "err": str(e)[:160]})
            tls_up.close()
            return

        with lock:
            alpn_seen[host] = {"client": tls_client.selected_alpn_protocol(),
                               "upstream": up_alpn}
        relay(tls_client, tls_up, host)
    except Exception as e:  # noqa: BLE001 - a spike proxy reports and moves on
        with lock:
            errors.append({"host": host, "stage": "proxy", "err": f"{type(e).__name__}: {str(e)[:140]}"})
    finally:
        try:
            client.close()
        except OSError:
            pass
        dump()


def dump():
    with lock:
        srt = sorted(mint_times_ms)
        out = {
            "connections": conn_count,
            "mints": len(mint_times_ms),
            "mint_ms_min": srt[0] if srt else None,
            "mint_ms_max": srt[-1] if srt else None,
            "mint_ms_median": srt[len(srt) // 2] if srt else None,
            "alpn": alpn_seen,
            "inspected": observed[:20],
            "errors": errors[:20],
        }
    with open(STATS, "w") as f:
        json.dump(out, f, indent=1)


def main():
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8080
    srv = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    srv.bind(("127.0.0.1", port))
    srv.listen(64)
    print(f"S7_PROXY listening on 127.0.0.1:{port}", flush=True)
    dump()
    while True:
        try:
            c, _ = srv.accept()
        except OSError:
            break
        threading.Thread(target=handle, args=(c,), daemon=True).start()


if __name__ == "__main__":
    main()
