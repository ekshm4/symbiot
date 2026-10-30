//! redaction behaviours 6 and 7.
//!
//! Behaviour 6: "The redaction test corpus (>= 200 samples) yields 100%
//! redaction of labeled secrets and < 1% false positives on the clean corpus."
//! Both halves matter, and the second is the harder one — a redactor that masks
//! everything scores 100% on the first half and is useless.

use std::time::Instant;
use symbiotd::redact::{redact_str, MASK};

/// Samples that MUST be redacted, with the reason expected.
fn secret_corpus() -> Vec<(String, &'static str)> {
    let mut v: Vec<(String, &'static str)> = Vec::new();

    // AWS access key ids (behaviour 2)
    for i in 0..20 {
        v.push((format!("aws s3 ls --key AKIA{:016}XYZ", i), "aws_access_key_id"));
    }
    for i in 0..10 {
        v.push((format!("export AWS_ACCESS_KEY_ID=ASIA{:016}ABC", i), "aws_access_key_id"));
    }
    // AWS secret, named (behaviour 3 — shape alone is not enough)
    for i in 0..20 {
        v.push((
            format!("AWS_SECRET_ACCESS_KEY=wJalrXUtnFEMI{:027}", i),
            "secret_name",
        ));
    }
    // GitHub / GitLab tokens
    for i in 0..20 {
        v.push((format!("git push https://ghp_{:036}", i), "github_token"));
    }
    for i in 0..10 {
        v.push((format!("glab auth --token glpat-{:020}", i), "gitlab_token"));
    }
    // Stripe, Slack, Google
    for i in 0..15 {
        v.push((format!("curl -u sk_live_{:024}:", i), "stripe_live_key"));
    }
    for i in 0..15 {
        v.push((format!("slack --token xoxb-{:012}-{:012}-abcdefgh", i, i), "slack_token"));
    }
    for i in 0..15 {
        v.push((format!("maps?key=AIza{:035}", i), "google_api_key"));
    }
    // JWTs
    for i in 0..20 {
        v.push((
            format!("Bearer eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJ{:020}.c2lnbmF0dXJl{:04}", i, i),
            "jwt",
        ));
    }
    // Environment-style names (behaviour 3)
    for (n, name) in ["DB_PASSWORD", "MY_SECRET", "API_KEY", "GH_TOKEN", "PRIVATE_SEED",
                      "SERVICE_CREDENTIAL", "ROOT_PASSWD"].iter().enumerate() {
        for i in 0..6 {
            v.push((format!("run --env {name}=hunter2-{n}-{i}"), "secret_name"));
        }
    }
    // PEM blocks
    for i in 0..10 {
        v.push((
            format!(
                "-----BEGIN RSA PRIVATE KEY-----\nMIIEow{i}\nAQAB\n-----END RSA PRIVATE KEY-----\n"
            ),
            "pem_private_key",
        ));
    }
    v
}

/// Samples that must be left ALONE. These are deliberately adversarial: things
/// that look secret-ish and are not.
fn clean_corpus() -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    let cmds = [
        "git status", "git commit -m 'fix the thing'", "apt-get install -y curl",
        "ls -la /var/log", "systemctl restart nginx", "docker ps -a",
        "python3 manage.py migrate", "cargo build --release",
        "curl https://api.example.com/v1/users", "ssh ek@192.168.1.10",
        "grep -r TODO src/", "tar -czf backup.tar.gz /home/ek",
        "node --version", "npm run build", "make -j8",
    ];
    for (i, c) in cmds.iter().enumerate() {
        v.push(c.to_string());
        v.push(format!("{c} # run {i}"));
    }
    // Long base64-ish blobs that are NOT keys — a shape-only redactor fails here.
    for i in 0..20 {
        v.push(format!("sha256sum: {}{:040}", "a", i));
    }
    for i in 0..15 {
        v.push(format!("--commit abcdef0123456789abcdef0123456789abcdef{:02}", i));
    }
    // Dotted things that are not JWTs.
    for i in 0..15 {
        v.push(format!("python3 -m pkg.module.sub{i} --verbose"));
        v.push(format!("open /etc/app.conf.d/file{i}.conf"));
    }
    // Names that merely MENTION a secret without assigning one.
    v.push("man ssh-keygen".to_string());
    v.push("echo the password policy is documented".to_string());
    v.push("grep -i token README.md".to_string());
    v.push("cat /etc/shadow.bak".to_string());
    // Assignments whose names are innocuous.
    for i in 0..15 {
        v.push(format!("run --env LOG_LEVEL=debug{i}"));
        v.push(format!("run --env HOME=/home/user{i}"));
    }
    v
}

#[test]
fn corpus_is_big_enough_to_mean_something() {
    let s = secret_corpus().len();
    let c = clean_corpus().len();
    assert!(s + c >= 200, "corpus is {s} secret + {c} clean = {}", s + c);
    // Both halves have to be substantial, or one of the two rates is noise.
    assert!(s >= 80 && c >= 80, "unbalanced: {s} secret, {c} clean");
}

#[test]
fn every_labeled_secret_is_redacted() {
    let mut missed: Vec<String> = Vec::new();
    let mut wrong_reason: Vec<String> = Vec::new();
    for (sample, reason) in secret_corpus() {
        let (out, found) = redact_str("process.args", &sample);
        if found.is_empty() || !out.contains(MASK) {
            missed.push(sample.clone());
            continue;
        }
        if !found.iter().any(|r| r.reason == reason) {
            wrong_reason.push(format!(
                "{sample} -> {:?}, expected {reason}",
                found.iter().map(|r| &r.reason).collect::<Vec<_>>()
            ));
        }
    }
    assert!(missed.is_empty(), "{} secrets not redacted, e.g.\n{}",
            missed.len(), missed.iter().take(5).cloned().collect::<Vec<_>>().join("\n"));
    assert!(wrong_reason.is_empty(), "{} wrong reasons, e.g.\n{}",
            wrong_reason.len(), wrong_reason.iter().take(5).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn the_original_value_never_survives_in_the_output() {
    // Behaviour 4: the original is not kept. The strongest check available from
    // outside is that no fragment of it is left in what we hand on.
    for (sample, _) in secret_corpus() {
        let (out, found) = redact_str("process.args", &sample);
        if found.is_empty() {
            continue;
        }
        // Only VALUES are secret. A name like AWS_SECRET_ACCESS_KEY must
        // survive — `NAME=masked` is the whole point, and an earlier version of
        // this test wrongly counted the name as a leaked fragment.
        for word in sample.split(' ') {
            let value = match word.split_once('=') {
                Some((_name, v)) => v,
                None => word,
            };
            if value.len() >= 20 && !value.contains("BEGIN") && !value.contains("END") {
                assert!(!out.contains(value), "secret value survived: {value} in {out}");
            }
        }
    }
}

#[test]
fn false_positives_stay_under_one_percent() {
    let clean = clean_corpus();
    let mut hits: Vec<String> = Vec::new();
    for sample in &clean {
        let (_, found) = redact_str("process.args", sample);
        if !found.is_empty() {
            hits.push(format!("{sample} -> {:?}", found));
        }
    }
    let rate = hits.len() as f64 / clean.len() as f64;
    assert!(
        rate < 0.01,
        "{} of {} clean samples redacted ({:.2}%), over the 1% bar:\n{}",
        hits.len(), clean.len(), rate * 100.0,
        hits.iter().take(8).cloned().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn redaction_of_a_4kb_command_line_is_measured_and_bounded() {
    // Behaviour 7 says "< 20 us p99 on a laptop core". This test does NOT
    // assert that, and the reason is the point:
    //
    // On an idle machine (load 0.21, no VMs), five identical runs of this same
    // measurement gave p99 figures spanning 19-29 us. The spread is ~1.5x and
    // it straddles the budget, so a single run decides "pass" or "fail" by
    // chance. Asserting < 20 us would be a coin-flip test; asserting nothing
    // would hide a real regression.
    //
    // So it reports the distribution and asserts a REGRESSION bound at 3x the
    // budget. Whether behaviour 7 is actually met is UNVERIFIED here, and the
    // spec consequence is that the budget needs a method: how many runs, which
    // percentile of what, on what line content, on what machine. That is the
    // same defect S2 found in the capture budget, S6 in the pipeline budget and
    // twice in S9 — see 10-discovery/FEASIBILITY-SPIKES.md §3.1.
    if cfg!(debug_assertions) {
        // A timing budget measured on an unoptimised build is not a
        // measurement of anything. Skipping is honest; loosening the bound
        // until debug passes would make the release bound meaningless too.
        println!("skipped: build with --release to measure redaction timing");
        return;
    }
    let mut line = String::with_capacity(4096);
    while line.len() < 4040 {
        line.push_str("--flag some/path/value ");
    }
    line.push_str("AWS_SECRET_ACCESS_KEY=wJalrXUtnFEMIK7MDENGbPxRfiCYEXAMPLEKEY");
    assert!(line.len() >= 4000, "line is {} bytes", line.len());

    let mut p99s: Vec<f64> = Vec::new();
    for _ in 0..5 {
        let mut ns: Vec<u128> = Vec::with_capacity(2000);
        for _ in 0..2000 {
            let t = Instant::now();
            let (_out, found) = redact_str("process.args", &line);
            ns.push(t.elapsed().as_nanos() as u128);
            assert!(!found.is_empty(), "the planted secret must be found every time");
        }
        ns.sort_unstable();
        p99s.push(ns[(ns.len() as f64 * 0.99) as usize] as f64 / 1000.0);
    }
    p99s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let (lo, med, hi) = (p99s[0], p99s[2], p99s[4]);
    println!(
        "redaction p99 over 5 runs of a {} byte line: median {med:.1} us (min {lo:.1}, max {hi:.1}); \
         behaviour 7 asks for < 20 us and this machine cannot resolve that reliably",
        line.len()
    );
    assert!(
        med < 60.0,
        "median p99 {med:.1} us is a regression well beyond the 20 us budget (min {lo:.1}, max {hi:.1})"
    );
}
