#!/usr/bin/env bash
# Build the S1 spike: eBPF object (nightly + bpf-linker), then the loader.
# Usage: ./build.sh [x86_64|aarch64]   (default: host arch)
# Output: out/s1-<arch> (static-ish binary with the eBPF object embedded)
set -euo pipefail
cd "$(dirname "$0")"
ARCH="${1:-$(uname -m)}"
case "$ARCH" in
  x86_64) TARGET=x86_64-unknown-linux-musl ;;
  aarch64) TARGET=aarch64-unknown-linux-musl ;;
  *) echo "unsupported arch $ARCH"; exit 2 ;;
esac

(cd s1-ebpf && cargo +nightly build --release)
OBJ="$PWD/s1-ebpf/target/bpfel-unknown-none/release/s1"

rustup target add "$TARGET" >/dev/null
LINKER_ENV=()
if [ "$ARCH" = aarch64 ] && [ "$(uname -m)" != aarch64 ]; then
  # Cross-link with rust-lld so no aarch64 gcc toolchain is needed.
  LINKER_ENV=(CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld)
fi
(cd s1 && env S1_EBPF_OBJ="$OBJ" "${LINKER_ENV[@]}" cargo build --release --target "$TARGET")
mkdir -p out
cp "s1/target/$TARGET/release/s1" "out/s1-$ARCH"
echo "built out/s1-$ARCH"
