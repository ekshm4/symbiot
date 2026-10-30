//! The `/proc/net` network poller.
//!
//! This is NOT `ebpf-network`; it is the stand-in that exists because the
//! kernel probe does not, and because the Globe, the destinations cache and
//! the rollup were all built and then fed by nothing. It sits directly in the
//! data path, so it is tested against real `/proc` text rather than trusted.

use symbiotd::netevent::Proto;
use symbiotd::netsource::*;

/// Real lines from this machine's `/proc/net/tcp`, kept verbatim.
const TCP4: &str = "\
  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode
   0: 0100007F:0035 00000000:0000 0A 00000000:00000000 00:00000000 00000000   101        0 24680 1 0000000000000000 100 0 0 10 0
   5: 4B01A8C0:9636 112EBE23:01BB 01 00000000:00000000 02:000009D1 00000000  1000        0 124410 2 0000000000000000 27 4 28 10 -1
   6: 4B01A8C0:C9F2 08080808:0050 01 00000000:00000000 02:000009D1 00000000  1000        0 124411 2 0000000000000000 27 4 28 10 -1
";

const TCP6: &str = "\
  sl  local_address                         remote_address                        st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode
   0: 00000000000000000000000001000000:1F90 00000000000000000000000000000000:0000 0A 00000000:00000000 00:00000000 00000000  1000        0 55500 1 0000000000000000 100 0 0 10 0
   1: 0D01A8C0000000000000000000000000:A1B2 0A0B0C0D000000000000000000000000:01BB 01 00000000:00000000 02:00000000 00000000  1000        0 55501 2 0000000000000000 27 4 28 10 -1
";

#[test]
fn parses_ipv4_rows_with_the_right_byte_order() {
    let rows = parse_table(TCP4, Proto::Tcp);
    assert_eq!(rows.len(), 3, "{rows:?}");

    // The kernel prints each address as a little-endian hex word. Getting
    // the order wrong gives a plausible-looking address that is completely
    // wrong, which is worse than failing — so this is pinned against values
    // read off the real file.
    let listen = &rows[0];
    assert_eq!(listen.local.to_string(), "127.0.0.1");
    assert_eq!(listen.local_port, 53);
    assert_eq!(listen.state, 0x0A, "0A is LISTEN");

    let a = &rows[1];
    assert_eq!(a.local.to_string(), "192.168.1.75");
    assert_eq!(a.local_port, 38454);
    assert_eq!(a.remote.to_string(), "35.190.46.17");
    assert_eq!(a.remote_port, 443);
    assert_eq!(a.state, 1, "01 is ESTABLISHED");
    assert_eq!(a.uid, 1000);
    assert_eq!(a.inode, 124410);
    assert_eq!(a.proto, Proto::Tcp);

    let b = &rows[2];
    assert_eq!(b.remote.to_string(), "8.8.8.8");
    assert_eq!(b.remote_port, 80);
    assert_eq!(b.inode, 124411, "each row gets its own inode");
}

#[test]
fn parses_ipv6_rows() {
    let rows = parse_table(TCP6, Proto::Tcp);
    assert_eq!(rows.len(), 2, "{rows:?}");
    // ::1, written as four little-endian words.
    assert_eq!(rows[0].local.to_string(), "::1");
    assert_eq!(rows[0].local_port, 8080);
    // A v6 address whose first word carries the bytes.
    assert_eq!(rows[1].local.to_string(), "c0a8:10d::");
    assert_eq!(rows[1].remote_port, 443);
}

#[test]
fn a_malformed_line_is_skipped_not_fatal() {
    // This file is written by the kernel, but a new column in a future
    // version must not take capture down.
    let junk = "\
header line
not enough fields
   1: ZZZZZZZZ:0050 00000000:0000 01 0 0 0 0 0 1000 0 99 1 0 1 1 1 1 1
   2: 4B01A8C0:9636 112EBE23:01BB 01 00000000:00000000 02:0 00000000  1000        0 124410 2 0 27 4 28 10 -1
";
    let rows = parse_table(junk, Proto::Tcp);
    // Only the well-formed row survives, and it is parsed correctly.
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].remote.to_string(), "35.190.46.17");

    // Empty input is empty output, not a panic.
    assert!(parse_table("", Proto::Tcp).is_empty());
    assert!(parse_table("only a header\n", Proto::Tcp).is_empty());
}

/// A `/proc`-shaped tree, so attribution is testable without being root.
fn fake_proc(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("symbiot-net-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("net")).expect("net");
    std::fs::write(d.join("net").join("tcp"), TCP4).expect("tcp");
    std::fs::write(d.join("net").join("tcp6"), "").expect("tcp6");
    std::fs::write(d.join("net").join("udp"), "").expect("udp");
    std::fs::write(d.join("net").join("udp6"), "").expect("udp6");
    d
}

fn add_proc(root: &std::path::Path, pid: u32, comm: &str, inodes: &[u64]) {
    let p = root.join(pid.to_string());
    std::fs::create_dir_all(p.join("fd")).expect("fd");
    std::fs::write(p.join("comm"), format!("{comm}\n")).expect("comm");
    for (i, inode) in inodes.iter().enumerate() {
        let link = p.join("fd").join(i.to_string());
        let _ = std::os::unix::fs::symlink(format!("socket:[{inode}]"), link);
    }
}

#[test]
fn attributes_a_flow_to_the_process_holding_the_socket() {
    let root = fake_proc("own");
    add_proc(&root, 4242, "curl", &[124410]);
    // A process whose fd is something else entirely must not be matched.
    add_proc(&root, 4243, "bash", &[]);
    std::fs::create_dir_all(root.join("4243").join("fd")).expect("fd");
    let _ = std::os::unix::fs::symlink("/dev/null", root.join("4243").join("fd").join("0"));

    let owners = Owners::scan(&root);
    assert_eq!(owners.get(124410).map(|(p, c)| (*p, c.as_str())), Some((4242, "curl")));
    assert!(owners.get(999999).is_none(), "an inode nobody holds is not guessed");
    assert_eq!(owners.scanned_pids, 2);

    let mut s = NetSource::new(&root, false);
    let events = s.poll("2026-10-13T10:00:00Z");

    let conns: Vec<&serde_json::Value> = events
        .iter()
        .filter(|e| e["event"]["type"] == "connection")
        .collect();
    assert_eq!(conns.len(), 2, "two established rows: {events:#?}");

    let curl = conns
        .iter()
        .find(|e| e["destination"]["ip"] == "35.190.46.17")
        .expect("the attributed flow");
    assert_eq!(curl["process"]["pid"], 4242);
    assert_eq!(curl["process"]["name"], "curl");
    assert_eq!(curl["destination"]["port"], 443);
    assert_eq!(curl["source"]["ip"], "192.168.1.75");
    // Every event says HOW it was captured, so nothing downstream mistakes a
    // poll for probe data.
    assert_eq!(curl["symbiot"]["capture_method"], "proc_poll");
    assert!(curl["symbiot"].get("attribution").is_none(), "this one is attributed");
    // The direction is a guess from the port numbers, and the event SAYS so
    // rather than presenting it as known.
    assert_eq!(curl["network"]["direction"], "outbound");
    assert_eq!(curl["network"]["direction_confidence"], "inferred_from_ports");

    // The flow nobody owns is still reported, and marked unknown — a
    // connection shown with no process looks like a connection belonging to
    // nothing, so the label has to be explicit.
    let orphan = conns
        .iter()
        .find(|e| e["destination"]["ip"] == "8.8.8.8")
        .expect("the unattributed flow");
    assert_eq!(orphan["process"]["name"], "unknown");
    assert_eq!(orphan["symbiot"]["attribution"], "unknown_process");
    assert_eq!(s.unattributed, 1);

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn reports_each_flow_once_and_reports_its_close() {
    let root = fake_proc("diff");
    add_proc(&root, 4242, "curl", &[124410, 124411]);

    let mut s = NetSource::new(&root, false);
    let first = s.poll("2026-10-13T10:00:00Z");
    assert_eq!(
        first.iter().filter(|e| e["event"]["type"] == "connection").count(),
        2
    );
    assert_eq!(s.live_count(), 2);

    // A second poll with nothing changed produces NOTHING. Reporting every
    // live connection on every poll is the difference between an event
    // stream and a flood.
    let again = s.poll("2026-10-13T10:00:01Z");
    assert!(
        !again.iter().any(|e| e["event"]["type"] == "connection"),
        "a live flow must not be re-reported: {again:#?}"
    );
    assert!(
        !again.iter().any(|e| e["event"]["type"] == "start"),
        "nor a listening port already reported"
    );

    // Drop one row: the flow has closed.
    let shorter: String = TCP4.lines().take(3).collect::<Vec<_>>().join("\n") + "\n";
    std::fs::write(root.join("net").join("tcp"), &shorter).expect("rewrite");
    let third = s.poll("2026-10-13T10:00:02Z");
    let ends: Vec<&serde_json::Value> =
        third.iter().filter(|e| e["event"]["type"] == "end").collect();
    assert_eq!(ends.len(), 1, "{third:#?}");
    assert_eq!(ends[0]["destination"]["ip"], "8.8.8.8");
    assert_eq!(s.live_count(), 1);

    // A poller never knows the byte counts — /proc/net has queue depths, not
    // totals — so they are ABSENT rather than zero. Reporting 0 bytes for a
    // connection that moved megabytes is a lie a reader cannot detect.
    assert!(ends[0]["network"]["bytes"].is_null(), "{}", ends[0]);
    assert!(ends[0]["source"]["bytes"].is_null());
    assert!(ends[0]["event"]["duration"].is_null());
    assert!(ends[0]["symbiot"]["note"].as_str().expect("note").contains("kernel probe"));

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_listening_port_is_a_start_not_a_connection() {
    let root = fake_proc("listen");
    add_proc(&root, 53, "systemd-resolve", &[24680]);

    let mut s = NetSource::new(&root, true); // loopback on, so :53 is kept
    let events = s.poll("2026-10-13T10:00:00Z");
    let starts: Vec<&serde_json::Value> =
        events.iter().filter(|e| e["event"]["type"] == "start").collect();
    assert_eq!(starts.len(), 1, "{events:#?}");
    assert_eq!(starts[0]["event"]["action"], "listen");
    assert_eq!(starts[0]["source"]["port"], 53);
    assert_eq!(starts[0]["process"]["name"], "systemd-resolve");
    // A listening socket has no peer, so it must not be reported as a
    // connection to 0.0.0.0 — which is what treating state 0A as a flow
    // would produce.
    assert!(
        !events
            .iter()
            .any(|e| e["event"]["type"] == "connection" && e["destination"]["ip"] == "0.0.0.0"),
        "{events:#?}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn loopback_is_dropped_unless_asked_for() {
    let root = fake_proc("lo");
    // A loopback ESTABLISHED flow.
    std::fs::write(
        root.join("net").join("tcp"),
        "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n\
           1: 0100007F:9636 0100007F:01BB 01 00000000:00000000 02:0 00000000  1000        0 77001 2 0 27 4 28 10 -1\n",
    )
    .expect("write");
    add_proc(&root, 4242, "psql", &[77001]);

    let mut off = NetSource::new(&root, false);
    let e = off.poll("2026-10-13T10:00:00Z");
    assert!(
        !e.iter().any(|x| x["event"]["type"] == "connection"),
        "loopback is dropped by default: {e:#?}"
    );

    let mut on = NetSource::new(&root, true);
    let e = on.poll("2026-10-13T10:00:00Z");
    let c: Vec<&serde_json::Value> =
        e.iter().filter(|x| x["event"]["type"] == "connection").collect();
    assert_eq!(c.len(), 1);
    assert_eq!(c[0]["network"]["direction"], "internal");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_limits_are_reported_not_hidden() {
    let root = fake_proc("status");
    let mut s = NetSource::new(&root, false);
    s.poll("2026-10-13T10:00:00Z");
    let st = s.status(7);

    assert_eq!(st["method"], "proc_poll");
    assert_eq!(st["polls"], 1);
    assert_eq!(st["pids_unreadable"], 7);
    // The three honest limits, in the status a user can read. A poller that
    // presented itself as a probe would be the dishonest version of this.
    let limits = st["limits"].as_array().expect("limits");
    assert_eq!(limits.len(), 3);
    let all = limits.iter().map(|l| l.as_str().unwrap_or("")).collect::<Vec<_>>().join(" ");
    assert!(all.contains("between polls"), "{all}");
    assert!(all.contains("root"), "{all}");
    assert!(all.contains("byte counts"), "{all}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_missing_proc_tree_is_empty_not_a_panic() {
    // The daemon must not die because /proc is not where it expected.
    let mut s = NetSource::new("/nonexistent/proc", false);
    assert!(s.poll("2026-10-13T10:00:00Z").is_empty());
    assert_eq!(Owners::scan(std::path::Path::new("/nonexistent")).len(), 0);
}

/// Against the REAL `/proc` on this machine, so the parser is not only tested
/// against text I wrote myself.
#[test]
fn parses_this_machine_s_real_proc_net() {
    let text = std::fs::read_to_string("/proc/net/tcp").expect("every Linux has this");
    let rows = parse_table(&text, Proto::Tcp);
    let real_lines = text.lines().count().saturating_sub(1);
    assert_eq!(
        rows.len(),
        real_lines,
        "every row of the real file parsed: {} of {real_lines}",
        rows.len()
    );
    for r in &rows {
        // Whatever this machine happens to be doing, every parsed row must be
        // self-consistent.
        assert!(r.local.is_ipv4(), "/proc/net/tcp is v4 only");
        // A socket in TIME_WAIT (state 06) has inode 0 AND uid 0 — the kernel
        // has already released it, so there is nothing to attribute it to.
        // My first version of this assertion required a non-zero inode unless
        // the row was LISTEN, and it passed on its own and then failed in the
        // full suite as soon as this machine happened to have a closing
        // connection. The parser was right; the assertion was wrong.
        if r.inode == 0 {
            assert_ne!(r.state, 1, "an ESTABLISHED socket always has an inode: {r:?}");
        }
    }
}

/// A closing socket must not be reported as a live flow, and a flow that
/// enters TIME_WAIT must be reported as ENDED.
///
/// This is the case the real-/proc test tripped over: TIME_WAIT rows are
/// ordinary and have no inode, so anything that treated every row as a flow
/// would report an unattributed connection to a host the machine had already
/// finished talking to.
#[test]
fn a_closing_socket_is_not_a_live_flow() {
    let root = fake_proc("timewait");
    add_proc(&root, 4242, "curl", &[124410]);
    let mut s = NetSource::new(&root, false);

    let first = s.poll("2026-10-13T10:00:00Z");
    assert!(first
        .iter()
        .any(|e| e["event"]["type"] == "connection" && e["destination"]["ip"] == "35.190.46.17"));
    assert_eq!(s.live_count(), 2);

    // The same flow, now in TIME_WAIT: state 06, inode 0, uid 0, exactly as
    // the kernel writes it.
    std::fs::write(
        root.join("net").join("tcp"),
        "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode
           5: 4B01A8C0:9636 112EBE23:01BB 06 00000000:00000000 03:00000B54 00000000     0        0 0 2 0 0 0 0 0 -1
",
    )
    .expect("write");
    let second = s.poll("2026-10-13T10:00:01Z");

    // It parses, and it is NOT a flow.
    let rows = parse_table(
        &std::fs::read_to_string(root.join("net").join("tcp")).expect("read"),
        Proto::Tcp,
    );
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].state, 6, "TIME_WAIT");
    assert_eq!(rows[0].inode, 0, "and the kernel has released the inode");
    assert!(
        !second
            .iter()
            .any(|e| e["event"]["type"] == "connection"),
        "a closing socket must not be reported as a new connection: {second:#?}"
    );

    // Both earlier flows are reported as ended, because neither is
    // established any more.
    let ends: Vec<&serde_json::Value> =
        second.iter().filter(|e| e["event"]["type"] == "end").collect();
    assert_eq!(ends.len(), 2, "{second:#?}");
    assert_eq!(s.live_count(), 0);

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_shared_listener_and_flow_remain_explicitly_unattributed() {
    let root = fake_proc("shared");
    add_proc(&root, 4242, "parent", &[24680, 124410]);
    add_proc(&root, 4243, "helper", &[24680, 124410]);
    let mut source = NetSource::new(&root, true);
    let events = source.poll("2026-10-15T12:00:00Z");
    let shared: Vec<_> = events.iter().filter(|e| e["process"]["name"] == "shared socket; owner ambiguous").collect();
    assert_eq!(shared.len(), 2, "both the listener and connection must be retained");
    for event in shared {
        assert_eq!(event["process"]["pid"], 0);
        assert_eq!(event["symbiot"]["attribution"], "unknown_process");
    }
    std::fs::remove_dir_all(root).unwrap();
}
