# Protocol (`nexus-wire` v4)

Client ↔ Living World host over TCP, one JSON object per line.

## Handshake

1. Client → `Hello { protocol_version: 4 }`
2. Host → `HelloAck { protocol_version, protocol_name }` or `Error` and close
3. Client → `SessionOpen { client_name, role, credential }`
4. Host → `SessionOpened { session_id, observer_id, player_id?, resume_token? }` + projection snapshot

`PROTOCOL_NAME` / `PROTOCOL_VERSION` live in `crates/nexus-protocol`.

## Roles

| Role | Player | Actions | Notes |
|------|--------|---------|-------|
| `Player` | yes | yes | Default human Client |
| `Observer` | no | no | Query / Lens only |
| `Controller` | yes | allowlisted | Requires `NEXUS_EXTERNAL_AI_CONTROLLER=1` |

## Credentials

```json
{ "New": null }
```

```json
{ "Resume": { "subject_id": 1, "observer_id": 2, "token": "…" } }
```

Host stores **hashes** only. Compare is constant-time style via stored digest equality. Tokens must not appear in logs.

## Frames

- UTF-8 JSON + `\n`
- Max size: `NEXUS_MAX_FRAME_BYTES` (default 65536)
- Oversized frames close the connection after an `Error`

## Idempotency

`ActionSubmit` carries `action_id` (Client key). Host binds `(player_id, action_id)` → outcome with payload hash. Reuse with a different payload rejects with `idempotency_key_reused_with_different_payload`.

## Errors

Wire `Error { message }` for session/protocol failures. Action outcomes use `ActionResult { action_id, outcome }` where `outcome` is `Accepted` | `Duplicate` | `Rejected { reason }`.

Stable reason examples: stale revision text from Resolution, `observer sessions may not submit Actions`, `credential_invalid`, `session_already_active`.

## Security boundary

- Clients never receive raw journal rows or reducer internals.
- Projections are Lens-filtered.
- Do not expose the port beyond loopback without an external security layer you own.

## See also

- [`013_NETWORK_PROTOCOL.md`](013_NETWORK_PROTOCOL.md)
- [`016_CLIENTS.md`](016_CLIENTS.md)
- [`adrs/ADR-0003_SESSION_IDENTITY_AND_RESUME_V4.md`](adrs/ADR-0003_SESSION_IDENTITY_AND_RESUME_V4.md)
