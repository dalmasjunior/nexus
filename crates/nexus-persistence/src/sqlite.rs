//! SQLite-backed durable Event journal.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use nexus_core::{ActionId, EventId, NexusError, NexusResult, SnapshotId, StreamId, WorldId};
use nexus_domain::{SnapshotRecord, SnapshotScope, WorldState};
use nexus_events::{AppendBatch, DomainEvent, EventJournal, EventRecord, PersistedActionOutcome};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use tracing::{info, warn};

/// Durable Event journal persisted in a SQLite database file.
pub struct SqliteEventJournal {
    conn: Connection,
}

impl SqliteEventJournal {
    /// Opens or creates a journal at `path`.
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
            ",
        )
        .map_err(|error| NexusError::Persistence(format!("migrate sqlite: {error}")))?;
        info!(path = %path.display(), "opened sqlite event journal");
        Ok(Self { conn })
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
            committed.push(record);
        }

        for outcome in &batch.action_outcomes {
            Self::insert_outcome(&tx, outcome)?;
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
