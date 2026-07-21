# ADR-0003 — Session Identity and Resume (nexus-wire v4)

> **"A number is not a credential."**

---

- Project: Nexus
- Document: ADR-0003_SESSION_IDENTITY_AND_RESUME_V4
- Status: Accepted
- Version: 1.0
- Decision Date: 2026-07-21

---

# Context

`nexus-wire` v3 opens and resumes Sessions with optional numeric `player_id` / `observer_id` and no secret. Any Client that can guess or observe those IDs can reclaim another Player’s identity and control grant. AI Observer stubs still travel through the Player-open path. The Living World host is intended for **local developer use** in the public alpha, not as an internet-facing service.

This ADR defines protocol v4 session roles and resume credentials before code lands, so Clients and hosts share one threat model and one upgrade story.

---

# Decision

## 1. Protocol version

- Bump `PROTOCOL_VERSION` from `3` to `4`.
- A Client that sends Hello with version `3` (or any other version) receives a clear protocol mismatch error and must upgrade.
- The host does **not** interpret v3 envelopes as v4.

## 2. Session roles

```text
SessionRole = Player | Observer | Controller
```

| Role | Creates Player | Control grant | Enters `active_players` | May submit Actions |
|------|----------------|---------------|-------------------------|--------------------|
| Player | yes (on New) | yes | yes | yes (subject to grants) |
| Observer | no | no | no | no |
| Controller | no (uses allowlisted Actor path) | as configured | no | only allowlisted Actions when host flag permits |

Authorization for Controller / external AI must **not** rely on `client_name` prefix alone. Role is explicit on `SessionOpen`; host flags remain a second gate for enabling those Clients at all.

## 3. Credentials

### First open (`SessionCredential::New`)

1. Host creates the subject (Player for role Player; Observer-only subject for role Observer; Controller subject for role Controller).
2. Host generates a cryptographically random resume token of at least **256 bits**.
3. Host persists only a **hash** of the token (SHA-256 of raw token bytes).
4. Host returns the raw token **once** in `SessionOpened`.
5. Token must never appear in structured logs; `Debug` on types that hold raw tokens must redact.

### Resume (`SessionCredential::Resume`)

1. Client sends `subject_id`, optional `observer_id` when applicable, and the raw token.
2. Host verifies hash with constant-time comparison of digests.
3. IDs without a token are rejected.
4. Public errors must **not** distinguish “unknown id” from “bad token” (uniform `credential_invalid`).
5. Revoked credentials fail the same way.

### Storage model (alpha)

Credentials are **operational durable state**, not World Reality Events:

- Stored in a dedicated SQLite table managed by `nexus-persistence`.
- Not part of Event replay / State hash.
- Survive host restart with the journal database.
- Schema supports `revoked_at` / inactive for future logout UI; alpha may omit a full revoke Client command but must not block the schema.

Rationale: resume tokens are Client-host session secrets. Putting them in the Event log would mix operational secrets into historical Reality and complicate redaction.

## 4. Observer-only sessions

- Role `Observer` creates an Observer with an authorized Lens (default: public / world overview Lens already used for projections).
- Does not create a Player.
- Does not receive an Entity control grant.
- Does not occupy an `active_players` slot.
- ActionSubmit is rejected with a stable public error.

## 5. Client local storage

- CLI and stubs store `{ subject_id, observer_id?, token, role, host }` in a local file.
- Default path under the user data / cwd config directory; overridable by env.
- File mode restricted when the OS supports it (e.g. `0600` on Unix).
- Never commit credential files.
- Corrupt files fail loudly with reset/backup guidance; do **not** silently mint a new identity.

## 6. Concurrent sessions (alpha policy)

- Second simultaneous login with the same Player credential is rejected with `session_already_active`.
- No silent takeover of the first socket.

## 7. Wire shape (normative intent)

```rust
enum SessionRole { Player, Observer, Controller }

enum SessionCredential {
    New,
    Resume {
        subject_id: u64,
        observer_id: Option<u64>,
        token: String,
    },
}

SessionOpen {
    client_name: String,
    role: SessionRole,
    credential: SessionCredential,
}
```

Field names may use serde-friendly spelling; semantics above are required.

`SessionOpened` for `New` includes the one-time `resume_token`. Resume responses must not re-emit the token.

## 8. What this is not

This ADR does **not** provide:

- production account security;
- TLS or mutual auth;
- recovery email / password reset;
- internet-facing bind as a supported mode.

Local alpha security = stop ID-only impersonation on a shared loopback host and bound resources. Public hosted servers require a later threat model (see post-alpha track B).

---

# Threat model (alpha local)

| Threat | Mitigation in v4 | Residual |
|--------|------------------|----------|
| Steal Player by guessing numeric IDs | Resume requires token | Attacker with filesystem access to Client credential file still wins |
| Replay stolen token | Same as possession of secret; revoke schema ready | No short TTL in alpha |
| Token in logs | Redacted Debug; tests assert absence | Misconfigured tracing of raw messages still a risk — do not log full frames |
| AI Observer becomes a Player | Explicit Observer role path | Host misconfiguration of flags |
| Remote bind without TLS | Separate bind policy (M1.5); default loopback | Opt-in insecure remote remains dangerous |
| Credential file theft | `0600` when supported | Shared multi-user machines need OS isolation |

---

# Consequences

## Positive

- Resume is authenticated for local multi-Client demos.
- Observer Clients cannot inflate Player population.
- Clear upgrade path off v3.

## Negative / cost

- All Clients must be updated together (CLI, AI stubs, tests).
- Existing v3 scripts break by design.
- Operators must preserve credential files across reconnect demos.

## Compatibility

- Journals from baseline remain readable for Events / snapshots.
- New credential table is additive.
- v3 Clients are rejected at Hello.

---

# Alternatives considered

1. **Keep numeric resume for alpha** — Rejected: blocks honest multiplayer demos and fails Gate 2.2.
2. **Put credentials in Event history** — Rejected for alpha: secrets in Reality stream.
3. **Passwords / accounts now** — Deferred to public-server track; overscope for local alpha.
4. **mTLS only** — Orthogonal; does not solve Client identity without device cert UX.

---

# Risks

| Risk | Severity | Mitigation |
|------|----------|------------|
| Clients lose credential files and “lose” bodies | MEDIUM | Document backup; bodies remain in World; new Player creates new body (M1.4) |
| Uniform errors hinder debugging | LOW | Host logs distinguish internally without echoing to Client |
| Hash algorithm change later | LOW | Version column on credential row if needed later |

---

# Rollback plan

1. Mark this ADR Superseded and restore `PROTOCOL_VERSION = 3` only on a branch that is not the public alpha tag.
2. Alpha Worlds that already minted credentials keep working on v4 hosts; rolling back protocol strands those Clients until they wipe credential files and use a v3 host.
3. Prefer forward fix over protocol downgrade after `v0.1.0-alpha.1`.

---

# References

- `docs/007_PLAYER_MODEL.md` — Player ≠ Entity
- `docs/013_NETWORK_PROTOCOL.md` — protocol surface
- `docs/017_SECURITY.md` — security objectives
- `docs/releases/BASELINE_D984D9D.md` — GAP-005 / GAP-007
