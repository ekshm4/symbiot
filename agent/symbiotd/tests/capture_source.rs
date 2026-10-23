//! Which capture source the Agent ends up with, and whether it says so.
//!
//! The point of these tests is the FALLBACK. A capture module that quietly
//! degrades from kernel probes to a `/proc` poller is the worst outcome
//! available: the Agent keeps reporting "capturing" while missing exactly the
//! processes someone would hide in. So the fallback must be reachable, must be
//! marked degraded, and must name its own limitation.
//!
//! These run unprivileged, which is what makes them useful — loading eBPF needs
//! privilege, so an ordinary `cargo test` exercises the fallback for real
//! rather than simulating it. The success path cannot be tested here; it is
//! `packaging/acceptance/ebpf-wired.sh`, as root in a guest.

use symbiotd::capture::Source;

#[test]
fn start_always_yields_a_working_source() {
    let (src, _why) = Source::start();
    // Whatever happened, the Agent has a capture source and a module id for it.
    assert!(!src.module_id().is_empty());
}

#[test]
fn unprivileged_falls_back_to_the_poller_and_says_why() {
    let (src, why) = Source::start();
    assert_eq!(
        src.module_id(),
        "capture.process_poll",
        "an unprivileged process cannot load eBPF, so this must be the poller"
    );
    let why = why.expect("a fallback must carry a reason, or an operator cannot act on it");
    assert!(!why.is_empty());

    let note = src.note(Some(&why));
    // The note is what reaches health and the App. It must state the
    // limitation, not just the name of the module.
    assert!(
        note.contains("MISSES"),
        "the poller's note must state that it misses short-lived processes: {note}"
    );
    assert!(
        note.contains(&why),
        "the note must carry the reason the probes are not in use: {note}"
    );
}

#[cfg(not(feature = "ebpf"))]
#[test]
fn a_build_without_the_feature_says_that_specifically() {
    let (_src, why) = Source::start();
    let why = why.expect("a build with no eBPF support must report a reason");
    assert!(
        why.contains("ebpf"),
        "the reason must name the missing cargo feature, so the fix is obvious: {why}"
    );
}

#[cfg(feature = "ebpf")]
#[test]
fn a_build_with_the_feature_reports_the_kernels_refusal_not_a_missing_feature() {
    // This is the distinction that matters when diagnosing a real install: did
    // the Agent lack the code, or did the kernel refuse it?
    let (_src, why) = Source::start();
    let why = why.expect("loading eBPF unprivileged must fail with a reason");
    assert!(
        !why.contains("cargo feature"),
        "this build HAS the feature, so the reason must come from the kernel: {why}"
    );
}

#[test]
fn the_poller_is_never_reported_as_healthy() {
    let (src, why) = Source::start();
    if src.module_id() == "capture.process_poll" {
        assert!(
            why.is_some(),
            "the poller is only ever a fallback, so it always has a reason"
        );
    }
}

#[test]
fn the_poller_reports_no_kernel_drops_rather_than_inventing_them() {
    // Behaviour 8 counts samples the KERNEL dropped. The poller has no ring
    // buffer, so 0 is the honest answer; its own shortfall is in the note.
    let (mut src, _) = Source::start();
    if src.module_id() == "capture.process_poll" {
        assert_eq!(src.lost_since_last_poll(), 0);
    }
}
