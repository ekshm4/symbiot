//! Separate installed identities; the GPT service never uses the original state.
use std::path::{Path, PathBuf};
use crate::config::Config;
pub const GPT_GROUP: &str = "symbiot-gpt";
pub const GPT_SOCKET: &str = "/run/symbiot-gpt/symbiotd.sock";
pub const GPT_CONFIG: &str = "/etc/symbiot-gpt/symbiotd.toml";
pub const GPT_STATE: &str = "/var/lib/symbiot-gpt/events.db";
pub const GPT_LOCK: &str = "/run/symbiot-gpt/symbiotd.lock";

/// An installed GPT instance has fixed private storage/socket locations. Config
/// cannot accidentally redirect an administrator upgrade to the original Agent.
pub fn isolate(config: &mut Config) {
    config.storage.path = PathBuf::from(GPT_STATE);
    config.api.socket = PathBuf::from(GPT_SOCKET);
}

pub fn config_path(explicit: Option<String>, gpt: bool) -> Option<PathBuf> {
    explicit.map(PathBuf::from).or_else(|| gpt.then(|| Path::new(GPT_CONFIG).to_path_buf()))
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn gpt_paths_do_not_alias_the_original_even_with_a_copied_config() {
        let mut cfg=Config::default();
        isolate(&mut cfg);
        assert_eq!(cfg.storage.path,Path::new(GPT_STATE));
        assert_eq!(cfg.api.socket,Path::new(GPT_SOCKET));
        assert_ne!(cfg.storage.path,Config::default().storage.path);
        assert_ne!(cfg.api.socket,Config::default().api.socket);
        assert_eq!(config_path(None,true).unwrap(),Path::new(GPT_CONFIG));
        assert!(config_path(None,false).is_none());
    }
}

/// Human-readable fixes must name the same isolated installation as the socket.
pub fn access_names(socket:&Path)->(&'static str,&'static str){if socket.starts_with("/run/symbiot-gpt"){(GPT_GROUP,"symbiot-gpt-agent")}else{("symbiot","symbiotd")}}
