# Contributing to Nexus

Thanks for helping build a persistent-world runtime. Nexus is an experimental **local-only** public alpha: Clients submit intentions; the Living World host owns Reality.

## Scope

In scope: kernel correctness, Living World host, wire protocol, certification evidence, docs clarity.

Out of scope for drive-by PRs: graphical Clients, LLM-in-host, public internet exposure, ADR-0002 full topology, sharding.

## Choose work

1. Prefer labeled issues (`good first issue`, `help wanted`).
2. For larger design changes, open a Discussion / RFC and an ADR before coding.
3. Ask before adding structural dependencies.

## Setup

See [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md) and [`docs/QUICKSTART.md`](docs/QUICKSTART.md).

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
./scripts/check-docs.sh
# when touching runtime/events/persistence/protocol/CI:
./scripts/certify.sh
```

## Commits and PRs

- Small, reversible commits with imperative subjects (`fix: …`, `feat: …`, `docs: …`).
- One concern per PR when practical.
- Fill the PR template completely.
- Never commit secrets, credential files, or journals with real tokens.

## Actions / Events / Reducers checklist

- [ ] No silent rename of serialized Event/Action variants
- [ ] Reject paths return Action Results (not automatic Events)
- [ ] Replay / reopen covered when State changes
- [ ] Evidence catalog + registry updated when claiming foundational coverage
- [ ] Protocol changes bump / negotiate `PROTOCOL_VERSION` deliberately

## ADR requirement

Required for new services, auth models, persistence contracts, protocol breaks, or Kernel↔Living World boundary moves. See `docs/adrs/`.

## AI-assisted contributions

You remain responsible for understanding, testing, and owning the change. Do not submit generated code you cannot explain.

## License

Contributions are dual-licensed MIT OR Apache-2.0 matching the repository.

## Conduct

Be respectful. See [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).
