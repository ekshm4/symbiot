#!/usr/bin/env bash
# Run inside a clean ubuntu:VERSION image with the checkout mounted at /src.
set -euo pipefail
version=${1:?Ubuntu version required}
[[ $version =~ ^(20|22|24|26)\.04$ ]] || { echo 'Unsupported Ubuntu build version' >&2; exit 1; }
# shellcheck disable=SC1091
. /etc/os-release
[[ ${ID:-} == ubuntu && ${VERSION_ID:-} == "$version" ]] || { echo 'Wrong build image' >&2; exit 1; }

export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get install -y --no-install-recommends ca-certificates curl build-essential pkg-config libssl-dev dpkg-dev python3 zstd git
curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
export PATH="/root/.cargo/bin:$PATH"
rustup toolchain install nightly --profile minimal --component rust-src

# Upstream recommends its prebuilt linker; source builds need matching LLVM.
curl -fL https://github.com/aya-rs/bpf-linker/releases/latest/download/bpf-linker-x86_64-unknown-linux-musl.tar.zst -o /tmp/bpf-linker.tar.zst
tar -xpf /tmp/bpf-linker.tar.zst -C /usr/local/bin
test -x /usr/local/bin/bpf-linker

cd /src/agent/symbiotd-ebpf
cargo +nightly build --release --locked
cd /src/agent/symbiotd
cargo +stable build --release --locked --features ebpf
cd /src/app/coding-helper
cargo +stable build --release --locked
cargo +stable test --locked
cd /src/app/coding-core
cargo +stable test --locked coding::
cd /src
python3 packaging/gpt/build.py
python3 packaging/gpt/test_package.py -v

arch=$(dpkg --print-architecture)
[[ $arch == amd64 ]] || { echo "Unsupported architecture: $arch" >&2; exit 1; }
source_deb="target/gpt-packages/symbiot-gpt-agent_0.1.0+gpt1_${arch}.deb"
target_deb="target/gpt-packages/symbiot-gpt-agent_0.1.0+gpt1_ubuntu${version}_${arch}.deb"
mv -- "$source_deb" "$target_deb"
dpkg-deb --field "$target_deb" Package Version Architecture
(cd target/gpt-packages && sha256sum "$(basename -- "$target_deb")" > "$(basename -- "$target_deb").sha256")
