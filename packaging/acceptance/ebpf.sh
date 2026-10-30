#!/bin/bash
# Load the ebpf-process probes and verify them, as root inside a guest.
#
# Loading BPF needs CAP_BPF/CAP_SYS_ADMIN, which is why this cannot run on the
# developer host. The binary is musl-static, so the guest's glibc is irrelevant
# — which matters, because symbiotd itself needs glibc 2.38 and this guest has
# 2.36.
set -u
echo "EBPF_LOG $(uname -r), $(. /etc/os-release; echo "$PRETTY_NAME"), glibc $(ldd --version 2>/dev/null | head -1 | grep -oE '[0-9]+\.[0-9]+$')"

# field_offset() reads /sys/kernel/tracing/events/.../format, so tracefs has to
# be mounted. A cloud image does not always mount it.
if [ ! -d /sys/kernel/tracing/events ]; then
  mount -t tracefs none /sys/kernel/tracing 2>/dev/null \
    && echo "EBPF_LOG mounted tracefs" \
    || echo "EBPF_LOG could not mount tracefs"
fi
[ -r /sys/kernel/btf/vmlinux ] && echo "EBPF_LOG BTF present ($(stat -c %s /sys/kernel/btf/vmlinux) bytes)"

chmod +x /root/probe-test 2>/dev/null
/root/probe-test
rc=$?
echo "EBPF_LOG probe-test exit $rc"
echo "EBPF_DONE"
