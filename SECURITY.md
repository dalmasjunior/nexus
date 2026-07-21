# Security Policy

## Supported versions

Only the latest published `v0.1.0-alpha.*` tag is supported on a **best-effort** basis. There is no production SLA.

## Local-only warning

Nexus Living World defaults to loopback TCP without TLS. Remote bind is an insecure opt-in for local experiments. Do not expose the port to the public internet and do not treat resume tokens as production credentials.

## Reporting a vulnerability

1. Prefer a **private** GitHub Security Advisory on `dalmasjunior/nexus`.
2. If Advisories are unavailable, contact the repository owner privately — do **not** open a public issue with exploit details first.
3. Include: affected commit/tag, OS, reproduction steps, impact, and sanitized logs (no tokens, no credential files).

## Response expectations

Maintainers will acknowledge when able. Alpha projects may take days to weeks. Please do not demand same-day fixes.

## Safe harbor

Good-faith research against your own local instance is welcome. Do not attack third-party deployments or shared infrastructure.
