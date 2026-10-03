#!/usr/bin/env bash
# Cross-build the S9 benchmark for a Raspberry Pi 4 (aarch64).
#
# S9's one open question is whether scoring makes 50 µs on a Pi — the margin on
# an x86 laptop is 4.3x and a Cortex-A72 is commonly 4-6x slower, which is
# exactly the range that flips it. This exists so answering it is a file copy
# and one command, not a build session.
#
# rust-lld is used as the linker so no aarch64 gcc toolchain is needed, the same
# trick spikes/S1/build.sh uses.
set -euo pipefail
cd "$(dirname "$0")"
TARGET=aarch64-unknown-linux-musl
rustup target add "$TARGET" >/dev/null
mkdir -p out
(cd s9 && RUSTFLAGS="-C linker=rust-lld" cargo build --release --target "$TARGET")
cp "s9/target/$TARGET/release/s9" "out/s9-aarch64"
echo "built out/s9-aarch64"
file out/s9-aarch64
echo
echo "On the Pi:  nice -n 19 taskset -c 0 ./s9-aarch64"
echo "Compare score_ns_p99 against the 50000 ns budget, and against the x86"
echo "figure in logs/matrix-s9.jsonl (11,620 ns p99 at 200 trees)."
