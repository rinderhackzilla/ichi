//! ICHI core: domain, store, library, sources, adapters, launch, sessions. Must not depend on `tauri` (ADR-0002, AK8).
mod account_http;
pub mod accounts;
pub mod adapters;
pub mod artwork;
pub mod domain;
pub mod epic_account;
pub mod gog_account;
pub mod launch;
pub mod library;
pub mod manual;
pub mod market;
pub mod providers;
pub mod secrets;
pub mod sessions;
pub mod sources;
pub mod steam_account;
pub mod steam_store;
pub mod store;
