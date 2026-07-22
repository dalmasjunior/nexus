# Demo scenario — public alpha (`SCENARIO_ALPHA_1`)

Canonical ~4 minute path for recording and playtests. Uses the same binaries users build.

## Fresh World

```bash
rm -rf data/living-world
# Terminal 1
NEXUS_TICK_MS=200 cargo run -p living-world
# Terminal 2
cargo run -p nexus-cli
```

`NEXUS_TICK_MS=200` speeds harvest/build waits for demos; default `1000` is fine too.

## Solo path (literal)

| Step | Command / action | Expect (semantic) | ~Time |
|------|------------------|-------------------|-------|
| 1 | Host starts | Startup summary; listening on `127.0.0.1:7420` | 5s |
| 2 | CLI connects | `whoami` lines; projection mentions village | 2s |
| 3 | `look` | Village / traveler visible | 1s |
| 4 | `go forest` | Accepted; Lens shows forest | 1s |
| 5 | `harvest <tree_id>` (from `look`; fresh seed often `harvest 3`) | Process starts; completes after World Time | 3–15s |
| 6 | `learn` | Recipe Knowledge gained | 1s |
| 7 | `go village` | Back in village with wood | 1s |
| 8 | `build` | Shelter process completes | 3–15s |
| 9 | `look` | Shelter present | 1s |
| 10 | `quit` | Client disconnects; host continues | 1s |
| 11 | Wait on host | Ticker / agents may log activity | 5s |
| 12 | Restart host (same data dir) | Journal reopen; no wipe | 5s |
| 13 | Restart CLI | Credential resumed; `look` still shows Shelter | 5s |

Optional second Client: harvest → `offer` / `accept` in village (see QUICKSTART).

## Recording notes

- Do not show `.nexus/credentials.json` contents or resume tokens.
- Prefer a clean terminal font; crop to host + Client panes.
- Regenerate media with `./assets/demo/record.sh` (writes `assets/demo/nexus-alpha.gif` and syncs `docs/assets/demo.gif`).

## Automation

CI exercises a protocol-level subset via `apps/living-world/tests/demo_alpha_smoke.rs` (no direct `Runtime` access).
