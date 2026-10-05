#!/bin/bash
# S7 — is per-app TLS inspection workable on a normal desktop?
#
# Runs as root INSIDE a throwaway guest. Generates a CA, installs it into the
# system and NSS trust stores, runs an intercepting proxy, and drives clients
# through it. Never run this on a real machine: it installs a CA into the system
# trust store, which is exactly the thing you do not want done casually.
#
# Spike row: 10-discovery/FEASIBILITY-SPIKES.md §2, S7
#   Method:    local proxy + generated CA; try Firefox, Chrome, curl, a pinned app
#   Pass mark: works for browsers and curl; pinned apps fail visibly
#   Decision:  D-028 (TLS interception, opt-in)
#
# No third-party hosts (§1 forbids them): the origin is a local HTTPS server in
# the guest with its own CA, so the proxy has a real certificate to verify
# upstream rather than a self-signed shortcut.
set -u

D=/etc/symbiot-s7
PASS=0; FAIL=0; NOTED=0
say() { echo "S7_LOG $*"; }
mark() {
  case "$1" in ok) PASS=$((PASS+1));; no) FAIL=$((FAIL+1));; *) NOTED=$((NOTED+1));; esac
  echo "S7_CHECK $(printf '%-4s' "$1") $2 — $3"
}
say "kernel $(uname -r)  openssl $(openssl version | awk '{print $2}')  curl $(curl --version | head -1 | awk '{print $2}')"

mkdir -p "$D/leaves"
HOSTN=origin.s7.test
echo "127.0.0.1 $HOSTN" >> /etc/hosts

# ---------------------------------------------------- 1. the two CAs and origin
# Symbiot's interception CA, and a separate CA for the origin so the proxy has
# something real to verify.
openssl req -x509 -newkey rsa:2048 -nodes -days 30 -sha256 \
  -subj "/CN=Symbiot Inspection CA (S7 spike)" \
  -addext "basicConstraints=critical,CA:TRUE,pathlen:0" \
  -addext "keyUsage=critical,keyCertSign,cRLSign" \
  -keyout "$D/ca.key" -out "$D/ca.crt" 2>/dev/null
openssl req -x509 -newkey rsa:2048 -nodes -days 30 -sha256 \
  -subj "/CN=S7 Origin CA" -addext "basicConstraints=critical,CA:TRUE" \
  -keyout "$D/origin-ca.key" -out "$D/origin-ca.crt" 2>/dev/null
openssl req -new -newkey rsa:2048 -nodes -subj "/CN=$HOSTN" \
  -keyout "$D/origin.key" -out "$D/origin.csr" 2>/dev/null
> "$D/origin.ext"
# Six hostnames on one cert, so leaf minting can be measured more than once:
# the first version of this spike minted exactly one leaf and reported a single
# sample as if it were a cost.
HOSTS="origin.s7.test a.s7.test b.s7.test c.s7.test d.s7.test e.s7.test"
SANS=$(for h in $HOSTS; do printf 'DNS:%s,' "$h"; done | sed 's/,$//')
for h in $HOSTS; do grep -q " $h\$" /etc/hosts || echo "127.0.0.1 $h" >> /etc/hosts; done
printf 'subjectAltName=%s\nbasicConstraints=CA:FALSE\nextendedKeyUsage=serverAuth\n' "$SANS" > "$D/origin.ext"
openssl x509 -req -in "$D/origin.csr" -CA "$D/origin-ca.crt" -CAkey "$D/origin-ca.key" \
  -CAcreateserial -out "$D/origin.crt" -days 30 -sha256 -extfile "$D/origin.ext" 2>/dev/null
[ -s "$D/ca.crt" ] && [ -s "$D/origin.crt" ] \
  && mark ok "CA and origin certificates generate" "$(openssl x509 -noout -subject -in "$D/ca.crt" | cut -c1-70)" \
  || { mark no "CA and origin certificates generate" "openssl failed"; echo S7_DONE; exit 1; }

# The origin is nginx with TLS and HTTP/2, so the row's named "HTTP/2" risk is
# actually exercised. The first version of this spike used python's http.server,
# which cannot speak h2, and had to record h2 as untested.
ORIGIN_KIND=none
if command -v nginx >/dev/null 2>&1; then
  rm -f /etc/nginx/sites-enabled/default
  {
    echo 'server {'
    echo '    listen 443 ssl default_server;'
    echo '    http2 on;'
    echo '    server_name _;'
    echo '    ssl_certificate     /etc/symbiot-s7/origin.crt;'
    echo '    ssl_certificate_key /etc/symbiot-s7/origin.key;'
    echo '    location / { default_type text/plain; return 200 "s7-origin-ok"; }'
    echo '}'
  } > /etc/nginx/sites-enabled/s7.conf
  if nginx -t >/tmp/s7-nginx.log 2>&1; then
    nginx >>/tmp/s7-nginx.log 2>&1 && ORIGIN_KIND=nginx
  else
    # nginx before 1.25 wants "listen 443 ssl http2;" rather than "http2 on;".
    sed -i 's/listen 443 ssl default_server;/listen 443 ssl http2 default_server;/; /http2 on;/d' \
      /etc/nginx/sites-enabled/s7.conf
    nginx -t >>/tmp/s7-nginx.log 2>&1 && nginx >>/tmp/s7-nginx.log 2>&1 && ORIGIN_KIND=nginx
  fi
fi
say "origin: $ORIGIN_KIND ($(nginx -v 2>&1 | head -1))"
[ "$ORIGIN_KIND" = nginx ] || say "nginx unusable: $(tail -2 /tmp/s7-nginx.log 2>/dev/null | tr -d '\n' | cut -c1-160)"
sleep 1.5
curl -s --max-time 5 --cacert "$D/origin-ca.crt" "https://$HOSTN/" >/dev/null 2>&1 \
  && mark ok "the local origin serves TLS" "reachable directly, verified against its own CA" \
  || mark no "the local origin serves TLS" "$(tail -3 /tmp/s7-nginx.log 2>/dev/null | tr -d "\n" | cut -c1-150)"

# ------------------------------------------------- 2. the system trust store
cp "$D/ca.crt" /usr/local/share/ca-certificates/symbiot-s7.crt
if update-ca-certificates >/tmp/s7-ca.log 2>&1; then
  N=$(grep -oE '[0-9]+ added' /tmp/s7-ca.log | head -1)
  mark ok "the CA installs into the system trust store" "update-ca-certificates: ${N:-done}"
else
  mark no "the CA installs into the system trust store" "$(tail -1 /tmp/s7-ca.log)"
fi

# ---------------------------------------------------------- 3. the proxy
python3 /usr/local/bin/proxy.py 8080 >/tmp/s7-proxy.log 2>&1 &
PROXY=$!
for _ in $(seq 1 40); do grep -q S7_PROXY /tmp/s7-proxy.log 2>/dev/null && break; sleep 0.1; done
say "proxy: $(head -1 /tmp/s7-proxy.log)"

# ------------------------------------- 4. curl through the proxy, system trust
OUT=$(curl -s --max-time 10 -x http://127.0.0.1:8080 "https://$HOSTN/" 2>&1)
if [ "$OUT" = "s7-origin-ok" ]; then
  mark ok "curl works through interception on system trust" "got the origin's body back through the proxy"
else
  mark no "curl works through interception on system trust" "got: $(echo "$OUT" | tr -d '\n' | cut -c1-140)"
fi

# Did the proxy actually SEE the plaintext? That is the point of inspecting.
sleep 0.5
INSP=$(python3 -c "
import json
d=json.load(open('/tmp/s7-proxy-stats.json'))
i=d.get('inspected') or []
print(i[0]['first_line'] if i else '')" 2>/dev/null)
if [ -n "$INSP" ]; then
  mark ok "the proxy sees plaintext" "first line observed: '$INSP'"
else
  mark no "the proxy sees plaintext" "nothing captured — the connection may have been tunnelled, not inspected"
fi

# Probe five more hostnames so leaf minting is sampled more than once.
for h in a.s7.test b.s7.test c.s7.test d.s7.test e.s7.test; do
  curl -s -o /dev/null --max-time 10 -x http://127.0.0.1:8080 "https://$h/" || true
done
say "requested six distinct hostnames, so six leaves had to be minted"

# ----------------------------------------------- 5. HTTP/2 via ALPN
H2=$(curl -s --max-time 10 --http2 -x http://127.0.0.1:8080 -o /dev/null -w '%{http_version}' "https://$HOSTN/" 2>&1)
ALPN=$(python3 -c "
import json; d=json.load(open('/tmp/s7-proxy-stats.json'))
a=d.get('alpn') or {}
print(next(iter(a.values())) if a else {})" 2>/dev/null)
say "curl --http2 negotiated version $H2; proxy ALPN view: $ALPN"
if [ "$H2" = "2" ]; then
  mark ok "HTTP/2 survives interception" "negotiated h2 end to end"
else
  if [ "$ORIGIN_KIND" = nginx ]; then
    mark no "HTTP/2 survives interception" "curl reported HTTP/$H2 against an h2-capable nginx origin, so h2 did not survive the proxy. ALPN view: $ALPN"
  else
    mark note "HTTP/2 is untested" "curl reported HTTP/$H2, but nginx was unavailable so the origin could not offer h2 at all. Not shown to fail — simply not exercised"
  fi
fi

# ----------------------------------------------- 6. a pinned client must fail
PIN=$(openssl x509 -in "$D/origin.crt" -pubkey -noout 2>/dev/null | openssl pkey -pubin -outform der 2>/dev/null | openssl dgst -sha256 -binary | openssl enc -base64)
say "origin public key pin: sha256//$PIN"
PINOUT=$(curl -s --max-time 10 -x http://127.0.0.1:8080 --pinnedpubkey "sha256//$PIN" "https://$HOSTN/" 2>&1; echo "rc=$?")
if echo "$PINOUT" | grep -q 'rc=0'; then
  mark no "a pinned client fails visibly" "it SUCCEEDED through the proxy, which means pinning was bypassed: $(echo "$PINOUT" | tr -d '\n' | cut -c1-120)"
else
  RC=$(echo "$PINOUT" | grep -o 'rc=[0-9]*')
  mark ok "a pinned client fails visibly" "curl refused with $RC (curl 90 = pinned key mismatch), and said so rather than failing silently"
fi
# The control: the same pin works when NOT intercepted, so the failure above is
# the interception and not a broken pin.
DIRECT=$(curl -s --max-time 10 --cacert "$D/origin-ca.crt" --pinnedpubkey "sha256//$PIN" "https://$HOSTN/" 2>&1; echo "rc=$?")
if echo "$DIRECT" | grep -q 'rc=0'; then
  mark ok "the pin itself is valid (control)" "the same pin succeeds when the proxy is bypassed"
else
  mark note "the pin itself is valid (control)" "the direct pinned request also failed, so the pin may be wrong: $(echo "$DIRECT" | tr -d '\n' | cut -c1-100)"
fi

# ----------------------------------------------- 7. the NSS store (Firefox/Chrome)
# Browsers do not use the system store; they use their own NSS database. This is
# the half of the trust-store question the specs gloss over.
if command -v certutil >/dev/null 2>&1; then
  NSSDIR=/root/.pki/nssdb
  mkdir -p "$NSSDIR"
  certutil -N -d sql:"$NSSDIR" --empty-password >/dev/null 2>&1
  if certutil -A -d sql:"$NSSDIR" -t "C,," -n "symbiot-s7" -i "$D/ca.crt" >/tmp/s7-nss.log 2>&1; then
    LIST=$(certutil -L -d sql:"$NSSDIR" 2>/dev/null | grep -c symbiot-s7)
    mark ok "the CA installs into an NSS database" "certutil added it with C,, trust; it is listed ($LIST entry)"
  else
    mark no "the CA installs into an NSS database" "$(tail -1 /tmp/s7-nss.log)"
  fi
  : # superseded by check 11 below, which installs a browser and verifies it
else
  mark note "NSS tooling absent" "libnss3-tools is not installed, so the Firefox/Chrome trust path is entirely untested"
fi

# ----------------------------------------------- 8. HTTP/3
if curl --version | grep -q HTTP3; then
  Q=$(curl -s --max-time 8 --http3 -x http://127.0.0.1:8080 -o /dev/null -w '%{http_version}' "https://$HOSTN/" 2>&1; echo " rc=$?")
  mark note "HTTP/3 through a CONNECT proxy" "curl has HTTP3 support; result: $Q. QUIC is UDP and does not use CONNECT, so an interception design must handle it separately"
else
  mark note "HTTP/3 is untestable here" "this curl has no HTTP3 support. QUIC runs over UDP and never traverses a CONNECT proxy, so TLS interception as built here cannot see it at all — the design must either block QUIC to force a TCP fallback or let it pass uninspected"
fi

# ----------------------------------------------- 9. cost of interception
say "--- handshake cost: 20 requests through the proxy vs direct ---"
# Warm both paths first, and verify a request through the proxy actually
# SUCCEEDS before timing it — the first version of this timed failed requests
# and reported interception as faster than not intercepting.
curl -s -o /dev/null --max-time 10 -x http://127.0.0.1:8080 "https://$HOSTN/" || true
curl -s -o /dev/null --max-time 10 --cacert "$D/origin-ca.crt" "https://$HOSTN/" || true
TIMED_OK=$(curl -s --max-time 10 -x http://127.0.0.1:8080 "https://$HOSTN/" 2>/dev/null)
[ "$TIMED_OK" = "s7-origin-ok" ] && say "timing loop: proxied requests succeed, so the numbers are real" \
  || say "WARNING timing loop: proxied requests are FAILING, so ms_via_proxy measures failures"
T0=$(date +%s%N); for i in $(seq 1 20); do curl -s -o /dev/null --max-time 10 -x http://127.0.0.1:8080 "https://$HOSTN/"; done; T1=$(date +%s%N)
VIA=$(( (T1-T0)/20000000 ))
T0=$(date +%s%N); for i in $(seq 1 20); do curl -s -o /dev/null --max-time 10 --cacert "$D/origin-ca.crt" "https://$HOSTN/"; done; T1=$(date +%s%N)
DIR=$(( (T1-T0)/20000000 ))
say "mean per request: ${VIA} ms through the proxy, ${DIR} ms direct"
MINT=$(python3 -c "
import json; d=json.load(open('/tmp/s7-proxy-stats.json'))
print(f\"mints={d.get('mints')} median={d.get('mint_ms_median')}ms max={d.get('mint_ms_max')}ms\")" 2>/dev/null)
say "leaf minting: $MINT"

# ------------------- 10. the obvious fix for minting cost: EC instead of RSA
# Minting is the first-connection penalty, and the proxy mints RSA-2048 because
# that is the default nobody thinks about. EC P-256 is the same security level
# with far cheaper key generation. Measure both rather than assume.
bench_leaf() { # bench_leaf <kind> <n>
  local kind="$1" n="$2" t0 t1 i
  t0=$(date +%s%N)
  for i in $(seq 1 "$n"); do
    if [ "$kind" = rsa ]; then
      openssl req -new -newkey rsa:2048 -nodes -subj "/CN=bench$i.s7.test" \
        -keyout /tmp/b.key -out /tmp/b.csr 2>/dev/null
    else
      openssl req -new -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes \
        -subj "/CN=bench$i.s7.test" -keyout /tmp/b.key -out /tmp/b.csr 2>/dev/null
    fi
    openssl x509 -req -in /tmp/b.csr -CA "$D/ca.crt" -CAkey "$D/ca.key" \
      -CAcreateserial -out /tmp/b.crt -days 30 -sha256 2>/dev/null
  done
  t1=$(date +%s%N); echo $(( (t1-t0)/(n*1000000) ))
}
RSA_MS=$(bench_leaf rsa 5)
EC_MS=$(bench_leaf ec 5)
say "leaf generation, mean of 5: RSA-2048 ${RSA_MS} ms, EC P-256 ${EC_MS} ms"
if [ "$EC_MS" -gt 0 ] && [ "$RSA_MS" -gt "$EC_MS" ]; then
  mark ok "EC leaves are cheaper to mint than RSA" "${EC_MS} ms against ${RSA_MS} ms, a $(( RSA_MS / (EC_MS>0?EC_MS:1) ))x reduction in the first-connection penalty"
else
  mark note "EC did not beat RSA here" "RSA ${RSA_MS} ms, EC ${EC_MS} ms"
fi

kill $PROXY 2>/dev/null
STATS=$(cat /tmp/s7-proxy-stats.json 2>/dev/null | tr -d '\n ' | cut -c1-400)
say "proxy stats: $STATS"
# ============================================================================
# 11. The browser half of the pass mark (added 2026-10-03)
#
# "works for browsers and curl" — curl was met from the start; browsers were
# unverified because none was installed. certutil proves the NSS MECHANISM, not
# that Firefox honours it. This installs firefox-esr, puts the CA in a profile's
# own NSS database, points the browser at the proxy and loads the origin.
#
# The proof is the PROXY's own log, not the browser's exit code: a headless
# Firefox exits 0 and writes a screenshot even when it renders a certificate
# error page. If Firefox trusts the CA, the proxy records an inspected request
# from that connection; if it does not, the proxy records a client_handshake
# error. That distinction is unfakeable.
# ============================================================================
say "--- browser half: installing firefox-esr ---"
if DEBIAN_FRONTEND=noninteractive apt-get install -y -qq firefox-esr </dev/null >/tmp/s7-ff-install.log 2>&1; then
  FFVER=$(firefox-esr --version 2>/dev/null | head -1)
  say "firefox: ${FFVER:-installed}"
else
  FFVER=""
  say "firefox-esr install failed: $(tail -2 /tmp/s7-ff-install.log | tr -d '\n' | cut -c1-160)"
fi

if [ -n "$FFVER" ]; then
  rm -f /tmp/s7-proxy-stats.json
  python3 /usr/local/bin/proxy.py 8081 >/tmp/s7-proxy2.log 2>&1 &
  PROXY2=$!
  for _ in $(seq 1 40); do grep -q S7_PROXY /tmp/s7-proxy2.log 2>/dev/null && break; sleep 0.1; done
  PROF=/root/ffprof
  rm -rf "$PROF"; mkdir -p "$PROF"
  # The CA goes into the PROFILE's NSS db, which is what a browser actually reads.
  certutil -N -d sql:"$PROF" --empty-password >/dev/null 2>&1
  certutil -A -d sql:"$PROF" -t "C,," -n "symbiot-s7" -i "$D/ca.crt" >/dev/null 2>&1
  CERTOK=$(certutil -L -d sql:"$PROF" 2>/dev/null | grep -c symbiot-s7)
  # allow_hijacking_localhost matters: Firefox bypasses proxies for localhost by
  # default, and our origin resolves to 127.0.0.1.
  cat > "$PROF/user.js" <<'JS'
user_pref("network.proxy.type", 1);
user_pref("network.proxy.http", "127.0.0.1");
user_pref("network.proxy.http_port", 8081);
user_pref("network.proxy.ssl", "127.0.0.1");
user_pref("network.proxy.ssl_port", 8081);
user_pref("network.proxy.allow_hijacking_localhost", true);
user_pref("network.proxy.no_proxies_on", "");
user_pref("browser.shell.checkDefaultBrowser", false);
user_pref("datareporting.policy.dataSubmissionEnabled", false);
user_pref("toolkit.telemetry.enabled", false);
user_pref("app.update.enabled", false);
JS
  say "profile NSS entries for our CA: $CERTOK"
  timeout 90 firefox-esr --headless --profile "$PROF" --no-remote \
    --screenshot /tmp/s7-ff.png "https://$HOSTN/" >/tmp/s7-ff-run.log 2>&1
  FFRC=$?
  sleep 2
  kill $PROXY2 2>/dev/null
  sleep 0.5
  FF=$(python3 - <<'PYX'
import json
try:
    d = json.load(open("/tmp/s7-proxy-stats.json"))
except Exception:
    print("nostats"); raise SystemExit
ins = d.get("inspected") or []
errs = [e for e in (d.get("errors") or []) if e.get("stage") == "client_handshake"]
print(f"inspected={len(ins)} handshake_errors={len(errs)} conns={d.get('connections')}")
PYX
)
  say "firefox rc=$FFRC screenshot=$( [ -s /tmp/s7-ff.png ] && stat -c%s /tmp/s7-ff.png || echo none ) bytes; proxy: $FF"
  INS=$(echo "$FF" | sed -n 's/.*inspected=\([0-9]*\).*/\1/p')
  HSE=$(echo "$FF" | sed -n 's/.*handshake_errors=\([0-9]*\).*/\1/p')
  if [ "${INS:-0}" -gt 0 ] && [ "${HSE:-0}" -eq 0 ]; then
    mark ok "a real browser works through interception" "Firefox (${FFVER}) completed TLS with our minted leaf and the proxy inspected its request; 0 handshake rejections. The browser half of the pass mark is now MET"
  elif [ "${HSE:-0}" -gt 0 ]; then
    mark no "a real browser works through interception" "Firefox REJECTED the minted leaf: $HSE client handshake failures. Installing the CA in the profile NSS db was not sufficient"
  else
    mark note "the browser result is inconclusive" "firefox rc=$FFRC, proxy saw $FF — no inspected request and no handshake rejection, so the browser probably never reached the proxy (check network.proxy.allow_hijacking_localhost)"
  fi
else
  mark note "no browser installed" "firefox-esr could not be installed in this guest, so the browser half of the pass mark stays unverified"
fi

# ============================================================================
# 12. Chrome, the other browser the row names (added 2026-10-03)
#
# Firefox was verified in check 11; the row says "Firefox, Chrome, curl". Chrome
# and Chromium use NSS on Linux too, but read ~/.pki/nssdb rather than a profile
# directory, so it is a genuinely different path through the same mechanism.
#
# Chromium's --dump-dom is stronger proof than Firefox's screenshot: it prints
# the loaded DOM, so the origin's own body text appearing in it proves the page
# really loaded through the proxy rather than a certificate error page rendering.
# ============================================================================
say "--- Chrome half: installing chromium ---"
if DEBIAN_FRONTEND=noninteractive apt-get install -y -qq chromium </dev/null >/tmp/s7-cr-install.log 2>&1; then
  CRVER=$(chromium --version 2>/dev/null | head -1)
  say "chromium: ${CRVER:-installed}"
else
  CRVER=""
  say "chromium install failed: $(tail -2 /tmp/s7-cr-install.log | tr -d '\n' | cut -c1-160)"
fi

if [ -n "$CRVER" ]; then
  # Chromium reads the NSS user db at ~/.pki/nssdb regardless of --user-data-dir,
  # and check 7 already populated it.
  CRCERT=$(certutil -L -d sql:/root/.pki/nssdb 2>/dev/null | grep -c symbiot-s7)
  say "CA entries in /root/.pki/nssdb: $CRCERT"

  # Chromium's background services (sync, component update, optimization hints)
  # open connections to real Google domains, and Chromium PINS those, so it
  # rightly refuses a minted leaf for them. Counting raw handshake failures
  # therefore measures Chromium's pinning, not whether interception works on the
  # page under test -- the first version of this check did exactly that and
  # reported a flat "Chrome REJECTED the leaf" off 2 failures it never attributed
  # to a host. Isolate the origin, and judge per host.
  CRFLAGS="--headless --no-sandbox --disable-gpu --disable-dev-shm-usage
           --no-first-run --no-default-browser-check
           --disable-background-networking --disable-sync --disable-component-update
           --disable-features=OptimizationHints,Translate,MediaRouter
           --virtual-time-budget=5000
           --proxy-server=http://127.0.0.1:8082 --proxy-bypass-list=<-loopback>"

  # run_chromium <tag> <extra-flags...> -> sets DOM/CRRC, leaves stats in $STATSF
  run_chromium() {
    local tag="$1"; shift
    rm -rf "/tmp/s7-cr-profile-$tag"; rm -f /tmp/s7-proxy-stats.json
    python3 /usr/local/bin/proxy.py 8082 >"/tmp/s7-proxy3-$tag.log" 2>&1 &
    PROXY3=$!
    for _ in $(seq 1 40); do grep -q S7_PROXY "/tmp/s7-proxy3-$tag.log" 2>/dev/null && break; sleep 0.1; done
    DOM=$(timeout 120 chromium $CRFLAGS --user-data-dir="/tmp/s7-cr-profile-$tag" "$@" \
          --dump-dom "${S7URL:-https://$HOSTN/}" 2>"/tmp/s7-cr-run-$tag.log")
    CRRC=$?
    sleep 2
    kill $PROXY3 2>/dev/null
    sleep 0.5
    cp -f /tmp/s7-proxy-stats.json "/tmp/s7-cr-stats-$tag.json" 2>/dev/null || true
  }

  # read_stats <tag> <host> -> "inspected_host=N hs_host=N hs_other=N conns=N hosts=..."
  read_stats() {
    S7TAG="$1" S7HOST="$2" python3 - <<'PYY'
import json, os
tag, host = os.environ["S7TAG"], os.environ["S7HOST"]
try:
    d = json.load(open(f"/tmp/s7-cr-stats-{tag}.json"))
except Exception:
    print("inspected_host=0 hs_host=0 hs_other=0 conns=0 hosts=nostats"); raise SystemExit
ins = d.get("inspected") or []
errs = [e for e in (d.get("errors") or []) if e.get("stage") == "client_handshake"]
ih = [i for i in ins if host in (i.get("host") or "")]
hh = [e for e in errs if host in (e.get("host") or "")]
ho = [e for e in errs if host not in (e.get("host") or "")]
names = sorted({(e.get("host") or "?") for e in errs})
print(f"inspected_host={len(ih)} hs_host={len(hh)} hs_other={len(ho)} "
      f"conns={d.get('connections')} hosts={','.join(names) or 'none'}")
if hh:
    print("  our-origin handshake error: " + str(hh[0].get("err"))[:150])
PYY
  }

  # Treatment: does Chromium accept our minted leaf on the strength of the CA
  # being in its NSS db?
  run_chromium trust
  TBODY=$(printf '%s' "$DOM" | grep -c 's7-origin-ok' || true)
  TRC=$CRRC
  TST=$(read_stats trust "$HOSTN")
  say "chromium[trust] rc=$TRC body-match=$TBODY; $TST"
  say "chromium[trust] stderr: $(tail -3 /tmp/s7-cr-run-trust.log 2>/dev/null | tr '\n' ' ' | cut -c1-200)"

  # Control: --ignore-certificate-errors removes trust from the question entirely.
  # If the control is inspected and the treatment is not, the finding is about the
  # trust store alone, not about whether the proxy can carry Chromium's traffic.
  run_chromium ignore --ignore-certificate-errors
  CBODY=$(printf '%s' "$DOM" | grep -c 's7-origin-ok' || true)
  CRC2=$CRRC
  CST=$(read_stats ignore "$HOSTN")
  say "chromium[ignore-cert-errors] rc=$CRC2 body-match=$CBODY; $CST"

  TINS=$(printf '%s' "$TST" | sed -n 's/.*inspected_host=\([0-9]*\).*/\1/p')
  THS=$(printf '%s' "$TST" | sed -n 's/.*hs_host=\([0-9]*\).*/\1/p')
  CINS=$(printf '%s' "$CST" | sed -n 's/.*inspected_host=\([0-9]*\).*/\1/p')

  if [ "${TBODY:-0}" -ge 1 ] && [ "${TINS:-0}" -gt 0 ] && [ "${THS:-0}" -eq 0 ]; then
    mark ok "Chrome works through interception too" "chromium (${CRVER}) loaded the origin's own body through the proxy and the proxy inspected it, trusting the CA from its NSS db; 0 handshake rejections for $HOSTN. Both browsers the row names are now verified"
  elif [ "${THS:-0}" -gt 0 ]; then
    mark no "Chrome works through interception too" "chromium REJECTED the minted leaf for $HOSTN itself: $THS client handshake failures with the CA present in ~/.pki/nssdb (control with --ignore-certificate-errors inspected ${CINS:-0}). Chromium needs a trust path the NSS user db does not give it"
  elif [ "${CINS:-0}" -gt 0 ]; then
    mark no "Chrome works through interception too" "chromium never completed the request under normal trust (inspected 0, no handshake error for $HOSTN) yet the --ignore-certificate-errors control was inspected ${CINS} time(s) -- so the proxy can carry its traffic and the CA in the NSS db is not being honoured"
  else
    mark note "the Chrome result is inconclusive" "treatment: $TST / control: $CST / rc=$TRC,$CRC2 body=$TBODY,$CBODY; neither run reached the proxy, so this says nothing about trust. See /tmp/s7-cr-run-*.log"
  fi
else
  mark note "chromium not installed" "the Chrome half of the row stays unverified; Firefox is covered by check 11"
fi


# ============================================================================
# 13. The remedy check 12 points at: Chromium's CACertificates policy
#     (added 2026-10-05)
#
# Check 12 established that Chromium refuses a CA installed in the NSS user
# database. The documented path for an administratively added root is the
# enterprise policy CACertificates (Chrome 131+), which certutil cannot write.
# RESULT.md §4.5 recorded that remedy as EXPECTED and UNMEASURED, which is a
# weak thing for a spec consequence to rest on: this check measures it, so
# tls-interception either gains a mechanism that works or D-028 gains a
# feasibility problem.
#
# Three arms and a control, because this spike has twice produced a confident
# wrong answer from a measurement with nothing holding it down:
#
#   13a precondition  Is managed policy read by THIS build at all? Which
#                     directory a Chromium reads is a PACKAGING choice, not a
#                     Chrome one, so "it did not work" and "the file was in the
#                     wrong place" are indistinguishable without this. A
#                     URLBlocklist entry in the same policy file settles it
#                     behaviourally -- if Chromium refuses a host it would
#                     otherwise fetch, the file was read. That beats reading
#                     chrome://policy, whose table renders into a shadow root
#                     that --dump-dom does not print.
#   13b policy + NSS  the additive case: does the policy help when the NSS entry
#                     check 12 used is still there?
#   13c policy only   the NSS entry deleted, so trust can only come from the
#                     policy. This is the arm that answers the question.
#   13d control       policy files removed too, so NEITHER route is present. If
#                     13c passes and this also passes, then something else --
#                     the system trust store, which this guest also installed
#                     the CA into at check 3 -- is doing the work, and 13c's
#                     conclusion would be wrong. A pass in 13c is only
#                     attributable to the policy if this fails.
# ============================================================================
if [ -n "$CRVER" ]; then
  say "--- Chrome, second arm: the CACertificates enterprise policy ---"
  BLOCKH=e.s7.test

  # CACertificates takes base64-encoded DER, which is a PEM body with the
  # headers and newlines removed.
  CAB64=$(openssl x509 -in "$D/ca.crt" -outform DER 2>/dev/null | base64 -w0)
  say "CA as base64 DER: ${#CAB64} chars"

  # Google Chrome reads /etc/opt/chrome, Debian's chromium reads /etc/chromium,
  # and some builds read /etc/chromium-browser. Writing all three costs nothing
  # and removes file placement as an explanation for a failure.
  POLDIRS="/etc/chromium/policies/managed /etc/chromium-browser/policies/managed /etc/opt/chrome/policies/managed"
  for pd in $POLDIRS; do
    mkdir -p "$pd" 2>/dev/null || continue
    printf '{"CACertificates":["%s"],"URLBlocklist":["%s"]}\n' "$CAB64" "$BLOCKH" > "$pd/symbiot-s7.json"
  done
  say "policy written to:$(for pd in $POLDIRS; do [ -f "$pd/symbiot-s7.json" ] && printf ' %s' "$pd"; done)"

  # --- 13a: is managed policy read at all? ---------------------------------
  S7URL="https://$BLOCKH/" run_chromium polprobe
  PBLK=$(printf '%s' "$DOM" | grep -ci 'BLOCKED_BY_ADMINISTRATOR\|blocked by your administrator\|ERR_BLOCKED' || true)
  PPST=$(read_stats polprobe "$BLOCKH")
  say "chromium[policy-probe] rc=$CRRC blocked-page=$PBLK; $PPST"
  # This probe is REPORTED, not believed. On 2026-10-05 it did not fire while
  # CACertificates from the SAME FILE demonstrably worked (13c vs 13d), so as a
  # gate it produced a false negative that suppressed a clean result. The
  # precondition that actually holds is 13d: if removing the policy removes the
  # trust, the policy was both read and load-bearing, which is what the probe
  # was only trying to approximate.
  if [ "${PBLK:-0}" -ge 1 ]; then
    say "policy-probe: URLBlocklist fired, so the file is definitely read"
  else
    say "policy-probe: URLBlocklist did NOT fire ($PPST) -- inconclusive on its own; 13d below is the precondition that counts"
  fi

  # --- 13b: policy + the NSS entry ----------------------------------------
  run_chromium polnss
  PNBODY=$(printf '%s' "$DOM" | grep -c 's7-origin-ok' || true)
  PNST=$(read_stats polnss "$HOSTN")
  say "chromium[policy+nss] rc=$CRRC body-match=$PNBODY; $PNST"
  say "chromium[policy+nss] stderr: $(tail -3 /tmp/s7-cr-run-polnss.log 2>/dev/null | tr '\n' ' ' | cut -c1-200)"

  # --- 13c: policy only, NSS entry deleted --------------------------------
  certutil -D -d sql:/root/.pki/nssdb -n "symbiot-s7" >/dev/null 2>&1
  NSSLEFT=$(certutil -L -d sql:/root/.pki/nssdb 2>/dev/null | grep -c symbiot-s7 || true)
  say "CA entries left in /root/.pki/nssdb after delete: $NSSLEFT"
  run_chromium polonly
  POBODY=$(printf '%s' "$DOM" | grep -c 's7-origin-ok' || true)
  POST=$(read_stats polonly "$HOSTN")
  say "chromium[policy-only] rc=$CRRC body-match=$POBODY; $POST"
  say "chromium[policy-only] stderr: $(tail -3 /tmp/s7-cr-run-polonly.log 2>/dev/null | tr '\n' ' ' | cut -c1-200)"

  # --- 13d: control -- neither the policy nor the NSS entry ---------------
  for pd in $POLDIRS; do rm -f "$pd/symbiot-s7.json"; done
  run_chromium nopol
  NPBODY=$(printf '%s' "$DOM" | grep -c 's7-origin-ok' || true)
  NPST=$(read_stats nopol "$HOSTN")
  say "chromium[control: no policy, no nss] rc=$CRRC body-match=$NPBODY; $NPST"

  PNINS=$(printf '%s' "$PNST" | sed -n 's/.*inspected_host=\([0-9]*\).*/\1/p')
  PNHS=$(printf '%s'  "$PNST" | sed -n 's/.*hs_host=\([0-9]*\).*/\1/p')
  POINS=$(printf '%s' "$POST" | sed -n 's/.*inspected_host=\([0-9]*\).*/\1/p')
  POHS=$(printf '%s'  "$POST" | sed -n 's/.*hs_host=\([0-9]*\).*/\1/p')
  NPINS=$(printf '%s' "$NPST" | sed -n 's/.*inspected_host=\([0-9]*\).*/\1/p')

  POLOK=0
  [ "${POBODY:-0}" -ge 1 ] && [ "${POINS:-0}" -gt 0 ] && [ "${POHS:-0}" -eq 0 ] && POLOK=1
  # The control is EXPECTED to fail, and check 12 is why: the CA was in the
  # system trust store for that check too and Chromium still refused the leaf,
  # so this build does not honour the system store. 13d confirms that rather
  # than discovering it -- but it has to be run, because if it passed, 13c's
  # pass would be the system store's doing and not the policy's.
  CTLFAILED=0
  if [ "${NPBODY:-0}" -eq 0 ] || [ "${NPINS:-0}" -eq 0 ]; then CTLFAILED=1; fi

  if [ "$POLOK" -eq 1 ] && [ "$CTLFAILED" -eq 1 ]; then
    mark ok "the CACertificates policy makes Chromium trust the CA" "with the CA REMOVED from the NSS db and present only in the managed policy, chromium (${CRVER}) loaded the origin's own body through the proxy and the proxy inspected it; 0 handshake rejections for $HOSTN. The control with neither route present was refused (inspected ${NPINS:-0}), so the pass is attributable to the policy and not to the system trust store. This is the mechanism tls-interception must use for Chromium-family browsers"
  elif [ "$POLOK" -eq 1 ]; then
    mark note "Chromium trusts the CA, but the control does not isolate the policy" "the policy-only arm was inspected (${POINS:-0}) AND so was the control with neither the policy nor the NSS entry (${NPINS:-0}). Something other than the policy is granting trust -- most likely the system trust store this guest also installed the CA into -- so this run cannot credit the policy. Re-run with the system store entry removed as well"
  elif [ "${PNBODY:-0}" -ge 1 ] && [ "${PNINS:-0}" -gt 0 ]; then
    mark note "the policy appears to work only alongside the NSS entry" "policy+nss was inspected (${PNINS}) but policy-only was not (inspected ${POINS:-0}, hs=${POHS:-0}), which is the opposite of how an administratively added root should behave. Worth a second look before the spec names either path"
  elif [ "${PBLK:-0}" -ge 1 ]; then
    mark no "the CACertificates policy does not make Chromium trust the CA" "the policy file WAS read (the URLBlocklist probe fired) and chromium still refused the leaf for $HOSTN: policy+nss inspected ${PNINS:-0} hs=${PNHS:-0}; policy-only inspected ${POINS:-0} hs=${POHS:-0}. No route tried here lets Symbiot inspect Chromium's traffic, so D-028 may have a FEASIBILITY problem rather than a specification gap -- but rule out the CACertificates ENCODING first (this writes base64 DER; confirm that is what this Chrome build expects) before reporting it as one"
  else
    mark note "the CACertificates arms failed, but nothing proves the policy was read" "chromium refused the leaf (policy+nss inspected ${PNINS:-0}, policy-only inspected ${POINS:-0}) AND the URLBlocklist probe did not fire, so file placement, the key's encoding and the mechanism itself are all still candidates. Do not report this as a feasibility problem: find a policy this build demonstrably honours first"
  fi
fi


echo "S7_SUMMARY {\"kernel\":\"$(uname -r)\",\"ms_via_proxy\":$VIA,\"ms_direct\":$DIR,\"checks_pass\":$PASS,\"checks_fail\":$FAIL,\"checks_noted\":$NOTED}"
echo "S7_DONE"
