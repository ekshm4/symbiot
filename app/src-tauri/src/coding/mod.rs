//! The coding agent's engine — `02-backend/03-coding-runtime`.
//!
//! D-020: it runs inside the App with the desktop user's privileges, never
//! through the root Agent, and the Agent watches it like any other process.
//! So nothing in here can reach Symbiot's own controls; what it can reach is
//! a workspace and a sandbox, and both of those refuse before it starts.

pub use symbiot_coding_core::coding::{types, apply, checkpoint, patch, tools, exec};
pub mod service;
