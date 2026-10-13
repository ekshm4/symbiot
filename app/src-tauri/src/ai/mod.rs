//! The App's AI engine — `02-backend/02-ai-engine`.
//!
//! P3: AI proposes, the human acts. Nothing in here executes anything; the
//! runtime turns a model's write intentions into a plan for the confirm
//! dialog.

pub mod guard;
pub mod injection;
pub mod provider;
pub mod router;
pub mod runtime;
pub mod copilot;
pub mod explain;
