#!/usr/bin/env bash
# Build a Tauri Linux SDK locally, WITHOUT root.
#
# BUILD-STATUS.md recorded the Tauri shell as blocked on
# `sudo apt install libwebkit2gtk-4.1-dev` — 119 packages and a mesa upgrade on
# a live Wayland session, which is a bad thing to do mid-session. That was the
# wrong conclusion: only the -dev packages are missing. The RUNTIME library is
# already installed (libwebkit2gtk-4.1-0), and `apt-get download` needs no root
# at all, so the headers, the .pc files and the linker symlinks can live in a
# throwaway sysroot that the system never sees.
#
# This changes nothing outside $SDK. Nothing is installed, no package database
# is touched, and deleting $SDK undoes all of it.
#
# Usage:
#   eval "$(tools/dev/tauri-sdk.sh)"      # set up (once) and export the env
#   tools/dev/tauri-sdk.sh --env-only     # just print the env, no download
#
# Then `cargo build` in app/src-tauri finds webkit2gtk-4.1 like any other
# dependency.
set -euo pipefail

SDK="${TAURI_SDK_DIR:-${TMPDIR:-/tmp}/symbiot-tauri-sdk}"
ROOT="$SDK/root"
ARCH="$(dpkg --print-architecture 2>/dev/null || echo amd64)"
TRIPLE="$(gcc -dumpmachine 2>/dev/null || echo x86_64-linux-gnu)"

emit_env() {
    # PKG_CONFIG_SYSROOT_DIR rewrites the -I and -L paths in the .pc files,
    # which all say prefix=/usr. Without it pkg-config happily reports success
    # and hands the compiler include paths that do not exist.
    echo "export PATH=\"$ROOT/usr/bin:\$PATH\""
    echo "export PKG_CONFIG_SYSROOT_DIR=\"$ROOT\""
    echo "export PKG_CONFIG_PATH=\"$ROOT/usr/lib/$TRIPLE/pkgconfig:$ROOT/usr/share/pkgconfig\""
    echo "export LD_LIBRARY_PATH=\"$ROOT/usr/lib/$TRIPLE:\${LD_LIBRARY_PATH:-}\""
}

if [ "${1:-}" = "--env-only" ]; then
    emit_env
    exit 0
fi

if [ -f "$ROOT/usr/lib/$TRIPLE/pkgconfig/webkit2gtk-4.1.pc" ]; then
    echo "# Tauri SDK already present at $SDK" >&2
    emit_env
    exit 0
fi

echo "# building a local Tauri SDK in $SDK (no root, nothing installed)" >&2
mkdir -p "$SDK/debs" "$ROOT"

# Only the -dev packages, and only the ones this machine is missing. The
# recursive dependency list also drags in every aspell dictionary as an
# alternative, which has nothing to do with building a webview.
cd "$SDK"
apt-cache depends --recurse --no-recommends --no-suggests --no-conflicts \
    --no-breaks --no-replaces --no-enhances libwebkit2gtk-4.1-dev 2>/dev/null \
  | grep -oE '^[a-z0-9][a-z0-9+.-]*$' | sort -u > all.txt
dpkg-query -W -f='${Package}\n' 2>/dev/null | sed 's/:.*//' | sort -u > have.txt
# pkg-config itself may be missing too, and then every build reports a missing
# library rather than a missing tool.
{ comm -23 all.txt have.txt | grep -E -- '-dev$'; \
  comm -23 all.txt have.txt | grep -xE 'pkg-config|pkgconf|pkgconf-bin|libpkgconf3'; } \
  | sort -u > need.txt
echo "# $(wc -l < need.txt) packages to fetch" >&2

cd "$SDK/debs"
xargs -a "$SDK/need.txt" apt-get download >&2
for d in *.deb; do dpkg-deb -x "$d" "$ROOT/"; done

# Repair the dangling development symlinks.
#
# A -dev package ships `libfoo.so -> libfoo.so.0`, a RELATIVE link, while
# `libfoo.so.0` comes from the runtime package — which is installed on the
# system, not here. So inside the sysroot those links dangle, and the linker
# reports "unable to find library -lfoo" even though pkg-config found it and
# every compile succeeded. 98 of them failed this way on the first build.
#
# Pointing each missing target at the system copy is correct rather than a
# bodge: it is the same shared object the program will load at run time.
linked=0
for so in "$ROOT/usr/lib/$TRIPLE"/*.so; do
    [ -L "$so" ] || continue
    [ -e "$so" ] && continue
    target="$(readlink "$so")"
    case "$target" in /*) continue ;; esac          # already absolute
    if [ -e "/usr/lib/$TRIPLE/$target" ]; then
        ln -sf "/usr/lib/$TRIPLE/$target" "$ROOT/usr/lib/$TRIPLE/$target"
        linked=$((linked + 1))
    fi
done
echo "# repaired $linked dangling .so links against the system runtime" >&2

[ -f "$ROOT/usr/lib/$TRIPLE/pkgconfig/webkit2gtk-4.1.pc" ] || {
    echo "webkit2gtk-4.1.pc is still missing after extraction" >&2
    exit 1
}
echo "# ok: $(ls "$ROOT/usr/lib/$TRIPLE/pkgconfig" | wc -l) .pc files" >&2
emit_env
