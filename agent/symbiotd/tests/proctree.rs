//! `system_map.get_process_tree` — the Services Tree's source.
//!
//! Half of these run against a FIXTURE `/proc`, so the shape is pinned, and
//! half against this machine's real `/proc`, because a parser that only ever
//! sees fixtures its own author wrote is a parser that has never been tested.
//! The real-`/proc` tests assert only what must be true on any Linux.

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use symbiotd::proctree::{cpu_percent, forest, parse_stat, scan, scan_report, tree, TICKS_PER_SEC};

/// One `/proc/<pid>/stat` line with the six fields this parser reads in their
/// real `proc(5)` positions and zeros everywhere else.
///
/// A builder rather than 22 hand-written numbers per test: counting filler
/// zeros by eye is how a test ends up asserting against the wrong field, which
/// is the very bug `parse_stat` exists to avoid.
fn stat_line(
    pid: u32, ppid: u32, comm: &str, state: char, threads: u32,
    utime: u64, stime: u64, start: u64,
) -> String {
    let mut f: Vec<String> = vec![format!("{pid}"), format!("({comm})"), state.to_string(), format!("{ppid}")];
    for _ in 5..=13 { f.push("0".into()); }
    f.push(format!("{utime}"));  // 14
    f.push(format!("{stime}"));  // 15
    for _ in 16..=19 { f.push("0".into()); }
    f.push(format!("{threads}")); // 20
    f.push("0".into());           // 21
    f.push(format!("{start}"));   // 22
    f.join(" ")
}

/// A `/proc` with the pids given, each `(pid, ppid, comm, state, threads,
/// utime, stime, starttime)`, plus an `uptime`.
fn fake_proc(rows: &[(u32, u32, &str, char, u32, u64, u64, u64)], uptime_secs: f64) -> PathBuf {
    // Unique per CALL, not per process: these tests run as threads of one
    // process, so a pid-only name had them sharing — and removing — one dir.
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "symbiotd-proctree-{}-{}",
        std::process::id(),
        N.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("mkdir");
    for (pid, ppid, comm, state, threads, utime, stime, start) in rows {
        let d = dir.join(pid.to_string());
        fs::create_dir_all(&d).expect("mkdir pid");
        fs::write(
            d.join("stat"),
            stat_line(*pid, *ppid, comm, *state, *threads, *utime, *stime, *start),
        )
        .expect("write stat");
    }
    fs::write(dir.join("uptime"), format!("{uptime_secs} 0.0")).expect("write uptime");
    dir
}

fn names(items: &[Value]) -> Vec<&str> {
    items.iter().map(|i| i["name"].as_str().unwrap()).collect()
}

#[test]
fn inventory_scan_marks_unreadable_entries_incomplete_and_keeps_whole_snapshot() {
    let dir = fake_proc(&[(1, 0, "systemd", 'S', 1, 1, 1, 0)], 10.0);
    fs::create_dir_all(dir.join("99999")).unwrap();
    fs::write(dir.join("99999/stat"), "not a proc stat record").unwrap();
    let report = scan_report(&dir, TICKS_PER_SEC);
    assert_eq!(report.processes.len(), 1);
    assert!(!report.complete);
    assert_eq!(report.skipped_unreadable, 1);

    let clean = fake_proc(&[(1, 0, "systemd", 'S', 1, 1, 1, 0)], 10.0);
    let report = scan_report(&clean, TICKS_PER_SEC);
    assert!(report.complete);
    assert_eq!(report.skipped_unreadable, 0);
    assert_eq!(report.processes.len(), 1);
}

#[test]
fn missing_procfs_is_incomplete_not_an_empty_clean_inventory() {
    let missing = std::env::temp_dir().join(format!("symbiotd-no-proc-{}", std::process::id()));
    let _ = fs::remove_dir_all(&missing);
    let report = scan_report(&missing, TICKS_PER_SEC);
    assert!(!report.complete);
    assert_eq!(report.processes.len(), 0);
    assert!(report.skipped_unreadable > 0);
}

#[test]
fn a_program_name_with_a_space_and_a_bracket_still_parses() {
    // The bug this exists for: `split_whitespace().nth(3)` for ppid, which on
    // Firefox's `(Web Content)` reads the word "Content" and fails, and on a
    // deliberately named `(evil) ) 1 1` process reads an attacker's number.
    // Field 2 is only delimited by the LAST ')'.
    let p = parse_stat(&stat_line(4242, 1337, "Web Content", 'S', 7, 11, 22, 900))
        .expect("parses");
    assert_eq!(p.pid, 4242);
    assert_eq!(p.name, "Web Content");
    assert_eq!(p.ppid, 1337);
    assert_eq!(p.state, 'S');
    assert_eq!(p.threads, 7);
    assert_eq!(p.cpu_ticks, 33, "utime + stime");
    assert_eq!(p.start_ticks, 900);

    let nasty = parse_stat(&stat_line(5, 9, "a) b", 'R', 1, 1, 1, 10)).expect("parses");
    assert_eq!(nasty.name, "a) b", "the last ')' is the anchor, not the first");
    assert_eq!(nasty.ppid, 9, "a ')' in the name must not shift the fields");
}

#[test]
fn cpu_is_the_share_of_its_own_lifetime_not_of_the_machine() {
    let p = parse_stat(&stat_line(1, 0, "half", 'S', 1, 50, 50, 0)).expect("parses");
    // 100 ticks of CPU over a 1000-tick lifetime is 10%.
    assert_eq!(cpu_percent(&p, 1000, TICKS_PER_SEC), 10.0);
    // A process that started this very tick has no lifetime to divide by. 0.0,
    // not a spike and not a panic.
    assert_eq!(cpu_percent(&p, 0, TICKS_PER_SEC), 0.0);
    let young = parse_stat(&stat_line(2, 0, "new", 'S', 1, 1, 0, 1000)).expect("parses");
    assert_eq!(cpu_percent(&young, 1000, TICKS_PER_SEC), 0.0);
}

#[test]
fn the_tree_nests_children_under_their_parent() {
    let dir = fake_proc(
        &[
            (1, 0, "systemd", 'S', 1, 10, 10, 0),
            (100, 1, "gnome-shell", 'S', 12, 50, 50, 0),
            (200, 100, "firefox", 'S', 40, 0, 0, 0),
            (201, 100, "Web Content", 'S', 30, 0, 0, 0),
        ],
        10.0,
    );
    let (procs, uptime) = scan(&dir, TICKS_PER_SEC);
    assert_eq!(procs.len(), 4);
    assert_eq!(uptime, 1000, "10 s at 100 ticks/s");

    let f = forest(&procs, uptime, TICKS_PER_SEC);
    assert_eq!(names(&f), vec!["systemd"], "pid 1 is the only root");
    let shell = &f[0]["children"][0];
    assert_eq!(shell["name"], "gnome-shell");
    let kids = shell["children"].as_array().unwrap();
    assert_eq!(names(kids), vec!["firefox", "Web Content"], "ordered by pid");
    assert_eq!(f[0]["cpu_percent"], 2.0, "20 ticks over a 1000-tick lifetime");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn an_orphan_becomes_a_root_rather_than_disappearing() {
    // Its parent exited between the directory read and the stat read. Hanging
    // the node off nothing would drop a LIVE process off the screen, which is
    // the one thing this view must not do.
    let dir = fake_proc(
        &[(1, 0, "systemd", 'S', 1, 0, 0, 0), (900, 404, "orphan", 'S', 1, 0, 0, 0)],
        1.0,
    );
    let (procs, uptime) = scan(&dir, TICKS_PER_SEC);
    let f = forest(&procs, uptime, TICKS_PER_SEC);
    assert_eq!(names(&f), vec!["systemd", "orphan"]);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_description_is_fact_and_carries_no_command_line() {
    let dir = fake_proc(&[(1, 0, "systemd", 'R', 3, 0, 0, 0)], 1.0);
    let (procs, uptime) = scan(&dir, TICKS_PER_SEC);
    let f = forest(&procs, uptime, TICKS_PER_SEC);
    assert_eq!(f[0]["description"], "running · 3 threads");

    let one = fake_proc(&[(1, 0, "init", 'S', 1, 0, 0, 0)], 1.0);
    let (p2, u2) = scan(&one, TICKS_PER_SEC);
    assert_eq!(forest(&p2, u2, TICKS_PER_SEC)[0]["description"], "sleeping · 1 thread");
    let _ = fs::remove_dir_all(&dir);
    let _ = fs::remove_dir_all(&one);
}

#[test]
fn a_cycle_in_the_data_does_not_recurse_forever() {
    // /proc cannot produce this. A corrupted read, a fixture or a future
    // non-/proc source can, and a stack overflow takes the whole daemon with
    // it — so the walk is depth-capped rather than trusting its input.
    let dir = fake_proc(&[(7, 7, "self-parent", 'S', 1, 0, 0, 0)], 1.0);
    let (procs, uptime) = scan(&dir, TICKS_PER_SEC);
    let f = forest(&procs, uptime, TICKS_PER_SEC);
    assert_eq!(names(&f), vec!["self-parent"], "a self-parent is a root");
    assert!(f[0]["children"].as_array().unwrap().is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_missing_proc_is_an_empty_tree_not_a_panic() {
    let (procs, uptime) = scan(Path::new("/nonexistent-proc-abc"), TICKS_PER_SEC);
    assert!(procs.is_empty());
    assert_eq!(uptime, 0);
    let t = tree(Path::new("/nonexistent-proc-abc"));
    assert_eq!(t["items"].as_array().unwrap().len(), 0);
    assert_eq!(t["process_count"], 0);
}

#[test]
fn reads_this_machine_s_real_proc() {
    let t = tree(Path::new("/proc"));
    let count = t["process_count"].as_u64().expect("count");
    assert!(count > 5, "this machine is running more than 5 processes, got {count}");
    assert_eq!(t["cpu_basis"], "lifetime_average", "the basis must be stated");

    // Every process must appear exactly once in the forest, or the tree is
    // either hiding a program or showing one twice.
    fn walk(items: &[Value], out: &mut Vec<u64>) {
        for i in items {
            out.push(i["pid"].as_u64().expect("pid"));
            walk(i["children"].as_array().expect("children"), out);
        }
    }
    let mut pids = Vec::new();
    walk(t["items"].as_array().unwrap(), &mut pids);
    assert_eq!(pids.len() as u64, count, "every scanned process is in the tree once");
    let mut sorted = pids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), pids.len(), "no pid appears twice");

    // This test process is one of them, and it is running.
    let me = std::process::id() as u64;
    assert!(pids.contains(&me), "the test's own pid {me} must be in the tree");

    // Lifetime-average ps-style CPU can exceed 100% when a multithreaded
    // process uses more than one core. It must stay finite and non-negative.
    fn check(items: &[Value]) {
        for i in items {
            let c = i["cpu_percent"].as_f64().expect("cpu_percent");
            assert!(c.is_finite() && c >= 0.0, "cpu_percent {c} is invalid for {}", i["name"]);
            assert!(!i["name"].as_str().unwrap().is_empty(), "every process has a name");
            check(i["children"].as_array().unwrap());
        }
    }
    check(t["items"].as_array().unwrap());
}

#[test]
fn the_tool_is_shipped_and_reads_only() {
    let d = symbiotd::tools::shipped()
        .into_iter()
        .find(|t| t["name"] == "system_map.get_process_tree")
        .expect("system_map.get_process_tree must be in the shipped set, or the \
                 Services Tree screen is fed by nothing again");
    assert_eq!(d["effect"], "read");
    assert_eq!(d["reversible"], true);
    assert!(
        d["technical"].as_str().unwrap().contains("LIFETIME AVERAGE"),
        "the CPU basis belongs in the descriptor too: a client reading the \
         schema must not have to guess what the number means",
    );
}
