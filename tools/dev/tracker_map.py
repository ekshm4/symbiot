#!/usr/bin/env python3
"""Map Symbiot Test Tracker entries to the tests that actually ran.

The tracker lists 945 behaviour-mapped tests from the specs. This maps only the
83 belonging to increment 0, and only where a REAL test or acceptance check
covers the same claim. Everything else stays `not_started`, which is what the
tracker already shows, so no write is needed for it.

Rules used, so the result can be argued with:

  * `passing`  — a named test or acceptance check asserts this claim and passed.
  * `skipped`  — the claim is exercised but the evidence does not settle it:
                 the measurement is too noisy, the decision behind it is still
                 Proposed, or the test exists only at a weaker level than the
                 tracker asks for (a component test where it wants e2e).
  * untouched  — no evidence. Including a check that PASSED VACUOUSLY: the eBPF
                 ring-buffer-loss and argument-truncation checks both report
                 "ok" having observed no loss and no truncation, which does not
                 demonstrate that either is reported when it happens.

Run with --write to print the ArtifactData batch payload.

The artifact DB is authoritative for evidence TEXT: several entries there carry
a longer account (written when the work was done) than the one-liners here, and
a --write must not flatten them. Pin writes with if_version and only resend an
entry whose STATUS changed.
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))

# testId suffix -> (status, evidence). Keys are "<section-slug>__<spec>__<test>".
MAP = {
    # ---------------------------------------------- 03-agent/01-runtime
    "ag-01-runtime__config-system__load_defaults_when_missing": (
        "passing", "config_and_normalize.rs: a_missing_file_means_all_defaults_and_is_not_an_error"),
    "ag-01-runtime__config-system__unknown_keys_warn": (
        "passing", "config_and_normalize.rs: unknown_top_level_keys_warn_once_each_and_are_ignored"),

    "ag-01-runtime__encrypted-storage__key_created_with_permissions": (
        "passing", "storage_behaviours.rs: the_key_is_256_bits_at_0600_in_a_0700_directory"),
    "ag-01-runtime__encrypted-storage__key_permission_guard": (
        "passing", "storage_behaviours.rs: a_key_readable_by_others_means_storage_refuses_to_open"),
    "ag-01-runtime__encrypted-storage__db_encrypted_at_rest": (
        "passing", "storage_behaviours.rs: the_database_cannot_be_read_without_the_key"),
    "ag-01-runtime__encrypted-storage__migrations_ordered": (
        "passing", "storage_behaviours.rs: migrations_run_once_in_order_and_are_recorded"),
    "ag-01-runtime__encrypted-storage__crash_consistency": (
        "passing", "storage_behaviours.rs: the_database_opens_cleanly_after_an_abrupt_stop"),

    "ag-01-runtime__health-and-metrics__status_fields_complete": (
        "passing", "runtime_behaviours.rs: status_carries_everything_behaviour_1_lists"),

    "ag-01-runtime__process-and-privileges__single_instance_lock": (
        "passing", "runtime_behaviours.rs: the_lock_is_exclusive_and_released_when_the_holder_drops"),
    "ag-01-runtime__process-and-privileges__kernel_requirement_check": (
        "passing", "runtime_behaviours.rs: an_old_kernel_or_missing_btf_is_refused_with_a_reason"),
    "ag-01-runtime__process-and-privileges__startup_order": (
        "passing", "runtime_behaviours.rs: the_startup_order_is_the_one_the_spec_lists"),
    "ag-01-runtime__process-and-privileges__graceful_shutdown": (
        "passing", "runtime_behaviours.rs: shutdown_is_the_reverse_of_startup"),
    "ag-01-runtime__process-and-privileges__systemd_notify": (
        "passing", "inc0.sh on Debian 12 and Ubuntu 22.04: symbiotd.service is active, "
                   "Type=notify, so READY=1 arrived"),
    "ag-01-runtime__process-and-privileges__lifecycle_events": (
        "passing", "runtime_behaviours.rs: agent_start_and_end_carry_version_kernel_and_uptime"),

    # ------------------------------------------ 03-agent/02-capture-core
    "ag-02-capture-core__ebpf-process__exec_event_emitted": (
        "passing", "ebpf.sh as root on 6.1/5.15/6.19: every exec produces a process/start event"),
    "ag-02-capture-core__ebpf-process__short_lived_process_seen": (
        "passing", "ebpf.sh: 20 of 20 /bin/true execs seen; ebpf-wired.sh: the same 20 reach "
                   "the tool API, which the /proc poller's own test asserts it misses"),
    "ag-02-capture-core__ebpf-process__exit_code_and_signal": (
        "passing", "ebpf.sh: exit 42 reported as 42, a clean exit as 0, SIGKILL as signal 9; "
                   "ebpf-wired.sh confirms both through the tool API"),
    "ag-02-capture-core__ebpf-process__lineage_built": (
        "passing", "ebpf.sh: lineage runs oldest-ancestor-first and is capped at 16"),
    # These two used to be left unmarked: both checks reported ok having seen
    # no truncation and no loss, which demonstrated nothing. The checks now
    # induce the condition, so they assert something.
    "ag-02-capture-core__ebpf-process__args_truncated_and_redacted": (
        "passing", "ebpf.sh: an 8000-byte argv (40 args of 200) against 16 slots of 256 "
                   "was spawned on purpose; the event carried the truncation flag and "
                   "args_trunc read 1"),
    "ag-02-capture-core__ebpf-process__ringbuf_loss_reported": (
        "passing", "ebpf.sh: 800 execs with nothing draining raised ringbuf_full from 0 "
                   "to 624, so loss is counted rather than silent"),

    "ag-02-capture-core__redaction__pattern_redaction": (
        "passing", "redaction_corpus.rs: every_labeled_secret_is_redacted"),
    "ag-02-capture-core__redaction__env_name_redaction": (
        "passing", "redaction_corpus.rs: redact::prefix_agreement::every_listed_prefix_is_actually_matched"),
    "ag-02-capture-core__redaction__redaction_recorded_not_stored": (
        "passing", "redaction_corpus.rs: the_original_value_never_survives_in_the_output"),
    "ag-02-capture-core__redaction__corpus_accuracy": (
        "passing", "redaction_corpus.rs: false_positives_stay_under_one_percent and "
                   "corpus_is_big_enough_to_mean_something"),
    "ag-02-capture-core__redaction__redaction_speed": (
        "skipped", "the test runs and bounds the work, but the 20 us p99 budget measured "
                   "19-29 us across identical runs on an idle machine, so the measurement "
                   "does not settle the budget. Recorded as unverified in BUILD-STATUS.md"),

    # --------------------------------------- 03-agent/03-event-pipeline
    "ag-03-event-pipeline__event-queue__emit_nonblocking": (
        "passing", "queue_behaviours.rs: emit_returns_in_under_5us_p99"),
    "ag-03-event-pipeline__event-queue__queue_bounded": (
        "passing", "queue_behaviours.rs: the_queue_holds_at_most_its_capacity"),
    "ag-03-event-pipeline__event-queue__leaky_bucket": (
        "passing", "queue_behaviours.rs: sustained_intake_over_the_rate_limit_sheds_but_bursts_"
                   "are_admitted, plus a_p0_is_admitted_over_the_rate_limit_while_there_is_room"),
    "ag-03-event-pipeline__event-queue__priority_shedding": (
        "passing", "queue_behaviours.rs: shedding_drops_p2_first_then_p1_and_p0_only_when_full"),

    "ag-03-event-pipeline__normalization__reject_invalid": (
        "passing", "config_and_normalize.rs: events_missing_required_fields_are_rejected_and_"
                   "counted_per_module"),
    "ag-03-event-pipeline__normalization__envelope_filled": (
        "passing", "config_and_normalize.rs: the_normalizer_assigns_the_envelope and "
                   "event_id_is_a_real_ulid_whose_timestamp_decodes_to_now"),
    "ag-03-event-pipeline__normalization__unknown_category_rejected": (
        "passing", "config_and_normalize.rs: an_unknown_category_or_type_pair_is_rejected_not_coerced"),
    "ag-03-event-pipeline__normalization__batched_write_visibility": (
        "passing", "pipeline_order.rs: a batch is queryable once the turn completes, a "
                   "turn takes at most 500, and an empty queue is a no-op"),
    "ag-03-event-pipeline__normalization__publish_after_enrich": (
        "passing", "pipeline_order.rs: subscribers receive the enriched event (asserted "
                   "by its envelope), what a subscriber saw is also in the store, and a "
                   "rejected event reaches neither destination"),

    # ------------------------------------------- 03-agent/12-tool-api
    "ag-12-tool-api__event-subscriptions__subscribe_batches": (
        "passing", "toolapi_parts.rs: a_batch_is_at_most_200_items and only_matching_events_are_buffered"),
    "ag-12-tool-api__event-subscriptions__drop_oldest_with_count": (
        "passing", "toolapi_parts.rs: overflow_drops_the_oldest_and_reports_the_count_once"),
    "ag-12-tool-api__event-subscriptions__subscription_limit": (
        "passing", "toolapi_parts.rs: a_client_may_hold_at_most_16_subscriptions"),
    "ag-12-tool-api__event-subscriptions__cleanup": (
        "passing", "toolapi_parts.rs: unsubscribe_and_disconnect_free_the_buffers"),

    "ag-12-tool-api__local-socket-server__socket_permissions": (
        "passing", "toolapi_parts.rs: bind_sets_the_mode_and_reports_whether_it_set_the_group; "
                   "inc0.sh confirms 0660 root:symbiot on a real install"),
    "ag-12-tool-api__local-socket-server__peercred_group_check": (
        "passing", "inc0.sh: a non-root user in group symbiot sees the real status (D-071), "
                   "and a user outside the group is refused with the plain fix"),
    "ag-12-tool-api__local-socket-server__hello_first": (
        "passing", "ebpf-wired.sh over the real socket: any method before system.hello is "
                   "refused NOT_AUTHENTICATED with 'system.hello must come first'"),
    "ag-12-tool-api__local-socket-server__framing_limits": (
        "passing", "socket_server.rs: a frame over 4 MB is refused and the connection "
                   "closes, a 1 MB frame is still served, and a line of garbage does not "
                   "take the server down for the next connection"),
    "ag-12-tool-api__local-socket-server__dispatch_rules": (
        "passing", "socket_server.rs: a method before hello is NOT_AUTHENTICATED, a wrong "
                   "protocol major is PROTOCOL_VERSION, an unknown method is NOT_FOUND"),
    "ag-12-tool-api__local-socket-server__client_limit": (
        "passing", "socket_server.rs: the 21st concurrent client is refused RATE_LIMITED "
                   "naming the limit, and a slot frees when a client leaves"),

    "ag-12-tool-api__tool-registry__list_filtered": (
        "passing", "toolapi_parts.rs: the_list_is_filtered_by_actor_and_remote_and_sorted_by_name"),
    "ag-12-tool-api__tool-registry__arg_validation": (
        "passing", "toolapi_parts.rs: args_are_validated_and_the_first_error_names_its_json_pointer"),
    "ag-12-tool-api__tool-registry__descriptor_validation": (
        "passing", "toolapi_parts.rs: an_invalid_descriptor_disables_only_that_tool, "
                   "the_real_fixture_descriptors_all_validate, and "
                   "an_unsupported_schema_keyword_is_refused_rather_than_ignored"),
    "ag-12-tool-api__tool-registry__stable_order": (
        "passing", "toolapi_parts.rs: the_list_is_filtered_by_actor_and_remote_and_sorted_by_name "
                   "asserts the ordering"),

    # ------------------------------------ 03-agent/13-cli-and-packaging
    "ag-13-cli-and-packaging__commands__status_command": (
        "passing", "inc0.sh: symbiot status is green and fits the 15-line budget in 10 lines"),
    "ag-13-cli-and-packaging__commands__events_tail": (
        "passing", "inc0.sh: symbiot events tail streamed 20 live process lines in 25 s"),
    "ag-13-cli-and-packaging__commands__json_and_exit_codes": (
        "passing", "inc0.sh: status --json is the contract shape (capture=capturing)"),
    "ag-13-cli-and-packaging__commands__friendly_connection_errors": (
        "passing", "inc0.sh: a user outside the group gets the plain fix, naming usermod "
                   "and the log-out step"),

    "ag-13-cli-and-packaging__install-and-service__install_setup": (
        "passing", "inc0.sh on Debian 12 and Ubuntu 22.04: installs with apt, no prompts, "
                   "exit 0; group, /etc/symbiot and /var/lib/symbiot created; purge leaves nothing"),
    "ag-13-cli-and-packaging__install-and-service__doctor_command": (
        "passing", "inc0.sh: symbiot doctor passes on a supported machine, 7 checks ok"),
    "ag-13-cli-and-packaging__install-and-service__unit_hardening": (
        "skipped", "systemd-analyze verify is clean and the exposure level is recorded at "
                   "5.2 MEDIUM, down from S10's 7.9 EXPOSED, but D-072 is still Proposed so "
                   "there is no accepted target to pass against"),
    "ag-13-cli-and-packaging__install-and-service__install_preflight": (
        "passing", "test-packaging.py: preinst refuses 5.4 and an unparseable release and "
                   "accepts 7.0; the shipped preflight.sh does the same and says what it "
                   "verified; and both name the same 5.15, BTF path and cgroup probe, so "
                   "the duplicated logic cannot drift"),

    # ------------------------------------------- 01-frontend/01-ui-shell
    "fe-01-ui-shell__navigation-and-tabs__registry_tabs": (
        "passing", "shell.test.tsx: sorts main tabs by order and hides views whose requirements "
                   "are unmet; marks the active tab; renders the active view"),
    "fe-01-ui-shell__navigation-and-tabs__unknown_view_safe": (
        "passing", "shell.test.tsx: shows an empty state with a way back for an unknown id, "
                   "never a crash"),

    "fe-01-ui-shell__status-bar__capture_pill": (
        "passing", "StatusBar.test.tsx behaviour 1: CAPTURING, PAUSED, offers pause rather than "
                   "performing it, not clickable with no Agent"),
    "fe-01-ui-shell__status-bar__latency_text": (
        "passing", "StatusBar.test.tsx behaviour 2: reads 'net <x> ms - proc <y> ms' and updates "
                   "at most once per second"),
    "fe-01-ui-shell__status-bar__offline_state": (
        "passing", "StatusBar.test.tsx behaviour 7: shows OFFLINE and the reconnect status, "
                   "not the latency"),

    "fe-01-ui-shell__ui-state-architecture__slice_registration_unique": (
        "passing", "store.vitest.test.ts slice_registration_unique: 3 tests, including failing at "
                   "startup on a duplicate name and naming both features"),
    "fe-01-ui-shell__ui-state-architecture__selector_only_access": (
        "passing", "store.vitest.test.ts selector_only_access: 2 tests"),
    "fe-01-ui-shell__ui-state-architecture__encapsulation_type_test": (
        "passing", "store.vitest.test.ts encapsulation_type_test: a slice renames an internal "
                   "field without touching callers"),
    "fe-01-ui-shell__ui-state-architecture__no_unrelated_rerenders": (
        "passing", "useSelector.test.tsx no_unrelated_rerenders: 3 tests"),
    "fe-01-ui-shell__ui-state-architecture__devtools_dev_only": (
        "passing", "store.vitest.test.ts devtools_dev_only: 2 tests"),

    "fe-01-ui-shell__window-and-titlebar__window_restores_geometry": (
        "passing", "shell.test.tsx behaviour 1: defaults to 1280x800, restores the last saved "
                   "size and position, clamps a saved size below the minimum"),
    "fe-01-ui-shell__window-and-titlebar__window_buttons": (
        "passing", "shell.test.tsx behaviour 3: gives every window button an accessible label"),
    "fe-01-ui-shell__window-and-titlebar__titlebar_slots": (
        "passing", "shell.test.tsx behaviour 6: shows the wordmark and fills the slots"),
    "fe-01-ui-shell__window-and-titlebar__titlebar_drag_and_dblclick": (
        "skipped", "the tracker asks for e2e. A component test asserts the drag region, the "
                   "38 px height and the double-click toggle against a mocked window API, but "
                   "there is no app/src-tauri crate, so nothing runs in a real window"),
    "fe-01-ui-shell__window-and-titlebar__resize_edges": (
        "skipped", "the tracker asks for e2e. A component test asserts all eight edges and "
                   "corners start native resizing against a mock; no Tauri shell exists yet"),
    "fe-01-ui-shell__design-system-components__tokens_only_lint": (
        "passing", "components.test.tsx: no literal colour anywhere in src outside "
                   "tokens.css, paired with a check that tokens.css really holds them"),
    "fe-01-ui-shell__design-system-components__focus_visible": (
        "passing", "components.test.tsx: every interactive component renders a real "
                   "<button>, tokens.css carries a :focus-visible outline rule naming "
                   "each interactive element, and nothing does outline:none"),
    "fe-01-ui-shell__design-system-components__icon_labels_required": (
        "passing", "components.test.tsx: an icon-only control exposes its label, its icon "
                   "is aria-hidden, and a @ts-expect-error asserts the prop is required"),
    "fe-01-ui-shell__design-system-components__reduced_motion": (
        "passing", "components.test.tsx: the indicator animates only when asked, and "
                   "tokens.css stops animation for BOTH the OS preference and ui.motion"),

    # ----------------------------------------- 01-frontend/03-user-layer
    "fe-03-user-layer__event-stream-view__paced_stream": (
        "passing", "EventStreamView.test.tsx behaviour 1 and buffer.vitest.test.ts pacedSlice: "
                   "adds at most one row per ui.event_rate_sec, shows everything when pacing is off"),
    "fe-03-user-layer__event-stream-view__header_counts": (
        "passing", "EventStreamView.test.tsx behaviour 2: the header reads exactly what the "
                   "spec says"),
    "fe-03-user-layer__event-stream-view__view_pause_buffer": (
        "passing", "EventStreamView.test.tsx behaviour 4 and buffer.vitest.test.ts: freezes "
                   "rendering, keeps buffering, caps at 10,000, discards the oldest at the cap"),
    "fe-03-user-layer__event-stream-view__dropped_shown": (
        "passing", "EventStreamView.test.tsx behaviour 5: shows what the subscription skipped "
                   "in the spec's words, and says nothing when nothing was dropped"),

    # agent-client: bridge-check.ts covers these but needs a running Agent, is
    # not wired to an npm script, and has never been run.

    # -------------------------------------- 03-agent/01-runtime (increment 1)
    "ag-01-runtime__config-system__invalid_module_section_isolated": (
        "passing", "config_inc1.rs: invalid_module_section_isolated"),
    "ag-01-runtime__config-system__atomic_write": (
        "passing", "config_inc1.rs: atomic_write"),
    "ag-01-runtime__config-system__reconfigure_or_restart": (
        "passing", "config_inc1.rs: reconfigure_or_restart"),
    "ag-01-runtime__config-system__config_change_audited": (
        "passing", "config_inc1.rs: config_change_audited"),
    "ag-01-runtime__config-system__config_get_masks_secrets": (
        "passing", "config_inc1.rs: config_get_masks_secrets"),

    "ag-01-runtime__encrypted-storage__namespace_isolation": (
        "passing", "storage_inc1.rs: namespace_isolation — the same key in two "
                   "namespaces holds two values, a delete in one leaves the other, and "
                   "open_other by name returns NAMESPACE_FORBIDDEN while its own "
                   "namespace is allowed, so the refusal is about the name"),
    "ag-01-runtime__encrypted-storage__retention_limits": (
        "passing", "storage_inc1.rs: retention_limits — age then oldest-first by size, "
                   "idempotent on a second pass, and the 90-day audit floor holds "
                   "against a 7-day config without clamping a 3650-day one down to it"),
    "ag-01-runtime__encrypted-storage__disk_full_pause_resume": (
        "passing", "storage_inc1.rs: disk_full_pause_resume — stops below 2%, 3% does "
                   "NOT reopen it, resumes above 5%, one event per change not per "
                   "check, and a refused write is an Err rather than Ok(0)"),

    "ag-01-runtime__health-and-metrics__pause_resume": (
        "skipped", "toolapi_parts.rs: pause_and_resume_flip_the_state_without_tearing_"
                   "anything_down covers the Health flag, but behaviour 2 says emission "
                   "stops: Health's paused flag and EventQueue's are two separate flags "
                   "nobody links yet (ponytail comment on both), and capture.pause is a "
                   "write tool waiting on the increment-2 plan lifecycle"),
    "ag-01-runtime__health-and-metrics__pause_notifies": (
        "passing", "socket_server.rs: pause_notifies_live_subscribers_within_a_second "
                   "and re_pausing_an_already_paused_agent_pushes_nothing"),
    "ag-01-runtime__health-and-metrics__resource_sampling": (
        "passing", "toolapi_parts.rs: cpu_and_rss_are_sampled_from_proc_self — the "
                   "first sample reports 0 because CPU is a rate, the second gives one"),
    "ag-01-runtime__health-and-metrics__over_budget_event": (
        "passing", "toolapi_parts.rs: over_budget_event — fires at 61 s and not at 59, "
                   "does not re-fire in the same window, a second burn arms a fresh one, "
                   "an idle sample disarms it"),

    "ag-01-runtime__process-and-privileges__sighup_reload": (
        "passing", "runtime_inc1.rs: sighup_reload, plus sighup_with_a_broken_config_"
                   "keeps_the_running_one and the_rate_limit_is_live_settable"),
    "ag-01-runtime__process-and-privileges__capability_drop": (
        "skipped", "no Rust test and none is missing: dropping capabilities requires "
                   "running privileged, so it is the systemd unit's "
                   "CapabilityBoundingSet. packaging/test-packaging.py asserts the "
                   "exact ten-capability keep-set with CAP_NET_RAW absent, but that "
                   "suite needs a root install and has not run on this machine"),

    # ------------------------------------ 03-agent/12-tool-api (increment 1)
    "ag-12-tool-api__event-subscriptions__status_push": (
        "passing", "socket_server.rs: pause_notifies_live_subscribers_within_a_second "
                   "and re_pausing_an_already_paused_agent_pushes_nothing"),
    "ag-12-tool-api__event-subscriptions__resume_by_sequence": (
        "passing", "socket_server.rs: a_reconnecting_client_gets_only_what_it_missed_"
                   "in_order — over the real socket, including that the same cursor "
                   "again returns nothing rather than replaying the tail"),
    "ag-12-tool-api__local-socket-server__actor_declaration": (
        "passing", "runtime_inc1.rs: actor_declaration"),
    "ag-12-tool-api__tool-registry__export_descriptors": (
        "passing", "runtime_inc1.rs: export_descriptors — --export-tools writes one "
                   "file per tool and they load back"),

    # ------------------------------- 03-agent/03-event-pipeline (increment 1)
    "ag-03-event-pipeline__event-queue__drop_report": (
        "passing", "queue_behaviours.rs: shedding_is_reported_every_interval_when_there_"
                   "are_drops and no_report_before_the_interval_elapses"),
    "ag-03-event-pipeline__event-queue__paused_not_counted": (
        "passing", "queue_behaviours.rs: a_paused_agent_discards_without_counting_drops"),

    "ag-03-event-pipeline__normalization__safety_net_redaction": (
        "passing", "normalization_inc1.rs: behaviour 4 had NEVER been implemented, so P6 "
                   "rested entirely on the capture-side pass. Runs BEFORE the 64 KB cap, "
                   "because truncating first can cut a secret in half and store the prefix "
                   "as clean data; skips symbiot.redactions itself, because masking a "
                   "recorded reason destroys the record of what was removed"),
    "ag-03-event-pipeline__normalization__size_cap": (
        "passing", "normalization_inc1.rs: exercises the only-just-over case that caused "
                   "the old off-by-3-bytes bug, and the tag-before-shrink ordering holds"),

    "ag-03-event-pipeline__rules-engine__invalid_rule_disabled_visible": (
        "passing", "rules_engine.rs: invalid_rule_disabled_visible"),
    "ag-03-event-pipeline__rules-engine__category_index": (
        "passing", "rules_engine.rs: category_index"),
    "ag-03-event-pipeline__rules-engine__alert_created_from_template": (
        "passing", "rules_engine.rs: alert_created_from_template"),
    "ag-03-event-pipeline__rules-engine__dedup_by_group_key": (
        "passing", "rules_engine.rs: dedup_by_group_key"),
    "ag-03-event-pipeline__rules-engine__correlation_windows": (
        "passing", "rules_engine.rs: correlation_windows"),
    "ag-03-event-pipeline__rules-engine__suppression": (
        "passing", "rules_engine.rs: suppression"),
    "ag-03-event-pipeline__rules-engine__hot_reload_and_ai_disabled": (
        "passing", "rules_engine.rs: hot_reload_and_ai_disabled"),
    "ag-03-event-pipeline__rules-engine__rules_throughput": (
        "passing", "rules_engine.rs: rules_throughput — the budget is met in a DEBUG "
                   "build, which is stricter than the release benchmark the tracker asks for"),

    "ag-03-event-pipeline__known-destinations-cache__upsert_fields_complete": (
        "passing", "destinations_cache.rs: upsert_fields_complete"),
    "ag-03-event-pipeline__known-destinations-cache__private_ranges_grouped": (
        "passing", "destinations_cache.rs: private_ranges_grouped"),
    "ag-03-event-pipeline__known-destinations-cache__verdict_rules": (
        "passing", "destinations_cache.rs: verdict_rules"),
    "ag-03-event-pipeline__known-destinations-cache__human_override_and_reopen": (
        "passing", "destinations_cache.rs: human_override_and_reopen"),
    "ag-03-event-pipeline__known-destinations-cache__persist_and_retention": (
        "passing", "destinations_cache.rs: persist_and_retention — against a real "
                   "rusqlite connection, not a fake"),
    "ag-03-event-pipeline__known-destinations-cache__eviction_protects_flagged": (
        "passing", "destinations_cache.rs: eviction_protects_flagged"),
    "ag-03-event-pipeline__known-destinations-cache__list_and_get_tools": (
        "passing", "destinations_cache.rs: list_and_get_tools for the data and sort "
                   "order, plus socket_server.rs: the_shipped_read_tools_answer_over_"
                   "the_socket — destinations.list and destinations.get now answer over "
                   "the real socket, verdicts included, and a private address resolves "
                   "to its aggregate"),
    "ag-03-event-pipeline__known-destinations-cache__live_updates_throttled": (
        "passing", "destinations_cache.rs: live_updates_throttled"),
    "ag-03-event-pipeline__known-destinations-cache__verdict_change_event": (
        "passing", "destinations_cache.rs: verdict_change_event"),
    "ag-03-event-pipeline__known-destinations-cache__latency_and_no_network": (
        "passing", "destinations_cache.rs: latency_and_no_network"),

    "ag-03-event-pipeline__enrichment__geoip_local": (
        "skipped", "enrichment.rs: geoip_local covers the absent-database case for real "
                   "(fields absent, status unavailable) but the present-database case runs "
                   "against a MapGeo fake — there is no MaxMind reader and no .mmdb on this "
                   "machine, so the parse half of behaviour 1 is undemonstrated"),
    "ag-03-event-pipeline__enrichment__private_ip_label": (
        "passing", "enrichment.rs: private_ip_label — v4 private, loopback, link-local "
                   "and v6 ::1/fe80::, each labelled and each skipping the lookup"),
    "ag-03-event-pipeline__enrichment__home_location_private": (
        "passing", "enrichment.rs: home_location_private"),
    "ag-03-event-pipeline__enrichment__lookup_lists_fast": (
        "passing", "enrichment.rs: lookup_lists_fast — 50k-entry set, 10k lookups, "
                   "label-aligned domain suffixes"),
    "ag-03-event-pipeline__enrichment__first_seen_tags": (
        "skipped", "enrichment.rs: first_seen_tags covers all four tags, once-only "
                   "firing and the 90-day decay, but the sets are in-memory HashSets: "
                   "neither the PERSISTENT nor the bloom-filter half of behaviour 5 is "
                   "demonstrated (HashSet is deliberate — a bloom false positive would "
                   "mark a genuinely new thing as already-seen)"),
    "ag-03-event-pipeline__enrichment__enrich_latency": (
        "passing", "enrichment.rs: enrich_latency — 5,000 events, p99 under 50us in a "
                   "debug build"),
    "ag-03-event-pipeline__enrichment__lookup_update_atomic": (
        "skipped", "enrichment.rs: lookup_update_atomic covers atomic replace/append and "
                   "the audit record, but lookups.update is a WRITE tool and the plan "
                   "lifecycle it needs is increment 2, so it is deliberately not "
                   "registered yet"),

    "ag-03-event-pipeline__process-network-rollup__counts_per_process_and_exe": (
        "passing", "process_rollup.rs: counts_per_process_and_exe — includes a reused "
                   "pid with a different start time staying a separate process"),
    "ag-03-event-pipeline__process-network-rollup__exited_fold": (
        "passing", "process_rollup.rs: exited_fold"),
    "ag-03-event-pipeline__process-network-rollup__verdict_line": (
        "passing", "process_rollup.rs: verdict_line_test"),
    "ag-03-event-pipeline__process-network-rollup__rollup_tools": (
        "passing", "process_rollup.rs: rollup_tools for the sort order and verdicts, "
                   "plus socket_server.rs: the_shipped_read_tools_answer_over_the_socket "
                   "— both tools answer over the real socket, and a pid filter needs pid "
                   "AND start_ms"),
    "ag-03-event-pipeline__process-network-rollup__channel_throttle": (
        "passing", "process_rollup.rs: channel_throttle — including that the throttle "
                   "is per process, not global"),
    "ag-03-event-pipeline__process-network-rollup__bounded_memory": (
        "passing", "process_rollup.rs: bounded_memory"),
    "ag-03-event-pipeline__process-network-rollup__self_processes_marked": (
        "passing", "process_rollup.rs: self_processes_marked"),
}


def main():
    data = json.load(open(os.path.join(HERE, "tracker-data.json")))
    valid = {}
    for sec in data:
        for sp in sec["specs"]:
            for t in sp["tests"]:
                valid[f"{sec['slug']}__{sp['id']}__{t['n']}"] = t["i"]

    bad = [k for k in MAP if k not in valid]
    if bad:
        print("THESE IDS DO NOT EXIST IN THE TRACKER:", file=sys.stderr)
        for b in bad:
            print("  " + b, file=sys.stderr)
        sys.exit(1)

    DONE = ("inc-0", "inc-1")
    wrong_inc = [k for k in MAP if valid[k] not in DONE]
    if wrong_inc:
        print("NOT a built increment:", wrong_inc, file=sys.stderr)
        sys.exit(1)

    inc0 = [k for k, v in valid.items() if v in DONE]
    by_status = {}
    for _, (st, _e) in MAP.items():
        by_status[st] = by_status.get(st, 0) + 1
    untouched = len(inc0) - len(MAP)

    if "--write" in sys.argv:
        print(json.dumps([
            {"collection": "tests", "doc_id": k,
             "data": {"status": st, "updatedAt": "2026-10-08", "evidence": ev}}
            for k, (st, ev) in sorted(MAP.items())
        ], indent=1))
        return

    for inc in DONE:
        n = len([k for k, v in valid.items() if v == inc])
        m = len([k for k in MAP if valid[k] == inc])
        print(f"{inc}: {m} of {n} tracker tests mapped")
    print(f"mapped: {len(MAP)}  ({by_status})")
    print(f"left not_started: {untouched}")
    print("\nnot mapped, and why they stay not_started:")
    for k in sorted(set(inc0) - set(MAP)):
        print("  " + k)


if __name__ == "__main__":
    main()
