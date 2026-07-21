# Compatibility policy (public alpha)

## Scope

This document covers Event journal history, Snapshots, and `nexus-wire` for
`v0.1.0-alpha.*` tags. It is **not** a 1.0 compatibility guarantee.

## Protocol (`nexus-wire`)

- Current version: **4**
- Clients and hosts must negotiate via `Hello` / `HelloAck`
- Mismatched versions close the session after an error
- Within a single alpha.minor line, additive JSON fields may appear; Clients should ignore unknown fields when practical
- Removing or renaming serialized message variants requires a version bump

## Events and Snapshots

- Committed Events are immutable history
- Schema versions live in `EVENT_SCHEMA_VERSION`, `SNAPSHOT_SCHEMA_VERSION`, `SNAPSHOT_RULE_VERSION`
- Silent renames of persisted variants are forbidden
- Baseline Worlds from older commits may be **unsupported**, **migratable**, or **incompatible** — release notes must say which
- When incompatible: wipe only the documented data directory (e.g. `data/living-world`) after backup if needed

## Client credentials

- Resume tokens are local demo secrets, not portable account credentials across hosts
- Credential file format may change across alpha tags; delete `.nexus/credentials.json` to mint a new Player (Entities remain)

## Certification

`local-workspace` certification proves gates on a developer machine/CI checkout. It does not certify production deployments.
