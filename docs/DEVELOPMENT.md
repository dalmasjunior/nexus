# Development

Contributor gates and local workflow for the Nexus workspace.

## Toolchain

- Pin: [`rust-toolchain.toml`](../rust-toolchain.toml) → Rust **1.85.1**
- Components: `rustfmt`, `clippy`
- Always prefer `--locked` to match CI

## Fast gates

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
./scripts/check-docs.sh
```

## Full certification (local-workspace)

```bash
./scripts/certify.sh
```

Includes foundational property tests, registry/docs validation, replay corpus, and LWT `--profile smoke`.

Artifact: `target/certification/report.json`.

## Living World Test profiles

```bash
cargo run -p nexus-testing --bin nexus-lwt -- run --profile smoke   # 50 ticks (PR)
cargo run -p nexus-testing --bin nexus-lwt -- run --profile alpha   # 1000 ticks
cargo run -p nexus-testing --bin nexus-lwt -- run --profile soak    # long
```

## Adding an Action / Event

1. Define Action in `nexus-domain` and Event payload in `nexus-events` **without** silent renames of existing serialized variants.
2. Implement Resolution + Reducer paths.
3. Add tests (happy path, reject, replay).
4. If foundational: add evidence IDs to `crates/nexus-testing/src/evidence.rs` and `docs/invariants/registry.toml`.
5. Bump schema versions only with an explicit migration plan.
6. Update protocol ClientAction only with wire version discipline (`PROTOCOL_VERSION`).

## Environment variables

See [`AGENTS.md`](../AGENTS.md). Common: `NEXUS_BIND`, `NEXUS_DATA_DIR`, `NEXUS_TICK_MS`, `NEXUS_AGENTS`, `RUST_LOG`.

## Inspecting SQLite

```bash
sqlite3 data/living-world/events.sqlite '.tables'
```

Read-only inspection is fine. Do not hand-edit Event rows; the journal is authoritative history.

## Logs

Host and CLI use `tracing` to stdout. Do not log resume tokens or credential file contents.
