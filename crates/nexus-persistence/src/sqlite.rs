//! SQLite-backed durable Event journal.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use nexus_core::{
    ActionId, EventId, NexusError, NexusResult, ObserverId, ScheduleId, SnapshotId, StreamId,
    WorldId, WorldTime,
};
use nexus_domain::{
    DurableSchedule, Lens, ScheduleKind, ScheduleStatus, SnapshotRecord, SnapshotScope, WorldState,
};
use nexus_events::{
    AppendBatch, ClientActionBinding, DomainEvent, EventJournal, EventRecord,
    PersistedActionOutcome,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

/// Durable Event journal persisted in a SQLite database file.
pub struct SqliteEventJournal {
    conn: Connection,
}

/// Persisted Observer record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredObserver {
    /// Observer identity.
    pub observer_id: ObserverId,
    /// Creating Client label.
    pub client_name: String,
    /// Authorized Lens.
    pub lens: Lens,
}

/// Durable Client Action outcome for Observer recovery.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StoredActionOutcome {
    /// Accepted.
    Accepted,
    /// Duplicate replay.
    Duplicate,
    /// Rejected.
    Rejected {
        /// Reason.
        reason: String,
    },
}

impl SqliteEventJournal {
    /// Opens or creates a journal at `path`.
    #[allow(clippy::too_many_lines)]
    pub fn open(path: impl AsRef<Path>) -> NexusResult<Self> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|error| {
                NexusError::Persistence(format!("create data directory: {error}"))
            })?;
        }
        let conn = Connection::open(path)
            .map_err(|error| NexusError::Persistence(format!("open sqlite: {error}")))?;
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;
            CREATE TABLE IF NOT EXISTS events (
                commit_position INTEGER PRIMARY KEY AUTOINCREMENT,
                event_id INTEGER NOT NULL UNIQUE,
                action_id INTEGER NOT NULL,
                world_id INTEGER NOT NULL,
                stream_id INTEGER NOT NULL,
                stream_revision INTEGER NOT NULL,
                world_time INTEGER NOT NULL,
                recorded_at_ms INTEGER NOT NULL,
                schema_version INTEGER NOT NULL,
                rule_version INTEGER NOT NULL,
                event_type TEXT NOT NULL,
                payload_json TEXT NOT NULL,
                UNIQUE (stream_id, stream_revision)
            );
            CREATE TABLE IF NOT EXISTS action_outcomes (
                action_id INTEGER PRIMARY KEY,
                kind TEXT NOT NULL,
                reason TEXT,
                event_ids_json TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_events_world
                ON events (world_id, commit_position);
            CREATE TABLE IF NOT EXISTS snapshots (
                snapshot_id INTEGER PRIMARY KEY,
                world_id INTEGER NOT NULL,
                scope TEXT NOT NULL,
                stream_id INTEGER NOT NULL,
                included_stream_revision INTEGER NOT NULL,
                included_commit_position INTEGER NOT NULL,
                world_time INTEGER NOT NULL,
                schema_version INTEGER NOT NULL,
                rule_version INTEGER NOT NULL,
                created_at_ms INTEGER NOT NULL,
                integrity_hash TEXT NOT NULL,
                state_json TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_snapshots_world
                ON snapshots (world_id, included_commit_position DESC, snapshot_id DESC);
            CREATE TABLE IF NOT EXISTS schedules (
                schedule_id INTEGER PRIMARY KEY,
                world_id INTEGER NOT NULL,
                due_at INTEGER NOT NULL,
                kind_json TEXT NOT NULL,
                status TEXT NOT NULL,
                updated_commit_position INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_schedules_due
                ON schedules (world_id, status, due_at);
            CREATE TABLE IF NOT EXISTS world_time_anchor (
                world_id INTEGER PRIMARY KEY,
                world_time INTEGER NOT NULL,
                wall_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS observers (
                observer_id INTEGER PRIMARY KEY,
                client_name TEXT NOT NULL,
                lens_json TEXT NOT NULL,
                created_at_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS observer_actions (
                observer_id INTEGER NOT NULL,
                client_action_id INTEGER NOT NULL,
                outcome_json TEXT NOT NULL,
                PRIMARY KEY (observer_id, client_action_id)
            );
            CREATE TABLE IF NOT EXISTS session_credentials (
                credential_id INTEGER PRIMARY KEY AUTOINCREMENT,
                role TEXT NOT NULL,
                subject_id INTEGER NOT NULL,
                observer_id INTEGER,
                token_hash BLOB NOT NULL UNIQUE,
                created_at_ms INTEGER NOT NULL,
                revoked_at_ms INTEGER
            );
            CREATE INDEX IF NOT EXISTS idx_session_credentials_subject
                ON session_credentials (role, subject_id, revoked_at_ms);
            CREATE TABLE IF NOT EXISTS client_action_outcomes (
                player_id INTEGER NOT NULL,
                client_action_id INTEGER NOT NULL,
                observer_id INTEGER NOT NULL,
                payload_hash BLOB NOT NULL,
                internal_action_id INTEGER,
                outcome_json TEXT NOT NULL,
                PRIMARY KEY (player_id, client_action_id)
            );
            CREATE INDEX IF NOT EXISTS idx_client_action_observer
                ON client_action_outcomes (observer_id, client_action_id);
            ",
        )
        .map_err(|error| NexusError::Persistence(format!("migrate sqlite: {error}")))?;
        let mut journal = Self { conn };
        journal.rebuild_schedule_projection_if_empty()?;
        info!(path = %path.display(), "opened sqlite event journal");
        Ok(journal)
    }

    /// Pending schedules due at or before `as_of`.
    pub fn due_schedules(
        &self,
        world_id: WorldId,
        as_of: WorldTime,
    ) -> NexusResult<Vec<DurableSchedule>> {
        self.schedules_by_status(world_id, ScheduleStatus::Pending, Some(as_of))
    }

    /// Lists schedules for a World, optionally filtered by status.
    pub fn list_schedules(
        &self,
        world_id: WorldId,
        status: Option<ScheduleStatus>,
    ) -> NexusResult<Vec<DurableSchedule>> {
        if let Some(status) = status {
            return self.schedules_by_status(world_id, status, None);
        }
        let mut stmt = self
            .conn
            .prepare(
                "
                SELECT schedule_id, world_id, due_at, kind_json, status,
                       updated_commit_position
                FROM schedules
                WHERE world_id = ?1
                ORDER BY schedule_id ASC
                ",
            )
            .map_err(|error| NexusError::Persistence(format!("prepare list_schedules: {error}")))?;
        let rows = stmt
            .query_map(params![world_id.get()], Self::map_schedule_row)
            .map_err(|error| NexusError::Persistence(format!("query list_schedules: {error}")))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| NexusError::Persistence(format!("decode list_schedules: {error}")))
    }

    /// Returns one durable schedule by identity.
    pub fn get_schedule(&self, schedule_id: ScheduleId) -> NexusResult<Option<DurableSchedule>> {
        self.conn
            .query_row(
                "
                SELECT schedule_id, world_id, due_at, kind_json, status, updated_commit_position
                FROM schedules
                WHERE schedule_id = ?1
                ",
                params![schedule_id.get()],
                Self::map_schedule_row,
            )
            .optional()
            .map_err(|error| NexusError::Persistence(format!("get schedule: {error}")))
    }

    /// Returns the wall-clock anchor used for downtime catch-up.
    pub fn world_time_anchor(&self, world_id: WorldId) -> NexusResult<Option<(WorldTime, u64)>> {
        self.conn
            .query_row(
                "
                SELECT world_time, wall_ms
                FROM world_time_anchor
                WHERE world_id = ?1
                ",
                params![world_id.get()],
                |row| Ok((WorldTime::new(row.get(0)?), row.get(1)?)),
            )
            .optional()
            .map_err(|error| NexusError::Persistence(format!("world time anchor: {error}")))
    }

    /// Test helper: backdates the wall-clock anchor to simulate downtime.
    pub fn backdate_world_time_anchor(
        &mut self,
        world_id: WorldId,
        wall_ms: u64,
    ) -> NexusResult<()> {
        let changed = self
            .conn
            .execute(
                "
                UPDATE world_time_anchor
                SET wall_ms = ?1
                WHERE world_id = ?2
                ",
                params![wall_ms, world_id.get()],
            )
            .map_err(|error| NexusError::Persistence(format!("backdate anchor: {error}")))?;
        if changed == 0 {
            return Err(NexusError::NotFound("world time anchor"));
        }
        Ok(())
    }

    /// Creates a durable Observer record.
    pub fn create_observer(
        &mut self,
        observer_id: ObserverId,
        client_name: &str,
        lens: &Lens,
    ) -> NexusResult<()> {
        let lens_json = serde_json::to_string(lens)
            .map_err(|error| NexusError::Persistence(format!("serialize lens: {error}")))?;
        self.conn
            .execute(
                "
                INSERT INTO observers (observer_id, client_name, lens_json, created_at_ms)
                VALUES (?1, ?2, ?3, ?4)
                ",
                params![observer_id.get(), client_name, lens_json, now_ms()],
            )
            .map_err(|error| NexusError::Persistence(format!("insert observer: {error}")))?;
        Ok(())
    }

    /// Loads an Observer by identity.
    pub fn get_observer(&self, observer_id: ObserverId) -> NexusResult<Option<StoredObserver>> {
        self.conn
            .query_row(
                "
                SELECT observer_id, client_name, lens_json
                FROM observers
                WHERE observer_id = ?1
                ",
                params![observer_id.get()],
                |row| {
                    let lens_json: String = row.get(2)?;
                    let lens: Lens = serde_json::from_str(&lens_json).map_err(|error| {
                        rusqlite::Error::FromSqlConversionFailure(
                            2,
                            rusqlite::types::Type::Text,
                            Box::new(error),
                        )
                    })?;
                    Ok(StoredObserver {
                        observer_id: ObserverId::new(row.get(0)?),
                        client_name: row.get(1)?,
                        lens,
                    })
                },
            )
            .optional()
            .map_err(|error| NexusError::Persistence(format!("get observer: {error}")))
    }

    /// Returns the next Observer identity to allocate.
    pub fn next_observer_id(&self) -> NexusResult<ObserverId> {
        let max: u64 = self
            .conn
            .query_row(
                "SELECT COALESCE(MAX(observer_id), 0) FROM observers",
                [],
                |row| row.get(0),
            )
            .map_err(|error| NexusError::Persistence(format!("next observer id: {error}")))?;
        Ok(ObserverId::new(max + 1))
    }

    /// Persists a Client Action outcome for an Observer (lost-response recovery).
    pub fn remember_observer_action(
        &mut self,
        observer_id: ObserverId,
        client_action_id: u64,
        outcome: &StoredActionOutcome,
    ) -> NexusResult<()> {
        let outcome_json = serde_json::to_string(outcome)
            .map_err(|error| NexusError::Persistence(format!("serialize outcome: {error}")))?;
        self.conn
            .execute(
                "
                INSERT INTO observer_actions (observer_id, client_action_id, outcome_json)
                VALUES (?1, ?2, ?3)
                ON CONFLICT(observer_id, client_action_id) DO NOTHING
                ",
                params![observer_id.get(), client_action_id, outcome_json],
            )
            .map_err(|error| {
                NexusError::Persistence(format!("remember observer action: {error}"))
            })?;
        Ok(())
    }

    /// Resolves a previously remembered Observer Action outcome.
    pub fn observer_action_outcome(
        &self,
        observer_id: ObserverId,
        client_action_id: u64,
    ) -> NexusResult<Option<StoredActionOutcome>> {
        let row = self
            .conn
            .query_row(
                "
                SELECT outcome_json
                FROM observer_actions
                WHERE observer_id = ?1 AND client_action_id = ?2
                ",
                params![observer_id.get(), client_action_id],
                |row| row.get::<_, String>(0),
            )
            .optional()
            .map_err(|error| {
                NexusError::Persistence(format!("observer action outcome: {error}"))
            })?;
        let Some(outcome_json) = row else {
            return Ok(None);
        };
        let outcome = serde_json::from_str(&outcome_json)
            .map_err(|error| NexusError::Persistence(format!("decode outcome: {error}")))?;
        Ok(Some(outcome))
    }

    /// Stores a session credential hash (never the raw token).
    pub fn create_credential(
        &mut self,
        role: &str,
        subject_id: u64,
        observer_id: Option<u64>,
        token_hash: &[u8],
    ) -> NexusResult<u64> {
        if token_hash.len() != 32 {
            return Err(NexusError::InvalidRequest("token hash must be 32 bytes"));
        }
        // Revoke any prior active credential for the same subject/role.
        self.conn
            .execute(
                "
                UPDATE session_credentials
                SET revoked_at_ms = ?1
                WHERE role = ?2 AND subject_id = ?3 AND revoked_at_ms IS NULL
                ",
                params![now_ms(), role, subject_id],
            )
            .map_err(|error| {
                NexusError::Persistence(format!("revoke prior credential: {error}"))
            })?;
        self.conn
            .execute(
                "
                INSERT INTO session_credentials (
                    role, subject_id, observer_id, token_hash, created_at_ms, revoked_at_ms
                ) VALUES (?1, ?2, ?3, ?4, ?5, NULL)
                ",
                params![role, subject_id, observer_id, token_hash, now_ms()],
            )
            .map_err(|error| NexusError::Persistence(format!("create credential: {error}")))?;
        Ok(u64::try_from(self.conn.last_insert_rowid()).unwrap_or(0))
    }

    /// Verifies a credential hash for an active (non-revoked) row.
    ///
    /// Compares digests in constant time. Returns false for any mismatch,
    /// unknown subject, or revoked credential (no existence oracle to callers).
    /// When `observer_id` is `Some`, the stored observer must match.
    pub fn verify_credential(
        &self,
        role: &str,
        subject_id: u64,
        observer_id: Option<u64>,
        token_hash: &[u8],
    ) -> NexusResult<bool> {
        if token_hash.len() != 32 {
            return Ok(false);
        }
        let row: Option<(Vec<u8>, Option<u64>)> = self
            .conn
            .query_row(
                "
                SELECT token_hash, observer_id
                FROM session_credentials
                WHERE role = ?1 AND subject_id = ?2 AND revoked_at_ms IS NULL
                ORDER BY credential_id DESC
                LIMIT 1
                ",
                params![role, subject_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(|error| NexusError::Persistence(format!("verify credential: {error}")))?;
        let Some((stored_hash, stored_observer)) = row else {
            return Ok(false);
        };
        if let Some(expected_observer) = observer_id {
            if stored_observer != Some(expected_observer) {
                return Ok(false);
            }
        }
        Ok(constant_time_eq(&stored_hash, token_hash))
    }

    /// Revokes all active credentials for a subject/role.
    pub fn revoke_credential(&mut self, role: &str, subject_id: u64) -> NexusResult<()> {
        self.conn
            .execute(
                "
                UPDATE session_credentials
                SET revoked_at_ms = ?1
                WHERE role = ?2 AND subject_id = ?3 AND revoked_at_ms IS NULL
                ",
                params![now_ms(), role, subject_id],
            )
            .map_err(|error| NexusError::Persistence(format!("revoke credential: {error}")))?;
        Ok(())
    }

    fn schedules_by_status(
        &self,
        world_id: WorldId,
        status: ScheduleStatus,
        due_at_most: Option<WorldTime>,
    ) -> NexusResult<Vec<DurableSchedule>> {
        if let Some(as_of) = due_at_most {
            let mut stmt = self
                .conn
                .prepare(
                    "
                    SELECT schedule_id, world_id, due_at, kind_json, status,
                           updated_commit_position
                    FROM schedules
                    WHERE world_id = ?1
                      AND status = ?2
                      AND due_at <= ?3
                    ORDER BY due_at ASC, schedule_id ASC
                    ",
                )
                .map_err(|error| {
                    NexusError::Persistence(format!("prepare due_schedules: {error}"))
                })?;
            let rows = stmt
                .query_map(
                    params![world_id.get(), status.as_str(), as_of.get()],
                    Self::map_schedule_row,
                )
                .map_err(|error| {
                    NexusError::Persistence(format!("query due_schedules: {error}"))
                })?;
            return rows.collect::<Result<Vec<_>, _>>().map_err(|error| {
                NexusError::Persistence(format!("decode due_schedules: {error}"))
            });
        }
        let mut stmt = self
            .conn
            .prepare(
                "
                SELECT schedule_id, world_id, due_at, kind_json, status, updated_commit_position
                FROM schedules
                WHERE world_id = ?1 AND status = ?2
                ORDER BY schedule_id ASC
                ",
            )
            .map_err(|error| {
                NexusError::Persistence(format!("prepare schedules_by_status: {error}"))
            })?;
        let rows = stmt
            .query_map(
                params![world_id.get(), status.as_str()],
                Self::map_schedule_row,
            )
            .map_err(|error| {
                NexusError::Persistence(format!("query schedules_by_status: {error}"))
            })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|error| {
            NexusError::Persistence(format!("decode schedules_by_status: {error}"))
        })
    }

    fn map_schedule_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<DurableSchedule> {
        let kind_json: String = row.get(3)?;
        let kind: ScheduleKind = serde_json::from_str(&kind_json).map_err(|error| {
            rusqlite::Error::FromSqlConversionFailure(
                3,
                rusqlite::types::Type::Text,
                Box::new(error),
            )
        })?;
        let status_raw: String = row.get(4)?;
        let status = ScheduleStatus::parse(&status_raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                4,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("unknown schedule status: {status_raw}"),
                )),
            )
        })?;
        Ok(DurableSchedule {
            id: ScheduleId::new(row.get(0)?),
            world_id: WorldId::new(row.get(1)?),
            due_at: WorldTime::new(row.get(2)?),
            kind,
            status,
            updated_commit_position: row.get(5)?,
        })
    }

    fn rebuild_schedule_projection_if_empty(&mut self) -> NexusResult<()> {
        let count: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM schedules", [], |row| row.get(0))
            .map_err(|error| NexusError::Persistence(format!("count schedules: {error}")))?;
        if count > 0 {
            return Ok(());
        }
        let events = self.read_stream(StreamId::new(1))?;
        if events.is_empty() {
            return Ok(());
        }
        let tx = self.conn.transaction().map_err(|error| {
            NexusError::Persistence(format!("begin rebuild schedules: {error}"))
        })?;
        for event in &events {
            Self::project_schedule(&tx, event)?;
            Self::touch_world_time_anchor(
                &tx,
                event.world_id,
                event.world_time,
                event.recorded_at_ms,
            )?;
        }
        tx.commit().map_err(|error| {
            NexusError::Persistence(format!("commit rebuild schedules: {error}"))
        })?;
        Ok(())
    }

    #[allow(
        clippy::too_many_lines,
        clippy::match_same_arms,
        clippy::collapsible_match
    )]
    fn project_schedule(tx: &Transaction<'_>, event: &EventRecord) -> NexusResult<()> {
        match &event.payload {
            DomainEvent::SaplingPlanted {
                world_id,
                entity_id,
                schedule_id,
                matures_at,
                completes_schedule_id,
                ..
            } => {
                if let Some(completed) = completes_schedule_id {
                    Self::set_schedule_status(
                        tx,
                        *completed,
                        ScheduleStatus::Completed,
                        event.commit_position,
                    )?;
                }
                let kind = ScheduleKind::MatureSapling {
                    sapling_id: *entity_id,
                };
                Self::insert_pending_schedule(
                    tx,
                    *schedule_id,
                    *world_id,
                    *matures_at,
                    &kind,
                    event.commit_position,
                )?;
            }
            DomainEvent::ForestRegrowthScheduled {
                world_id,
                schedule_id,
                boundary_id,
                sapling_id,
                maturation_schedule_id,
                name,
                due_at,
            } => {
                let kind = ScheduleKind::RegrowForest {
                    boundary_id: *boundary_id,
                    sapling_id: *sapling_id,
                    maturation_schedule_id: *maturation_schedule_id,
                    name: name.clone(),
                };
                Self::insert_pending_schedule(
                    tx,
                    *schedule_id,
                    *world_id,
                    *due_at,
                    &kind,
                    event.commit_position,
                )?;
            }
            DomainEvent::CraftingProcessStarted {
                world_id,
                process_id,
                recipe_id,
                initiator_id,
                consumed_batch_id,
                shelter_id,
                schedule_id,
                completes_at,
                ..
            } => {
                let kind = ScheduleKind::CompleteCraftingProcess {
                    process_id: *process_id,
                    shelter_id: *shelter_id,
                    initiator_id: *initiator_id,
                    consumed_batch_id: *consumed_batch_id,
                    recipe_id: recipe_id.clone(),
                };
                Self::insert_pending_schedule(
                    tx,
                    *schedule_id,
                    *world_id,
                    *completes_at,
                    &kind,
                    event.commit_position,
                )?;
            }
            DomainEvent::HarvestProcessStarted {
                world_id,
                process_id,
                tree_id,
                harvester_id,
                wood_batch_id,
                schedule_id,
                completes_at,
                ..
            } => {
                let kind = ScheduleKind::CompleteHarvest {
                    process_id: *process_id,
                    tree_id: *tree_id,
                    harvester_id: *harvester_id,
                    wood_batch_id: *wood_batch_id,
                };
                Self::insert_pending_schedule(
                    tx,
                    *schedule_id,
                    *world_id,
                    *completes_at,
                    &kind,
                    event.commit_position,
                )?;
            }
            DomainEvent::DebtCreated {
                world_id,
                debt_id,
                debtor_id,
                creditor_id,
                owed_batch_id,
                schedule_id,
                due_at,
                ..
            } => {
                let kind = ScheduleKind::DebtDue {
                    debt_id: *debt_id,
                    debtor_id: *debtor_id,
                    creditor_id: *creditor_id,
                    owed_batch_id: *owed_batch_id,
                };
                Self::insert_pending_schedule(
                    tx,
                    *schedule_id,
                    *world_id,
                    *due_at,
                    &kind,
                    event.commit_position,
                )?;
            }
            DomainEvent::CreatureRespawnScheduled {
                world_id,
                schedule_id,
                definition_id,
                boundary_id,
                entity_id,
                due_at,
            } => {
                let kind = ScheduleKind::CreatureRespawn {
                    definition_id: definition_id.clone(),
                    boundary_id: *boundary_id,
                    entity_id: *entity_id,
                };
                Self::insert_pending_schedule(
                    tx,
                    *schedule_id,
                    *world_id,
                    *due_at,
                    &kind,
                    event.commit_position,
                )?;
            }
            DomainEvent::CreatureSpawned {
                completes_schedule_id: Some(schedule_id),
                ..
            } => {
                Self::set_schedule_status(
                    tx,
                    *schedule_id,
                    ScheduleStatus::Completed,
                    event.commit_position,
                )?;
            }
            DomainEvent::SaplingMatured { schedule_id, .. }
            | DomainEvent::CraftingProcessCompleted { schedule_id, .. }
            | DomainEvent::DebtDefaulted { schedule_id, .. } => {
                Self::set_schedule_status(
                    tx,
                    *schedule_id,
                    ScheduleStatus::Completed,
                    event.commit_position,
                )?;
            }
            DomainEvent::TreeHarvested {
                schedule_id: Some(schedule_id),
                ..
            } => {
                Self::set_schedule_status(
                    tx,
                    *schedule_id,
                    ScheduleStatus::Completed,
                    event.commit_position,
                )?;
            }
            DomainEvent::ScheduleVoided { schedule_id, .. } => {
                Self::set_schedule_status(
                    tx,
                    *schedule_id,
                    ScheduleStatus::Voided,
                    event.commit_position,
                )?;
            }
            DomainEvent::ScheduleCancelled { schedule_id, .. }
            | DomainEvent::CraftingProcessCancelled { schedule_id, .. }
            | DomainEvent::HarvestProcessCancelled { schedule_id, .. }
            | DomainEvent::DebtRepaid { schedule_id, .. } => {
                Self::set_schedule_status(
                    tx,
                    *schedule_id,
                    ScheduleStatus::Cancelled,
                    event.commit_position,
                )?;
            }
            _ => {}
        }
        Ok(())
    }

    fn insert_pending_schedule(
        tx: &Transaction<'_>,
        schedule_id: ScheduleId,
        world_id: WorldId,
        due_at: WorldTime,
        kind: &ScheduleKind,
        commit_position: u64,
    ) -> NexusResult<()> {
        let kind_json = serde_json::to_string(kind).map_err(|error| {
            NexusError::Persistence(format!("serialize schedule kind: {error}"))
        })?;
        tx.execute(
            "
            INSERT INTO schedules (
                schedule_id, world_id, due_at, kind_json, status, updated_commit_position
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            ",
            params![
                schedule_id.get(),
                world_id.get(),
                due_at.get(),
                kind_json,
                ScheduleStatus::Pending.as_str(),
                commit_position,
            ],
        )
        .map_err(|error| NexusError::Persistence(format!("insert schedule: {error}")))?;
        Ok(())
    }

    fn set_schedule_status(
        tx: &Transaction<'_>,
        schedule_id: ScheduleId,
        status: ScheduleStatus,
        commit_position: u64,
    ) -> NexusResult<()> {
        let changed = tx
            .execute(
                "
                UPDATE schedules
                SET status = ?1, updated_commit_position = ?2
                WHERE schedule_id = ?3
                ",
                params![status.as_str(), commit_position, schedule_id.get()],
            )
            .map_err(|error| NexusError::Persistence(format!("update schedule status: {error}")))?;
        if changed == 0 {
            return Err(NexusError::Invariant("schedule projection missing"));
        }
        Ok(())
    }

    fn touch_world_time_anchor(
        tx: &Transaction<'_>,
        world_id: WorldId,
        world_time: WorldTime,
        wall_ms: u64,
    ) -> NexusResult<()> {
        tx.execute(
            "
            INSERT INTO world_time_anchor (world_id, world_time, wall_ms)
            VALUES (?1, ?2, ?3)
            ON CONFLICT(world_id) DO UPDATE SET
                world_time = excluded.world_time,
                wall_ms = excluded.wall_ms
            ",
            params![world_id.get(), world_time.get(), wall_ms],
        )
        .map_err(|error| NexusError::Persistence(format!("touch world time anchor: {error}")))?;
        Ok(())
    }

    /// Persists a Snapshot. Snapshots are never written to the Event stream.
    pub fn save_snapshot(&mut self, snapshot: &SnapshotRecord) -> NexusResult<()> {
        snapshot.validate()?;
        let scope = match snapshot.scope {
            SnapshotScope::World => "world",
        };
        let state_json = serde_json::to_string(&snapshot.state)
            .map_err(|error| NexusError::Persistence(format!("serialize snapshot: {error}")))?;
        self.conn
            .execute(
                "
                INSERT INTO snapshots (
                    snapshot_id, world_id, scope, stream_id,
                    included_stream_revision, included_commit_position, world_time,
                    schema_version, rule_version, created_at_ms, integrity_hash, state_json
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
                ",
                params![
                    snapshot.id.get(),
                    snapshot.world_id.get(),
                    scope,
                    snapshot.stream_id.get(),
                    snapshot.included_stream_revision,
                    snapshot.included_commit_position,
                    snapshot.world_time.get(),
                    snapshot.schema_version,
                    snapshot.rule_version,
                    snapshot.created_at_ms,
                    snapshot.integrity_hash,
                    state_json,
                ],
            )
            .map_err(|error| NexusError::Persistence(format!("insert snapshot: {error}")))?;
        info!(
            snapshot_id = snapshot.id.get(),
            included_commit_position = snapshot.included_commit_position,
            "snapshot saved"
        );
        Ok(())
    }

    /// Loads Snapshots for a World newest-first (by included commit position).
    pub fn list_snapshots(&self, world_id: WorldId) -> NexusResult<Vec<SnapshotRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "
                SELECT snapshot_id, world_id, scope, stream_id,
                       included_stream_revision, included_commit_position, world_time,
                       schema_version, rule_version, created_at_ms, integrity_hash, state_json
                FROM snapshots
                WHERE world_id = ?1
                ORDER BY included_commit_position DESC, snapshot_id DESC
                ",
            )
            .map_err(|error| NexusError::Persistence(format!("prepare list_snapshots: {error}")))?;
        let rows = stmt
            .query_map(params![world_id.get()], Self::map_snapshot_row)
            .map_err(|error| NexusError::Persistence(format!("query list_snapshots: {error}")))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| NexusError::Persistence(format!("decode list_snapshots: {error}")))
    }

    /// Returns the newest Snapshot that validates, falling back through older ones.
    pub fn latest_valid_snapshot(&self, world_id: WorldId) -> NexusResult<Option<SnapshotRecord>> {
        for snapshot in self.list_snapshots(world_id)? {
            match self.validate_snapshot_for_recovery(&snapshot) {
                Ok(()) => return Ok(Some(snapshot)),
                Err(error) => {
                    warn!(
                        snapshot_id = snapshot.id.get(),
                        %error,
                        "skipping invalid snapshot; trying earlier or full replay"
                    );
                }
            }
        }
        Ok(None)
    }

    /// Validates Snapshot integrity and that its included Event position exists.
    pub fn validate_snapshot_for_recovery(&self, snapshot: &SnapshotRecord) -> NexusResult<()> {
        snapshot.validate()?;
        let exists: bool = self
            .conn
            .query_row(
                "
                SELECT EXISTS(
                    SELECT 1 FROM events
                    WHERE stream_id = ?1
                      AND stream_revision = ?2
                      AND commit_position = ?3
                )
                ",
                params![
                    snapshot.stream_id.get(),
                    snapshot.included_stream_revision,
                    snapshot.included_commit_position
                ],
                |row| row.get(0),
            )
            .map_err(|error| {
                NexusError::Persistence(format!("validate snapshot position: {error}"))
            })?;
        if !exists {
            return Err(NexusError::Invariant(
                "snapshot included event position missing",
            ));
        }
        Ok(())
    }

    /// Test/helper: corrupts the integrity hash of a Snapshot without deleting it.
    pub fn corrupt_snapshot_integrity(&mut self, snapshot_id: SnapshotId) -> NexusResult<()> {
        let changed = self
            .conn
            .execute(
                "
                UPDATE snapshots
                SET integrity_hash = 'corrupt-' || integrity_hash
                WHERE snapshot_id = ?1
                ",
                params![snapshot_id.get()],
            )
            .map_err(|error| NexusError::Persistence(format!("corrupt snapshot: {error}")))?;
        if changed == 0 {
            return Err(NexusError::NotFound("snapshot"));
        }
        Ok(())
    }

    fn map_snapshot_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<SnapshotRecord> {
        let scope = match row.get::<_, String>(2)?.as_str() {
            "world" => SnapshotScope::World,
            other => {
                return Err(rusqlite::Error::FromSqlConversionFailure(
                    2,
                    rusqlite::types::Type::Text,
                    Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("unknown snapshot scope: {other}"),
                    )),
                ));
            }
        };
        let state_json: String = row.get(11)?;
        let state: WorldState = serde_json::from_str(&state_json).map_err(|error| {
            rusqlite::Error::FromSqlConversionFailure(
                11,
                rusqlite::types::Type::Text,
                Box::new(error),
            )
        })?;
        Ok(SnapshotRecord {
            id: SnapshotId::new(row.get(0)?),
            world_id: WorldId::new(row.get(1)?),
            scope,
            stream_id: StreamId::new(row.get(3)?),
            included_stream_revision: row.get(4)?,
            included_commit_position: row.get(5)?,
            world_time: nexus_core::WorldTime::new(row.get(6)?),
            schema_version: row.get(7)?,
            rule_version: row.get(8)?,
            created_at_ms: row.get(9)?,
            integrity_hash: row.get(10)?,
            state,
        })
    }

    /// Persists an Action outcome without appending Events (used for rejections).
    pub fn persist_action_outcome(&mut self, outcome: &PersistedActionOutcome) -> NexusResult<()> {
        let tx = self
            .conn
            .transaction()
            .map_err(|error| NexusError::Persistence(format!("begin tx: {error}")))?;
        Self::insert_outcome(&tx, outcome)?;
        tx.commit()
            .map_err(|error| NexusError::Persistence(format!("commit tx: {error}")))?;
        Ok(())
    }

    fn map_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<EventRecord> {
        let payload_json: String = row.get(11)?;
        let payload: DomainEvent = serde_json::from_str(&payload_json).map_err(|error| {
            rusqlite::Error::FromSqlConversionFailure(
                11,
                rusqlite::types::Type::Text,
                Box::new(error),
            )
        })?;
        Ok(EventRecord {
            commit_position: row.get(0)?,
            id: EventId::new(row.get(1)?),
            action_id: ActionId::new(row.get(2)?),
            world_id: WorldId::new(row.get(3)?),
            stream_id: StreamId::new(row.get(4)?),
            stream_revision: row.get(5)?,
            world_time: nexus_core::WorldTime::new(row.get(6)?),
            recorded_at_ms: row.get(7)?,
            schema_version: row.get(8)?,
            rule_version: row.get(9)?,
            payload,
        })
    }

    fn insert_event(tx: &Transaction<'_>, record: &EventRecord) -> NexusResult<u64> {
        tx.execute(
            "
            INSERT INTO events (
                event_id, action_id, world_id, stream_id, stream_revision,
                world_time, recorded_at_ms, schema_version, rule_version,
                event_type, payload_json
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
            ",
            params![
                record.id.get(),
                record.action_id.get(),
                record.world_id.get(),
                record.stream_id.get(),
                record.stream_revision,
                record.world_time.get(),
                record.recorded_at_ms,
                record.schema_version,
                record.rule_version,
                record.type_name(),
                serde_json::to_string(&record.payload).map_err(|error| {
                    NexusError::Persistence(format!("serialize payload: {error}"))
                })?,
            ],
        )
        .map_err(|error| {
            let message = error.to_string();
            if message.contains("UNIQUE") && message.contains("event_id") {
                NexusError::Conflict("duplicate event id")
            } else if message.contains("UNIQUE") {
                NexusError::Conflict("duplicate stream revision")
            } else {
                NexusError::Persistence(format!("insert event: {error}"))
            }
        })?;
        u64::try_from(tx.last_insert_rowid())
            .map_err(|_| NexusError::Persistence("invalid commit position".into()))
    }

    fn insert_outcome(tx: &Transaction<'_>, outcome: &PersistedActionOutcome) -> NexusResult<()> {
        let (action_id, kind, reason, event_ids) = match outcome {
            PersistedActionOutcome::Accepted {
                action_id,
                event_ids,
            } => (*action_id, "accepted", None, event_ids.clone()),
            PersistedActionOutcome::Rejected { action_id, reason } => {
                (*action_id, "rejected", Some(reason.clone()), Vec::new())
            }
        };
        let event_ids_json = serde_json::to_string(
            &event_ids
                .iter()
                .map(|event_id| event_id.get())
                .collect::<Vec<_>>(),
        )
        .map_err(|error| NexusError::Persistence(format!("serialize event ids: {error}")))?;
        tx.execute(
            "
            INSERT INTO action_outcomes (action_id, kind, reason, event_ids_json)
            VALUES (?1, ?2, ?3, ?4)
            ON CONFLICT(action_id) DO NOTHING
            ",
            params![action_id.get(), kind, reason, event_ids_json],
        )
        .map_err(|error| NexusError::Persistence(format!("insert action outcome: {error}")))?;
        Ok(())
    }

    fn insert_client_action(
        tx: &Transaction<'_>,
        binding: &ClientActionBinding,
    ) -> NexusResult<()> {
        tx.execute(
            "
            INSERT INTO client_action_outcomes (
                player_id, client_action_id, observer_id, payload_hash,
                internal_action_id, outcome_json
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            ",
            params![
                binding.player_id,
                binding.client_action_id,
                binding.observer_id,
                binding.payload_hash.as_slice(),
                binding.internal_action_id,
                binding.outcome_json,
            ],
        )
        .map_err(|error| {
            NexusError::Persistence(format!("insert client action outcome: {error}"))
        })?;
        Ok(())
    }

    /// Looks up a Client Action outcome by Player + client Action id.
    pub fn client_action_outcome(
        &self,
        player_id: u64,
        client_action_id: u64,
    ) -> NexusResult<Option<(Vec<u8>, StoredActionOutcome)>> {
        let row: Option<(Vec<u8>, String)> = self
            .conn
            .query_row(
                "
                SELECT payload_hash, outcome_json
                FROM client_action_outcomes
                WHERE player_id = ?1 AND client_action_id = ?2
                ",
                params![player_id, client_action_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(|error| NexusError::Persistence(format!("client action outcome: {error}")))?;
        let Some((hash, outcome_json)) = row else {
            return Ok(None);
        };
        let outcome = serde_json::from_str(&outcome_json)
            .map_err(|error| NexusError::Persistence(format!("decode client outcome: {error}")))?;
        Ok(Some((hash, outcome)))
    }

    /// Looks up by Observer + client Action id (lost-response resolve).
    pub fn client_action_outcome_by_observer(
        &self,
        observer_id: ObserverId,
        client_action_id: u64,
    ) -> NexusResult<Option<StoredActionOutcome>> {
        let row: Option<String> = self
            .conn
            .query_row(
                "
                SELECT outcome_json
                FROM client_action_outcomes
                WHERE observer_id = ?1 AND client_action_id = ?2
                ",
                params![observer_id.get(), client_action_id],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| {
                NexusError::Persistence(format!("client action by observer: {error}"))
            })?;
        let Some(outcome_json) = row else {
            // Fall back to legacy observer_actions for journals minted before M1.3.
            return self.observer_action_outcome(observer_id, client_action_id);
        };
        let outcome = serde_json::from_str(&outcome_json)
            .map_err(|error| NexusError::Persistence(format!("decode client outcome: {error}")))?;
        Ok(Some(outcome))
    }

    /// Persists a Client Action outcome without Events (rejection path).
    pub fn persist_client_action_outcome(
        &mut self,
        binding: &ClientActionBinding,
    ) -> NexusResult<()> {
        let tx = self.conn.transaction().map_err(|error| {
            NexusError::Persistence(format!("begin client outcome tx: {error}"))
        })?;
        Self::insert_client_action(&tx, binding)?;
        tx.commit()
            .map_err(|error| NexusError::Persistence(format!("commit client outcome: {error}")))?;
        Ok(())
    }
}

impl EventJournal for SqliteEventJournal {
    fn append_batch(&mut self, batch: AppendBatch) -> NexusResult<Vec<EventRecord>> {
        if batch.events.is_empty() {
            return Err(NexusError::InvalidRequest("empty event batch"));
        }

        let stream_id = batch.events[0].stream_id;
        if batch
            .events
            .iter()
            .any(|event| event.stream_id != stream_id)
        {
            return Err(NexusError::Invariant("batch spans multiple streams"));
        }

        let tx = self
            .conn
            .transaction()
            .map_err(|error| NexusError::Persistence(format!("begin tx: {error}")))?;

        let current = stream_revision_tx(&tx, stream_id)?;
        if let Some(expected) = batch.expected_stream_revision {
            if current != expected {
                return Err(NexusError::Conflict("stale stream revision"));
            }
        }

        let mut committed = Vec::with_capacity(batch.events.len());
        for (expected_revision, mut record) in (current + 1..).zip(batch.events) {
            if record.stream_revision != expected_revision {
                return Err(NexusError::Invariant("event stream revision mismatch"));
            }
            if record.recorded_at_ms == 0 {
                record.recorded_at_ms = now_ms();
            }
            let commit_position = Self::insert_event(&tx, &record)?;
            record.commit_position = commit_position;
            Self::project_schedule(&tx, &record)?;
            Self::touch_world_time_anchor(
                &tx,
                record.world_id,
                record.world_time,
                record.recorded_at_ms,
            )?;
            committed.push(record);
        }

        for outcome in &batch.action_outcomes {
            Self::insert_outcome(&tx, outcome)?;
        }

        if let Some(client) = &batch.client_action {
            Self::insert_client_action(&tx, client)?;
        }

        tx.commit()
            .map_err(|error| NexusError::Persistence(format!("commit tx: {error}")))?;
        Ok(committed)
    }

    fn read_stream(&self, stream_id: StreamId) -> NexusResult<Vec<EventRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "
                SELECT commit_position, event_id, action_id, world_id, stream_id,
                       stream_revision, world_time, recorded_at_ms, schema_version,
                       rule_version, event_type, payload_json
                FROM events
                WHERE stream_id = ?1
                ORDER BY stream_revision ASC
                ",
            )
            .map_err(|error| NexusError::Persistence(format!("prepare read_stream: {error}")))?;
        let rows = stmt
            .query_map(params![stream_id.get()], Self::map_row)
            .map_err(|error| NexusError::Persistence(format!("query read_stream: {error}")))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| NexusError::Persistence(format!("decode read_stream: {error}")))
    }

    fn read_stream_after(
        &self,
        stream_id: StreamId,
        after_commit_position: u64,
    ) -> NexusResult<Vec<EventRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "
                SELECT commit_position, event_id, action_id, world_id, stream_id,
                       stream_revision, world_time, recorded_at_ms, schema_version,
                       rule_version, event_type, payload_json
                FROM events
                WHERE stream_id = ?1
                  AND commit_position > ?2
                ORDER BY stream_revision ASC
                ",
            )
            .map_err(|error| {
                NexusError::Persistence(format!("prepare read_stream_after: {error}"))
            })?;
        let rows = stmt
            .query_map(
                params![stream_id.get(), after_commit_position],
                Self::map_row,
            )
            .map_err(|error| {
                NexusError::Persistence(format!("query read_stream_after: {error}"))
            })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| NexusError::Persistence(format!("decode read_stream_after: {error}")))
    }

    fn read_world_history(&self, world_id: WorldId) -> NexusResult<Vec<EventRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "
                SELECT commit_position, event_id, action_id, world_id, stream_id,
                       stream_revision, world_time, recorded_at_ms, schema_version,
                       rule_version, event_type, payload_json
                FROM events
                WHERE world_id = ?1
                ORDER BY commit_position ASC
                ",
            )
            .map_err(|error| {
                NexusError::Persistence(format!("prepare read_world_history: {error}"))
            })?;
        let rows = stmt
            .query_map(params![world_id.get()], Self::map_row)
            .map_err(|error| {
                NexusError::Persistence(format!("query read_world_history: {error}"))
            })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|error| NexusError::Persistence(format!("decode read_world_history: {error}")))
    }

    fn resolve_action_outcome(
        &self,
        action_id: ActionId,
    ) -> NexusResult<Option<PersistedActionOutcome>> {
        let row = self
            .conn
            .query_row(
                "
                SELECT kind, reason, event_ids_json
                FROM action_outcomes
                WHERE action_id = ?1
                ",
                params![action_id.get()],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, Option<String>>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                },
            )
            .optional()
            .map_err(|error| NexusError::Persistence(format!("resolve action: {error}")))?;

        let Some((kind, reason, event_ids_json)) = row else {
            return Ok(None);
        };
        let event_ids: Vec<u64> = serde_json::from_str(&event_ids_json)
            .map_err(|error| NexusError::Persistence(format!("decode event ids: {error}")))?;
        let event_ids = event_ids.into_iter().map(EventId::new).collect();
        match kind.as_str() {
            "accepted" => Ok(Some(PersistedActionOutcome::Accepted {
                action_id,
                event_ids,
            })),
            "rejected" => Ok(Some(PersistedActionOutcome::Rejected {
                action_id,
                reason: reason.unwrap_or_default(),
            })),
            _ => Err(NexusError::Persistence(format!(
                "unknown action outcome kind: {kind}"
            ))),
        }
    }

    fn stream_revision(&self, stream_id: StreamId) -> NexusResult<u64> {
        self.conn
            .query_row(
                "
                SELECT COALESCE(MAX(stream_revision), 0)
                FROM events
                WHERE stream_id = ?1
                ",
                params![stream_id.get()],
                |row| row.get(0),
            )
            .map_err(|error| NexusError::Persistence(format!("stream revision: {error}")))
    }
}

fn stream_revision_tx(tx: &Transaction<'_>, stream_id: StreamId) -> NexusResult<u64> {
    tx.query_row(
        "
        SELECT COALESCE(MAX(stream_revision), 0)
        FROM events
        WHERE stream_id = ?1
        ",
        params![stream_id.get()],
        |row| row.get(0),
    )
    .map_err(|error| NexusError::Persistence(format!("stream revision: {error}")))
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| {
            u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
        })
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0_u8;
    for (a, b) in left.iter().zip(right.iter()) {
        diff |= a ^ b;
    }
    diff == 0
}
