//! claude-companion core — provider registry, local key store, model catalog,
//! failover router, and the local OpenAI-compatible HTTP server.

pub mod agents;
pub mod anthropic;
pub mod catalog;
pub mod keys;
pub mod open_models;
pub mod paths;
pub mod providers;
pub mod responses;
pub mod router;
pub mod server;
pub mod types;
pub mod usage;
