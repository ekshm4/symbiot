//! S10 spike: the `symbiot` CLI, cut down to what the install path needs -
//! `status`, `doctor` and the `uninstall-cleanup` the maintainer scripts call.
use std::path::Path;

const MARKER: &str = "/var/lib/symbiot/protected";
const EVENT_LOG: &str = "/var/lib/symbiot/events.log";

fn have(cmd: &str) -> bool {
    std::env::var("PATH")
        .unwrap_or_default()
        .split(':')
        .any(|d| Path::new(d).join(cmd).exists())
}

fn in_symbiot_group() -> bool {
    std::fs::read_to_string("/etc/group")
        .map(|g| {
            g.lines()
                .filter(|l| l.starts_with("symbiot:"))
                .any(|l| l.split(':').nth(3).map(|m| !m.trim().is_empty()).unwrap_or(false))
        })
        .unwrap_or(false)
}

fn status() {
    match std::fs::read_to_string(MARKER) {
        Ok(m) => {
            let events = std::fs::read_to_string(EVENT_LOG)
                .map(|s| s.lines().count())
                .unwrap_or(0);
            // The plain-language line from install-and-service.
            println!("Symbiot is installed and protecting this machine.");
            for line in m.lines() {
                println!("  {line}");
            }
            println!("  events logged: {events}");
        }
        Err(_) => {
            println!("Symbiot is not protecting this machine yet.");
            println!("  Start it with: sudo systemctl start symbiotd");
        }
    }
}

fn doctor() {
    let kernel = std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let mut it = kernel.split(['.', '-']);
    let maj: u32 = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let min: u32 = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let checks: Vec<(&str, bool, String)> = vec![
        ("kernel 5.15+", maj > 5 || (maj == 5 && min >= 15), format!("running {kernel}")),
        ("BTF", Path::new("/sys/kernel/btf/vmlinux").exists(), "/sys/kernel/btf/vmlinux".into()),
        (
            "cgroup v2",
            std::fs::read_to_string("/proc/mounts").map(|m| m.contains("cgroup2")).unwrap_or(false),
            "mounted".into(),
        ),
        ("nftables", have("nft"), "nft on PATH".into()),
        ("symbiot group has a member", in_symbiot_group(), "/etc/group".into()),
        ("service unit installed", Path::new("/lib/systemd/system/symbiotd.service").exists(), "".into()),
        ("protected marker", Path::new(MARKER).exists(), MARKER.into()),
    ];
    let mut bad = 0;
    for (name, ok, detail) in &checks {
        println!("{} {:<28} {}", if *ok { "ok  " } else { "FAIL" }, name, detail);
        if !ok {
            bad += 1;
        }
    }
    if bad > 0 {
        println!("\n{bad} check(s) failed. Fixes:");
        println!("  kernel/BTF  - install a distro kernel 5.15 or newer built with BTF");
        println!("  cgroup v2   - boot with systemd.unified_cgroup_hierarchy=1");
        println!("  nftables    - install the nftables package");
        println!("  group       - sudo usermod -aG symbiot $USER, then log in again");
        println!("  service     - sudo systemctl enable --now symbiotd");
        std::process::exit(1);
    }
    println!("\nAll checks passed.");
}

/// Called by the maintainer scripts on removal. In the real agent this releases
/// the kill switch, drops symbiot_* nftables tables and removes the CA from
/// every trust store in the ledger. The stub reports what it would do and
/// removes anything it actually created.
fn uninstall_cleanup(purge: bool) {
    println!("symbiot uninstall-cleanup (purge={purge})");
    println!("  kill switch: nothing to release (stub)");
    println!("  nftables symbiot_* tables: none created (stub)");
    println!("  trust stores: no CA was installed (stub)");
    if purge {
        for p in [EVENT_LOG, MARKER] {
            if Path::new(p).exists() {
                let _ = std::fs::remove_file(p);
                println!("  removed {p}");
            }
        }
    } else {
        println!("  data kept in /var/lib/symbiot (removal without purge)");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("status") => status(),
        Some("doctor") => doctor(),
        Some("uninstall-cleanup") => uninstall_cleanup(args.iter().any(|a| a == "--purge")),
        _ => {
            println!("symbiot (S10 spike stub)");
            println!("  symbiot status");
            println!("  symbiot doctor");
            println!("  symbiot uninstall-cleanup [--purge]");
        }
    }
}
