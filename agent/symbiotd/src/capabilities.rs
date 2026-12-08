//! Runtime evidence for the documentation coverage matrix. No optimistic defaults.
use serde_json::{json, Value};
pub fn report() -> Value {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let caps = status
        .lines()
        .find(|s| s.starts_with("CapEff:"))
        .and_then(|s| s.split_whitespace().nth(1))
        .and_then(|s| u64::from_str_radix(s, 16).ok())
        .unwrap_or(0);
    let bpf = caps & (1 << 39) != 0;
    let perf = caps & (1 << 38) != 0;
    let admin = caps & (1 << 21) != 0;
    json!({"kernel":crate::runtime::kernel_release(),"btf":std::path::Path::new("/sys/kernel/btf/vmlinux").exists(),"ebpf_compiled":cfg!(feature="ebpf"),"capabilities":{"bpf":bpf,"perfmon":perf,"sys_admin":admin},"can_attach":(bpf&&perf)||admin,"sources":[
 {"id":"process","implementation":"eBPF process probes with /proc fallback","compiled":cfg!(feature="ebpf"),"note":"See the capture module for the source actually attached. Polling misses short-lived processes."},
 {"id":"network","implementation":"eBPF TCP lifecycle probes with /proc fallback; UDP socket polling","compiled":cfg!(feature="ebpf"),"note":"See capture.network health for the active TCP source and attachment errors. Kernel UDP and DNS payload probes remain unfinished; polling can miss brief flows."},
 {"id":"dns","implementation":null,"compiled":false,"note":"DNS decoding exists but no kernel payload source is wired."},
 {"id":"syscall","implementation":null,"compiled":false,"note":"Only exec/exit hooks used by process capture exist; the documented configurable security syscall source is missing."},
 {"id":"file","implementation":"bounded metadata-only baseline scan, recursive inotify monitoring, and manual/automatic gap reconciliation","compiled":true,"state":"watcher_capable","note":"Local-human initiated scans cover explicitly selected roots with depth, count, and time limits; paths are stored encrypted and not returned. The runtime reports watcher availability per baseline; inotify overflow, path loss, or watch-limit errors preserve an uncertain state. Changes while the Agent is stopped are reconciled as a startup gap. File contents are not read."},
 {"id":"docker","implementation":"bounded local Docker Engine Unix-socket inventory and filtered container event monitoring","compiled":true,"state":"watcher_capable","note":"A local-human initiated inventory enables a filtered local Docker events stream. Events trigger snapshots at no more than once per second; disconnects preserve uncertainty and reconnects perform audited reconciliation. Daemon unavailability is not an empty inventory."},
 {"id":"device","implementation":"kernel USB/block uevents, bounded sysfs inventory and NIC state polling","compiled":true,"note":"See capture.device health for the active source. NIC state is polled once per second; USB/block reconcile every 30 seconds after notification loss. Camera/microphone opens still require a file capture source."}],
 "services":{"inspection":"explicit HTTP proxy; HTTPS CONNECT passthrough","privacy":"HTTP header policies on explicit proxy traffic","training":"local 200-tree isolation forest; observed desktop feature schema, not the full planned rarity/GeoIP feature schema","terminal":"desktop-owned unprivileged interactive PTY; legacy Agent one-shot runner remains bounded","checkpoints":"Agent policy/rule/Canvas configuration and explicit workspace files","canvas":"saved event review routing"}})
}
