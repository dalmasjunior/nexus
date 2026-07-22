# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/) with
pre-release tags (`0.1.0-alpha.1`).

## [Unreleased]

## [0.1.0-alpha.1] - 2026-07-22

First public alpha. **Local-only** World host + terminal Client. Not a hosted
multiplayer service. Certification scope remains `local-workspace`.

### Added

- `nexus-wire` v4 sessions with role-based resume credentials (hashed tokens)
- Durable `traveler-<player_id>` bodies (no silent reclaim)
- Transport bounds: frame size, connection limit, loopback-default bind
- Living World owns bootstrap, seed policies, and deterministic Agent Controllers
- Modular host (`config` / `host` / `transport` / `session` / `dispatch` / `actions` / `projection` / `wire`)
- Foundational property tests; LWT profiles `smoke` / `alpha` / `soak`
- Controlled reopen vs real host crash recovery in LWT
- Certification evidence IDs bound to compiled tests; registry path validation
- Public onboarding: README, Quickstart, Architecture, Development, Protocol, Known limitations
- Community files: CONTRIBUTING, CoC, SECURITY, SUPPORT, GOVERNANCE, issue/PR templates
- Canonical demo scenario, protocol smoke test, regenerable terminal GIF (`assets/demo`)
- Local-only Docker Compose quickstart
- `COMPATIBILITY.md`, release workflow (draft GitHub Release on `v*` tags)
- Launch kit under `docs/launch/`
- Dependabot (weekly Cargo + Actions)

### Changed

- Agent Controllers moved out of `nexus-runtime` into Living World
- CI split into Format / Check / Clippy / Test / Docs / Deny / Certification

### Security

- Resume tokens never logged; observer-only sessions do not mint Players
- Client action idempotency persisted atomically
- `cargo-deny` licenses/bans/sources in CI (advisories deferred until toolchain/deny can parse CVSS 4.0)

### Compatibility notes

- Protocol: **v4** (v3 rejected clearly)
- Rust workspace API: may break between alphas
- Event schema: v1 retained for this tag; data dirs from earlier private builds may need a fresh journal
- See `COMPATIBILITY.md` and `docs/KNOWN_LIMITATIONS.md`

[Unreleased]: https://github.com/dalmasjunior/nexus/compare/v0.1.0-alpha.1...HEAD
[0.1.0-alpha.1]: https://github.com/dalmasjunior/nexus/releases/tag/v0.1.0-alpha.1
