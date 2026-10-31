// The desktop and the SSH helper compile the same workspace and sandbox rules.
// Keep the source beside the Tauri service until the helper protocol is stable.
#[path = "../../src-tauri/src/workspace/mod.rs"]
pub mod workspace;
#[path = "../../src-tauri/src/sandbox/mod.rs"]
pub mod sandbox;
pub mod coding;
