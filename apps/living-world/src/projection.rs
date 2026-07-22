//! Lens projections and Action outcome wire mapping.

use std::fmt::Write as _;
use std::net::TcpStream;
use std::sync::Mutex;

use nexus_core::ObserverId;
use nexus_protocol::{ActionOutcome, ServerMessage};
use nexus_runtime::StoredActionOutcome;

use crate::host::{WorldHost, lock_host};
use crate::wire::send;

pub(crate) fn resolve_outcome(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    action_id: u64,
) -> std::io::Result<Option<ActionOutcome>> {
    let host = lock_host(host);
    let stored = host
        .runtime
        .observer_action_outcome(observer_id, action_id)
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    Ok(stored.map(stored_to_wire))
}

pub(crate) fn projection_text(
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
) -> std::io::Result<(u64, String)> {
    let host = lock_host(host);
    let observer = host
        .runtime
        .get_observer(observer_id)
        .map_err(|error| std::io::Error::other(error.to_string()))?
        .ok_or_else(|| std::io::Error::other("observer missing"))?;
    let state = host
        .runtime
        .state()
        .ok_or_else(|| std::io::Error::other("world missing"))?;
    let mut text = state.project_for_lens_with_presence(&observer.lens, &host.active_players);
    if let Some(body) = state.primary_entity() {
        if let Some(projection) = host.runtime.project_reputation("builders_guild", body.id) {
            let _ = write!(
                text,
                "\nguild:{} stance={:?} policy_v{} evidence={}",
                projection.context,
                projection.stance,
                projection.policy_version,
                projection.evidence_event_ids.len()
            );
        }
    }
    // Private notes are intentionally omitted from public projections.
    Ok((state.revision.get(), text))
}

pub(crate) fn current_revision(host: &Mutex<WorldHost>) -> Option<u64> {
    let host = lock_host(host);
    host.runtime.state().map(|state| state.revision.get())
}

pub(crate) fn send_projection_snapshot(
    writer: &mut TcpStream,
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
) -> std::io::Result<()> {
    let (revision, text) = projection_text(host, observer_id)?;
    send(
        writer,
        &ServerMessage::ProjectionSnapshot {
            observer_id: observer_id.get(),
            revision,
            text,
        },
    )
}

pub(crate) fn send_projection_update(
    writer: &mut TcpStream,
    host: &Mutex<WorldHost>,
    observer_id: ObserverId,
    from_revision: u64,
) -> std::io::Result<()> {
    let (to_revision, text) = projection_text(host, observer_id)?;
    if from_revision == 0 || to_revision <= from_revision {
        return send(
            writer,
            &ServerMessage::ProjectionSnapshot {
                observer_id: observer_id.get(),
                revision: to_revision,
                text,
            },
        );
    }
    send(
        writer,
        &ServerMessage::ProjectionDelta {
            observer_id: observer_id.get(),
            from_revision,
            to_revision,
            text,
        },
    )
}

pub(crate) fn stored_to_wire(outcome: StoredActionOutcome) -> ActionOutcome {
    match outcome {
        StoredActionOutcome::Accepted => ActionOutcome::Accepted,
        StoredActionOutcome::Duplicate => ActionOutcome::Duplicate,
        StoredActionOutcome::Rejected { reason } => ActionOutcome::Rejected { reason },
    }
}
