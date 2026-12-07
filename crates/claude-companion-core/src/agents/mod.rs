//! Agent integrations — per-agent config file generators.
//!
//! Filenames keep their canonical hyphenated names via `#[path]` because Rust
//! module files cannot contain `-`.

#[path = "open-code.rs"]
pub mod open_code;

#[path = "claude-code.rs"]
pub mod claude_code;

#[path = "codex.rs"]
pub mod codex;
