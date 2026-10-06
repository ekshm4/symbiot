# `packaging/`

`03-agent/13-cli-and-packaging/install-and-service`, behaviours 1, 2, 3 and 5.

```sh
cargo build --release --manifest-path agent/symbiotd/Cargo.toml
./packaging/build-deb.sh            # needs NO root; only installing does
python3 packaging/test-packaging.py # 30 checks
```

| File | |
|---|---|
| `systemd/symbiotd.service` | behaviour 3, plus the eight directives D-072 proposes |
| `preflight/preflight.sh` | behaviour 2's kernel check, shipped for `symbiot doctor` |
| `debian/preinst` | behaviour 2 **inlined**, because the package is not unpacked yet |
| `debian/postinst` | behaviour 1: group, the installing user, directories, enable + start |
| `debian/postrm` | purge removes the store and the config |
| `build-deb.sh` | builds the `.deb` and refuses to ship fixtures (D-057) |

## Three traps worth knowing

**`@bpf` is not a systemd syscall group.** `SystemCallFilter=@system-service @bpf`
is the obvious spelling and it is wrong: systemd logs *"Unknown system call
group, ignoring"* and proceeds with `@system-service` alone, which contains
neither `bpf` nor `perf_event_open` (both are `@privileged`). The unit would
load, start, and then block every eBPF program load — capture silently dead,
with the hardening that caused it looking correct. `systemd-analyze verify`
found it; a test now asserts the group is absent and both syscalls are named.

**Two hardening directives must stay off, and are listed rather than omitted so
nobody adds them later.** `MemoryDenyWriteExecute` would stop eBPF loading.
`ProtectControlGroups` would break per-program blocking, which S4 measured
working through `socket cgroupv2` and which D-075 specifies.

**The preflight cannot call the thing it gates.** In `preinst` the package is
not unpacked, so `/usr/bin/symbiotd` does not exist — S10 found this. The check
is inlined shell, and a test asserts `preinst` references neither the binary nor
the shipped script.

## What is not done

Behaviour 4's full teardown (kill switch, `symbiot_*` nftables tables, the CA
trust-store ledger) has nothing to undo yet, because increment 0 creates none of
those; `postrm` says so rather than implying the system is clean. No rpm or
Arch packaging — S10 noted rpm has no purge, so behaviour 4 needs an rpm answer
of its own. **The package has never been installed**: that needs root, and a
clean-VM install is increment 0's acceptance test.
