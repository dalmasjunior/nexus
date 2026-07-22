//! Shared World host state and lock policy.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::Duration;

use tracing::{info, warn};

use crate::agent_controller::AgentController;
use crate::config::HostConfig;
use crate::creature_controller::CreatureController;
use nexus_core::PlayerId;
use nexus_runtime::Runtime;

/// Authoritative host process state behind a single mutex.
pub struct WorldHost {
    pub runtime: Runtime,
    /// Players with an open Session on this process (not durable).
    pub active_players: HashSet<PlayerId>,
    /// Open TCP connections currently handled.
    pub open_connections: usize,
    /// Connections refused due to `max_sessions`.
    pub refused_connections: u64,
    /// Maximum concurrent TCP sessions.
    pub max_sessions: usize,
    /// Maximum JSON frame size in bytes.
    pub max_frame_bytes: usize,
    /// Ephemeral Creature Controllers (not durable).
    pub creatures: CreatureController,
    /// Ephemeral deterministic Agent Controllers (Horizon IV).
    pub agents: AgentController,
    /// When false, Agent Controllers do not step (`NEXUS_AGENTS=0`).
    pub agents_enabled: bool,
    /// Accept external `ai-observer:` Clients (query-only).
    pub external_ai_observer: bool,
    /// Accept external `ai-controller:` Clients (allowlisted Actions).
    pub external_ai_controller: bool,
}

/// Single poison-recovery policy for the host mutex.
pub(crate) fn lock_host(host: &Mutex<WorldHost>) -> MutexGuard<'_, WorldHost> {
    host.lock().unwrap_or_else(|poisoned| {
        warn!("host mutex poisoned; recovering guard");
        poisoned.into_inner()
    })
}

/// Advances World Time without requiring connected Clients.
pub(crate) fn spawn_world_ticker(host: Arc<Mutex<WorldHost>>, config: &HostConfig) {
    let tick_ms = config.tick_ms;
    let snapshot_every = config.snapshot_every_commits;
    if tick_ms == 0 {
        info!("world ticker disabled (NEXUS_TICK_MS=0)");
        return;
    }

    thread::spawn(move || {
        info!(tick_ms, "world ticker started");
        loop {
            thread::sleep(Duration::from_millis(tick_ms));
            let mut host = lock_host(&host);
            match host.runtime.tick() {
                Ok(result) if result.is_accepted() => {
                    let time = host
                        .runtime
                        .state()
                        .map_or(0, |state| state.clock.time.get());
                    tracing::debug!(world_time = time, "world time advanced");
                    match host.runtime.maybe_create_periodic_snapshot(snapshot_every) {
                        Ok(Some(snapshot_id)) => {
                            info!(snapshot_id = snapshot_id.get(), "periodic snapshot saved");
                        }
                        Ok(None) => {}
                        Err(error) => warn!(%error, "periodic snapshot failed"),
                    }
                }
                Ok(_) => {}
                Err(error) => warn!(%error, "world tick failed"),
            }
            let active = host.active_players.clone();
            let mut creatures = std::mem::take(&mut host.creatures);
            creatures.step(&mut host.runtime, &active);
            host.creatures = creatures;
            if host.agents_enabled {
                let mut agents = std::mem::take(&mut host.agents);
                agents.step(&mut host.runtime, &active);
                host.agents = agents;
            }
        }
    });
}
