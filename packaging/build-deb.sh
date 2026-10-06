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
        echo "  cargo build --release --manifest-path agent/symbiotd/Cargo.toml" >&2
        exit 1
    }
done

install -d "$ROOT/DEBIAN" "$ROOT/usr/bin" "$ROOT/lib/systemd/system" \
           "$ROOT/usr/share/symbiot/tools" "$ROOT/usr/share/doc/symbiot"

install -m 0755 agent/symbiotd/target/release/symbiotd "$ROOT/usr/bin/symbiotd"
install -m 0755 agent/symbiotd/target/release/symbiot  "$ROOT/usr/bin/symbiot"
install -m 0644 packaging/systemd/symbiotd.service "$ROOT/lib/systemd/system/"
install -m 0755 packaging/preflight/preflight.sh "$ROOT/usr/share/symbiot/preflight.sh"

# The tool registry. These are contract descriptors the Agent serves, not
# fixtures: tool-registry behaviour 3 validates them at start.
install -m 0644 tools/fixtures/tools/*.json "$ROOT/usr/share/symbiot/tools/"

for s in preinst postinst prerm postrm; do
    install -m 0755 "packaging/debian/$s" "$ROOT/DEBIAN/$s"
done

size_kb="$(du -sk "$ROOT" | cut -f1)"
sed -e "s/@VERSION@/$VERSION/" -e "s/@ARCH@/$ARCH/" -e "s/@SIZE@/$size_kb/" \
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
