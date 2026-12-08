//! Tracepoint field-offset parsing.
//!
//! These use real `format` text copied from the kernels in the acceptance
//! matrix. The bug they exist for: the matcher accepted a field name as a
//! SUFFIX, so `pid` resolved to `common_pid` at offset 4. Every format file
//! begins with `common_pid`, so this never failed to find something — it found
//! the wrong thing, and the wrong thing was a valid-looking pid. The probe
//! recorded each signal against its sender instead of its target.

use ebpf_probe::parse_offset;

/// `signal/signal_generate` on Debian 12, 6.1.
const SIGNAL_GENERATE: &str = "\
name: signal_generate
ID: 171
format:
\tfield:unsigned short common_type;\toffset:0;\tsize:2;\tsigned:0;
\tfield:unsigned char common_flags;\toffset:2;\tsize:1;\tsigned:0;
\tfield:unsigned char common_preempt_count;\toffset:3;\tsize:1;\tsigned:0;
\tfield:int common_pid;\toffset:4;\tsize:4;\tsigned:1;

\tfield:int sig;\toffset:8;\tsize:4;\tsigned:1;
\tfield:int errno;\toffset:12;\tsize:4;\tsigned:1;
\tfield:int code;\toffset:16;\tsize:4;\tsigned:1;
\tfield:char comm[16];\toffset:20;\tsize:16;\tsigned:0;
\tfield:pid_t pid;\toffset:36;\tsize:4;\tsigned:1;
\tfield:int group;\toffset:40;\tsize:4;\tsigned:1;
\tfield:int result;\toffset:44;\tsize:4;\tsigned:1;
";

/// `sched/sched_process_exec`, whose filename is a `__data_loc` with brackets
/// in the middle of the declaration.
const PROCESS_EXEC: &str = "\
\tfield:int common_pid;\toffset:4;\tsize:4;\tsigned:1;

\tfield:__data_loc char[] filename;\toffset:8;\tsize:4;\tsigned:1;
\tfield:pid_t pid;\toffset:12;\tsize:4;\tsigned:1;
\tfield:pid_t old_pid;\toffset:16;\tsize:4;\tsigned:1;
";

/// `sched/sched_process_fork`, two comm arrays and two pids.
const PROCESS_FORK: &str = "\
\tfield:int common_pid;\toffset:4;\tsize:4;\tsigned:1;

\tfield:char parent_comm[16];\toffset:8;\tsize:16;\tsigned:0;
\tfield:pid_t parent_pid;\toffset:24;\tsize:4;\tsigned:1;
\tfield:char child_comm[16];\toffset:28;\tsize:16;\tsigned:0;
\tfield:pid_t child_pid;\toffset:44;\tsize:4;\tsigned:1;
";

#[test]
fn pid_is_not_common_pid() {
    // THE regression. 36 is the signal's target; 4 is whoever sent it.
    assert_eq!(parse_offset(SIGNAL_GENERATE, "pid"), Some(36));
}

#[test]
fn common_pid_is_still_reachable_by_its_real_name() {
    assert_eq!(parse_offset(SIGNAL_GENERATE, "common_pid"), Some(4));
}

#[test]
fn a_plain_scalar_field() {
    assert_eq!(parse_offset(SIGNAL_GENERATE, "sig"), Some(8));
    assert_eq!(parse_offset(SIGNAL_GENERATE, "result"), Some(44));
}

#[test]
fn an_array_field_is_named_by_its_identifier_not_its_length() {
    // `char comm[16]` declares `comm`; the last token is `16`.
    assert_eq!(parse_offset(SIGNAL_GENERATE, "comm"), Some(20));
    assert_eq!(parse_offset(SIGNAL_GENERATE, "16"), None);
}

#[test]
fn data_loc_brackets_mid_declaration_do_not_hide_the_name() {
    assert_eq!(parse_offset(PROCESS_EXEC, "filename"), Some(8));
}

#[test]
fn a_prefixed_field_does_not_answer_for_its_suffix() {
    // `old_pid` must not satisfy `pid`, and `pid` must not satisfy `old_pid`.
    assert_eq!(parse_offset(PROCESS_EXEC, "pid"), Some(12));
    assert_eq!(parse_offset(PROCESS_EXEC, "old_pid"), Some(16));
    // Both fork pids are suffixed; neither may collapse onto the other.
    assert_eq!(parse_offset(PROCESS_FORK, "parent_pid"), Some(24));
    assert_eq!(parse_offset(PROCESS_FORK, "child_pid"), Some(44));
    assert_eq!(parse_offset(PROCESS_FORK, "parent_comm"), Some(8));
    assert_eq!(parse_offset(PROCESS_FORK, "child_comm"), Some(28));
}

#[test]
fn a_field_that_is_not_there_is_absent_rather_than_approximated() {
    assert_eq!(parse_offset(PROCESS_FORK, "exit_code"), None);
    assert_eq!(parse_offset(PROCESS_FORK, ""), None);
}

#[test]
fn non_field_lines_are_ignored() {
    assert_eq!(parse_offset("name: signal_generate\nID: 171\nformat:\n", "sig"), None);
}
