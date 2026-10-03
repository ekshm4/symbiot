set -e
# Kernel preflight (install-and-service behavior 2). Sourced by the maintainer
# scripts before anything is created or started.
symbiot_preflight() {
    # Paths are overridable so the abort path can be tested without a broken box.
    : "${SYMBIOT_OSRELEASE:=/proc/sys/kernel/osrelease}"
    : "${SYMBIOT_BTF:=/sys/kernel/btf/vmlinux}"
    : "${SYMBIOT_MOUNTS:=/proc/mounts}"
    k=$(cat "$SYMBIOT_OSRELEASE" 2>/dev/null)
    maj=$(echo "$k" | cut -d. -f1)
    min=$(echo "$k" | cut -d. -f2 | cut -d- -f1)
    ok=1
    if [ "$maj" -lt 5 ] || { [ "$maj" -eq 5 ] && [ "$min" -lt 15 ]; }; then
        echo "Symbiot needs Linux 5.15 or newer. This machine runs $k." >&2
        ok=0
    fi
    if [ ! -f "$SYMBIOT_BTF" ]; then
        echo "Symbiot needs a kernel built with BTF (/sys/kernel/btf/vmlinux is missing)." >&2
        ok=0
    fi
    if ! grep -q cgroup2 "$SYMBIOT_MOUNTS" 2>/dev/null; then
        echo "Symbiot needs cgroup v2 to be mounted." >&2
        ok=0
    fi
    if [ "$ok" -eq 0 ]; then
        echo "Nothing was installed or started." >&2
        return 1
    fi
    return 0
}
# $1 is 1 on first install, 2+ on upgrade.
symbiot_preflight || exit 1
exit 0
