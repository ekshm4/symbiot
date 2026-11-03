//! The Symbiot App's desktop shell — `01-frontend/01-ui-shell/window-and-titlebar`.
//!
//! The window is FRAMELESS (`decorations: false`), because the App draws its
//! own title bar. On Linux that removes the system's resize edges and its
//! minimise/maximise/close buttons, so the title bar has to drive all of them.
//!
//! Almost nothing is implemented here on purpose. Tauri already exposes
//! minimise, maximise, is-maximised, drag, resize-drag, set-size and
//! set-position as core commands, so `app/src/tauri/windowApi.ts` calls those
//! directly and `capabilities/default.json` is what grants them. Re-wrapping
//! each one in a custom command would be a second implementation to keep
//! correct, with the permission surface duplicated beside it.
//!
//! What IS here is the part Tauri cannot decide: closing means two different
//! things (behaviour 5), and hiding needs somewhere to come back from.

#[cfg(unix)]
pub mod agent;
#[cfg(windows)]
#[path = "agent_windows.rs"]
pub mod agent;
pub mod ssh;
#[cfg(unix)]
pub mod coding;
pub use symbiot_coding_core::{sandbox, workspace};
#[cfg(unix)]
pub mod terminal;
#[cfg(unix)]
pub mod remote_coding;
#[cfg(unix)]
pub mod remote_shell;
pub mod ai;
#[cfg(unix)]
mod credentials;
#[cfg(windows)]
#[path = "credentials_windows.rs"]
mod credentials;
use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Manager, Runtime,
};

/// Behaviour 5: hide to the tray, or quit.
///
/// The App owns the branch, because the App reads `ui.close_to_tray`; it passes
/// the answer in. Reading the setting here as well would put it in two places
/// and let them disagree.
#[tauri::command]
fn window_close<R: Runtime>(app: AppHandle<R>, close_to_tray: bool) -> Result<(), String> {
    if !close_to_tray {
        app.exit(0);
        return Ok(());
    }
    app.get_webview_window("main")
        .ok_or_else(|| "no window named \"main\"".to_string())?
        .hide()
        .map_err(|e| e.to_string())
}

/// The tray, which exists so that hiding is recoverable.
///
/// `windowApi.ts` names the failure this prevents: getting behaviour 5 wrong
/// "either strands the App invisibly or kills it when the user wanted it
/// hidden". Hiding the only window with no tray to restore from is the first
/// of those, so the tray is not optional decoration — it is the other half of
/// the feature.
fn install_tray<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Show Symbiot", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &quit])?;

    let icon = Image::from_bytes(include_bytes!("../icons/32x32.png"))?;
    TrayIconBuilder::with_id("symbiot-tray")
        .icon(icon)
        .tooltip("Symbiot")
        .menu(&menu)
        // Left-click shows the window; the menu is the right-click. A tray
        // icon whose only affordance is a menu is easy to miss.
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let tauri::tray::TrayIconEvent::Click {
                button: tauri::tray::MouseButton::Left,
                button_state: tauri::tray::MouseButtonState::Up,
                ..
            } = event
            {
                reveal(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => reveal(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

/// Show AND focus. A window that is visible but behind everything else reads
/// as "nothing happened".
fn reveal<R: Runtime>(app: &AppHandle<R>) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

#[cfg(unix)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            install_tray(app.handle())?;
            Ok(())
        })
        .manage(agent::AgentState::default())
        .manage(remote_coding::RemoteCodingState::default())
        .manage(remote_shell::RemoteShellState::default())
        .manage(coding::service::CodingState::default())
        .manage(terminal::TerminalState::default())
        .invoke_handler(tauri::generate_handler![
            window_close,
            endpoint_request, credential_set, credential_has, credential_delete,
            agent::agent_connect,
            agent::agent_disconnect,
            agent::agent_rpc,
            agent::agent_socket,
            remote_coding::remote_coding_call,
            remote_shell::remote_shell_open, remote_shell::remote_shell_input,
            remote_shell::remote_shell_resize, remote_shell::remote_shell_poll,
            remote_shell::remote_shell_close,
            coding::service::coding_open, coding::service::coding_read_file,
            coding::service::coding_search, coding::service::coding_list_dir,
            coding::service::coding_git_status, coding::service::coding_git_diff,
            coding::service::coding_run_command, coding::service::coding_run_tests,
            coding::service::coding_test_command, coding::service::coding_propose,
            coding::service::coding_apply, coding::service::coding_undo,
            coding::service::coding_undo_warning,
            terminal::term_open, terminal::term_run, terminal::term_input,
            terminal::term_resize, terminal::term_poll, terminal::term_close,
        ])
        .run(tauri::generate_context!())
        .expect("the Symbiot window could not start");
}

#[cfg(windows)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            install_tray(app.handle())?;
            Ok(())
        })
        .manage(agent::AgentState::default())
        .invoke_handler(tauri::generate_handler![
            window_close,
            endpoint_request, credential_set, credential_has, credential_delete,
            agent::agent_connect, agent::agent_disconnect, agent::agent_rpc, agent::agent_socket,
        ])
        .run(tauri::generate_context!())
        .expect("the Symbiot window could not start");
}

#[tauri::command]
async fn endpoint_request(mut request: symbiot_network::EndpointRequest) -> Result<serde_json::Value, String> {
    if request.api_key.is_some() { return Err("Desktop requests must use a saved key reference.".into()); }
    if let Some(id) = request.endpoint_id.as_deref() {
        let kind = match &request.kind {
            symbiot_network::Kind::Ollama => "ollama",
            symbiot_network::Kind::Openai => "openai",
            symbiot_network::Kind::Anthropic => "anthropic",
            symbiot_network::Kind::Daemon => return Err("Daemon endpoints do not use AI keys.".into()),
        };
        request.api_key = tokio::time::timeout(
            std::time::Duration::from_secs(10),
            credentials::lookup(id, &request.base_url, kind),
        ).await.map_err(|_| "The desktop keyring did not respond. Unlock it and try again.")??;
        if request.api_key.is_none() { return Err("No API key is saved for this endpoint. Enter it again in Settings.".into()); }
    }
    if let Some(body) = request.body.as_mut() { redact_model_body(body); }
    let mut response = symbiot_network::endpoint_request(request).await?;
    redact_model_body(&mut response);
    Ok(response)
}

#[tauri::command]
async fn credential_set(endpoint_id: String, base_url: String, kind: String, key: String) -> Result<(), String> {
    tokio::time::timeout(std::time::Duration::from_secs(10), credentials::set(&endpoint_id, &base_url, &kind, &key))
        .await.map_err(|_| "The desktop keyring did not respond. Unlock it and try again.".to_string())?
}

#[tauri::command]
async fn credential_has(endpoint_id: String, base_url: String, kind: String) -> Result<bool, String> {
    tokio::time::timeout(std::time::Duration::from_secs(10), credentials::has(&endpoint_id, &base_url, &kind))
        .await.map_err(|_| "The desktop keyring did not respond. Unlock it and try again.".to_string())?
}

#[tauri::command]
async fn credential_delete(endpoint_id: String) -> Result<(), String> {
    tokio::time::timeout(std::time::Duration::from_secs(10), credentials::delete(&endpoint_id))
        .await.map_err(|_| "The desktop keyring did not respond. Unlock it and try again.".to_string())?
}

// Scan text fields, never API credentials or the model/endpoint identifiers.
fn redact_model_body(value: &mut serde_json::Value) {
    use serde_json::Value;
    match value {
        Value::Object(fields) => for (key, value) in fields {
            if matches!(key.as_str(), "content" | "text" | "system") {
                if let Some(text) = value.as_str() {
                    *value = Value::String(ai::guard::guard(text, "", ai::guard::Locality::Cloud, &Default::default()).text);
                } else { redact_model_body(value); }
            } else if value.is_object() || value.is_array() { redact_model_body(value); }
        },
        Value::Array(items) => for item in items { redact_model_body(item); },
        _ => {}
    }
}

#[cfg(test)]
mod endpoint_tests {
    #[test]
    fn desktop_request_rejects_raw_keys_before_network_access() {
        let request = symbiot_network::EndpointRequest {
            base_url: "https://openrouter.ai/api/v1".into(),
            kind: symbiot_network::Kind::Openai,
            action: symbiot_network::Action::Models,
            api_key: Some("test-api-key".into()),
            endpoint_id: None,
            body: None,
            timeout: 10,
        };
        assert!(tauri::async_runtime::block_on(super::endpoint_request(request))
            .unwrap_err()
            .contains("saved key reference"));
    }

    #[test]
    fn prompts_and_answers_are_scanned_without_corrupting_model_identifiers() {
        let mut body = serde_json::json!({"model":"ghp_model-name", "messages":[{"role":"user","content":"TOKEN=secret"}],"content":[{"type":"text","text":"ghp_secret-token"}]});
        super::redact_model_body(&mut body);
        assert_eq!(body["model"], "ghp_model-name");
        assert!(!body.to_string().contains("TOKEN=secret"));
        assert!(!body.to_string().contains("ghp_secret-token"));
    }
}
