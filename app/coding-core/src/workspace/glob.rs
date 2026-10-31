//! The glob subset the workspace rules need.
//!
//! Hand-written rather than a crate, because what is needed is small and
//! exactly specified: `workspace-schema.md` uses `**`, `*` and literals, and
//! nothing else. A general glob library would bring character classes,
//! brace expansion and `!` negation — none of which appears in the contract,
//! and each of which is another way for a deny rule to mean something other
//! than it reads.
//!
//! `*` never crosses a `/`. `**` crosses any number of them, including none,
//! so `**/.env` matches `.env` at the root as well as `a/b/.env` — which is
//! the behaviour the deny list depends on.

/// Does `pattern` match this `/`-separated relative path?
pub fn matches(pattern: &str, path: &str) -> bool {
    let p: Vec<&str> = pattern.split('/').collect();
    let s: Vec<&str> = path.split('/').collect();
    segments(&p, &s)
}

fn segments(pattern: &[&str], path: &[&str]) -> bool {
    match pattern.first() {
        // Pattern exhausted: a match only if the path is too.
        None => path.is_empty(),
        Some(&"**") => {
            // `**` matches zero or more segments, so try every split. Zero
            // first: `**/.env` must match `.env`.
            for take in 0..=path.len() {
                if segments(&pattern[1..], &path[take..]) {
                    return true;
                }
            }
            false
        }
        Some(seg) => match path.first() {
            None => false,
            Some(here) => one(seg, here) && segments(&pattern[1..], &path[1..]),
        },
    }
}

/// One segment, where `*` matches any run of characters within it.
fn one(pattern: &str, s: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = s.chars().collect();
    // Classic two-pointer wildcard match with backtracking on the last `*`,
    // which is linear in practice and cannot blow up on a hostile pattern.
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star, mut mark) = (usize::MAX, 0usize);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == '?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star = pi;
            mark = ti;
            pi += 1;
        } else if star != usize::MAX {
            pi = star + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_star_does_not_cross_a_slash() {
        assert!(matches("src/*.rs", "src/main.rs"));
        assert!(!matches("src/*.rs", "src/a/main.rs"), "* stays in one segment");
        assert!(matches("*.pem", "server.pem"));
        assert!(!matches("*.pem", "certs/server.pem"));
    }

    #[test]
    fn a_double_star_matches_no_segments_as_well_as_many() {
        // The deny list depends on this: `**/.env` has to catch `.env` at
        // the root, which is exactly where it usually is.
        assert!(matches("**/.env", ".env"));
        assert!(matches("**/.env", "a/.env"));
        assert!(matches("**/.env", "a/b/c/.env"));
        assert!(matches("**", "anything/at/all"));
        assert!(matches("**", "x"));
    }

    #[test]
    fn the_schema_s_own_patterns_catch_what_they_name() {
        for (pattern, path) in [
            ("**/*.pem", "certs/server.pem"),
            ("**/*.key", "deploy.key"),
            ("**/id_*", ".ssh/id_ed25519"),
            ("**/id_*", "id_rsa"),
            (".env.*", ".env.production"),
            (".git/**", ".git/config"),
            ("node_modules/**", "node_modules/left-pad/index.js"),
        ] {
            assert!(matches(pattern, path), "{pattern} should match {path}");
        }
    }

    #[test]
    fn it_does_not_match_what_it_does_not_name() {
        for (pattern, path) in [
            ("**/*.key", "keyboard.rs"),
            ("**/id_*", "src/identity.rs"),
            (".env.*", "environment.ts"),
            (".git/**", "gitignore"),
            ("src/**", "tests/a.rs"),
        ] {
            assert!(!matches(pattern, path), "{pattern} should NOT match {path}");
        }
    }

    #[test]
    fn a_pathological_pattern_does_not_hang() {
        // A deny rule comes from a config file, and a config file is input.
        let started = std::time::Instant::now();
        assert!(!matches("*a*a*a*a*a*a*a*b", &"a".repeat(64)));
        assert!(started.elapsed().as_millis() < 100);
    }
}
