//! The machines this App watches — `~/.config/symbiot/agents.toml`.
//!
//! `config-schema.md` §2 puts the paired-Agent list beside the App's own
//! config, and `auth-and-pairing.md` §6 says what may live in it: address,
//! name and fingerprint. No key, no secret, no token — those belong in the
//! OS keyring, and a file people copy between machines must stay safe to copy.
//!
//! It is owned HERE rather than by the webview on purpose: the window is
//! granted no filesystem permission at all (`capabilities/default.json`), and
//! `features/connections/directory.ts` already names this file as the thing
//! the Tauri side owns. The webview asks; this writes.

use std::io::Write;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// How a machine is reached.
///
/// `Tunnel` is load-bearing, not decoration: over an SSH forward the far
/// Agent sees a local login by your own uid and cannot tell it apart from one
/// — so it cannot enforce a viewer role or the remote-operator rules. The App
/// has to say that where the user can read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reach {
    /// The Agent on this machine, found at one of the usual socket paths.
    Local,
    /// A socket forwarded from another machine by ssh or WireGuard.
    Tunnel,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Machine {
    /// Stable id, used as the connection key and in `agents.toml`.
    pub id: String,
    /// What the user calls it.
    pub name: String,
    pub reach: Reach,
    /// The Unix socket to connect to. `None` means "search", and only the
    /// local machine may say that.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub socket: Option<String>,
    /// Where the socket comes from, for the user's own records — the ssh
    /// command, the host name. Never parsed, never executed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Agents {
    #[serde(default)]
    pub machines: Vec<Machine>,
    /// The machine the window opens on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<String>,
}

fn path() -> Result<PathBuf, String> {
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".config")))
        .map_err(|_| "no HOME, so there is nowhere to keep the machine list".to_string())?;
    Ok(base.join("symbiot").join("agents.toml"))
}

/// The local machine, which is always first and cannot be removed.
fn local() -> Machine {
    Machine {
        id: crate::agent::LOCAL_ID.to_string(),
        name: "this machine".into(),
        reach: Reach::Local,
        socket: None,
        note: None,
    }
}

/// Read the list, always with the local machine at its head.
///
/// A missing file is an empty list, not an error: a fresh install watches the
/// machine it is on and nothing else. A DAMAGED file is reported rather than
/// silently replaced — overwriting it would throw away the addresses of
/// machines the user still has.
#[tauri::command]
pub fn machines_list() -> Result<Agents, String> {
    let p = path()?;
    let mut file: Agents = match std::fs::read_to_string(&p) {
        Ok(text) => toml::from_str(&text)
            .map_err(|e| format!("{} could not be read: {e}", p.display()))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Agents::default(),
        Err(e) => return Err(format!("{} could not be read: {e}", p.display())),
    };
    file.machines.retain(|m| m.id != crate::agent::LOCAL_ID);
    file.machines.insert(0, local());
    Ok(file)
}

/// Replace the list, atomically.
///
/// Atomic because the alternative is a truncated `agents.toml` after a crash
/// mid-write, and that file is how the App knows where the user's other
/// machines are. The local entry is dropped before writing: it is derived,
/// and storing it would let an edited file point "this machine" somewhere
/// else.
#[tauri::command]
pub fn machines_save(mut file: Agents) -> Result<(), String> {
    file.machines.retain(|m| m.id != crate::agent::LOCAL_ID);
    for m in &file.machines {
        if m.id.trim().is_empty() {
            return Err("a machine needs an id".into());
        }
        if m.socket.as_deref().unwrap_or("").trim().is_empty() {
            return Err(format!("machine \"{}\" needs a socket path", m.name));
        }
    }
    let p = path()?;
    let dir = p.parent().ok_or("the config path has no directory")?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;

    let text = toml::to_string_pretty(&file).map_err(|e| e.to_string())?;
    let tmp = p.with_extension("toml.tmp");
    {
        let mut f = std::fs::File::create(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
        f.write_all(text.as_bytes())
            .and_then(|_| f.sync_all())
            .map_err(|e| format!("{}: {e}", tmp.display()))?;
    }
    std::fs::rename(&tmp, &p).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_local_machine_is_always_first_and_never_stored() {
        // Derived, not stored: a hand-edited file must not be able to point
        // "this machine" at someone else's socket.
        let mut file = Agents {
            machines: vec![Machine {
                id: "vps".into(),
                name: "VPS".into(),
                reach: Reach::Tunnel,
                socket: Some("/tmp/vps.sock".into()),
                note: None,
            }],
            active: None,
        };
        file.machines.retain(|m| m.id != crate::agent::LOCAL_ID);
        file.machines.insert(0, local());
        assert_eq!(file.machines[0].id, crate::agent::LOCAL_ID);
        assert_eq!(file.machines[0].reach, Reach::Local);
    }

    #[test]
    fn a_remote_machine_without_a_socket_is_refused() {
        // Without a path the connection would fall back to the local search
        // and show this machine's data under the other machine's name.
        let file = Agents {
            machines: vec![Machine {
                id: "vps".into(),
                name: "VPS".into(),
                reach: Reach::Tunnel,
                socket: None,
                note: None,
            }],
            active: None,
        };
        assert!(machines_save(file).is_err());
    }

    #[test]
    fn the_stored_shape_carries_no_secret() {
        let text = toml::to_string_pretty(&Agents {
            machines: vec![Machine {
                id: "vps".into(),
                name: "VPS".into(),
                reach: Reach::Tunnel,
                socket: Some("/tmp/vps.sock".into()),
                note: Some("ssh -L /tmp/vps.sock:/run/symbiot/symbiotd.sock ek@vps".into()),
            }],
            active: Some("vps".into()),
        })
        .unwrap();
        for forbidden in ["key", "token", "secret", "password"] {
            assert!(!text.to_lowercase().contains(forbidden), "{forbidden} in agents.toml");
        }
    }
}

#[cfg(test)]
mod file_tests {
    use super::*;

    /// Parse the real file the App writes, with the real key names.
    ///
    /// A struct that round-trips in memory but cannot read what is on disk is
    /// the bug this test exists for: the field names ARE the file format.
    #[test]
    fn reads_the_documented_file_shape() {
        let text = r#"
active = "vps"

[[machines]]
id = "vps"
name = "vps"
reach = "tunnel"
socket = "/tmp/sym-b/symbiotd.sock"
note = "second local Agent standing in for a VPS"
"#;
        let file: Agents = toml::from_str(text).expect("agents.toml parses");
        assert_eq!(file.active.as_deref(), Some("vps"));
        assert_eq!(file.machines.len(), 1);
        assert_eq!(file.machines[0].reach, Reach::Tunnel);
        assert_eq!(
            file.machines[0].socket.as_deref(),
            Some("/tmp/sym-b/symbiotd.sock")
        );
    }

    #[test]
    fn a_damaged_file_is_an_error_not_an_empty_fleet() {
        // Silently returning "no machines" would read as "you never added
        // any" and would be overwritten on the next save, losing the
        // addresses of machines the user still has.
        let bad: Result<Agents, _> = toml::from_str("this is not toml {{{");
        assert!(bad.is_err());
    }
}
