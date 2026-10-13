//! App-side client for the Symbiot Agent —
//! `02-backend/01-agent-connections/agent-client`.
//!
//! Increment 0 subset: behaviours 1, 2, 4 and 5 over the **local Unix socket**.
//! Remote TLS (and behaviour 7, which says the webview never receives TLS keys)
//! is a later increment — and this crate is deliberately free of any Tauri or
//! webview dependency, so "the webview cannot reach a key" is structural rather
//! than a rule someone has to remember.
//!
//! Protocol: `app-agent-protocol.md` v1 — JSON-RPC 2.0, newline-delimited,
//! 4 MB cap, `system.hello` first.

pub mod pairing;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::sync::{mpsc, oneshot, Mutex};

/// app-agent-protocol.md §1.
pub const MAX_MSG: usize = 4 * 1024 * 1024;
/// The protocol major version this client speaks.
pub const PROTOCOL_MAJOR: u32 = 1;
/// Behaviour 5: a request times out after the tool's `timeout_ms` + 5 s.
pub const TIMEOUT_GRACE: Duration = Duration::from_secs(5);
/// Behaviour 5: "(default 35 s)" — i.e. a 30 s tool plus the grace.
pub const DEFAULT_TOOL_TIMEOUT: Duration = Duration::from_secs(30);
/// Behaviour 4: batches of <= 200 items or every 100 ms.
pub const BATCH_MAX: usize = 200;
pub const BATCH_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentError {
    /// The contract's own code, preserved verbatim (behaviour 2).
    pub code: String,
    pub message: String,
}

impl std::fmt::Display for AgentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for AgentError {}

impl AgentError {
    fn new(code: &str, message: impl Into<String>) -> Self {
        Self { code: code.to_string(), message: message.into() }
    }
}

#[derive(Debug, Clone)]
pub struct AgentInfo {
    pub id: String,
    pub hostname: String,
    pub version: String,
    pub protocol: String,
    pub role: String,
}

/// A batch of subscription items, as behaviour 4 forwards them.
#[derive(Debug, Clone)]
pub struct PushBatch {
    pub subscription: String,
    pub items: Vec<Value>,
    /// Passed through from the Agent, never recomputed (behaviour 4).
    pub dropped: u64,
}

type Pending = Arc<Mutex<HashMap<i64, oneshot::Sender<Result<Value, AgentError>>>>>;

/// Behaviour 6: what has to survive a reconnect.
///
/// Kept beside the client rather than in the webview, because the webview is
/// the thing that may have been reloaded. A subscription the App believes it
/// holds but the Agent has forgotten is the worst of the three outcomes: the
/// UI looks live and receives nothing.
#[derive(Debug, Clone, Default)]
pub struct ResumeState {
    /// The `where` filters, by the subscription id the Agent last gave us.
    pub subscriptions: Vec<(String, Value)>,
    /// The highest `event.sequence` the App has actually seen.
    pub last_sequence: u64,
}

impl ResumeState {
    /// Track the highest sequence across every batch. The MAXIMUM, not the
    /// last one seen: batches from two subscriptions interleave, so "the most
    /// recent number" can go backwards and would re-fetch events twice.
    pub fn note_batch(&mut self, b: &PushBatch) {
        for item in &b.items {
            if let Some(seq) = item["event"]["sequence"].as_u64() {
                self.last_sequence = self.last_sequence.max(seq);
            }
        }
    }

    pub fn remember(&mut self, id: &str, where_: Value) {
        self.subscriptions.retain(|(s, _)| s != id);
        self.subscriptions.push((id.to_string(), where_));
    }

    pub fn forget(&mut self, id: &str) {
        self.subscriptions.retain(|(s, _)| s != id);
    }
}

pub struct AgentClient {
    writer: Arc<Mutex<tokio::net::unix::OwnedWriteHalf>>,
    next_id: AtomicI64,
    pending: Pending,
    pub info: AgentInfo,
}

/// Parse the major version out of a `"1.0"`-style protocol string.
fn major_of(v: &str) -> Option<u32> {
    v.split('.').next()?.parse().ok()
}

impl AgentClient {
    /// Connect, handshake, and start the read loop.
    ///
    /// Behaviour 1: an Agent whose protocol MAJOR differs is refused, with the
    /// message the spec specifies — and the direction (newer/older) is worked
    /// out rather than guessed, because telling someone to update when they
    /// should downgrade is worse than saying nothing.
    pub async fn connect(
        socket: impl AsRef<std::path::Path>,
        client_version: &str,
        on_push: mpsc::Sender<PushBatch>,
    ) -> Result<Self, AgentError> {
        let stream = UnixStream::connect(socket)
            .await
            .map_err(|e| AgentError::new("INTERNAL", format!("cannot connect: {e}")))?;
        let (rd, wr) = stream.into_split();
        let pending: Pending = Arc::new(Mutex::new(HashMap::new()));
        let writer = Arc::new(Mutex::new(wr));

        // Read loop: resolves pending calls, forwards notifications.
        {
            let pending = pending.clone();
            tokio::spawn(async move {
                let mut lines = BufReader::new(rd).lines();
                let mut pushes = PushBatcher::new(on_push);
                loop {
                    match lines.next_line().await {
                        Ok(Some(line)) => {
                            if line.len() > MAX_MSG {
                                continue;
                            }
                            let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
                            if let Some(id) = v.get("id").and_then(|i| i.as_i64()) {
                                let tx = pending.lock().await.remove(&id);
                                if let Some(tx) = tx {
                                    let _ = tx.send(interpret(&v));
                                }
                            } else if v.get("method").and_then(|m| m.as_str())
                                == Some("events.push")
                            {
                                pushes.offer(&v).await;
                            }
                        }
                        // EOF or error: fail every waiter rather than leaving
                        // them to time out one by one.
                        _ => {
                            let mut p = pending.lock().await;
                            for (_, tx) in p.drain() {
                                let _ = tx.send(Err(AgentError::new(
                                    "INTERNAL",
                                    "connection closed",
                                )));
                            }
                            pushes.flush().await;
                            return;
                        }
                    }
                }
            });
        }

        let client = Self {
            writer,
            next_id: AtomicI64::new(1),
            pending,
            info: AgentInfo {
                id: String::new(), hostname: String::new(), version: String::new(),
                protocol: String::new(), role: String::new(),
            },
        };

        let hello = client
            .request(
                "system.hello",
                json!({"client":"symbiot-app","client_version":client_version,
                       "protocol":"1.0","features":["subscriptions"]}),
                DEFAULT_TOOL_TIMEOUT,
            )
            .await?;

        let proto = hello["protocol"].as_str().unwrap_or("").to_string();
        let agent_version = hello["agent"]["version"].as_str().unwrap_or("").to_string();
        match major_of(&proto) {
            Some(m) if m == PROTOCOL_MAJOR => {}
            other => {
                let which = match other {
                    Some(m) if m > PROTOCOL_MAJOR => "newer",
                    Some(_) => "older",
                    None => "different",
                };
                return Err(AgentError::new(
                    "PROTOCOL_VERSION",
                    format!(
                        "This machine runs a {which} Symbiot ({}). Update to connect.",
                        if agent_version.is_empty() { &proto } else { &agent_version }
                    ),
                ));
            }
        }

        Ok(Self {
            info: AgentInfo {
                id: hello["agent"]["id"].as_str().unwrap_or("").to_string(),
                hostname: hello["agent"]["hostname"].as_str().unwrap_or("").to_string(),
                version: agent_version,
                protocol: proto,
                role: hello["role"].as_str().unwrap_or("").to_string(),
            },
            ..client
        })
    }

    /// One JSON-RPC request. Behaviour 5: times out after `tool_timeout` + 5 s
    /// with code `TIMEOUT`.
    pub async fn request(
        &self,
        method: &str,
        params: Value,
        tool_timeout: Duration,
    ) -> Result<Value, AgentError> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let msg = json!({"jsonrpc":"2.0","id":id,"method":method,"params":params});
        let mut line = serde_json::to_string(&msg)
            .map_err(|e| AgentError::new("INTERNAL", e.to_string()))?;
        if line.len() + 1 > MAX_MSG {
            return Err(AgentError::new(
                "INVALID_ARGS",
                format!("request is {} bytes, over the 4 MB cap", line.len()),
            ));
        }
        line.push('\n');

        let (tx, rx) = oneshot::channel();
        self.pending.lock().await.insert(id, tx);
        {
            let mut w = self.writer.lock().await;
            w.write_all(line.as_bytes())
                .await
                .map_err(|e| AgentError::new("INTERNAL", format!("write failed: {e}")))?;
            w.flush()
                .await
                .map_err(|e| AgentError::new("INTERNAL", format!("flush failed: {e}")))?;
        }

        match tokio::time::timeout(tool_timeout + TIMEOUT_GRACE, rx).await {
            Ok(Ok(result)) => result,
            Ok(Err(_)) => Err(AgentError::new("INTERNAL", "request dropped")),
            Err(_) => {
                // Stop waiting, and stop holding the slot.
                self.pending.lock().await.remove(&id);
                Err(AgentError::new(
                    "TIMEOUT",
                    format!(
                        "{method} did not answer within {} s",
                        (tool_timeout + TIMEOUT_GRACE).as_secs()
                    ),
                ))
            }
        }
    }

    // ---- behaviour 2: one method per Tool API method, codes preserved -----

    pub async fn status(&self) -> Result<Value, AgentError> {
        self.request("system.status", json!({}), DEFAULT_TOOL_TIMEOUT).await
    }

    pub async fn tools(&self) -> Result<Vec<Value>, AgentError> {
        let v = self.request("tools.list", json!({}), DEFAULT_TOOL_TIMEOUT).await?;
        Ok(v["tools"].as_array().cloned().unwrap_or_default())
    }

    pub async fn query_events(&self, query: Value) -> Result<Value, AgentError> {
        self.request("events.query", query, DEFAULT_TOOL_TIMEOUT).await
    }

    pub async fn subscribe_events(&self, where_: Value) -> Result<String, AgentError> {
        let v = self
            .request("events.subscribe", where_, DEFAULT_TOOL_TIMEOUT)
            .await?;
        v["subscription"]
            .as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| AgentError::new("INTERNAL", "no subscription id in result"))
    }

    pub async fn unsubscribe_events(&self, subscription: &str) -> Result<(), AgentError> {
        self.request(
            "events.unsubscribe",
            json!({"subscription": subscription}),
            DEFAULT_TOOL_TIMEOUT,
        )
        .await
        .map(|_| ())
    }

    /// Behaviour 6: re-establish subscriptions and fetch what was missed.
    ///
    /// Order matters. Subscribing FIRST and then querying leaves a window in
    /// which an event arrives live and is also returned by the backfill (a
    /// duplicate, which the UI can de-duplicate by sequence); querying first
    /// leaves a window in which an event is in neither (a loss, which nothing
    /// can recover). Duplicates are the recoverable failure, so subscribe
    /// first.
    ///
    /// Returns the new subscription ids and the backfilled events.
    pub async fn resume(
        &self,
        state: &mut ResumeState,
    ) -> Result<(Vec<String>, Vec<Value>), AgentError> {
        let wanted: Vec<(String, Value)> = state.subscriptions.clone();
        let mut new_ids = Vec::new();
        state.subscriptions.clear();
        for (_old_id, where_) in wanted {
            // The Agent assigns a NEW id: the old one belonged to a
            // connection that is gone, and reusing it would have the App
            // cancel a subscription that is not its own.
            let id = self.subscribe_events(where_.clone()).await?;
            state.remember(&id, where_);
            new_ids.push(id);
        }

        // `cursor`, which is `tool-api.md` §3's name. The
        // `event-subscriptions` spec calls the same thing `after_sequence`,
        // the mock-agent implements only `cursor` and the Agent originally
        // implemented only `after_sequence` — so a client picking the wrong
        // one is silently handed the whole history on every reconnect
        // instead of the gap. (That is how this was found: the second resume
        // re-delivered everything.) The Agent now accepts both; the contract
        // name is the one to send.
        let backfill = self
            .query_events(json!({"cursor": state.last_sequence.to_string(), "limit": 1000}))
            .await?;
        let items = backfill["items"].as_array().cloned().unwrap_or_default();
        for item in &items {
            if let Some(seq) = item["event"]["sequence"].as_u64() {
                state.last_sequence = state.last_sequence.max(seq);
            }
        }
        Ok((new_ids, items))
    }

    /// `tools.call`, with the tool's own timeout honoured (behaviour 5).
    pub async fn call(
        &self,
        tool: &str,
        args: Value,
        tool_timeout: Option<Duration>,
    ) -> Result<Value, AgentError> {
        self.request(
            "tools.call",
            json!({"tool": tool, "args": args}),
            tool_timeout.unwrap_or(DEFAULT_TOOL_TIMEOUT),
        )
        .await
    }
}

/// Turn a JSON-RPC reply into a result, preserving `data.code` (behaviour 2).
fn interpret(v: &Value) -> Result<Value, AgentError> {
    if let Some(err) = v.get("error") {
        let code = err["data"]["code"]
            .as_str()
            .unwrap_or("INTERNAL")
            .to_string();
        let message = err["message"].as_str().unwrap_or("error").to_string();
        return Err(AgentError { code, message });
    }
    Ok(v.get("result").cloned().unwrap_or(Value::Null))
}

/// Behaviour 4: forward subscription items in batches of <= 200 items or every
/// 100 ms, passing `dropped` through.
///
/// The cap and the interval are both needed: the cap alone would stall a slow
/// trickle until 200 arrive, and the interval alone would send unbounded
/// batches under load. Which one fires first depends on the rate, which is the
/// point.
struct PushBatcher {
    out: mpsc::Sender<PushBatch>,
    buf: Vec<Value>,
    subscription: String,
    dropped: u64,
    last: tokio::time::Instant,
}

impl PushBatcher {
    fn new(out: mpsc::Sender<PushBatch>) -> Self {
        Self {
            out,
            buf: Vec::new(),
            subscription: String::new(),
            dropped: 0,
            last: tokio::time::Instant::now(),
        }
    }

    async fn offer(&mut self, note: &Value) {
        let p = &note["params"];
        if let Some(s) = p["subscription"].as_str() {
            self.subscription = s.to_string();
        }
        if let Some(d) = p["dropped"].as_u64() {
            self.dropped = d;
        }
        if let Some(items) = p["items"].as_array() {
            self.buf.extend(items.iter().cloned());
        }
        if self.buf.len() >= BATCH_MAX || self.last.elapsed() >= BATCH_INTERVAL {
            self.flush().await;
        }
    }

    async fn flush(&mut self) {
        if self.buf.is_empty() {
            return;
        }
        // Never emit more than the cap in one batch, however much arrived.
        while !self.buf.is_empty() {
            let take = self.buf.len().min(BATCH_MAX);
            let items: Vec<Value> = self.buf.drain(..take).collect();
            let _ = self
                .out
                .send(PushBatch {
                    subscription: self.subscription.clone(),
                    items,
                    dropped: self.dropped,
                })
                .await;
        }
        self.last = tokio::time::Instant::now();
    }
}

#[cfg(test)]
mod version_tests {
    use super::major_of;

    #[test]
    fn major_version_parsing() {
        assert_eq!(major_of("1.0"), Some(1));
        assert_eq!(major_of("2.3"), Some(2));
        assert_eq!(major_of("1"), Some(1));
        assert_eq!(major_of(""), None);
        assert_eq!(major_of("x.y"), None);
    }
}
