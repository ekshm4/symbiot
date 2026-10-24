//! `symbiotd` — the Agent.
//!
//! Wires the increment 0 pieces together in the order
//! `process-and-privileges` behaviour 4 specifies, and serves the tool API.
//!
//! Capture is the `/proc` poller in `capture.rs`, NOT `ebpf-process`. See that
//! module's header: a poller cannot see a short-lived process, which is the
//! whole reason the real capture belongs in the kernel (S3).

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use symbiotd::normalize;
use symbiotd::{
    capture::Source,
    config,
    health::{Health, SAMPLE_INTERVAL},
    normalize::Normalizer,
    queue::{EventQueue, QueueConfig},
    redact::redact_args,
    registry::ToolRegistry,
    runtime::{
        self, check_kernel, kernel_release, KernelVerdict, ProcessLock, Stage, StageLog,
        EXIT_ALREADY_RUNNING, EXIT_UNSUPPORTED_KERNEL,
    },
    store::{load_or_create_key, EventStore},
    subs::SubscriptionSet,
    toolapi::{bind_group, group_gid, PipelineState, Server, Services},
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

extern "C" {
    fn getuid() -> u32;
}

fn arg(args: &[String], key: &str) -> Option<String> {
    args.iter()
        .position(|a| a == &format!("--{key}"))
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--version") {
        println!("symbiotd {VERSION}");
        return;
    }
    if args.iter().any(|a| a == "--build-info") {
        println!(
            "{}",
            serde_json::json!({"version":VERSION,"ebpf":cfg!(feature="ebpf"),"standalone_gpt":true,"ssh_stdio_relay":true})
        );
        return;
    }
    if args.iter().any(|a| a == "--relay") {
        let socket = arg(&args, "socket").unwrap_or_else(|| symbiotd::instance::GPT_SOCKET.into());
        if let Err(e) = symbiotd::relay::run(std::path::Path::new(&socket)) {
            eprintln!("Cannot reach the Agent socket: {e}");
            std::process::exit(1)
        }
        return;
    }
    // tool-registry behaviour 4.
    if let Some(dir) = arg(&args, "export-tools") {
        export_tools(&dir);
        return;
    }
    let dev = args.iter().any(|a| a == "--dev");
    let gpt = args.iter().any(|a| a == "--gpt");
    let socket_group = if gpt {
        symbiotd::instance::GPT_GROUP
    } else {
        "symbiot"
    };
    // In --dev everything lives under one directory, which SYMBIOT_DEV_DIR can
    // move. Without that, two --dev Agents collide on the same lock and socket,
    // so parallel integration tests would fight over them and all but one
    // would exit 3 ("another symbiotd is running") — correct behaviour, but a
    // confusing way to discover a hardcoded path.
    let dev_dir = PathBuf::from(
        std::env::var("SYMBIOT_DEV_DIR").unwrap_or_else(|_| "/tmp/symbiot-dev".into()),
    );
    let started = Instant::now();
    let mut log = StageLog::default();

    // ---- behaviour 4's order: lock -> kernel -> config -> storage -> ...
    let lock_path = if dev {
        dev_dir.join("symbiotd.lock")
    } else {
        PathBuf::from(if gpt {
            symbiotd::instance::GPT_LOCK
        } else {
            "/run/symbiot/symbiotd.lock"
        })
    };
    let _lock = log.run(Stage::Lock, || match ProcessLock::acquire(&lock_path) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("symbiotd: {e}");
            std::process::exit(EXIT_ALREADY_RUNNING);
        }
    });

    log.run(Stage::KernelCheck, || {
        let release = kernel_release();
        let btf = PathBuf::from("/sys/kernel/btf/vmlinux");
        match check_kernel(&release, &btf) {
            KernelVerdict::Ok { .. } => {}
            KernelVerdict::TooOld { reason, .. } | KernelVerdict::NoBtf { reason } => {
                if dev {
                    // --dev exists so the pipeline and tool API can run on a
                    // machine the real capture could not. It says so loudly
                    // rather than looking like a supported configuration.
                    eprintln!("symbiotd: WARNING {reason} — continuing because --dev");
                } else {
                    eprintln!("symbiotd: {reason}");
                    std::process::exit(EXIT_UNSUPPORTED_KERNEL);
                }
            }
        }
    });

    let cfg = log.run(Stage::Config, || {
        let path = symbiotd::instance::config_path(arg(&args, "config"), gpt);
        let mut c = match config::load(path.as_deref()) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("symbiotd: {e}");
                std::process::exit(1);
            }
        };
        if gpt {
            symbiotd::instance::isolate(&mut c);
        }
        if dev {
            c.storage.path = dev_dir.join("events.db");
            c.api.socket = dev_dir.join("symbiotd.sock");
        }
        for w in &c.warnings {
            eprintln!("symbiotd: {w}");
        }
        c
    });

    let store = log.run(Stage::Storage, || {
        let key_path = cfg.storage.path.with_file_name("storage.key");
        let key = match load_or_create_key(&key_path) {
            Ok(k) => k,
            Err(e) => {
                eprintln!("symbiotd: {e}");
                std::process::exit(1);
            }
        };
        match EventStore::open(&cfg.storage.path, &key) {
            Ok(s) => Arc::new(Mutex::new(s)),
            Err(e) => {
                eprintln!("symbiotd: {e}");
                std::process::exit(1);
            }
        }
    });

    log.run(Stage::Redactor, || { /* stateless; see redact.rs */ });

    let health = Arc::new(Health::new(VERSION));
    let queue = log.run(Stage::Pipeline, || {
        EventQueue::new(QueueConfig {
            capacity: cfg.capture.queue_capacity,
            rate_limit_eps: cfg.capture.rate_limit_eps,
            burst: cfg.capture.burst,
        })
    });
    let mut netsource = symbiotd::network_capture::NetworkCapture::start(
        cfg.capture.network_enabled,
        cfg.capture.include_loopback,
    );

    let mut devices = cfg
        .capture
        .device_enabled
        .then(|| symbiotd::devices::DeviceSource::start("/sys"));

    // The pipeline state the read tools serve from. It was constructed empty
    // and never written to, which is why destinations.list and
    // network.process_rollup both answered 0 on a machine with live
    // connections.
    let pipeline_state = Arc::new(Mutex::new(PipelineState::default()));
    // The capture thread and the socket server share it: one writes what the
    // other serves, which is the entire point of wiring it up.
    let pipeline_for_capture = pipeline_state.clone();

    // One pause flag, not two. Before this the Agent could report
    // `capturing` while the queue discarded every event, because the state it
    // REPORTED and the state it ACTED on were separate cells.
    queue.share_paused_flag(health.share_paused_flag());

    let start_seq = store.lock().expect("store").max_sequence().unwrap_or(0);
    let hostname = std::fs::read_to_string("/proc/sys/kernel/hostname")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "unknown".into());
    let agent_id = {
        let g = store.lock().expect("store");
        let module = g.module("runtime");
        if let Some(id) = module
            .get("agent_id")
            .expect("agent identity")
            .and_then(|v| v.as_str().map(str::to_owned))
        {
            id
        } else {
            let mut bytes = [0u8; 16];
            use std::io::Read as _;
            std::fs::File::open("/dev/urandom")
                .and_then(|mut f| f.read_exact(&mut bytes))
                .expect("random agent identity");
            bytes[6] = (bytes[6] & 15) | 64;
            bytes[8] = (bytes[8] & 63) | 128;
            let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
            let id = format!(
                "{}-{}-{}-{}-{}",
                &hex[..8],
                &hex[8..12],
                &hex[12..16],
                &hex[16..20],
                &hex[20..]
            );
            module
                .put("agent_id", &serde_json::json!(id))
                .expect("persist agent identity");
            id
        }
    };
    let normalizer = Arc::new(Normalizer::new(
        agent_id.clone(),
        VERSION,
        hostname.clone(),
        start_seq,
    ));

    normalizer.set_rules(
        symbiotd::redact::Rules::compile(&cfg.capture.custom_redaction).unwrap_or_else(|e| {
            eprintln!("symbiotd: cannot initialize custom redaction: {e}");
            std::process::exit(1)
        }),
    );

    log.run(
        Stage::Executor,
        || { /* the action executor is a later increment */ },
    );

    let live: Arc<Mutex<Vec<Arc<Mutex<SubscriptionSet>>>>> = Arc::new(Mutex::new(Vec::new()));
    let mut capture = log.run(Stage::Modules, || {
        // Prefer the kernel probes; fall back to the /proc poller if they
        // cannot load. `Source::start` primes the poller itself when it falls
        // back, so the first poll is a baseline rather than a burst reporting
        // every running process as having just started.
        let (c, fallback) = Source::start();
        if let Some(why) = &fallback {
            // Loud, because a fallback changes what the Agent can see. S3
            // established the poller misses short-lived processes entirely.
            eprintln!("symbiotd: eBPF capture unavailable, using the /proc poller: {why}");
        }
        health.set_modules(vec![serde_json::json!({
            "id": c.module_id(),
            "enabled": true,
            "health": if fallback.is_some() { "degraded" } else { "ok" },
            "note": c.note(fallback.as_deref()),
        })]);
        c
    });

    health.update_module(netsource.status());
    health.update_module(
        devices
            .as_ref()
            .map(|d| d.status())
            .unwrap_or_else(symbiotd::devices::disabled_status),
    );

    // behaviour 8: agent/start.
    emit(
        &queue,
        &normalizer,
        runtime::start_event(VERSION, &kernel_release(), &normalize::now_rfc3339()),
    );

    let descriptors = symbiotd::tools::load_from(if gpt {
        "/usr/share/symbiot-gpt/tools"
    } else {
        "/usr/share/symbiot/tools"
    });
    let registry = ToolRegistry::new(descriptors);
    for d in registry.disabled() {
        // tool-registry behaviour 3.
        eprintln!("symbiotd: tool {} disabled: {}", d.name, d.reason);
    }

    let listener = log.run(Stage::ToolApi, || {
        match bind_group(&cfg.api.socket, socket_group) {
            Ok((l, group_warning)) => {
                if let Some(why) = group_warning {
                    // Loud, because the socket's mode alone looks correct while
                    // every non-root group member is still refused.
                    eprintln!(
                        "symbiotd: WARNING the tool-API socket is not group-owned by \
                     {socket_group}: {why}"
                    );
                }
                l
            }
            Err(e) => {
                eprintln!("symbiotd: cannot bind {}: {e}", cfg.api.socket.display());
                std::process::exit(1);
            }
        }
    });

    // Take one sample before announcing readiness. Behaviour 4 says CPU and
    // RSS are sampled every 5 s, which is not the same as "unknown for the
    // first 5 s" — a status request right after start would otherwise report
    // rss_mb 0, which reads as a broken metric rather than a fresh one. CPU
    // stays 0 until a second sample, because a rate needs two points.
    health.sample_proc();

    // The write state is created HERE, not at the Services construction, so
    // the pipeline thread and the socket server share one: the rules write
    // alerts into it and `alerts.set_status` reads them back.
    let write_state = {
        let mut w = symbiotd::writeapi::WriteState::default();
        // `privileged` from the REAL uid, not a config flag: a daemon that
        // believes it can change the firewall when it cannot would report a
        // block that never happened.
        w.privileged = unsafe { getuid() } == 0;
        w.capture = Some(health.clone());
        w.effective_config = symbiotd::config::snapshot(&cfg);
        w.content_trust_keys = cfg.content_trusted_keys.clone();
        symbiotd::geo::initialize(cfg.source.as_deref());
        // The inbox from last time. A triage decision that does not survive a
        // restart is worse than losing the alert: the user dealt with it, and
        // it comes back demanding to be dealt with again, which is how a list
        // stops being trusted.
        {
            let guard = store.lock().expect("store");
            w.alerts = symbiotd::alert::Alerts::load(&guard.module("alerts"));
            match symbiotd::lookup_catalog::Catalog::load(&guard.module("lookups")) {
                Ok(catalog) => { w.lookups = catalog.service(); w.lookup_catalog = catalog; }
                Err(reason) => { eprintln!("symbiotd: lookup lists unavailable: {reason}"); w.lookup_error = Some(reason); }
            }
            // The audit chain, read back and CHECKED. A chain that no longer
            // verifies is the one thing this Agent must not keep quiet
            // about: the log exists to be evidence, and evidence nobody
            // flagged as broken is worse than none.
            w.audit = symbiotd::audit::AuditLog::load(&guard.module("audit"));
            let v = w.audit.verify();
            match v {
                symbiotd::audit::VerifyResult::Ok if !w.audit.is_empty() => {
                    eprintln!(
                        "symbiotd: {} audit records restored, chain verifies",
                        w.audit.len()
                    );
                }
                symbiotd::audit::VerifyResult::Ok => {}
                symbiotd::audit::VerifyResult::Broken { .. } => {
                    eprintln!(
                        "symbiotd: WARNING the audit chain does NOT verify: {} of {} \
                         records check out, the break is at {} ({}). The log has been \
                         altered since it was written.",
                        w.audit.checked(v),
                        w.audit.len(),
                        w.audit.broken_id(v).unwrap_or_else(|| "?".into()),
                        w.audit.break_kind(v).unwrap_or("?"),
                    );
                }
            }
        }
        w.alert_store = Some(store.clone());
        let workspace_root = std::env::var_os("SYMBIOT_WORKSPACE")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::env::current_dir().expect("working directory"));
        w.workspace = Arc::new(Mutex::new(
            symbiotd::workspace::Workspace::open(store.clone(), workspace_root).unwrap_or_else(
                |e| {
                    eprintln!("symbiotd: desktop state could not be opened: {e}");
                    std::process::exit(1)
                },
            ),
        ));
        if let Some(dir) = w.workspace.lock().expect("workspace").data["geo_directory"].as_str() {
            if let Err(e) = symbiotd::geo::configure(std::path::Path::new(dir)) {
                eprintln!("symbiotd: GeoIP directory unavailable: {e}");
            }
        }
        if !w.alerts.is_empty() {
            eprintln!("symbiotd: {} alerts restored", w.alerts.len());
        }
        Arc::new(Mutex::new(w))
    };

    // The rules that ship, plus anything installed on disk. A file that
    // half-loads is the worst outcome — the Agent starts, the inbox looks
    // normal, and the rule the user relied on is not there — so the loader
    // reports each rule it refused instead of failing silently or refusing
    // the whole file.
    let ruleset = {
        let mut rules = Vec::new();
        let mut disabled = Vec::new();
        for dir in [
            if gpt {
                "/usr/share/symbiot-gpt/rules"
            } else {
                "/usr/share/symbiot/rules"
            },
            "rules",
        ] {
            let Ok(rd) = std::fs::read_dir(dir) else {
                continue;
            };
            let mut paths: Vec<_> = rd.flatten().map(|e| e.path()).collect();
            paths.sort();
            let mut found = false;
            for path in paths {
                if !matches!(
                    path.extension().and_then(|e| e.to_str()),
                    Some("yaml" | "yml")
                ) {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                let name = path.display().to_string();
                let (ok, bad) = symbiotd::rules::parse_rules(&text, &name);
                rules.extend(ok);
                disabled.extend(bad);
                found = true;
            }
            if found {
                break;
            }
        }
        for d in &disabled {
            eprintln!("symbiotd: rule \"{}\" disabled: {}", d.id, d.error);
        }
        let set = symbiotd::rules::RuleSet::new(rules, disabled);
        eprintln!("symbiotd: {} rules loaded", set.enabled_count());
        set
    };
    // One home for the ruleset: the detect pass matches against it and
    // `rules.list` serves it, and two copies would be two answers to "which
    // rules are running".
    {
        let mut w = write_state.lock().expect("write");
        w.rules = ruleset;
        symbiotd::writeapi::apply_rule_overrides(&mut w);
    }

    let stopping = Arc::new(AtomicBool::new(false));
    // Behaviour 6: SIGHUP reloads config without a restart.
    let reload = Arc::new(AtomicBool::new(false));
    install_signals(stopping.clone(), Some(reload.clone()));
    let file_watcher = std::thread::Builder::new()
        .name("file-baseline-watcher".into())
        .spawn({
            let store = store.clone();
            let write = write_state.clone();
            let stopping = stopping.clone();
            move || symbiotd::file_recovery::run_watcher(store, write, stopping)
        })
        .map_err(|e| eprintln!("symbiotd: cannot start file baseline watcher: {e}"))
        .ok();
    let docker_watcher = std::thread::Builder::new()
        .name("docker-event-watcher".into())
        .spawn({
            let store = store.clone();
            let write = write_state.clone();
            let stopping = stopping.clone();
            move || symbiotd::docker_recovery::run_watcher(store, write, stopping)
        })
        .map_err(|e| eprintln!("symbiotd: cannot start Docker event watcher: {e}"))
        .ok();

    // ---- the pipeline: capture -> queue -> normalize -> store -> subscribers
    {
        let (queue, normalizer, store, health, live, stopping) = (
            queue.clone(),
            normalizer.clone(),
            store.clone(),
            health.clone(),
            live.clone(),
            stopping.clone(),
        );
        let (reload, cfg_path) = (reload.clone(), cfg.source.clone());
        let (write_for_rules, agent_id_for_alerts) = (write_state.clone(), agent_id.clone());
        let (store_cfg, retain_store) = (cfg.storage.clone(), store.clone());
        std::thread::spawn(move || {
            let mut last_sample = Instant::now();
            let mut last_process_scan = Instant::now() - Duration::from_millis(250);
            // Nothing pruned ANYTHING before this. `EventStore::prune` was
            // written and tested with no production caller, so the database
            // grew until the disk did — on a machine that is meant to run
            // for months.
            //
            // Hourly, not per turn: the pass is three DELETEs and a count,
            // and running it every 250 ms would spend the Agent's budget
            // asking a question whose answer changes once a day.
            let mut last_retention = Instant::now();
            while !stopping.load(Ordering::Relaxed) {
                // Behaviour 6: SIGHUP re-reads the file and applies what can
                // be applied live. Done HERE rather than in the handler
                // because a signal handler may only touch Atomics — parsing
                // TOML in one deadlocks on the allocator lock the interrupted
                // thread may hold.
                if reload.swap(false, Ordering::Relaxed) {
                    match symbiotd::config::load(cfg_path.as_deref()) {
                        Ok(fresh) => {
                            let redaction = match symbiotd::redact::Rules::compile(
                                &fresh.capture.custom_redaction,
                            ) {
                                Ok(r) => r,
                                Err(e) => {
                                    eprintln!("symbiotd: keeping previous configuration; custom redaction failed: {e}");
                                    continue;
                                }
                            };
                            normalizer.set_rules(redaction);
                            let was = queue.rate_limit();
                            queue.set_rate_limit(fresh.capture.rate_limit_eps);
                            netsource.reconfigure(
                                fresh.capture.network_enabled,
                                fresh.capture.include_loopback,
                            );
                            let mut w = write_for_rules.lock().expect("write");
                            if fresh.capture.device_enabled != devices.is_some() {
                                devices = fresh
                                    .capture
                                    .device_enabled
                                    .then(|| symbiotd::devices::DeviceSource::start("/sys"));
                            }
                            w.effective_config["capture"]["device"]["enabled"] =
                                serde_json::json!(fresh.capture.device_enabled);
                            // Report only settings actually applied.
                            w.effective_config["capture"]["rate_limit_eps"] =
                                serde_json::json!(fresh.capture.rate_limit_eps);
                            w.content_trust_keys = fresh.content_trusted_keys.clone();
                            drop(w);
                            eprintln!(
                                "symbiotd: SIGHUP reloaded config: rate_limit_eps {was} -> {}",
                                queue.rate_limit()
                            );
                            // Reported, not swallowed: a custom redaction rule
                            // that failed to load is a privacy hole the
                            // operator believes is closed.
                            for (name, why) in &fresh.capture.custom_redaction_errors {
                                eprintln!("symbiotd: redaction rule {name} refused: {why}");
                            }
                        }
                        // The running config is kept. A bad edit must not take
                        // capture down — that is the moment someone most needs
                        // it still running.
                        Err(e) => eprintln!(
                            "symbiotd: SIGHUP reload failed, keeping the running config: {e}"
                        ),
                    }
                }
                // Capture, through the redactor (P6: redact before write).
                if !health.state().eq(&symbiotd::health::CaptureState::Paused) {
                    if last_process_scan.elapsed() >= Duration::from_millis(250) {
                        last_process_scan = Instant::now();
                        for mut e in capture.poll(&normalize::now_rfc3339()) {
                            if let Some(args) = e["process"]["args"].as_array() {
                                let owned: Vec<String> = args
                                    .iter()
                                    .map(|a| a.as_str().unwrap_or("").to_string())
                                    .collect();
                                let (clean, found) = redact_args("process.args", &owned);
                                e["process"]["args"] = serde_json::json!(clean);
                                if !found.is_empty() {
                                    e["symbiot"] = serde_json::json!({
                                        "redactions": found.iter().map(|r| serde_json::json!(
                                            {"field": r.field, "reason": r.reason})
                                        ).collect::<Vec<_>>()
                                    });
                                }
                            }
                            let cat = e["event"]["category"].as_str().unwrap_or("").to_string();
                            let ty = e["event"]["type"].as_str().unwrap_or("").to_string();
                            queue.emit(&cat, &ty, e);
                        }

                        if let Some(source) = devices.as_mut() {
                            for e in source.poll(&normalize::now_rfc3339()) {
                                let ty = e["event"]["type"]
                                    .as_str()
                                    .unwrap_or("connection")
                                    .to_string();
                                queue.emit("device", &ty, e);
                            }
                        }
                    }
                    // Kernel TCP, or clearly labeled /proc fallback, through
                    // the same redaction/storage path as every other source.
                    for mut e in netsource.poll(&normalize::now_rfc3339()) {
                        normalizer.redact_producer(&mut e);
                        observe_network(&pipeline_for_capture, &e, &normalize::now_rfc3339());
                        let cat = e["event"]["category"].as_str().unwrap_or("").to_string();
                        let ty = e["event"]["type"].as_str().unwrap_or("").to_string();
                        queue.emit(&cat, &ty, e);
                    }
                }

                if health.state() == symbiotd::health::CaptureState::Paused {
                    if let Some(source) = devices.as_mut() {
                        source.discard_pending();
                    }
                    // Keep kernel rings drained while paused so resuming never
                    // publishes observations collected during the pause.
                    let _ = netsource.poll(&normalize::now_rfc3339());
                }
                health.update_module(
                    devices
                        .as_ref()
                        .map(|d| d.status())
                        .unwrap_or_else(symbiotd::devices::disabled_status),
                );
                health.update_module(netsource.status());

                // Drain, normalize, store, publish — one turn, in
                // `pipeline::pump` so the ordering is testable. It used to be
                // inline here, where nothing could reach it.
                // The rules run inside the write lock, because the alert
                // store lives there — one lock for everything a write
                // touches, held for one batch.
                let now = normalize::now_rfc3339();
                let st = {
                    let mut w = write_for_rules.lock().expect("write");
                    // Use the same loaded catalog generation as replay. Keep it
                    // out while alerts mutably borrows the write state.
                    let lists = std::mem::take(&mut w.lookups);
                    // Taken out for the turn and put back, like the other
                    // fields: `w` is borrowed mutably for `w.alerts`, so the
                    // ruleset cannot also be borrowed from it.
                    let rules = std::mem::take(&mut w.rules);
                    let det = symbiotd::pipeline::Detection {
                        rules: &rules,
                        lists: &lists,
                        alerts: &mut w.alerts,
                        agent_id: &agent_id_for_alerts,
                    };
                    let st = symbiotd::pipeline::pump(
                        &queue,
                        &normalizer,
                        &store,
                        &live,
                        Some(&health),
                        &now,
                        Some(det),
                    );
                    // PUT IT BACK. Taken and not returned, the second turn
                    // would match against an empty ruleset and `rules.list`
                    // would answer "none" — on an Agent that loaded three.
                    w.rules = rules;
                    w.lookups = lists;
                    st
                };
                // Published outside the lock: a subscriber's filter is its
                // own work and holding the write lock through it would stall
                // every triage click for the duration.
                // The audit chain is appended to by every write the socket
                // serves, so it is flushed on the pipeline's turn rather
                // than inside each call: `save` only writes the rows that
                // are not there yet, so a turn with nothing new costs one
                // `keys()`.
                {
                    let w = write_for_rules.lock().expect("write");
                    let guard = store.lock().expect("store");
                    if let Err(e) = w.audit.save(&guard.module("audit")) {
                        eprintln!("symbiotd: could not save the audit log: {e}");
                    }
                }

                if !st.alerts.is_empty() {
                    // Persisted before publishing, for the same reason events
                    // are stored before being published: a subscriber told
                    // about an alert a restart would lose is a subscriber
                    // whose list disagrees with the Agent's.
                    if let Err(e) = write_for_rules
                        .lock()
                        .expect("write")
                        .alerts
                        .save(&store.lock().expect("store").module("alerts"))
                    {
                        eprintln!("symbiotd: could not save alerts: {e}");
                    }
                    let sets = live.lock().expect("live").clone();
                    for s in sets {
                        let mut g = s.lock().expect("subs");
                        for a in &st.alerts {
                            g.offer(a);
                        }
                    }
                    for a in &st.alerts {
                        eprintln!(
                            "symbiotd: ALERT {} {} — {}",
                            a["alert"]["risk_label"].as_str().unwrap_or("?"),
                            a["detector"]["id"].as_str().unwrap_or("?"),
                            a["summary"]["what"].as_str().unwrap_or(""),
                        );
                    }
                }
                if let Some(e) = st.store_error {
                    eprintln!("symbiotd: store: {e}");
                }

                if last_retention.elapsed() >= Duration::from_secs(3600) {
                    last_retention = Instant::now();
                    let now = normalize::now_rfc3339();
                    let guard = retain_store.lock().expect("store");
                    let size = std::fs::metadata(&store_cfg.path)
                        .map(|m| m.len())
                        .unwrap_or(0);
                    match guard.prune(
                        &now,
                        store_cfg.events_max_days,
                        u64::from(store_cfg.events_max_gb) * 1_000_000_000,
                        // The 90-day floor is applied inside `prune`, so a
                        // config asking for less cannot shorten the audit
                        // log — which is the point of the floor.
                        store_cfg.events_max_days,
                        size,
                    ) {
                        Ok(p) if p != symbiotd::store::Pruned::default() => {
                            eprintln!(
                                "symbiotd: retention removed {} events by age, {} by size",
                                p.events_by_age, p.events_by_size,
                            );
                        }
                        Ok(_) => {}
                        Err(e) => eprintln!("symbiotd: retention: {e}"),
                    }
                    // The audit chain is pruned through its OWN path, which
                    // records the last pruned hash and chains a marker from
                    // it. A SQL delete would leave a log that no longer
                    // verifies, and the next startup would report retention
                    // doing its job as tampering.
                    let mut w = write_for_rules.lock().expect("write");
                    if let Some(marker) =
                        symbiotd::alert::retain(&mut w.audit, &guard.module("audit"), &now)
                    {
                        eprintln!(
                            "symbiotd: retention removed {} audit records",
                            marker["details"]["records_removed"],
                        );
                        drop(w);
                        drop(guard);
                        queue.emit("agent", "info", marker);
                    }
                }

                let totals = queue.totals();
                health.set_queue_depth(totals.depth as u64);
                health.observe_queue_totals(totals.admitted, totals.dropped,
                    totals.dropped_by_category);
                if let Some(report) = queue.shedding_report(Duration::from_secs(10)) {
                    queue.emit("agent", "error", report);
                }
                if last_sample.elapsed() >= SAMPLE_INTERVAL {
                    health.sample_proc();
                    last_sample = Instant::now();
                    if let Some(e) = health.over_budget_event(Instant::now()) {
                        queue.emit("agent", "error", e);
                    }
                    if let Some(iv) = runtime::watchdog_interval() {
                        let _ = iv;
                        runtime::sd_notify("WATCHDOG=1");
                    }
                }
                std::thread::sleep(Duration::from_millis(if netsource.kernel_active() {
                    5
                } else {
                    250
                }));
            }
        });
    }

    let server = Server::new(Services {
        registry,
        health: health.clone(),
        store: store.clone(),
        agent_id,
        hostname,
        version: VERSION.to_string(),
        live: live.clone(),
        pipeline: pipeline_state.clone(),
        // The SAME state the rules write alerts into, so `alerts.query`
        // answers with what the pipeline found rather than an empty list it
        // owns separately.
        write: write_state.clone(),
        docker_socket: None,
    });

    // Accepting blocks; the signal handler sets `stopping` and closing the
    // listener is what releases it.
    let gid = group_gid(socket_group);
    if gid.is_none() && !dev {
        eprintln!(
            "symbiotd: WARNING group {socket_group} does not exist, so no \
                   non-root user can connect"
        );
    }
    // In --dev the group does not exist and the Agent is not root, so without
    // this nobody could connect to their own socket. Stated loudly because it
    // is a relaxation of the access rule behaviour 2 exists to enforce.
    let dev_uid = if dev {
        let uid = unsafe { getuid() };
        eprintln!(
            "symbiotd: --dev allows uid {uid} to connect directly \
                   (group \"symbiot\" is not used)"
        );
        Some(uid)
    } else {
        None
    };
    // behaviour 7: READY=1 only after services, rules and signal handlers are initialized.
    if runtime::sd_notify("READY=1") {
        eprintln!("symbiotd: notified systemd READY=1");
    }
    println!(
        "SYMBIOTD_READY {}",
        serde_json::json!({
            "socket": cfg.api.socket, "version": VERSION, "hostname": server.services.hostname,
            "tools": server.services.registry.len(), "start_sequence": start_seq,
            "startup_ms": started.elapsed().as_millis(),
            "stages": log.order().iter().map(|s| s.name()).collect::<Vec<_>>(),
        })
    );

    server.serve(listener, gid, dev_uid, stopping.clone());

    // ---- behaviour 5: reverse-order shutdown within 5 s.
    stopping.store(true, Ordering::Relaxed);
    if let Some(watcher) = file_watcher {
        let _ = watcher.join();
    }
    if let Some(watcher) = docker_watcher {
        let _ = watcher.join();
    }
    emit(
        &queue,
        &normalizer,
        runtime::end_event(
            VERSION,
            &kernel_release(),
            started.elapsed(),
            &normalize::now_rfc3339(),
        ),
    );
    let t = Instant::now();
    for stage in runtime::shutdown_order() {
        eprintln!("symbiotd: stopping {}", stage.name());
    }
    let _ = std::fs::remove_file(&cfg.api.socket);
    eprintln!("symbiotd: stopped in {:?}", t.elapsed());
}

fn emit(queue: &Arc<EventQueue>, _n: &Arc<Normalizer>, producer: serde_json::Value) {
    let cat = producer["event"]["category"]
        .as_str()
        .unwrap_or("")
        .to_string();
    let ty = producer["event"]["type"].as_str().unwrap_or("").to_string();
    queue.emit(&cat, &ty, producer);
}

/// Load tool descriptors. In increment 0 they come from the shared fixtures,
/// which is also what `mock-agent` serves, so the two cannot disagree.

/// tool-registry behaviour 4: one JSON file per tool.
fn export_tools(dir: &str) {
    if let Err(e) = std::fs::create_dir_all(dir) {
        eprintln!("symbiotd: cannot create {dir}: {e}");
        std::process::exit(1);
    }
    let reg = ToolRegistry::new(symbiotd::tools::load());
    let mut n = 0;
    for d in reg.list(None, false) {
        let name = d["name"].as_str().unwrap_or("unnamed");
        let path = format!("{dir}/{name}.json");
        let body = serde_json::to_string_pretty(&d).unwrap_or_default();
        if let Err(e) = std::fs::write(&path, body + "\n") {
            eprintln!("symbiotd: cannot write {path}: {e}");
            std::process::exit(1);
        }
        n += 1;
    }
    println!("wrote {n} tool descriptors to {dir}");
}

/// Feed one network event into the destinations cache and the per-process
/// rollup, so the read tools have something to serve.
///
/// This is the wiring that was missing: both structures were built and
/// tested, and then nothing called them, so every tool that reads them
/// answered zero.
fn observe_network(state: &Arc<Mutex<PipelineState>>, e: &serde_json::Value, now: &str) {
    use symbiotd::destinations::{Observation, Program, Signals};
    use symbiotd::rollup::{Conn as RollupConn, Pid};

    let kind = e["event"]["type"].as_str().unwrap_or("");
    if !["connection", "end"].contains(&kind) {
        return;
    }
    let Some(ip) = e["destination"]["ip"].as_str() else {
        return;
    };
    let process = &e["process"];
    let pid = process["pid"].as_u64().unwrap_or(0) as u32;
    let start = process["start_ms"].as_u64();
    let executable = process["executable"].as_str();
    let hash = process["exe_hash"].as_str();
    let mut g = state.lock().expect("pipeline");
    let bytes_out = e["source"]["bytes"].as_u64().unwrap_or(0);
    let bytes_in = e["destination"]["bytes"].as_u64().unwrap_or(0);
    if kind == "end" {
        g.destinations.add_bytes(ip, bytes_out, bytes_in);
    }
    if kind == "connection" {
        g.destinations.observe(Observation {
            ip,
            now,
            bytes_out,
            bytes_in,
            country: None,
            city: None,
            asn: None,
            as_org: None,
            program: executable.map(|exe| Program {
                executable: exe.to_owned(),
                hash: hash.map(str::to_owned),
            }),
            domain: None,
            signals: Signals::default(),
        });
    }
    // Never invent a reusable process identity or an executable digest.
    let Some(start_ms) = start.filter(|_| pid > 0 && process["identity_available"] == true) else {
        return;
    };
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    let conn = RollupConn {
        pid: Pid { pid, start_ms },
        exe: executable.unwrap_or("unknown executable"),
        exe_hash: hash.unwrap_or(""),
        dest_ip: ip,
        bytes_out,
        bytes_in,
        open: kind == "connection",
        now_ms,
    };
    let dests = std::mem::take(&mut g.destinations);
    g.rollup.on_event(&conn, &dests);
    if kind == "end"
        && symbiotd::identity::read(std::path::Path::new("/proc"), pid)["start_ms"].as_u64()
            != Some(start_ms)
    {
        g.rollup.on_exit(&conn.pid, now_ms);
    }
    g.rollup.fold_expired(now_ms, &dests);
    g.destinations = dests;
}

/// SIGTERM/SIGINT set the flag; the accept loop ends when the listener closes.
fn install_signal_handlers(stopping: Arc<AtomicBool>) {
    install_signals(stopping, None)
}

/// `reload` is set on SIGHUP (process-and-privileges behaviour 6). Taken as a
/// flag rather than a callback because a signal handler may only touch
/// `Atomic`s — doing the reload inside the handler is the classic way to
/// deadlock on an allocator lock the interrupted thread already holds.
fn install_signals(stopping: Arc<AtomicBool>, reload: Option<Arc<AtomicBool>>) {
    extern "C" fn handler(_sig: i32) {
        STOP.store(true, Ordering::SeqCst);
    }
    extern "C" fn hup(_sig: i32) {
        HUP.store(true, Ordering::SeqCst);
    }
    static STOP: AtomicBool = AtomicBool::new(false);
    static HUP: AtomicBool = AtomicBool::new(false);
    extern "C" {
        fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize;
    }
    unsafe {
        signal(15, handler); // SIGTERM
        signal(2, handler); // SIGINT
        signal(1, hup); // SIGHUP
    }
    if let Some(flag) = reload {
        std::thread::spawn(move || loop {
            if HUP.swap(false, Ordering::SeqCst) {
                flag.store(true, Ordering::Relaxed);
            }
            std::thread::sleep(Duration::from_millis(100));
        });
    }
    std::thread::spawn(move || loop {
        if STOP.load(Ordering::SeqCst) {
            // Setting the flag is what ends the accept loop, which is what lets
            // the process exit 0. The forced exit below is the BACKSTOP for a
            // genuinely hung component, not the normal path — an orderly stop
            // must not report code 5.
            stopping.store(true, Ordering::Relaxed);
            std::thread::sleep(runtime::SHUTDOWN_DEADLINE);
            eprintln!(
                "symbiotd: shutdown did not finish within {:?}; forcing exit",
                runtime::SHUTDOWN_DEADLINE
            );
            std::process::exit(runtime::EXIT_SHUTDOWN_HUNG);
        }
        std::thread::sleep(Duration::from_millis(50));
    });
}
