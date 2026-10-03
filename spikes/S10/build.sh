#!/usr/bin/env bash
# Build the S10 spike: eBPF object, musl binaries, then a .deb and an .rpm.
# Output: out/*.deb, out/*.rpm
set -euo pipefail
cd "$(dirname "$0")"
TARGET=x86_64-unknown-linux-musl

echo "== eBPF object"
(cd symbiotd-ebpf && cargo +nightly build --release)
OBJ="$PWD/symbiotd-ebpf/target/bpfel-unknown-none/release/symbiotd-ebpf"
[ -s "$OBJ" ] || { echo "missing eBPF object $OBJ"; exit 1; }

echo "== symbiotd + symbiot ($TARGET)"
rustup target add "$TARGET" >/dev/null
(cd symbiotd && env SYMBIOTD_EBPF_OBJ="$OBJ" cargo build --release --target "$TARGET")

echo "== sync packaging into the package dir (cargo-deb/-rpm resolve inside it)"
rm -rf symbiotd/pkg && mkdir -p symbiotd/pkg
cp -r packaging/deb packaging/rpm packaging/systemd packaging/symbiotd.toml symbiotd/pkg/
chmod 755 symbiotd/pkg/deb/*

mkdir -p out
echo "== .deb"
(cd symbiotd && cargo deb --no-build --no-strip --target x86_64-unknown-linux-musl --output ../out/ 2>&1 | tail -3)

if command -v cargo-generate-rpm >/dev/null; then
  echo "== .rpm"
  (cd symbiotd && cargo generate-rpm --output ../out/ 2>&1 | tail -3)
else
  echo "== .rpm SKIPPED (cargo-generate-rpm not installed)"
fi
ls -la out/
