//! The folder the coding agent may work in — `workspace-schema.md` §1.
//!
//! Two questions, asked of every path before anything happens to it: may the
//! agent READ this, and may it WRITE this. They are separate because the
//! answers differ — `.git/**` is readable and not writable, `.env` is
//! neither — and because a single "allowed" would have to pick one.
//!
//! The deny list is not advice. `workspace-schema.md`: "Deny paths are never
//! read into model context and never written by the agent. The user can still
//! open them manually." A `.env` the agent never reads cannot end up in a
//! prompt, which is the only reliable way to keep it out of one.

use std::path::{Component, Path, PathBuf};

pub mod glob;

/// Always denied, whatever the workspace says. The schema's list, plus the
/// shapes that mean the same thing.
pub const ALWAYS_DENY: [&str; 9] = [
    ".env",
    ".env.*",
    "**/.env",
    "**/.env.*",
    "**/*.pem",
    "**/*.key",
    "**/id_*",
    "**/*.p12",
    "**/.npmrc",
];

/// Denied for WRITING only: the agent may read git's own files to understand
/// history, and may not rewrite them behind the user's back.
pub const DENY_WRITE: [&str; 2] = [".git/**", ".git"];

/// Never worth reading and never worth editing: build output and vendored
/// dependencies. Not a security boundary — a size one.
pub const DEFAULT_IGNORE: [&str; 8] = [
    "node_modules/**", "target/**", ".venv/**", "dist/**",
    "build/**", ".next/**", "__pycache__/**", ".git/objects/**",
];

#[derive(Debug, Clone)]
pub struct Workspace {
    pub root: PathBuf,
    /// Relative globs the agent may write. `["**"]` by default.
    pub allow: Vec<String>,
    /// On top of `ALWAYS_DENY`, never instead of it.
    pub deny: Vec<String>,
    pub ignore: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// Resolved to somewhere outside the workspace root.
    Outside,
    /// On a deny list — a key, a `.env`, git's own files for a write.
    Denied,
    /// Not matched by any allow glob.
    NotAllowed,
    /// Ignored: build output, vendored code.
    Ignored,
}

impl Refusal {
    /// What to tell the person, in their terms. The agent repeats this, so it
    /// has to be a sentence rather than a code.
    pub fn plain(self, path: &Path) -> String {
        let p = path.display();
        match self {
            Refusal::Outside => format!("{p} is outside this workspace."),
            Refusal::Denied => format!(
                "{p} is on the protected list — keys, .env files and git's own files \
                 are never read or changed by the agent. You can still open it yourself."
            ),
            Refusal::NotAllowed => format!("{p} is not in this workspace's allowed paths."),
            Refusal::Ignored => format!("{p} is ignored (build output or vendored code)."),
        }
    }
}

impl Workspace {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            allow: vec!["**".into()],
            deny: Vec::new(),
            ignore: DEFAULT_IGNORE.iter().map(|s| s.to_string()).collect(),
        }
    }

    /// The path relative to the root, with every `..` already resolved.
    ///
    /// Lexical rather than `canonicalize`, on purpose: a file the agent is
    /// about to CREATE does not exist yet, so canonicalize would fail on
    /// exactly the paths a write needs checking. Symlinks are handled
    /// separately, by `resolve`.
    fn relative(&self, path: &Path) -> Result<PathBuf, Refusal> {
        let joined = if path.is_absolute() { path.to_path_buf() } else { self.root.join(path) };
        let mut out = PathBuf::new();
        for c in joined.components() {
            match c {
                Component::ParentDir => {
                    if !out.pop() {
                        return Err(Refusal::Outside);
                    }
                }
                Component::CurDir => {}
                other => out.push(other.as_os_str()),
            }
        }
        out.strip_prefix(&self.root).map(Path::to_path_buf).map_err(|_| Refusal::Outside)
    }

    /// Resolve symlinks before deciding.
    ///
    /// A symlink inside the workspace pointing at `~/.ssh/id_ed25519` would
    /// otherwise pass every check above: the path is inside, the name does
    /// not match a deny glob, and the read follows the link. This is the one
    /// check that has to touch the filesystem.
    pub fn resolve(&self, path: &Path) -> Result<PathBuf, Refusal> {
        let rel = self.relative(path)?;
        let full = self.root.join(&rel);
        // The deepest existing ancestor is what can be canonicalized; the
        // rest does not exist yet, which is fine for a write.
        let mut existing = full.clone();
        let mut tail = Vec::new();
        while !existing.exists() {
            let Some(name) = existing.file_name().map(|n| n.to_os_string()) else {
                return Err(Refusal::Outside);
            };
            tail.push(name);
            if !existing.pop() {
                return Err(Refusal::Outside);
            }
        }
        let mut real = existing.canonicalize().map_err(|_| Refusal::Outside)?;
        for name in tail.into_iter().rev() {
            real.push(name);
        }
        let root_real = self.root.canonicalize().map_err(|_| Refusal::Outside)?;
        if !real.starts_with(&root_real) {
            // A symlink out of the workspace. The path looked fine; where it
            // points did not.
            return Err(Refusal::Outside);
        }
        real.strip_prefix(&root_real).map(Path::to_path_buf).map_err(|_| Refusal::Outside)
    }

    fn matches_any(rel: &Path, globs: &[String]) -> bool {
        let s = rel.to_string_lossy().replace('\\', "/");
        globs.iter().any(|g| glob::matches(g, &s))
    }

    fn denied(&self, rel: &Path) -> bool {
        let always: Vec<String> = ALWAYS_DENY.iter().map(|s| s.to_string()).collect();
        Self::matches_any(rel, &always) || Self::matches_any(rel, &self.deny)
    }

    /// May the agent read this into its context?
    pub fn may_read(&self, path: &Path) -> Result<PathBuf, Refusal> {
        let rel = self.resolve(path)?;
        if self.denied(&rel) {
            return Err(Refusal::Denied);
        }
        if Self::matches_any(&rel, &self.ignore) {
            return Err(Refusal::Ignored);
        }
        Ok(rel)
    }

    /// May the agent propose a change to this?
    pub fn may_write(&self, path: &Path) -> Result<PathBuf, Refusal> {
        let rel = self.may_read(path)?;
        let deny_write: Vec<String> = DENY_WRITE.iter().map(|s| s.to_string()).collect();
        if Self::matches_any(&rel, &deny_write) {
            return Err(Refusal::Denied);
        }
        if !Self::matches_any(&rel, &self.allow) {
            return Err(Refusal::NotAllowed);
        }
        Ok(rel)
    }

    /// The deny globs to hand the sandbox, as paths under the root.
    ///
    /// The sandbox empties these so a command cannot read them either — the
    /// checks above govern the agent's own tools, and a shell command is not
    /// one of its tools.
    pub fn sandbox_deny(&self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for name in [".env", ".env.local", ".env.production", ".npmrc"] {
            let p = self.root.join(name);
            if p.exists() {
                out.push(p);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn workspace(name: &str) -> (Workspace, Fixture) {
        let root = std::env::temp_dir()
            .join(format!("symbiot-ws-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::create_dir_all(root.join(".git")).unwrap();
        std::fs::create_dir_all(root.join("node_modules/left-pad")).unwrap();
        std::fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();
        std::fs::write(root.join(".env"), "API_KEY=sk-secret").unwrap();
        std::fs::write(root.join("deploy.key"), "PRIVATE").unwrap();
        std::fs::write(root.join(".git/config"), "[core]").unwrap();
        std::fs::write(root.join("node_modules/left-pad/index.js"), "x").unwrap();
        (Workspace::new(&root), Fixture(root))
    }

    #[test]
    fn ordinary_source_can_be_read_and_written() {
        let (ws, _f) = workspace("ok");
        assert!(ws.may_read(Path::new("src/main.rs")).is_ok());
        assert!(ws.may_write(Path::new("src/main.rs")).is_ok());
        // And a file that does not exist yet is writable, or nothing could
        // ever be created.
        assert!(ws.may_write(Path::new("src/new.rs")).is_ok());
    }

    #[test]
    fn secrets_are_neither_read_nor_written() {
        // Not read is the important half: a `.env` the agent never reads
        // cannot end up in a prompt, and that is the only reliable way to
        // keep it out of one.
        let (ws, _f) = workspace("secrets");
        for p in [".env", "deploy.key"] {
            assert_eq!(ws.may_read(Path::new(p)), Err(Refusal::Denied), "{p} was readable");
            assert_eq!(ws.may_write(Path::new(p)), Err(Refusal::Denied), "{p} was writable");
        }
    }

    #[test]
    fn git_is_readable_and_not_writable() {
        let (ws, _f) = workspace("git");
        assert!(ws.may_read(Path::new(".git/config")).is_ok(), "history is worth reading");
        assert_eq!(ws.may_write(Path::new(".git/config")), Err(Refusal::Denied));
    }

    #[test]
    fn nothing_escapes_the_workspace() {
        let (ws, _f) = workspace("escape");
        for p in ["../outside.txt", "../../etc/passwd", "/etc/passwd",
                  "src/../../outside", "src/./../../x"] {
            assert_eq!(ws.may_read(Path::new(p)), Err(Refusal::Outside), "{p} escaped");
        }
    }

    #[test]
    fn a_symlink_out_of_the_workspace_is_refused() {
        // The path is inside, the name matches no deny glob, and a read would
        // follow the link. Only resolving it catches this.
        let (ws, _f) = workspace("symlink");
        let target = std::env::temp_dir().join(format!("symbiot-outside-{}", std::process::id()));
        std::fs::write(&target, "secret elsewhere").unwrap();
        let link = ws.root.join("src/innocent.txt");
        std::os::unix::fs::symlink(&target, &link).unwrap();

        assert_eq!(ws.may_read(Path::new("src/innocent.txt")), Err(Refusal::Outside));
        let _ = std::fs::remove_file(&target);
    }

    #[test]
    fn build_output_is_ignored_rather_than_denied() {
        // A different refusal with a different sentence: node_modules is not
        // a secret, it is noise, and telling someone it is "protected" would
        // be wrong.
        let (ws, _f) = workspace("ignore");
        assert_eq!(
            ws.may_read(Path::new("node_modules/left-pad/index.js")),
            Err(Refusal::Ignored),
        );
        assert!(Refusal::Ignored.plain(Path::new("node_modules/x")).contains("ignored"));
        assert!(Refusal::Denied.plain(Path::new(".env")).contains("open it yourself"));
    }

    #[test]
    fn an_allow_list_narrows_writing_without_narrowing_reading() {
        let (mut ws, _f) = workspace("allow");
        ws.allow = vec!["src/**".into()];
        assert!(ws.may_write(Path::new("src/main.rs")).is_ok());
        assert_eq!(ws.may_write(Path::new("README.md")), Err(Refusal::NotAllowed));
        // Reading is not narrowed by the allow list: understanding the
        // project needs more than the part being edited.
        assert!(ws.may_read(Path::new("README.md")).is_ok());
    }

    #[test]
    fn an_extra_deny_adds_to_the_always_list_and_cannot_replace_it() {
        let (mut ws, _f) = workspace("extra");
        ws.deny = vec!["secrets/**".into()];
        assert_eq!(ws.may_read(Path::new("secrets/anything")), Err(Refusal::Denied));
        // .env is still denied although the caller's list does not mention it.
        assert_eq!(ws.may_read(Path::new(".env")), Err(Refusal::Denied));
    }

    #[test]
    fn the_sandbox_is_told_about_the_secrets_it_should_empty() {
        // The checks above govern the agent's TOOLS. A shell command is not
        // one of them, so the sandbox has to be told separately.
        let (ws, _f) = workspace("sbx");
        let deny = ws.sandbox_deny();
        assert!(deny.iter().any(|p| p.ends_with(".env")));
    }
}
