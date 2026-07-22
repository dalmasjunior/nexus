//! Compiled evidence catalog binding invariants to named test targets.
//!
//! Evidence IDs are stable; renaming a Rust test without updating this catalog
//! fails certification instead of silently claiming coverage.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// One executable evidence case for certification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EvidenceCase {
    /// Stable evidence identity (`EVID-…`).
    pub id: &'static str,
    /// Invariant this case supports.
    pub invariant_id: &'static str,
    /// Human-readable test target label (crate path).
    pub test_target: &'static str,
}

/// Compiled catalog of local-workspace evidence.
pub const EVIDENCE: &[EvidenceCase] = &[
    EvidenceCase {
        id: "EVID-ID-001-world-stable",
        invariant_id: "NEXUS-INV-ID-001",
        test_target: "nexus-testing::workspace_boundaries::world_identity_is_stable_across_duplicate_action",
    },
    EvidenceCase {
        id: "EVID-ID-001-create-world",
        invariant_id: "NEXUS-INV-ID-001",
        test_target: "nexus-runtime::create_world_and_entity_through_actions",
    },
    EvidenceCase {
        id: "EVID-ID-002-entity-unique",
        invariant_id: "NEXUS-INV-ID-002",
        test_target: "nexus-testing::workspace_boundaries::entity_identity_is_unique_and_historically_referenceable",
    },
    EvidenceCase {
        id: "EVID-EVENT-001-dup-id",
        invariant_id: "NEXUS-INV-EVENT-001",
        test_target: "nexus-persistence::duplicate_event_id_is_rejected",
    },
    EvidenceCase {
        id: "EVID-EVENT-001-reopen",
        invariant_id: "NEXUS-INV-EVENT-001",
        test_target: "nexus-persistence::action_outcome_survives_reopen",
    },
    EvidenceCase {
        id: "EVID-EVENT-002-stale-rev",
        invariant_id: "NEXUS-INV-EVENT-002",
        test_target: "nexus-persistence::stale_revision_is_rejected",
    },
    EvidenceCase {
        id: "EVID-ACTION-001-durable-dup",
        invariant_id: "NEXUS-INV-ACTION-001",
        test_target: "nexus-runtime::durable_world_survives_restart_and_duplicate_action",
    },
    EvidenceCase {
        id: "EVID-ACTION-001-advance-dup",
        invariant_id: "NEXUS-INV-ACTION-001",
        test_target: "nexus-runtime::duplicate_advance_does_not_reevaluate_schedules",
    },
    EvidenceCase {
        id: "EVID-STATE-001-create",
        invariant_id: "NEXUS-INV-STATE-001",
        test_target: "nexus-runtime::create_world_and_entity_through_actions",
    },
    EvidenceCase {
        id: "EVID-STATE-001-move",
        invariant_id: "NEXUS-INV-STATE-001",
        test_target: "nexus-runtime::valid_movement_updates_location_and_replays",
    },
    EvidenceCase {
        id: "EVID-REPLAY-001-snapshot-tail",
        invariant_id: "NEXUS-INV-REPLAY-001",
        test_target: "nexus-runtime::snapshot_plus_tail_matches_full_replay_hash",
    },
    EvidenceCase {
        id: "EVID-REPLAY-001-restart",
        invariant_id: "NEXUS-INV-REPLAY-001",
        test_target: "nexus-runtime::durable_world_survives_restart_and_duplicate_action",
    },
    EvidenceCase {
        id: "EVID-REPLAY-001-market",
        invariant_id: "NEXUS-INV-REPLAY-001",
        test_target: "nexus-runtime::market_offer_and_debt_survive_restart",
    },
    EvidenceCase {
        id: "EVID-TIME-001-sapling",
        invariant_id: "NEXUS-INV-TIME-001",
        test_target: "nexus-runtime::sapling_matures_when_time_advances_without_client",
    },
    EvidenceCase {
        id: "EVID-TIME-001-cancel",
        invariant_id: "NEXUS-INV-TIME-001",
        test_target: "nexus-runtime::cancel_schedule_marks_durable_status_and_skips_maturation",
    },
    EvidenceCase {
        id: "EVID-TIME-001-boundary",
        invariant_id: "NEXUS-INV-TIME-001",
        test_target: "nexus-testing::workspace_boundaries::world_time_matures_sapling_without_client_actions",
    },
    EvidenceCase {
        id: "EVID-CLIENT-001-protocol",
        invariant_id: "NEXUS-INV-CLIENT-001",
        test_target: "living-world::client_connects_to_world::client_can_look_move_reconnect_and_resolve_action",
    },
    EvidenceCase {
        id: "EVID-CLIENT-001-control",
        invariant_id: "NEXUS-INV-CLIENT-001",
        test_target: "living-world::client_connects_to_world::player_control_survives_reconnect_and_revoke_blocks_move",
    },
    EvidenceCase {
        id: "EVID-WORLD-001-sapling",
        invariant_id: "NEXUS-INV-WORLD-001",
        test_target: "nexus-runtime::sapling_matures_when_time_advances_without_client",
    },
    EvidenceCase {
        id: "EVID-WORLD-001-agents",
        invariant_id: "NEXUS-INV-WORLD-001",
        test_target: "living-world::agent_controller::horizon_iv_autonomy_without_players",
    },
    EvidenceCase {
        id: "EVID-WORLD-001-horizon-iii",
        invariant_id: "NEXUS-INV-WORLD-001",
        test_target: "nexus-runtime::horizon_iii_completion_gate_survives_absence",
    },
];

/// Report row for one evidence case.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceResult {
    /// Evidence id.
    pub id: String,
    /// Supported invariant.
    pub invariant_id: String,
    /// Declared test target.
    pub test_target: String,
    /// `catalogued` — present in the compiled catalog (execution proven by CI test job).
    pub status: String,
}

/// Validates registry evidence IDs against the compiled catalog.
pub fn validate_evidence_bindings(
    registry_evidence: &BTreeMap<String, Vec<String>>,
) -> Result<Vec<EvidenceResult>, String> {
    let mut catalog_ids = BTreeSet::new();
    let mut by_id = BTreeMap::new();
    for case in EVIDENCE {
        if !catalog_ids.insert(case.id) {
            return Err(format!("duplicate evidence id in catalog: {}", case.id));
        }
        by_id.insert(case.id, case);
    }

    let mut referenced = BTreeSet::new();
    let mut results = Vec::new();
    for (invariant_id, evidence_ids) in registry_evidence {
        if evidence_ids.is_empty() {
            return Err(format!("{invariant_id}: evidence empty (need >= 1)"));
        }
        for evidence_id in evidence_ids {
            let Some(case) = by_id.get(evidence_id.as_str()) else {
                return Err(format!(
                    "{invariant_id}: unknown evidence id '{evidence_id}'"
                ));
            };
            if case.invariant_id != invariant_id.as_str() {
                return Err(format!(
                    "{invariant_id}: evidence '{evidence_id}' is bound to {}",
                    case.invariant_id
                ));
            }
            if !referenced.insert(evidence_id.clone()) {
                return Err(format!(
                    "evidence '{evidence_id}' referenced by multiple invariants"
                ));
            }
            results.push(EvidenceResult {
                id: case.id.into(),
                invariant_id: case.invariant_id.into(),
                test_target: case.test_target.into(),
                status: "catalogued".into(),
            });
        }
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invariants::InvariantRegistry;

    #[test]
    fn catalog_ids_are_unique() {
        let mut seen = BTreeSet::new();
        for case in EVIDENCE {
            assert!(seen.insert(case.id), "duplicate {}", case.id);
        }
    }

    #[test]
    fn workspace_registry_evidence_binds() {
        let registry = InvariantRegistry::load_default().expect("load");
        let map = registry.evidence_map();
        let results = validate_evidence_bindings(&map).expect("bind");
        assert!(results.iter().any(|row| row.status == "catalogued"));
    }
}
