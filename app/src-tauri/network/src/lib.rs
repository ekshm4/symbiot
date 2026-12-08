use reqwest::{redirect::Policy, Client, Url};
use serde::Deserialize;
use serde_json::{json, Value};
use std::time::Duration;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EndpointRequest {
    pub base_url: String,
    pub kind: Kind,
    pub action: Action,
    pub api_key: Option<String>,
    #[serde(default)]
    pub endpoint_id: Option<String>,
    pub body: Option<Value>,
    pub timeout: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind { Ollama, Openai, Anthropic, Daemon }
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action { Models, Chat, Health }

fn private_host(url: &Url) -> bool {
    let Some(host) = url.host_str() else { return false };
    let host = host.trim_matches(['[', ']']);
    if host == "localhost" || host.ends_with(".localhost") || host.ends_with(".local") { return true; }
    match host.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(ip)) => ip.is_private() || ip.is_loopback() || ip.is_link_local(),
        Ok(std::net::IpAddr::V6(ip)) => ip.is_loopback() || (ip.segments()[0] & 0xfe00 == 0xfc00) || (ip.segments()[0] & 0xffc0 == 0xfe80),
        Err(_) => false,
    }
}

fn target(request: &EndpointRequest) -> Result<Url, String> {
    let url = Url::parse(&request.base_url).map_err(|_| "Invalid endpoint address.")?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() || !url.username().is_empty() || url.password().is_some() || url.query().is_some() || url.fragment().is_some() { return Err("Use an HTTP(S) base URL without credentials, query strings, or fragments.".into()); }
    if url.scheme() == "http" && !private_host(&url) { return Err("Hosted endpoints require HTTPS. HTTP is available on localhost and private LAN addresses.".into()); }
    let suffix = match (&request.kind, &request.action) {
        (Kind::Daemon, Action::Health) => "/health",
        (Kind::Daemon, _) | (_, Action::Health) => return Err("This action is not supported for the endpoint type.".into()),
        (Kind::Ollama, Action::Models) => "/api/tags",
        (Kind::Ollama, Action::Chat) => "/api/chat",
        (_, Action::Models) => "/models",
        (Kind::Anthropic, Action::Chat) => "/messages",
        (Kind::Openai, Action::Chat) => "/chat/completions",
    };
    Url::parse(&(url.as_str().trim_end_matches('/').to_owned() + suffix)).map_err(|_| "Invalid API path.".into())
}

pub async fn endpoint_request(request: EndpointRequest) -> Result<Value, String> {
    let url = target(&request)?;
    if !(10..=300).contains(&request.timeout) { return Err("Timeout must be between 10 and 300 seconds.".into()); }
    if matches!(request.action, Action::Chat) && (request.body.as_ref().and_then(|b| b.get("model")).and_then(Value::as_str).map_or(true, str::is_empty)) { return Err("Choose a model first.".into()); }
    if request.body.as_ref().is_some_and(|body| body.to_string().len() > 128_000) { return Err("The conversation is too large. Clear it and try again.".into()); }
    let client = Client::builder().timeout(Duration::from_secs(request.timeout)).connect_timeout(Duration::from_secs(10)).redirect(Policy::none()).build().map_err(|_| "Could not initialize the HTTP client.")?;
    let mut builder = if matches!(request.action, Action::Chat) { client.post(url).json(&request.body) } else { client.get(url) };
    builder = builder.header("Accept", "application/json");
    if matches!(request.kind, Kind::Anthropic) { builder = builder.header("anthropic-version", "2023-06-01"); }
    if let Some(key) = request.api_key.as_ref().filter(|key| !key.is_empty()) {
        builder = if matches!(request.kind, Kind::Anthropic) { builder.header("x-api-key", key) } else { builder.bearer_auth(key) };
    }
    // Errors do not include credentials, raw provider responses, or prompt contents.
    let mut response = builder.send().await.map_err(|e| if e.is_timeout() { "The model server timed out. Try increasing the timeout in Settings." } else { "Could not connect. Check the endpoint address, server, and TLS certificate." })?;
    if !response.status().is_success() {
        if response.status().as_u16() == 429 {
            return Err("Provider rate limit reached (HTTP 429). Wait and retry, choose another model, or check your provider usage and limits.".into());
        }
        return Err(format!("Endpoint returned HTTP {}. {}", response.status().as_u16(), match response.status().as_u16() { 401 | 403 => "Check your API key and access.", 404 => "Check the base URL and API type.", 300..=399 => "Redirects are not followed; enter the final API address.", _ => "Check the server and try again." }));
    }
    if matches!(request.action, Action::Health) { return Ok(json!({ "ok": true })); }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "Could not read the model server response.")? {
        if bytes.len() + chunk.len() > 2_000_000 { return Err("The endpoint response is too large.".into()); }
        bytes.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&bytes).map_err(|_| "The endpoint did not return valid JSON. Check its API type and base URL.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    fn request(url: &str, kind: Kind, action: Action) -> EndpointRequest {
        EndpointRequest { base_url: url.into(), kind, action, api_key: None, endpoint_id: None, body: None, timeout: 10 }
    }
    #[test]
    fn validates_lan_addresses_and_rejects_unsafe_targets() {
        assert_eq!(target(&request("http://192.168.1.23:14234", Kind::Ollama, Action::Models)).unwrap().as_str(), "http://192.168.1.23:14234/api/tags");
        assert_eq!(target(&request("http://192.168.1.23:14234/v1/", Kind::Openai, Action::Chat)).unwrap().path(), "/v1/chat/completions");
        for url in ["file:///etc/passwd", "http://example.com", "https://key@api.example.com", "https://api.example.com?key=secret"] { assert!(target(&request(url, Kind::Openai, Action::Models)).is_err()); }
    }
    #[tokio::test]
    async fn explains_rate_limit_from_a_real_http_response() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buffer = [0; 4096];
            let _ = socket.read(&mut buffer).await.unwrap();
            socket.write_all(b"HTTP/1.1 429 Too Many Requests\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").await.unwrap();
        });
        let error = endpoint_request(request(&format!("http://{address}/v1"), Kind::Openai, Action::Models)).await.unwrap_err();
        assert!(error.contains("rate limit reached (HTTP 429)"));
        server.await.unwrap();
    }
    #[tokio::test]
    async fn queries_a_real_local_http_server_without_exposing_keys() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buffer = [0; 4096]; let size = socket.read(&mut buffer).await.unwrap();
            let text = String::from_utf8_lossy(&buffer[..size]);
            assert!(text.starts_with("GET /api/tags "));
            assert!(text.contains("Bearer session-secret"));
            let body = r#"{"models":[{"name":"lan-test-model"}]}"#;
            socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body).as_bytes()).await.unwrap();
        });
        let mut req = request(&format!("http://{address}"), Kind::Ollama, Action::Models);
        req.api_key = Some("session-secret".into());
        assert_eq!(endpoint_request(req).await.unwrap()["models"][0]["name"], "lan-test-model");
        server.await.unwrap();
    }
}
