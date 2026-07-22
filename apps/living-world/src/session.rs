//! Session open/resume/close and credential helpers.

use std::net::TcpStream;
use std::sync::Mutex;

use nexus_core::{AccountId, EntityId, ObserverId, PlayerId};
use nexus_domain::{Action, EntityKind, Lens};
use nexus_protocol::{ClientAction, ServerMessage, SessionCredential, SessionRole};
use nexus_runtime::ActionResult;
use sha2::{Digest, Sha256};

use crate::host::{WorldHost, lock_host};
use crate::wire::send;

pub(crate) struct SessionContext {
    pub(crate) open: bool,
    pub(crate) role: Option<SessionRole>,
    pub(crate) observer_id: Option<ObserverId>,
    pub(crate) player_id: Option<PlayerId>,
    pub(crate) subscription_cursor: Option<u64>,
    pub(crate) client_name: String,
}

pub(crate) fn reject_role_gate(host: &Mutex<WorldHost>, role: SessionRole) -> Option<String> {
    let host = lock_host(host);
    match role {
        SessionRole::Observer if !host.external_ai_observer => {
            // Pure observers are always allowed for local demos; the env flag only
            // gates the dedicated AI observer stub naming is no longer auth.
            // Keep flag meaning: when explicitly using Controller/AI features.
            // Observer role itself is open.
            None
        }
        SessionRole::Controller if !host.external_ai_controller => {
            Some("external controller disabled (set NEXUS_EXTERNAL_AI_CONTROLLER=1)".into())
        }
        _ => None,
    }
}

pub(crate) fn reject_controller_action(
    role: Option<SessionRole>,
    action: &ClientAction,
) -> Option<String> {
    if role != Some(SessionRole::Controller) {
        return None;
    }
    if external_ai_controller_allowed(action) {
        None
    } else {
        Some("controller Action not in allowlist".into())
    }
}

pub(crate) struct OpenedSession {
    pub(crate) observer_id: ObserverId,
    pub(crate) player_id: Option<PlayerId>,
    pub(crate) resume_token: Option<String>,
}

pub(crate) fn open_session_by_role(
    host: &Mutex<WorldHost>,
    client_name: &str,
    role: SessionRole,
    credential: SessionCredential,
) -> std::io::Result<OpenedSession> {
    match role {
        SessionRole::Player => open_player_session(host, client_name, credential),
        SessionRole::Observer => open_observer_session(host, client_name, credential),
        SessionRole::Controller => open_controller_session(host, client_name, credential),
    }
}

pub(crate) fn open_player_session(
    host: &Mutex<WorldHost>,
    client_name: &str,
    credential: SessionCredential,
) -> std::io::Result<OpenedSession> {
    match credential {
        SessionCredential::New => {
            let player = create_player(host, client_name)?;
            {
                let mut host = lock_host(host);
                if host.active_players.contains(&player) {
                    return Err(std::io::Error::other("session_already_active"));
                }
                host.active_players.insert(player);
            }
            let body_name = controlled_body_name(host, player);
            let observer = create_observer(host, client_name, &body_name)?;
            let token =
                mint_and_store_credential(host, "player", player.get(), Some(observer.get()))?;
            Ok(OpenedSession {
                observer_id: observer,
                player_id: Some(player),
                resume_token: Some(token),
            })
        }
        SessionCredential::Resume {
            subject_id,
            observer_id,
            token,
        } => {
            if !verify_credential(host, "player", subject_id, observer_id, &token)? {
                return Err(std::io::Error::other("credential_invalid"));
            }
            let player = PlayerId::new(subject_id);
            {
                let mut host = lock_host(host);
                let Some(state) = host.runtime.state() else {
                    return Err(std::io::Error::other("credential_invalid"));
                };
                if !state.players.contains_key(&player) {
                    return Err(std::io::Error::other("credential_invalid"));
                }
                if host.active_players.contains(&player) {
                    return Err(std::io::Error::other("session_already_active"));
                }
                ensure_playable_control(&mut host, player)?;
                host.active_players.insert(player);
            }
            let observer = resume_or_create_observer(host, client_name, player, observer_id)?;
            Ok(OpenedSession {
                observer_id: observer,
                player_id: Some(player),
                resume_token: None,
            })
        }
    }
}

pub(crate) fn open_observer_session(
    host: &Mutex<WorldHost>,
    client_name: &str,
    credential: SessionCredential,
) -> std::io::Result<OpenedSession> {
    match credential {
        SessionCredential::New => {
            // Embodied traveler Lens for overview; no control grant, no Player.
            let observer = create_observer(host, client_name, "traveler")?;
            let token = mint_and_store_credential(host, "observer", observer.get(), None)?;
            Ok(OpenedSession {
                observer_id: observer,
                player_id: None,
                resume_token: Some(token),
            })
        }
        SessionCredential::Resume {
            subject_id,
            observer_id,
            token,
        } => {
            let observer_raw = observer_id.unwrap_or(subject_id);
            if !verify_credential(host, "observer", subject_id, Some(observer_raw), &token)?
                && !verify_credential(host, "observer", subject_id, None, &token)?
            {
                return Err(std::io::Error::other("credential_invalid"));
            }
            let observer_id = ObserverId::new(subject_id);
            let host = lock_host(host);
            if host
                .runtime
                .get_observer(observer_id)
                .map_err(|error| std::io::Error::other(error.to_string()))?
                .is_none()
            {
                return Err(std::io::Error::other("credential_invalid"));
            }
            Ok(OpenedSession {
                observer_id,
                player_id: None,
                resume_token: None,
            })
        }
    }
}

pub(crate) fn open_controller_session(
    host: &Mutex<WorldHost>,
    client_name: &str,
    credential: SessionCredential,
) -> std::io::Result<OpenedSession> {
    match credential {
        SessionCredential::New => {
            let player = create_player(host, client_name)?;
            {
                let host = lock_host(host);
                if host.active_players.contains(&player) {
                    return Err(std::io::Error::other("session_already_active"));
                }
                // Controllers do not occupy active_players (ADR-0003 table).
            }
            let body_name = controlled_body_name(host, player);
            let observer = create_observer(host, client_name, &body_name)?;
            let token =
                mint_and_store_credential(host, "controller", player.get(), Some(observer.get()))?;
            Ok(OpenedSession {
                observer_id: observer,
                player_id: Some(player),
                resume_token: Some(token),
            })
        }
        SessionCredential::Resume {
            subject_id,
            observer_id,
            token,
        } => {
            if !verify_credential(host, "controller", subject_id, observer_id, &token)? {
                return Err(std::io::Error::other("credential_invalid"));
            }
            let player = PlayerId::new(subject_id);
            {
                let mut host = lock_host(host);
                let Some(state) = host.runtime.state() else {
                    return Err(std::io::Error::other("credential_invalid"));
                };
                if !state.players.contains_key(&player) {
                    return Err(std::io::Error::other("credential_invalid"));
                }
                ensure_playable_control(&mut host, player)?;
            }
            let observer = resume_or_create_observer(host, client_name, player, observer_id)?;
            Ok(OpenedSession {
                observer_id: observer,
                player_id: Some(player),
                resume_token: None,
            })
        }
    }
}

pub(crate) fn create_player(
    host: &Mutex<WorldHost>,
    client_name: &str,
) -> std::io::Result<PlayerId> {
    let mut host = lock_host(host);
    let known_players: std::collections::BTreeSet<PlayerId> = host
        .runtime
        .state()
        .map(|state| state.players.keys().copied().collect())
        .unwrap_or_default();

    let action_id = host.runtime.next_action_id();
    let account_id = AccountId::new(action_id.get());
    match host.runtime.submit(Action::CreatePlayer {
        action_id,
        account_id,
        display_name: client_name.into(),
    }) {
        Ok(ActionResult::Accepted(_) | ActionResult::Duplicate(_)) => {}
        Ok(ActionResult::Rejected { reason }) => {
            return Err(std::io::Error::other(reason));
        }
        Err(error) => return Err(std::io::Error::other(error.to_string())),
    }

    let player_id = host
        .runtime
        .state()
        .and_then(|state| {
            state
                .players
                .keys()
                .copied()
                .find(|player_id| !known_players.contains(player_id))
        })
        .ok_or_else(|| std::io::Error::other("player creation produced no identity"))?;

    ensure_playable_control(&mut host, player_id)?;
    Ok(player_id)
}

pub(crate) fn create_observer(
    host: &Mutex<WorldHost>,
    client_name: &str,
    body_name: &str,
) -> std::io::Result<ObserverId> {
    let mut host = lock_host(host);
    host.runtime
        .create_observer(client_name, &Lens::embodied(body_name))
        .map_err(|error| std::io::Error::other(error.to_string()))
}

pub(crate) fn resume_or_create_observer(
    host: &Mutex<WorldHost>,
    client_name: &str,
    player: PlayerId,
    observer_id: Option<u64>,
) -> std::io::Result<ObserverId> {
    if let Some(raw) = observer_id {
        let observer_id = ObserverId::new(raw);
        let host = lock_host(host);
        if host
            .runtime
            .get_observer(observer_id)
            .map_err(|error| std::io::Error::other(error.to_string()))?
            .is_none()
        {
            return Err(std::io::Error::other("credential_invalid"));
        }
        return Ok(observer_id);
    }
    let body_name = controlled_body_name(host, player);
    create_observer(host, client_name, &body_name)
}

pub(crate) fn mint_and_store_credential(
    host: &Mutex<WorldHost>,
    role: &str,
    subject_id: u64,
    observer_id: Option<u64>,
) -> std::io::Result<String> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).map_err(|error| std::io::Error::other(error.to_string()))?;
    let token = hex::encode(bytes);
    let hash = Sha256::digest(token.as_bytes());
    let mut host = lock_host(host);
    host.runtime
        .create_session_credential(role, subject_id, observer_id, hash.as_slice())
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    Ok(token)
}

pub(crate) fn verify_credential(
    host: &Mutex<WorldHost>,
    role: &str,
    subject_id: u64,
    observer_id: Option<u64>,
    token: &str,
) -> std::io::Result<bool> {
    let hash = Sha256::digest(token.as_bytes());
    let host = lock_host(host);
    host.runtime
        .verify_session_credential(role, subject_id, observer_id, hash.as_slice())
        .map_err(|error| std::io::Error::other(error.to_string()))
}

pub(crate) fn external_ai_controller_allowed(action: &ClientAction) -> bool {
    matches!(
        action,
        ClientAction::Move { .. }
            | ClientAction::HarvestTree { .. }
            | ClientAction::LearnShelterRecipe
            | ClientAction::StartBuildShelter
            | ClientAction::CreateBarterOffer
            | ClientAction::AcceptOffer { .. }
            | ClientAction::TeachShelterRecipe { .. }
            | ClientAction::ObserveShelterBuild
    )
}

/// Ensures a durable Traveler body for a Session Player (`traveler-<player_id>`).
///
/// Legacy seed bodies `traveler` / `trader` remain NPCs and are never reclaimed.
pub(crate) fn ensure_playable_control(
    host: &mut WorldHost,
    player_id: PlayerId,
) -> std::io::Result<()> {
    {
        let Some(state) = host.runtime.state() else {
            return Ok(());
        };
        if !state.entities_controlled_by(player_id).is_empty() {
            return Ok(());
        }
    }

    let body_name = format!("traveler-{}", player_id.get());
    let existing = {
        let Some(state) = host.runtime.state() else {
            return Err(std::io::Error::other("world missing"));
        };
        state.entities.values().find_map(|entity| {
            (entity.kind == EntityKind::Traveler && entity.name == body_name).then_some(entity.id)
        })
    };

    let entity_id = if let Some(entity_id) = existing {
        let holder = {
            let state = host.runtime.state().expect("world");
            state
                .controls
                .values()
                .find(|grant| grant.entity_id == entity_id)
                .map(|grant| grant.player_id)
        };
        if let Some(holder) = holder {
            if holder != player_id {
                return Err(std::io::Error::other(
                    "player body is bound to a different Player",
                ));
            }
            return Ok(());
        }
        entity_id
    } else {
        let action_id = host.runtime.next_action_id();
        match host.runtime.submit(Action::CreateEntity {
            action_id,
            name: body_name.clone(),
        }) {
            Ok(ActionResult::Accepted(_) | ActionResult::Duplicate(_)) => {}
            Ok(ActionResult::Rejected { reason }) => {
                return Err(std::io::Error::other(reason));
            }
            Err(error) => return Err(std::io::Error::other(error.to_string())),
        }
        host.runtime
            .state()
            .and_then(|state| {
                state.entities.values().find_map(|entity| {
                    (entity.kind == EntityKind::Traveler && entity.name == body_name)
                        .then_some(entity.id)
                })
            })
            .ok_or_else(|| std::io::Error::other("failed to create player body"))?
    };

    grant_control(host, player_id, entity_id)
}

pub(crate) fn grant_control(
    host: &mut WorldHost,
    player_id: PlayerId,
    entity_id: EntityId,
) -> std::io::Result<()> {
    let action_id = host.runtime.next_action_id();
    match host.runtime.submit(Action::GrantEntityControl {
        action_id,
        player_id,
        entity_id,
    }) {
        Ok(ActionResult::Accepted(_) | ActionResult::Duplicate(_)) => Ok(()),
        Ok(ActionResult::Rejected { reason }) => Err(std::io::Error::other(reason)),
        Err(error) => Err(std::io::Error::other(error.to_string())),
    }
}

pub(crate) fn controlled_entity(
    state: &nexus_domain::WorldState,
    player_id: PlayerId,
) -> Option<EntityId> {
    state.entities_controlled_by(player_id).into_iter().next()
}

pub(crate) fn controlled_body_name(host: &Mutex<WorldHost>, player_id: PlayerId) -> String {
    let host = lock_host(host);
    let Some(state) = host.runtime.state() else {
        return "traveler".into();
    };
    controlled_entity(state, player_id)
        .and_then(|entity_id| state.entities.get(&entity_id))
        .map_or_else(|| "traveler".into(), |entity| entity.name.clone())
}

pub(crate) fn require_session(
    writer: &mut TcpStream,
    session: &SessionContext,
) -> std::io::Result<bool> {
    if session.open {
        return Ok(true);
    }
    send(
        writer,
        &ServerMessage::Error {
            message: "session not open".into(),
        },
    )?;
    Ok(false)
}
