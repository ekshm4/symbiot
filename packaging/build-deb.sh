#!/usr/bin/env bash
# Build the symbiot .deb. NEEDS NO ROOT — only installing does.
#
# D-057: no demo code and no fixtures in the package. The tool descriptors ARE
# shipped (the Agent needs its registry) but tools/fixtures/scenarios/ and
# tools/dev/ are not, and a check below fails the build if they appear.
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$here"

VERSION="${VERSION:-0.1.0}"
ARCH="$(dpkg --print-architecture 2>/dev/null || echo amd64)"
OUT="${OUT:-$here/dist}"
ROOT="$(mktemp -d)"
trap 'rm -rf "$ROOT"' EXIT

echo "building symbiot ${VERSION} (${ARCH})"

# The binaries must exist; building them here would hide a failure inside a
# packaging step.
for b in symbiotd symbiot; do
    [ -x "agent/symbiotd/target/release/$b" ] || {
        echo "missing agent/symbiotd/target/release/$b — build it first:" >&2
        echo "  cargo build --release --features ebpf \\" >&2
        echo "        --manifest-path agent/symbiotd/Cargo.toml" >&2
        exit 1
    }
done

# REFUSE to package an Agent with no eBPF compiled in.
#
# The feature is off by default, because building the probes needs nightly and
# bpf-linker. That default is right for `cargo build` and wrong for a package:
# such an Agent starts, reports "capturing", and falls back to the /proc poller,
# which MISSES exactly the short-lived processes the capture exists to see. It
# says so in its health, but nobody reads health on a machine that looks fine.
# A package is the one place this must be a hard error rather than a note.
if ! grep -qa 'capture\.ebpf_process' agent/symbiotd/target/release/symbiotd; then
    echo "refusing to package: symbiotd was built WITHOUT the eBPF feature" >&2
    echo "  it would silently fall back to the /proc poller. Rebuild with:" >&2
    echo "  cargo build --release --features ebpf \\" >&2
    echo "        --manifest-path agent/symbiotd/Cargo.toml" >&2
    exit 1
fi

install -d "$ROOT/DEBIAN" "$ROOT/usr/bin" "$ROOT/lib/systemd/system" \
           "$ROOT/usr/share/symbiot/tools" "$ROOT/usr/share/doc/symbiot" \
           "$ROOT/etc/apparmor.d"

install -m 0755 agent/symbiotd/target/release/symbiotd "$ROOT/usr/bin/symbiotd"
install -m 0755 agent/symbiotd/target/release/symbiot  "$ROOT/usr/bin/symbiot"
install -m 0644 packaging/systemd/symbiotd.service "$ROOT/lib/systemd/system/"
install -m 0755 packaging/preflight/preflight.sh "$ROOT/usr/share/symbiot/preflight.sh"

# The AppArmor profile that lets bwrap create a user namespace. Ubuntu 24.04
# and later set kernel.apparmor_restrict_unprivileged_userns=1 by DEFAULT, and
# bwrap ships no profile, so without this the coding agent's sandbox cannot be
# created at all and every command it would run is refused. Shipping it in the
# package rather than in a README is the difference between a sandbox people
# have and a sandbox people are told how to get.
install -m 0644 packaging/apparmor/symbiot-bwrap "$ROOT/etc/apparmor.d/symbiot-bwrap"

# The tool registry. These are contract descriptors the Agent serves, not
# fixtures: tool-registry behaviour 3 validates them at start.
install -m 0644 tools/fixtures/tools/*.json "$ROOT/usr/share/symbiot/tools/"

for s in preinst postinst prerm postrm; do
    install -m 0755 "packaging/debian/$s" "$ROOT/DEBIAN/$s"
done

# The glibc version the binaries actually need, computed rather than guessed.
#
# `Depends: libc6` alone is WRONG and the acceptance test proved it: the package
# installed cleanly on Debian 12 (glibc 2.36) and then every binary failed with
# "weak version GLIBC_2.39 not found". apt said yes and nothing worked, which is
# worse than a refusal. This is the job dpkg-shlibdeps does in a real Debian
# build; this computes the same thing from the symbol table so it stays correct
# as the toolchain moves.
GLIBC_REQ="$(
    for b in symbiotd symbiot; do
        objdump -T "agent/symbiotd/target/release/$b" 2>/dev/null \
            | grep -oE 'GLIBC_2\.[0-9]+'
    done | sed 's/GLIBC_//' | sort -V | tail -1
)"
[ -n "$GLIBC_REQ" ] || { echo "cannot read the glibc requirement from the binaries" >&2; exit 1; }
echo "binaries need glibc >= $GLIBC_REQ"

size_kb="$(du -sk "$ROOT" | cut -f1)"
# Comment lines are stripped: control.in carries the reasoning for fields like
# Recommends next to them, and a Debian control file has no comment syntax —
# dpkg-deb rejects it with "field name '#' must be followed by colon".
sed -e "s/@VERSION@/$VERSION/" -e "s/@ARCH@/$ARCH/" -e "s/@SIZE@/$size_kb/" \
    -e "s/@GLIBC@/$GLIBC_REQ/" \
    -e '/^#/d' \
    packaging/debian/control.in > "$ROOT/DEBIAN/control"

# conffiles: anything under /etc the admin may edit. There is none yet —
# symbiotd.toml is created by the admin, not shipped, so a missing file means
# defaults (config-system behaviour 1).

# --- D-057 check: no demo code or fixtures in the package -------------------
if find "$ROOT" -path '*scenarios*' -o -name '*.jsonl' -o -path '*tools/dev*' \
        | grep -q .; then
    echo "D-057: the package contains demo code or fixtures" >&2
    find "$ROOT" -path '*scenarios*' -o -name '*.jsonl' -o -path '*tools/dev*' >&2
    exit 1
fi

install -d "$OUT"
deb="$OUT/symbiot_${VERSION}_${ARCH}.deb"
dpkg-deb --root-owner-group --build "$ROOT" "$deb" >/dev/null
echo "wrote $deb ($(du -h "$deb" | cut -f1))"

# Say what is in it, so a reviewer does not have to unpack it to find out.
echo
dpkg-deb --contents "$deb" | awk '{print "  "$6" "$7" "$8}' | sort
