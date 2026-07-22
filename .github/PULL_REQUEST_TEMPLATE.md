## Problem and scope

## Layers touched

- [ ] protocol
- [ ] runtime / domain / events
- [ ] persistence
- [ ] living-world host
- [ ] cli
- [ ] docs / certification

## Compatibility

- [ ] No silent Event/Action/Snapshot schema break
- [ ] Protocol version considered

## Tests

- [ ] Added/updated automated tests
- [ ] Manual repro notes (if any)

## Gates run

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets --locked -- -D warnings`
- [ ] `cargo test --workspace --locked`
- [ ] `./scripts/check-docs.sh`
- [ ] `./scripts/certify.sh` (if runtime/events/persistence/protocol/CI)

## Docs / ADR

## Risk and rollback

## Secrets

- [ ] No secrets, tokens, or credential files in the diff
