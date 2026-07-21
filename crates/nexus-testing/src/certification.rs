//! Local-workspace certification corpus and gate evaluation (Horizon V / M19).

use std::path::Path;

use nexus_core::{BoundaryId, EntityId, WorldTime};
use nexus_domain::{
    Action, SAPLING_MATURATION_DELAY, SNAPSHOT_RULE_VERSION, SNAPSHOT_SCHEMA_VERSION,
    canonical_state_hash,
};
use nexus_events::EVENT_SCHEMA_VERSION;
use nexus_protocol::PROTOCOL_VERSION;
use nexus_runtime::Runtime;
use serde::{Deserialize, Serialize};

use crate::invariants::{FOUNDATIONAL_INVARIANT_IDS, InvariantRegistry};
use crate::waivers::WaiverRegistry;

/// One replay hash evidence row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayHash {
    /// Corpus step name.
    pub name: String,
    /// Hex SHA-256 of canonical State.
    pub hash: String,
    /// Event count at measurement.
    pub event_count: usize,
}

/// One migration corpus result.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MigrationResult {
    /// Migration check name.
    pub name: String,
    /// `passed` or `failed`.
    pub status: String,
    /// Detail message.
    pub detail: String,
}

/// Evaluated invariant row for the certification report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvariantResult {
    /// Invariant id.
    pub id: String,
    /// Registry certification status.
    pub certification_status: String,
    /// `pass` | `fail` | `waived`.
    pub gate: String,
    /// Human statement.
    pub statement: String,
}

/// Evidence gathered by the local-workspace corpus.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorpusEvidence {
    /// Replay hash rows.
    pub replay_hashes: Vec<ReplayHash>,
    /// Migration results.
    pub migration_results: Vec<MigrationResult>,
}

/// Runs the deterministic replay + identity-migration corpus.
pub fn run_local_workspace_corpus(temp_dir: &Path) -> Result<CorpusEvidence, String> {
    let path = temp_dir.join("cert-corpus.sqlite");
    {
        let mut runtime = Runtime::open_or_bootstrap_sqlite(&path, "cert-corpus", "traveler")
            .map_err(|error| format!("bootstrap: {error}"))?;
        let revision = runtime
            .state()
            .ok_or_else(|| "missing state after bootstrap".to_owned())?
            .revision;
        let move_id = runtime.next_action_id();
        runtime
            .submit(Action::MoveEntity {
                action_id: move_id,
                entity_id: EntityId::new(1),
                to_boundary_id: BoundaryId::new(2),
                expected_revision: revision,
                initiated_by: None,
            })
            .map_err(|error| format!("move: {error}"))?;
        let now = runtime
            .state()
            .ok_or_else(|| "missing state after move".to_owned())?
            .clock
            .time
            .get();
        let advance_id = runtime.next_action_id();
        runtime
            .submit(Action::AdvanceTime {
                action_id: advance_id,
                target: WorldTime::new(now + SAPLING_MATURATION_DELAY),
            })
            .map_err(|error| format!("advance: {error}"))?;
        runtime
            .create_snapshot()
            .map_err(|error| format!("snapshot: {error}"))?;
    }

    let runtime =
        Runtime::open_sqlite(&path).map_err(|error| format!("reopen after snapshot: {error}"))?;
    let from_reopen = runtime
        .state()
        .ok_or_else(|| "missing state after reopen".to_owned())?
        .clone();
    let from_rebuild = runtime
        .rebuild()
        .map_err(|error| format!("rebuild: {error}"))?;
    if from_reopen != from_rebuild {
        return Err("reopen state != full rebuild state".into());
    }
    let hash_reopen =
        canonical_state_hash(&from_reopen).map_err(|error| format!("hash reopen: {error}"))?;
    let hash_rebuild =
        canonical_state_hash(&from_rebuild).map_err(|error| format!("hash rebuild: {error}"))?;
    if hash_reopen != hash_rebuild {
        return Err(format!(
            "replay hash mismatch: reopen={hash_reopen} rebuild={hash_rebuild}"
        ));
    }
    let event_count = runtime.events().len();

    let migration = MigrationResult {
        name: "sqlite_identity_reopen".into(),
        status: "passed".into(),
        detail: format!(
            "event_schema={EVENT_SCHEMA_VERSION} snapshot_schema={SNAPSHOT_SCHEMA_VERSION} snapshot_rule={SNAPSHOT_RULE_VERSION} protocol={PROTOCOL_VERSION}"
        ),
    };

    // Schema identity assertions (migration corpus).
    if EVENT_SCHEMA_VERSION == 0 || SNAPSHOT_SCHEMA_VERSION == 0 || PROTOCOL_VERSION == 0 {
        return Err("schema/protocol versions must be non-zero".into());
    }

    Ok(CorpusEvidence {
        replay_hashes: vec![
            ReplayHash {
                name: "after_snapshot_reopen".into(),
                hash: hash_reopen,
                event_count,
            },
            ReplayHash {
                name: "full_rebuild".into(),
                hash: hash_rebuild,
                event_count,
            },
        ],
        migration_results: vec![migration],
    })
}

/// Evaluates foundational invariant gates against waivers.
pub fn evaluate_invariant_gates(
    registry: &InvariantRegistry,
    waivers: &WaiverRegistry,
    today: &str,
) -> Result<Vec<InvariantResult>, String> {
    let mut results = Vec::new();
    let mut failures = Vec::new();

    for id in FOUNDATIONAL_INVARIANT_IDS {
        let entry = registry
            .invariant
            .iter()
            .find(|entry| entry.id == *id)
            .ok_or_else(|| format!("missing foundational invariant {id}"))?;
        let status = entry.certification_status.as_str();
        let gate = match status {
            "certified" | "waived" => "pass".to_owned(),
            "partial" | "untested" => {
                if waivers.covers("invariant", id, today) {
                    "waived".to_owned()
                } else {
                    failures.push(format!(
                        "{id} has certification_status '{status}' without an active invariant waiver"
                    ));
                    "fail".to_owned()
                }
            }
            other => {
                failures.push(format!("{id}: unknown certification_status '{other}'"));
                "fail".to_owned()
            }
        };
        results.push(InvariantResult {
            id: (*id).to_owned(),
            certification_status: entry.certification_status.clone(),
            gate,
            statement: entry.statement.clone(),
        });
    }

    if failures.is_empty() {
        Ok(results)
    } else {
        Err(failures.join("; "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invariants::InvariantEntry;
    use crate::waivers::WaiverEntry;

    #[test]
    fn certification_corpus_replay_hashes_match() {
        let dir = tempfile::tempdir().expect("tempdir");
        let evidence = run_local_workspace_corpus(dir.path()).expect("corpus");
        assert_eq!(evidence.replay_hashes.len(), 2);
        assert_eq!(
            evidence.replay_hashes[0].hash,
            evidence.replay_hashes[1].hash
        );
        assert_eq!(evidence.migration_results[0].status, "passed");
        assert!(evidence.replay_hashes[0].event_count > 0);
    }

    #[test]
    fn untested_invariant_without_waiver_fails_gate() {
        let mut registry = InvariantRegistry::load_default().expect("registry");
        for entry in &mut registry.invariant {
            if entry.id == "NEXUS-INV-WORLD-001" {
                entry.certification_status = "untested".into();
            }
        }
        let waivers = WaiverRegistry::load_default().expect("waivers");
        let error =
            evaluate_invariant_gates(&registry, &waivers, "2026-07-16").expect_err("must fail");
        assert!(error.contains("NEXUS-INV-WORLD-001"));
    }

    #[test]
    fn untested_invariant_with_waiver_passes_gate() {
        let registry = InvariantRegistry {
            schema_version: 1,
            certification_scope: "local-workspace".into(),
            invariant: FOUNDATIONAL_INVARIANT_IDS
                .iter()
                .map(|id| InvariantEntry {
                    id: (*id).into(),
                    statement: "s".into(),
                    scope: "foundational".into(),
                    rationale: "r".into(),
                    owner: "runtime".into(),
                    twelve_law: "l".into(),
                    docs: vec!["docs/019_ROADMAP.md".into()],
                    enforcement: vec!["e".into()],
                    tests: vec!["t".into()],
                    evidence: vec![format!("EVID-TEST-{id}")],
                    runtime_assertions: vec!["none_yet".into()],
                    severity: "blocking".into(),
                    exceptions: vec![],
                    version: 1,
                    certification_status: if *id == "NEXUS-INV-WORLD-001" {
                        "untested".into()
                    } else {
                        "certified".into()
                    },
                })
                .collect(),
        };
        registry.validate().expect("registry ok");
        let mut waivers = WaiverRegistry::load_default().expect("waivers");
        waivers.waiver.push(WaiverEntry {
            id: "WAIVER-INV-WORLD-TEST".into(),
            kind: "invariant".into(),
            target: "NEXUS-INV-WORLD-001".into(),
            rationale: "test".into(),
            authority: "test".into(),
            expires: "2027-01-16".into(),
            risk: "test".into(),
        });
        let results =
            evaluate_invariant_gates(&registry, &waivers, "2026-07-16").expect("waived ok");
        let world = results
            .iter()
            .find(|row| row.id == "NEXUS-INV-WORLD-001")
            .expect("world");
        assert_eq!(world.gate, "waived");
    }
}
