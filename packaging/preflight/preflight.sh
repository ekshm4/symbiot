#!/bin/sh
# install-and-service behaviour 2: the kernel preflight, run FIRST, aborting
# with the plain requirement message on an unsupported system.
#
# This is SHELL and not the binary, and that is not a style choice: S10 found
# that in `preinst` (and rpm's `%pre`) the package is not unpacked yet, so
# /usr/bin/symbiotd does not exist when this has to run. A preflight that
# needs the thing it is gating cannot gate it.
set -eu

fail() {
    echo "symbiot: $1" >&2
    echo "" >&2
    echo "Nothing has been installed. Symbiot needs:" >&2
    echo "  * Linux 5.15 or newer" >&2
    echo "  * a kernel built with CONFIG_DEBUG_INFO_BTF (/sys/kernel/btf/vmlinux)" >&2
    echo "  * cgroup v2 mounted at /sys/fs/cgroup" >&2
    exit 1
}

# Kernel >= 5.15.
release=$(uname -r)
major=$(echo "$release" | cut -d. -f1)
minor=$(echo "$release" | cut -d. -f2 | cut -d- -f1)
case "$major$minor" in
    ''|*[!0-9]*) fail "cannot read a version from kernel release \"$release\"." ;;
esac
if [ "$major" -lt 5 ] || { [ "$major" -eq 5 ] && [ "$minor" -lt 15 ]; }; then
    fail "this kernel is $release, older than the required 5.15."
fi

# BTF, which eBPF CO-RE needs.
[ -r /sys/kernel/btf/vmlinux ] || \
    fail "/sys/kernel/btf/vmlinux is missing, so eBPF CO-RE cannot work."

# cgroup v2, which per-program blocking needs (S4, D-075).
if [ ! -f /sys/fs/cgroup/cgroup.controllers ]; then
    fail "cgroup v2 is not mounted at /sys/fs/cgroup."
fi

echo "symbiot: preflight ok (kernel $release, BTF present, cgroup v2)"
