#!/usr/bin/env bash
# Run the Symbiot App as a DESKTOP WINDOW, with the local Tauri SDK.
#
# Why this wrapper exists: `npm run dev` is `vite`, which serves the App in a
# browser tab and has no window. A window needs the Tauri shell, and building
# that needs webkit2gtk's -dev files — which are not installed system-wide
# here. `tools/dev/tauri-sdk.sh` puts them in a throwaway sysroot without root,
# and this exports the environment that makes cargo find them.
#
#   tools/dev/app.sh              # dev window, hot-reloading the frontend
#   tools/dev/app.sh build        # a release bundle (.deb)
#
# Set SYMBIOT_DEV_DIR and start `symbiotd --dev` first if you want the window
# to show REAL events; without an Agent the App runs on the testkit's fake and
# the status bar reads OFFLINE, which is the App behaving correctly rather
# than a fault.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"

# Sets up the sysroot on first run; just prints the env afterwards.
if ! pkg-config --exists webkit2gtk-4.1 gtk+-3.0; then
    eval "$("$HERE/tauri-sdk.sh")"
fi

cd "$ROOT/app"
case "${1:-dev}" in
    dev)   exec npx tauri dev ;;
    build) exec npx tauri build ;;
    *) echo "usage: app.sh [dev|build]" >&2; exit 2 ;;
esac
