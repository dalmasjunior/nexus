//! Reality Invariant Registry loader (Horizon V / M18).
//!
//! Loads the machine-readable registry from `docs/invariants/registry.toml`
//! and validates completeness for local-workspace certification.

use std::collections::BTreeSet;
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
    /// Automated verification references (test paths).
    pub tests: Vec<String>,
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
            if entry.runtime_assertions.is_empty() {
                messages.push(format!("{}: runtime_assertions empty", entry.id));
            }
            if entry.severity.trim().is_empty() {
                messages.push(format!("{}: severity empty", entry.id));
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
runtime_assertions = ["none_yet"]
severity = "blocking"
exceptions = []
version = 1
certification_status = "certified"
"#;
        let error = InvariantRegistry::parse_toml(broken).expect_err("must fail");
        assert!(error.contains("tests empty") || error.contains("missing foundational"));
    }
}
