//! Certification waiver registry (Horizon V / M19).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Allowed waiver kinds.
pub const WAIVER_KINDS: &[&str] = &["stage", "invariant"];

/// Stage targets that local-workspace certification may waive.
pub const KNOWN_STAGE_TARGETS: &[&str] = &["property_tests", "performance_tests", "chaos_tests"];

/// Top-level waivers document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaiverRegistry {
    /// Document schema version.
    pub schema_version: u32,
    /// Certification scope these waivers apply to.
    pub certification_scope: String,
    /// Waiver entries.
    pub waiver: Vec<WaiverEntry>,
}

/// One approved waiver.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaiverEntry {
    /// Stable waiver identity.
    pub id: String,
    /// `stage` or `invariant`.
    pub kind: String,
    /// Stage name or invariant id.
    pub target: String,
    /// Why the waiver exists.
    pub rationale: String,
    /// Approving authority label.
    pub authority: String,
    /// Expiration date `YYYY-MM-DD`.
    pub expires: String,
    /// Residual risk statement.
    pub risk: String,
}

/// Validation failure for waivers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaiverValidationError {
    /// Human-readable messages.
    pub messages: Vec<String>,
}

impl std::fmt::Display for WaiverValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}", self.messages.join("; "))
    }
}

impl std::error::Error for WaiverValidationError {}

impl WaiverRegistry {
    /// Loads and validates waivers from a TOML file.
    pub fn load_path(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let text = fs::read_to_string(path)
            .map_err(|error| format!("read {}: {error}", path.display()))?;
        Self::parse_toml(&text)
    }

    /// Parses TOML text and validates.
    pub fn parse_toml(text: &str) -> Result<Self, String> {
        let registry: Self =
            toml::from_str(text).map_err(|error| format!("parse waivers toml: {error}"))?;
        registry.validate().map_err(|error| error.to_string())?;
        Ok(registry)
    }

    /// Default path to workspace waivers.
    #[must_use]
    pub fn default_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/certification/waivers.toml")
    }

    /// Loads the workspace-canonical waivers file.
    pub fn load_default() -> Result<Self, String> {
        Self::load_path(Self::default_path())
    }

    /// Validates structure and required fields.
    pub fn validate(&self) -> Result<(), WaiverValidationError> {
        let mut messages = Vec::new();
        if self.schema_version == 0 {
            messages.push("schema_version must be >= 1".into());
        }
        if self.certification_scope.trim().is_empty() {
            messages.push("certification_scope must not be empty".into());
        }
        let mut seen = BTreeSet::new();
        for entry in &self.waiver {
            if entry.id.trim().is_empty() {
                messages.push("waiver id must not be empty".into());
            } else if !seen.insert(entry.id.clone()) {
                messages.push(format!("duplicate waiver id {}", entry.id));
            }
            if !WAIVER_KINDS.contains(&entry.kind.as_str()) {
                messages.push(format!("{}: unknown kind '{}'", entry.id, entry.kind));
            }
            if entry.target.trim().is_empty() {
                messages.push(format!("{}: target empty", entry.id));
            }
            if entry.kind == "stage" && !KNOWN_STAGE_TARGETS.contains(&entry.target.as_str()) {
                messages.push(format!(
                    "{}: unknown stage target '{}'",
                    entry.id, entry.target
                ));
            }
            if entry.rationale.trim().is_empty() {
                messages.push(format!("{}: rationale empty", entry.id));
            }
            if entry.authority.trim().is_empty() {
                messages.push(format!("{}: authority empty", entry.id));
            }
            if entry.risk.trim().is_empty() {
                messages.push(format!("{}: risk empty", entry.id));
            }
            if !is_iso_date(&entry.expires) {
                messages.push(format!(
                    "{}: expires must be YYYY-MM-DD (got '{}')",
                    entry.id, entry.expires
                ));
            }
        }
        if messages.is_empty() {
            Ok(())
        } else {
            Err(WaiverValidationError { messages })
        }
    }

    /// Returns true when an active (non-expired) waiver covers `kind`/`target`.
    #[must_use]
    pub fn covers(&self, kind: &str, target: &str, today: &str) -> bool {
        self.waiver.iter().any(|entry| {
            entry.kind == kind
                && entry.target == target
                && is_iso_date(&entry.expires)
                && entry.expires.as_str() >= today
        })
    }

    /// Stage targets currently waived (non-expired) for reporting.
    #[must_use]
    pub fn active_stage_targets(&self, today: &str) -> Vec<String> {
        let mut stages = BTreeSet::new();
        for entry in &self.waiver {
            if entry.kind == "stage" && entry.expires.as_str() >= today {
                stages.insert(entry.target.clone());
            }
        }
        stages.into_iter().collect()
    }
}

fn is_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 {
        return false;
    }
    matches!(
        bytes,
        [y0, y1, y2, y3, b'-', m0, m1, b'-', d0, d1]
            if y0.is_ascii_digit()
                && y1.is_ascii_digit()
                && y2.is_ascii_digit()
                && y3.is_ascii_digit()
                && m0.is_ascii_digit()
                && m1.is_ascii_digit()
                && d0.is_ascii_digit()
                && d1.is_ascii_digit()
    )
}

/// Today's UTC date as `YYYY-MM-DD` (best-effort from unix time).
#[must_use]
pub fn utc_today() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());
    // Civil date from days since Unix epoch (proleptic Gregorian).
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Algorithm from Howard Hinnant's `civil_from_days`.
fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let y = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let mp = (5 * day_of_year + 2) / 153;
    let d = day_of_year - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (
        i32::try_from(y).unwrap_or(1970),
        u32::try_from(m).unwrap_or(1),
        u32::try_from(d).unwrap_or(1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waivers_load_and_cover_deferred_stages() {
        let registry = WaiverRegistry::load_default().expect("load waivers");
        assert_eq!(registry.certification_scope, "local-workspace");
        let today = "2026-07-16";
        assert!(!registry.covers("stage", "property_tests", today));
        assert!(registry.covers("stage", "performance_tests", today));
        assert!(registry.covers("stage", "chaos_tests", today));
        assert!(!registry.covers("stage", "performance_tests", "2027-01-17"));
    }

    #[test]
    fn waivers_reject_bad_expires() {
        let broken = r#"
schema_version = 1
certification_scope = "local-workspace"

[[waiver]]
id = "W1"
kind = "stage"
target = "property_tests"
rationale = "x"
authority = "x"
expires = "16-07-2026"
risk = "x"
"#;
        let error = WaiverRegistry::parse_toml(broken).expect_err("must fail");
        assert!(error.contains("YYYY-MM-DD"));
    }
}
