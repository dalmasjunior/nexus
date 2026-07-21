//! Host configuration from environment variables.

use std::env;

use nexus_protocol::DEFAULT_MAX_FRAME_BYTES;
use tracing::warn;

/// Validated Living World host settings.
#[derive(Clone, Debug)]
pub struct HostConfig {
    pub max_sessions: usize,
    pub max_frame_bytes: usize,
    pub agents_enabled: bool,
    pub external_ai_observer: bool,
    pub external_ai_controller: bool,
    pub tick_ms: u64,
    pub snapshot_every_commits: u64,
}

impl HostConfig {
    /// Loads configuration from process environment.
    #[must_use]
    pub fn from_env() -> Self {
        Self {
            max_sessions: usize::try_from(env_u64("NEXUS_MAX_SESSIONS", 32)).unwrap_or(32),
            max_frame_bytes: usize::try_from(env_u64(
                "NEXUS_MAX_FRAME_BYTES",
                u64::try_from(DEFAULT_MAX_FRAME_BYTES).unwrap_or(65_536),
            ))
            .unwrap_or(DEFAULT_MAX_FRAME_BYTES),
            agents_enabled: env_flag("NEXUS_AGENTS", true),
            external_ai_observer: env_flag("NEXUS_EXTERNAL_AI_OBSERVER", false),
            external_ai_controller: env_flag("NEXUS_EXTERNAL_AI_CONTROLLER", false),
            tick_ms: env_u64("NEXUS_TICK_MS", 1_000),
            snapshot_every_commits: env_u64("NEXUS_SNAPSHOT_EVERY", 50),
        }
    }
}

/// Rejects non-loopback binds unless insecure remote is explicitly allowed.
pub fn validate_bind(bind: &str) -> std::io::Result<()> {
    let addr: std::net::SocketAddr = bind
        .parse()
        .map_err(|error| std::io::Error::other(format!("invalid NEXUS_BIND: {error}")))?;
    if addr.ip().is_loopback() {
        return Ok(());
    }
    if env_flag("NEXUS_ALLOW_INSECURE_REMOTE", false) {
        warn!(
            %bind,
            "NEXUS_ALLOW_INSECURE_REMOTE=1: binding non-loopback without TLS — local tests only, never production"
        );
        return Ok(());
    }
    Err(std::io::Error::other(format!(
        "refusing non-loopback bind {bind}; use 127.0.0.1 or set NEXUS_ALLOW_INSECURE_REMOTE=1 for local tests only"
    )))
}

pub(crate) fn env_u64(name: &str, default: u64) -> u64 {
    env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

pub(crate) fn env_flag(name: &str, default: bool) -> bool {
    match env::var(name) {
        Ok(value) => !matches!(value.as_str(), "0" | "false" | "FALSE" | "off" | "OFF"),
        Err(_) => default,
    }
}
