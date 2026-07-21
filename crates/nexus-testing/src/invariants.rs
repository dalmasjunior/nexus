//! Reality Invariant Registry loader (Horizon V / M18).
//!
//! Loads the machine-readable registry from `docs/invariants/registry.toml`
//! and validates completeness for local-workspace certification.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Foundational invariant IDs required by `docs/019_ROADMAP.md`.
pub const FOUNDATIONAL_INVARIANT_IDS: &[&str] = &[
    "NEXUS-INV-ID-001",
    "NEXUS-INV-ID-002",
    "NEXUS-INV-EVENT-001",
    "NEXUS-INV-EVENT-002",
    "NEXUS-INV-ACTION-001",
    "NEXUS-INV-STATE-001",
    "NEXUS-INV-REPLAY-001",
    "NEXUS-INV-TIME-001",
    "NEXUS-INV-CLIENT-001",
    "NEXUS-INV-WORLD-001",
];

/// Allowed certification status values.
pub const CERTIFICATION_STATUSES: &[&str] = &["certified", "partial", "untested", "waived"];

/// Allowed owners for registry entries.
pub const KNOWN_OWNERS: &[&str] = &[
    "runtime",
    "persistence",
    "host",
    "protocol",
    "domain",
    "testing",
];

/// Allowed severity values.
pub const KNOWN_SEVERITIES: &[&str] = &["blocking", "advisory"];

/// Top-level registry document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvariantRegistry {
    /// Registry schema version.
    pub schema_version: u32,
    /// Declared certification scope (for example `local-workspace`).
    pub certification_scope: String,
    /// Invariant entries.
    pub invariant: Vec<InvariantEntry>,
}

/// One Reality Invariant record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvariantEntry {
    /// Stable identifier (`NEXUS-INV-…`).
    pub id: String,
    /// Human-readable statement.
    pub statement: String,
    /// Scope label (`foundational`, domain, …).
    pub scope: String,
    /// Why the invariant exists.
    pub rationale: String,
    /// Owning area (`runtime`, `persistence`, `host`, …).
    pub owner: String,
    /// Related Twelve Law / principle reference.
    pub twelve_law: String,
    /// Related documentation paths.
    pub docs: Vec<String>,
    /// Enforcement locations (code or process).
    pub enforcement: Vec<String>,
    /// Automated verification references (test paths; human-oriented).
    pub tests: Vec<String>,
    /// Stable evidence IDs bound to the compiled catalog.
    #[serde(default)]
    pub evidence: Vec<String>,
    /// Runtime assertion strategy labels.
    pub runtime_assertions: Vec<String>,
    /// Severity classification.
    pub severity: String,
    /// Known exceptions.
    pub exceptions: Vec<String>,
    /// Invariant definition version.
    pub version: u32,
    /// Certification status for the declared scope.
    pub certification_status: String,
}

/// Validation failure for a registry document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegistryValidationError {
    /// Human-readable messages.
    pub messages: Vec<String>,
}

impl std::fmt::Display for RegistryValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.messages.join("; "))
    }
}

impl std::error::Error for RegistryValidationError {}

impl InvariantRegistry {
    /// Loads and validates the registry from a TOML file.
    pub fn load_path(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let text = fs::read_to_string(path)
            .map_err(|error| format!("read {}: {error}", path.display()))?;
        Self::parse_toml(&text)
    }

    /// Parses TOML text and validates completeness.
    pub fn parse_toml(text: &str) -> Result<Self, String> {
        let registry: Self =
            toml::from_str(text).map_err(|error| format!("parse registry toml: {error}"))?;
        registry.validate().map_err(|error| error.to_string())?;
        Ok(registry)
    }

    /// Default path to the workspace registry relative to this crate.
    #[must_use]
    pub fn default_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/invariants/registry.toml")
    }

    /// Loads the workspace-canonical registry.
    pub fn load_default() -> Result<Self, String> {
        Self::load_path(Self::default_path())
    }

    /// Validates IDs, required fields, and foundational coverage.
    pub fn validate(&self) -> Result<(), RegistryValidationError> {
        let mut messages = Vec::new();
        if self.schema_version == 0 {
            messages.push("schema_version must be >= 1".into());
        }
        if self.certification_scope.trim().is_empty() {
            messages.push("certification_scope must not be empty".into());
        }
        if self.invariant.is_empty() {
            messages.push("registry has no invariants".into());
        }

        let mut seen = BTreeSet::new();
        for entry in &self.invariant {
            if entry.id.trim().is_empty() {
                messages.push("invariant id must not be empty".into());
            } else if !seen.insert(entry.id.clone()) {
                messages.push(format!("duplicate invariant id {}", entry.id));
            }
            if entry.statement.trim().is_empty() {
                messages.push(format!("{}: statement empty", entry.id));
            }
            if entry.scope.trim().is_empty() {
                messages.push(format!("{}: scope empty", entry.id));
            }
            if entry.rationale.trim().is_empty() {
                messages.push(format!("{}: rationale empty", entry.id));
            }
            if entry.owner.trim().is_empty() {
                messages.push(format!("{}: owner empty", entry.id));
            } else if !KNOWN_OWNERS.contains(&entry.owner.as_str()) {
                messages.push(format!(
                    "{}: unknown owner '{}' (expected one of {})",
                    entry.id,
                    entry.owner,
                    KNOWN_OWNERS.join(", ")
                ));
            }
            if entry.twelve_law.trim().is_empty() {
                messages.push(format!("{}: twelve_law empty", entry.id));
            }
            if entry.docs.is_empty() {
                messages.push(format!("{}: docs empty", entry.id));
            }
            if entry.enforcement.is_empty() {
                messages.push(format!("{}: enforcement empty", entry.id));
            }
            if entry.tests.is_empty() {
                messages.push(format!("{}: tests empty (need >= 1)", entry.id));
            }
            if entry.evidence.is_empty() {
                messages.push(format!("{}: evidence empty (need >= 1)", entry.id));
            }
            if entry.runtime_assertions.is_empty() {
                messages.push(format!("{}: runtime_assertions empty", entry.id));
            }
            if entry.severity.trim().is_empty() {
                messages.push(format!("{}: severity empty", entry.id));
            } else if !KNOWN_SEVERITIES.contains(&entry.severity.as_str()) {
                messages.push(format!(
                    "{}: unknown severity '{}' (expected one of {})",
                    entry.id,
                    entry.severity,
                    KNOWN_SEVERITIES.join(", ")
                ));
            }
            if entry.version == 0 {
                messages.push(format!("{}: version must be >= 1", entry.id));
            }
            if !CERTIFICATION_STATUSES.contains(&entry.certification_status.as_str()) {
                messages.push(format!(
                    "{}: unknown certification_status '{}'",
                    entry.id, entry.certification_status
                ));
            }
        }

        let present: BTreeSet<&str> = self
            .invariant
            .iter()
            .map(|entry| entry.id.as_str())
            .collect();
        for required in FOUNDATIONAL_INVARIANT_IDS {
            if !present.contains(required) {
                messages.push(format!("missing foundational invariant {required}"));
            }
        }

        if messages.is_empty() {
            Ok(())
        } else {
            Err(RegistryValidationError { messages })
        }
    }

    /// Validates documentation paths exist under `workspace_root`.
    pub fn validate_docs_exist(
        &self,
        workspace_root: impl AsRef<Path>,
    ) -> Result<(), RegistryValidationError> {
        let root = workspace_root.as_ref();
        let mut messages = Vec::new();
        for entry in &self.invariant {
            for doc in &entry.docs {
                let path = root.join(doc);
                if !path.is_file() {
                    messages.push(format!(
                        "{}: missing doc path '{}' (resolved {})",
                        entry.id,
                        doc,
                        path.display()
                    ));
                }
            }
        }
        if messages.is_empty() {
            Ok(())
        } else {
            Err(RegistryValidationError { messages })
        }
    }

    /// Ensures blocking invariants that are `partial`/`untested` have an invariant waiver.
    pub fn validate_blocking_waivers(
        &self,
        waived_invariant_ids: &BTreeSet<String>,
    ) -> Result<(), RegistryValidationError> {
        let mut messages = Vec::new();
        for entry in &self.invariant {
            if entry.severity != "blocking" {
                continue;
            }
            if !matches!(entry.certification_status.as_str(), "partial" | "untested") {
                continue;
            }
            if !waived_invariant_ids.contains(&entry.id) {
                messages.push(format!(
                    "{}: blocking {} requires an invariant waiver",
                    entry.id, entry.certification_status
                ));
            }
        }
        if messages.is_empty() {
            Ok(())
        } else {
            Err(RegistryValidationError { messages })
        }
    }

    /// Loads registry and validates docs + waivers against the workspace tree.
    pub fn load_and_validate_workspace(workspace_root: impl AsRef<Path>) -> Result<Self, String> {
        let root = workspace_root.as_ref();
        let registry = Self::load_path(root.join("docs/invariants/registry.toml"))?;
        registry
            .validate_docs_exist(root)
            .map_err(|error| error.to_string())?;
        let waivers = crate::waivers::WaiverRegistry::load_path(
            root.join("docs/certification/waivers.toml"),
        )?;
        let waived: BTreeSet<String> = waivers
            .waiver
            .iter()
            .filter(|entry| entry.kind == "invariant")
            .map(|entry| entry.target.clone())
            .collect();
        registry
            .validate_blocking_waivers(&waived)
            .map_err(|error| error.to_string())?;
        crate::evidence::validate_evidence_bindings(&registry.evidence_map())?;
        Ok(registry)
    }

    /// Returns invariant id → evidence id list in registry order.
    #[must_use]
    pub fn evidence_map(&self) -> BTreeMap<String, Vec<String>> {
        self.invariant
            .iter()
            .map(|entry| (entry.id.clone(), entry.evidence.clone()))
            .collect()
    }

    /// Returns invariant id → certification_status pairs in registry order.
    #[must_use]
    pub fn status_pairs(&self) -> Vec<(String, String)> {
        self.invariant
            .iter()
            .map(|entry| (entry.id.clone(), entry.certification_status.clone()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_loads_and_covers_foundational_invariants() {
        let registry = InvariantRegistry::load_default().expect("load registry");
        assert_eq!(registry.schema_version, 1);
        assert_eq!(registry.certification_scope, "local-workspace");
        assert_eq!(registry.invariant.len(), FOUNDATIONAL_INVARIANT_IDS.len());
        for id in FOUNDATIONAL_INVARIANT_IDS {
            let entry = registry
                .invariant
                .iter()
                .find(|entry| entry.id == *id)
                .unwrap_or_else(|| panic!("missing {id}"));
            assert!(
                !entry.tests.is_empty(),
                "{id} must map to at least one test"
            );
            assert!(
                !entry.enforcement.is_empty(),
                "{id} must declare enforcement"
            );
            assert_eq!(entry.certification_status, "certified");
        }
    }

    #[test]
    fn registry_rejects_missing_tests() {
        let broken = r#"
schema_version = 1
certification_scope = "local-workspace"

[[invariant]]
id = "NEXUS-INV-ID-001"
statement = "x"
scope = "foundational"
rationale = "x"
owner = "runtime"
twelve_law = "x"
docs = ["docs/019_ROADMAP.md"]
enforcement = ["x"]
tests = []
evidence = ["EVID-FIXTURE"]
runtime_assertions = ["none_yet"]
severity = "blocking"
exceptions = []
version = 1
certification_status = "certified"
"#;
        let error = InvariantRegistry::parse_toml(broken).expect_err("must fail");
        assert!(error.contains("tests empty") || error.contains("missing foundational"));
    }

    #[test]
    fn registry_rejects_unknown_owner() {
        let broken = minimal_registry_with(r#"owner = "not-a-real-owner""#);
        let error = InvariantRegistry::parse_toml(&broken).expect_err("must fail");
        assert!(error.contains("unknown owner"), "{error}");
    }

    #[test]
    fn registry_rejects_duplicate_id() {
        let mut text = minimal_foundational_stub();
        text.push_str(
            r#"

[[invariant]]
id = "NEXUS-INV-ID-001"
statement = "dup"
scope = "foundational"
rationale = "x"
owner = "runtime"
twelve_law = "x"
docs = ["docs/019_ROADMAP.md"]
enforcement = ["x"]
tests = ["t"]
evidence = ["EVID-FIXTURE"]
runtime_assertions = ["none_yet"]
severity = "blocking"
exceptions = []
version = 1
certification_status = "certified"
"#,
        );
        let error = InvariantRegistry::parse_toml(&text).expect_err("must fail");
        assert!(error.contains("duplicate invariant id"), "{error}");
    }

    #[test]
    fn registry_rejects_missing_doc_path() {
        let registry = InvariantRegistry::load_default().expect("load");
        let mut broken = registry.clone();
        broken.invariant[0].docs = vec!["docs/DOES_NOT_EXIST.md".into()];
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let error = broken
            .validate_docs_exist(&root)
            .expect_err("missing doc must fail");
        assert!(error.to_string().contains("missing doc path"), "{}", error);
        assert!(
            error.to_string().contains(&broken.invariant[0].id),
            "{}",
            error
        );
    }

    #[test]
    fn registry_requires_waiver_for_blocking_untested() {
        let registry = InvariantRegistry::load_default().expect("load");
        let mut broken = registry;
        broken.invariant[0].certification_status = "untested".into();
        let error = broken
            .validate_blocking_waivers(&BTreeSet::new())
            .expect_err("must require waiver");
        assert!(error.to_string().contains("requires an invariant waiver"));
    }

    #[test]
    fn workspace_registry_docs_exist() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        InvariantRegistry::load_and_validate_workspace(&root).expect("workspace registry valid");
    }

    fn minimal_registry_with(owner_line: &str) -> String {
        format!(
            r#"
schema_version = 1
certification_scope = "local-workspace"

[[invariant]]
id = "NEXUS-INV-ID-001"
statement = "x"
scope = "foundational"
rationale = "x"
{owner_line}
twelve_law = "x"
docs = ["docs/019_ROADMAP.md"]
enforcement = ["x"]
tests = ["t"]
evidence = ["EVID-FIXTURE"]
runtime_assertions = ["none_yet"]
severity = "blocking"
exceptions = []
version = 1
certification_status = "certified"
"#
        )
    }

    fn minimal_foundational_stub() -> String {
        let mut text = String::from(
            r#"
schema_version = 1
certification_scope = "local-workspace"
"#,
        );
        for id in FOUNDATIONAL_INVARIANT_IDS {
            text.push_str(&format!(
                r#"

[[invariant]]
id = "{id}"
statement = "x"
scope = "foundational"
rationale = "x"
owner = "runtime"
twelve_law = "x"
docs = ["docs/019_ROADMAP.md"]
enforcement = ["x"]
tests = ["t"]
evidence = ["EVID-FIXTURE"]
runtime_assertions = ["none_yet"]
severity = "blocking"
exceptions = []
version = 1
certification_status = "certified"
"#
            ));
        }
        text
    }
}
