//! Architectural boundary: Living World content must not live in nexus-runtime.

#[test]
fn nexus_runtime_has_no_agent_controller_module() {
    let agents = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../crates/nexus-runtime/src/agents.rs");
    assert!(
        !agents.exists(),
        "AgentController must live under living-world, not nexus-runtime"
    );
}

#[test]
fn nexus_runtime_sources_avoid_seed_entity_name_literals() {
    let runtime_src =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/nexus-runtime/src");
    let mut hits = Vec::new();
    for entry in walkdir(&runtime_src) {
        let Ok(content) = std::fs::read_to_string(&entry) else {
            continue;
        };
        for needle in [
            "\"gatherer\"",
            "\"builder\"",
            "\"forest_wolf\"",
            "shelter_v1",
        ] {
            if content.contains(needle) {
                hits.push(format!("{} contains {needle}", entry.display()));
            }
        }
    }
    assert!(
        hits.is_empty(),
        "nexus-runtime still embeds Living World seed literals:\n{}",
        hits.join("\n")
    );
}

fn walkdir(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let Ok(entries) = std::fs::read_dir(root) else {
        return out;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(walkdir(&path));
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
    out
}
