//! Encrypted SSH stdio transport to a fixed Agent relay command. No forwarded
//! TCP port, remote arbitrary command field or password storage is introduced.
use serde::{Deserialize, Serialize};
#[cfg(unix)]
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    os::unix::{fs::DirBuilderExt, net::UnixListener},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, Mutex,
    },
    time::{Duration, Instant},
};
const RELAY: &str = "/usr/lib/symbiot-gpt/symbiotd --relay";
const WINDOWS_RELAY: &str = r"C:\ProgramData\Symbiot\bin\symbiotd-windows.exe --relay";
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AgentPlatform {
    #[default]
    Linux,
    Windows,
}
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SshTarget {
    pub host: String,
    pub user: String,
    pub port: u16,
    #[serde(default)]
    pub platform: AgentPlatform,
}
impl SshTarget {
    pub fn platform_name(&self) -> &'static str {
        match self.platform {
            AgentPlatform::Linux => "linux",
            AgentPlatform::Windows => "windows",
        }
    }
    pub fn relay_command(&self) -> &'static str {
        match self.platform {
            AgentPlatform::Linux => RELAY,
            AgentPlatform::Windows => WINDOWS_RELAY,
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.host.is_empty()
            || self.host.len() > 253
            || self.host.starts_with('-')
            || !self
                .host
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-:".contains(&b))
        {
            return Err("Enter a hostname or IP address".into());
        }
        if self.user.is_empty()
            || self.user.len() > 64
            || self.user.starts_with('-')
            || !self
                .user
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        {
            return Err("Enter the SSH account name".into());
        }
        if self.port == 0 {
            return Err("SSH port must be 1–65535".into());
        }
        Ok(())
    }
    pub fn label(&self) -> String {
        format!("{}@{}:{}", self.user, self.host, self.port)
    }
    pub(crate) fn args(&self, remote_command: &str) -> Vec<String> {
        vec![
            "-F".into(),
            if cfg!(windows) { "NUL" } else { "/dev/null" }.into(),
            "-T".into(),
            "-o".into(),
            "BatchMode=yes".into(),
            "-o".into(),
            "StrictHostKeyChecking=yes".into(),
            "-o".into(),
            "UpdateHostKeys=no".into(),
            "-o".into(),
            "ClearAllForwardings=yes".into(),
            "-o".into(),
            "ConnectTimeout=10".into(),
            "-o".into(),
            "ServerAliveInterval=15".into(),
            "-o".into(),
            "ServerAliveCountMax=2".into(),
            "-o".into(),
            "ForwardAgent=no".into(),
            "-p".into(),
            self.port.to_string(),
            "-l".into(),
            self.user.clone(),
            "--".into(),
            self.host.clone(),
            remote_command.into(),
        ]
    }
    /// Human interactive shell. Host and account still pass the same strict
    /// validation and OpenSSH trust settings as the fixed relays.
    pub(crate) fn shell_args(&self) -> Vec<String> {
        let mut args=self.args("/bin/bash -l");
        if let Some(flag)=args.iter_mut().find(|v|v.as_str()=="-T") {*flag="-tt".into();}
        args
    }
}
#[cfg(unix)]
fn pump(mut from: impl Read, mut to: impl Write) -> std::io::Result<()> {
    let mut buffer = [0u8; 8192];
    loop {
        let n = match from.read(&mut buffer) {
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            result => result?,
        };
        if n == 0 {
            return Ok(());
        }
        to.write_all(&buffer[..n])?;
        to.flush()?;
    }
}
#[cfg(unix)]
pub struct Tunnel {
    child: Child,
    directory: PathBuf,
    pub socket: PathBuf,
    errors: Arc<Mutex<Vec<u8>>>,
    stopped: Arc<AtomicBool>,
}
#[cfg(unix)]
impl Drop for Tunnel {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Relaxed);
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_file(&self.socket);
        let _ = fs::remove_dir(&self.directory);
    }
}
#[cfg(unix)]
impl Tunnel {
    pub fn diagnostics(&self) -> String {
        self.errors
            .lock()
            .map(|v| {
                String::from_utf8_lossy(&v)
                    .chars()
                    .filter(|c| !c.is_control() || *c == '\n')
                    .collect()
            })
            .unwrap_or_default()
    }
    pub fn start(target: &SshTarget) -> Result<Self, String> {
        Self::start_with(target, Path::new("ssh"), target.relay_command())
    }
    fn start_with(
        target: &SshTarget,
        program: &Path,
        remote_command: &str,
    ) -> Result<Self, String> {
        target.validate()?;
        let base = std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let mut nonce = [0u8; 12];
        fs::File::open("/dev/urandom")
            .and_then(|mut f| f.read_exact(&mut nonce))
            .map_err(|e| e.to_string())?;
        let nonce: String = nonce.iter().map(|b| format!("{b:02x}")).collect();
        let directory = base.join(format!("symbiot-gpt-ssh-{nonce}"));
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&directory)
            .map_err(|e| e.to_string())?;
        let socket = directory.join("agent.sock");
        if socket.as_os_str().len() > 100 {
            let _ = fs::remove_dir(&directory);
            return Err("Runtime directory is too long for a private Agent socket".into());
        }
        let mut child = match Command::new(program)
            .args(target.args(remote_command))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(c) => c,
            Err(e) => {
                let _ = fs::remove_dir(&directory);
                return Err(format!("Cannot start system OpenSSH: {e}"));
            }
        };
        let mut stdin = child.stdin.take().expect("piped stdin");
        let stdout = child.stdout.take().expect("piped stdout");
        let mut stderr = child.stderr.take().expect("piped stderr");
        let errors = Arc::new(Mutex::new(Vec::new()));
        let diagnostic = errors.clone();
        std::thread::spawn(move || {
            let mut b = [0u8; 1024];
            while let Ok(n) = stderr.read(&mut b) {
                if n == 0 {
                    break;
                }
                if let Ok(mut out) = diagnostic.lock() {
                    let remaining = 4096usize.saturating_sub(out.len());
                    out.extend_from_slice(&b[..n.min(remaining)]);
                }
            }
        });
        let tunnel = Self {
            child,
            directory,
            socket,
            errors,
            stopped: Arc::new(AtomicBool::new(false)),
        };
        // Require an authenticated remote relay connected to its actual Unix socket
        // before publishing the local socket. Shell banners are not RPC responses.
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut ready = String::new();
            let result = reader.by_ref().take(256).read_line(&mut ready);
            let _ = tx.send((result, ready, reader));
        });
        let mut reader = match rx.recv_timeout(Duration::from_secs(20)) {
            Ok((Ok(_), ready, reader)) if ready == "SYMBIOT_RELAY_READY\n" => reader,
            _ => {
                std::thread::sleep(Duration::from_millis(20));
                return Err(format!("SSH could not start the Agent relay. {} Verify the host fingerprint and key login in your terminal, and install symbiot-gpt-agent on that computer. The SSH account needs symbiot-gpt group access.",tunnel.diagnostics()));
            }
        };
        let listener = UnixListener::bind(&tunnel.socket).map_err(|e| e.to_string())?;
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&tunnel.socket, fs::Permissions::from_mode(0o600))
            .map_err(|e| e.to_string())?;
        let stopped = tunnel.stopped.clone();
        std::thread::spawn(move || {
            let started = Instant::now();
            let mut stream = loop {
                if stopped.load(Ordering::Relaxed) || started.elapsed() > Duration::from_secs(30) {
                    return;
                }
                match listener.accept() {
                    Ok((s, _)) => break s,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(10))
                    }
                    Err(_) => return,
                }
            };
            let Ok(mut input) = stream.try_clone() else {
                return;
            };
            std::thread::spawn(move || {
                let _ = pump(&mut input, &mut stdin);
                let _ = input.shutdown(std::net::Shutdown::Both);
            });
            let _ = pump(&mut reader, &mut stream);
            let _ = stream.shutdown(std::net::Shutdown::Both);
        });
        Ok(tunnel)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interactive_shell_keeps_strict_host_verification_and_fixed_command() {
        let target=SshTarget{host:"example.test".into(),user:"symbiot".into(),port:2222,platform:AgentPlatform::Linux};
        let args=target.shell_args();
        assert!(args.iter().any(|v|v=="-tt"));
        assert!(!args.iter().any(|v|v=="-T"));
        assert!(args.iter().any(|v|v=="StrictHostKeyChecking=yes"));
        assert_eq!(args.last().map(String::as_str),Some("/bin/bash -l"));
    }
    #[test]
    fn ssh_input_cannot_become_options_or_remote_commands() {
        for host in [
            "-oProxyCommand=id",
            "host;id",
            "user@host",
            "host\nHost *",
            "$(id)",
            "a/b",
        ] {
            assert!(SshTarget {
                host: host.into(),
                user: "owner".into(),
                port: 22,
                platform: AgentPlatform::Linux,
            }
            .validate()
            .is_err());
        }
        for user in ["-root", "user;id", "x@y", "$(id)"] {
            assert!(SshTarget {
                host: "server".into(),
                user: user.into(),
                port: 22,
                platform: AgentPlatform::Linux,
            }
            .validate()
            .is_err());
        }
        for host in ["192.168.1.66", "::1", "my-server", "server.example"] {
            assert!(SshTarget {
                host: host.into(),
                user: "owner".into(),
                port: 22,
                platform: AgentPlatform::Linux,
            }
            .validate()
            .is_ok());
        }
    }
    #[test]
    fn saved_linux_targets_default_to_existing_relay_and_windows_is_fixed() {
        let linux: SshTarget = serde_json::from_value(serde_json::json!({"host":"server","user":"owner","port":22})).unwrap();
        assert_eq!(linux.platform, AgentPlatform::Linux);
        assert_eq!(linux.relay_command(), RELAY);
        let windows: SshTarget = serde_json::from_value(serde_json::json!({"host":"server","user":"owner","port":22,"platform":"windows"})).unwrap();
        assert_eq!(windows.relay_command(), WINDOWS_RELAY);
        assert_eq!(windows.args(windows.relay_command()).last().map(String::as_str), Some(WINDOWS_RELAY));
        assert!(serde_json::from_value::<SshTarget>(serde_json::json!({"host":"server","user":"owner","port":22,"platform":"other"})).is_err());
    }
    #[test]
    fn only_the_fixed_relay_runs_and_host_verification_is_required() {
        let args = SshTarget {
            host: "server".into(),
            user: "owner".into(),
            port: 2222,
            platform: AgentPlatform::Linux,
        }
        .args(RELAY);
        for option in [
            "StrictHostKeyChecking=yes",
            "BatchMode=yes",
            "ForwardAgent=no",
            "UpdateHostKeys=no",
            "ClearAllForwardings=yes",
        ] {
            assert!(args.contains(&option.into()));
        }
        assert_eq!(
            &args[args.len() - 3..],
            &["--".to_string(), "server".to_string(), RELAY.to_string()]
        );
        assert!(!args.contains(&"-L".into()));
    }
}
#[cfg(test)]
#[cfg(unix)]
mod live_tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Write},
        os::unix::net::UnixStream,
    };

    fn rpc(
        stream: &mut UnixStream,
        reader: &mut BufReader<UnixStream>,
        id: u64,
        method: &str,
        params: serde_json::Value,
    ) -> serde_json::Value {
        writeln!(stream, "{}", serde_json::json!({"jsonrpc":"2.0","id":id,"method":method,"params":params})).unwrap();
        let mut line = String::new();
        assert!(reader.read_line(&mut line).unwrap() > 0, "Agent reply missing for {method}");
        let reply: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(reply["id"], id);
        reply
    }

    fn connected(tunnel: &Tunnel) -> (UnixStream, BufReader<UnixStream>) {
        let stream = UnixStream::connect(&tunnel.socket).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(30))).unwrap();
        let reader = BufReader::new(stream.try_clone().unwrap());
        (stream, reader)
    }

    #[test]
    #[ignore = "explicit local SSH fixture required; run tools/dev/check-ssh.py"]
    fn real_ssh_relay_reaches_an_independent_agent_and_rejects_changed_host_keys() {
        let fixture = std::env::var("SYMBIOT_TEST_SSH_FIXTURE").expect("run check-ssh.py");
        let fixture = PathBuf::from(fixture);
        let config: serde_json::Value =
            serde_json::from_slice(&fs::read(fixture.join("fixture.json")).unwrap()).unwrap();
        let target = SshTarget {
            host: "127.0.0.1".into(),
            user: config["user"].as_str().unwrap().into(),
            port: config["port"].as_u64().unwrap() as u16,
            platform: AgentPlatform::Linux,
        };
        let remote = format!(
            "{} --relay --socket {}",
            config["daemon"].as_str().unwrap(),
            fixture.join("state/symbiotd.sock").display()
        );
        let tunnel = Tunnel::start_with(&target, &fixture.join("ssh-good"), &remote)
            .expect("real authenticated SSH relay");
        let path = tunnel.socket.clone();
        let mut stream = UnixStream::connect(&path).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(30)))
            .unwrap();
        writeln!(stream,"{}",serde_json::json!({"jsonrpc":"2.0","id":1,"method":"system.hello","params":{"protocol":"1.0","actor":"copilot:ssh-acceptance"}})).unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut line = String::new();
        reader
            .read_line(&mut line)
            .unwrap_or_else(|e| panic!("SSH read: {e}; {}", tunnel.diagnostics()));
        let hello: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert!(
            hello["result"]["agent"]["id"].as_str().unwrap().len() > 10,
            "actual Agent identity, not an SSH banner"
        );
        writeln!(
            stream,
            "{}",
            serde_json::json!({"jsonrpc":"2.0","id":2,"method":"system.status","params":{}})
        )
        .unwrap();
        line.clear();
        reader.read_line(&mut line).unwrap();
        let status: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(status["result"]["capture"], "capturing");
        drop(reader);
        drop(stream);
        drop(tunnel);
        assert!(!path.exists(), "forwarding socket removed on close");
        assert!(
            Tunnel::start_with(&target, &fixture.join("ssh-bad"), &remote).is_err(),
            "a changed host key must fail closed"
        );
    }

    #[test]
    #[ignore = "explicit local SSH fixture required; run tools/dev/check-ssh.py"]
    fn packaged_agent_reply_loss_over_ssh_keeps_write_inspectable() {
        let fixture = PathBuf::from(std::env::var("SYMBIOT_TEST_SSH_FIXTURE").expect("run check-ssh.py"));
        let config: serde_json::Value =
            serde_json::from_slice(&fs::read(fixture.join("fixture.json")).unwrap()).unwrap();
        let target = SshTarget {
            host: "127.0.0.1".into(),
            user: config["user"].as_str().unwrap().into(),
            port: config["port"].as_u64().unwrap() as u16,
            platform: AgentPlatform::Linux,
        };
        let remote = format!(
            "{} --relay --socket {}",
            config["daemon"].as_str().unwrap(),
            fixture.join("state/symbiotd.sock").display()
        );

        for (kind, tool, args) in [
            ("read", "lookups.list", serde_json::json!({})),
            ("write", "lookups.update", serde_json::json!({
                "name":"p12_ssh_reply_loss", "kind":"ip", "values":["203.0.113.9"]
            })),
        ] {
            let tunnel = Tunnel::start_with(&target, &fixture.join(format!("ssh-fault-{kind}")), &remote)
                .expect("authenticated fault-injection SSH relay");
            let socket = tunnel.socket.clone();
            let (mut stream, mut reader) = connected(&tunnel);
            assert!(rpc(&mut stream, &mut reader, 1, "system.hello", serde_json::json!({
                "protocol":"1.0", "actor":"human:ssh-app"
            }))["result"].is_object());
            writeln!(stream, "{}", serde_json::json!({
                "jsonrpc":"2.0", "id":2, "method":"tools.call",
                "params":{"tool":tool,"args":args}
            })).unwrap();
            let mut lost = String::new();
            assert_eq!(reader.read_line(&mut lost).unwrap(), 0,
                "{tool} reply must be lost at the SSH boundary");
            assert!(fixture.join(format!("fault-{kind}.marker")).is_file(),
                "{tool} reply must reach the test proxy before it is dropped");
            drop(reader);
            drop(stream);
            drop(tunnel);
            assert!(!socket.exists(), "the disconnected tunnel must remove its local socket");
            if kind == "read" {
                let control = Tunnel::start_with(&target, &fixture.join("ssh-good"), &remote)
                    .expect("reconnect after lost read reply");
                let (mut stream, mut reader) = connected(&control);
                rpc(&mut stream, &mut reader, 1, "system.hello", serde_json::json!({
                    "protocol":"1.0", "actor":"human:ssh-app"
                }));
                let lists = rpc(&mut stream, &mut reader, 2, "tools.call", serde_json::json!({
                    "tool":"lookups.list", "args":{}
                }));
                assert_eq!(lists["result"]["revision"], 0,
                    "a lost read reply must not change the Agent's lookup state");
            }
        }

        let tunnel = Tunnel::start_with(&target, &fixture.join("ssh-good"), &remote)
            .expect("reconnect to packaged Agent");
        let (mut stream, mut reader) = connected(&tunnel);
        rpc(&mut stream, &mut reader, 1, "system.hello", serde_json::json!({
            "protocol":"1.0", "actor":"human:ssh-app"
        }));
        let lists = rpc(&mut stream, &mut reader, 2, "tools.call", serde_json::json!({
            "tool":"lookups.list", "args":{}
        }));
        assert_eq!(lists["result"]["revision"], 1,
            "do not retry an unknown write; inspect the Agent's saved state");
        assert!(lists["result"]["lists"].as_array().unwrap().iter().any(|list|
            list["name"] == "p12_ssh_reply_loss" && list["kind"] == "ip" && list["count"] == 1));
        let audit = rpc(&mut stream, &mut reader, 3, "audit.query", serde_json::json!({"limit":100}));
        assert!(audit["result"]["items"].as_array().unwrap().iter().any(|entry|
            entry["kind"] == "lookups.update" && entry["subject"] == "p12_ssh_reply_loss"));
    }
}
