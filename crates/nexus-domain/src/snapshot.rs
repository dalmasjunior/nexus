//! State Snapshots.
//!
//! Snapshots accelerate reconstruction. They are never Events and never replace
//! authoritative Event history.

use nexus_core::{SnapshotId, StreamId, WorldId, WorldTime};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::state::WorldState;

/// Snapshot payload schema version.
pub const SNAPSHOT_SCHEMA_VERSION: u32 = 1;
/// Rule version stamped into Snapshots at creation time.
pub const SNAPSHOT_RULE_VERSION: u32 = 1;

/// Explicit Snapshot scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SnapshotScope {
    /// Entire World State.
    World,
}

/// Persisted materialization of State at a known Event position.
///
/// Snapshots are not Events. They must not be appended to the Event stream.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotRecord {
    /// Snapshot identity.
    pub id: SnapshotId,
    /// World identity.
    pub world_id: WorldId,
    /// Snapshot scope.
    pub scope: SnapshotScope,
    /// Stream covered by this Snapshot.
    pub stream_id: StreamId,
    /// Last included stream revision.
    pub included_stream_revision: u64,
    /// Last included global commit position.
    pub included_commit_position: u64,
    /// World Time captured in the materialization.
    pub world_time: WorldTime,
    /// Snapshot schema version.
    pub schema_version: u32,
    /// Rule version active when the Snapshot was created.
    pub rule_version: u32,
    /// Wall-clock creation time in milliseconds.
    pub created_at_ms: u64,
    /// Integrity hash of the canonical State payload.
    pub integrity_hash: String,
    /// Materialized State at the included Event position.
    pub state: WorldState,
}

impl SnapshotRecord {
    /// Builds a World-scoped Snapshot from current State and Event position metadata.
    pub fn capture_world(
        id: SnapshotId,
        stream_id: StreamId,
        included_stream_revision: u64,
        included_commit_position: u64,
        created_at_ms: u64,
        state: WorldState,
    ) -> nexus_core::NexusResult<Self> {
        let integrity_hash = canonical_state_hash(&state)?;
        Ok(Self {
            id,
            world_id: state.world_id(),
            scope: SnapshotScope::World,
            stream_id,
            included_stream_revision,
            included_commit_position,
            world_time: state.clock.time,
            schema_version: SNAPSHOT_SCHEMA_VERSION,
            rule_version: SNAPSHOT_RULE_VERSION,
            created_at_ms,
            integrity_hash,
            state,
        })
    }

    /// Validates schema, integrity hash, and World identity consistency.
    pub fn validate(&self) -> nexus_core::NexusResult<()> {
        if self.schema_version != SNAPSHOT_SCHEMA_VERSION {
            return Err(nexus_core::NexusError::Invariant(
                "unsupported snapshot schema version",
            ));
        }
        if self.scope != SnapshotScope::World {
            return Err(nexus_core::NexusError::Invariant(
                "unsupported snapshot scope",
            ));
        }
        if self.state.world_id() != self.world_id {
            return Err(nexus_core::NexusError::Invariant(
                "snapshot world identity mismatch",
            ));
        }
        if self.state.clock.time != self.world_time {
            return Err(nexus_core::NexusError::Invariant(
                "snapshot world time mismatch",
            ));
        }
        let expected = canonical_state_hash(&self.state)?;
        if expected != self.integrity_hash {
            return Err(nexus_core::NexusError::Invariant(
                "snapshot integrity hash mismatch",
            ));
        }
        Ok(())
    }
}

/// Returns a stable hex-encoded SHA-256 of the canonical State JSON.
pub fn canonical_state_hash(state: &WorldState) -> nexus_core::NexusResult<String> {
    let json = serde_json::to_vec(state)
        .map_err(|error| nexus_core::NexusError::Persistence(format!("state json: {error}")))?;
    let digest = Sha256::digest(json);
    Ok(hex::encode(digest))
}
