#!/usr/bin/env bash
# Exercise the install preflight (install-and-service behavior 2), including the
# abort path, without needing a broken machine.
cd "$(dirname "$0")"
D=$(mktemp -d); trap 'rm -rf "$D"' EXIT
echo "5.4.0-200-generic" > "$D/old"; echo "6.1.0-53-cloud-amd64" > "$D/good"
echo "cgroup2 /sys/fs/cgroup cgroup2 rw 0 0" > "$D/mounts-ok"
echo "tmpfs /tmp tmpfs rw 0 0" > "$D/mounts-bad"
touch "$D/btf"
fail=0
check() { # check <label> <expected-exit> <osrelease> <btf> <mounts>
  local label="$1" want="$2"
  ( SYMBIOT_OSRELEASE="$3" SYMBIOT_BTF="$4" SYMBIOT_MOUNTS="$5"
    . ./packaging/preflight.sh
    symbiot_preflight ) > /tmp/pf.out 2>&1
  local rc=$?
  if [ "$rc" = "$want" ]; then echo "PASS $label (exit $rc)"; else echo "FAIL $label: exit $rc, wanted $want"; fail=1; fi
  sed 's/^/     | /' /tmp/pf.out
}
check "kernel too old" 1 "$D/old"  "$D/btf"     "$D/mounts-ok"
check "BTF missing"    1 "$D/good" "$D/nothing" "$D/mounts-ok"
check "no cgroup v2"   1 "$D/good" "$D/btf"     "$D/mounts-bad"
check "everything bad" 1 "$D/old"  "$D/nothing" "$D/mounts-bad"
check "supported"      0 "$D/good" "$D/btf"     "$D/mounts-ok"
exit $fail
