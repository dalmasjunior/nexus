# Announcement — Nexus public alpha (EN)

**Nexus `v0.1.0-alpha.1` — an experimental Rust runtime for persistent worlds**

Most game worlds pause, reset, or orbit the player. Nexus explores a different thesis: an authoritative World host that continues, evolves, and remembers through Events — even when no Client is connected.

## What this alpha demonstrates

- A Living World host (`living-world`) as the sole authority over Reality
- Terminal Clients (`nexus-cli`) that observe via Lens and submit intentions
- Durable journal (SQLite), causal World Time, reconnect with session credentials
- Crafting, market barter, creatures, and deterministic host Controllers — as Clients of the same protocol
- Local-workspace certification: tests, clippy, docs, replay, property checks, Living World Test

## Architecture (short)

Entity → Action → Resolution → State → Time (EARST). Clients never mutate State directly. AI is never embedded in the host; it would be just another Client behind explicit flags.

## Try it

See the repository README quickstart and [`docs/demo/SCENARIO_ALPHA_1.md`](../demo/SCENARIO_ALPHA_1.md). Demo GIF: [`assets/demo/nexus-alpha.gif`](../../assets/demo/nexus-alpha.gif).

## Honest limitations

Local TCP only. No TLS / production auth. No GUI. No public multiplayer server. Kernel × Living World extraction is incomplete. Not “World Certified” for production — evidence is **local-workspace**.

## Feedback we want

EARST clarity, event sourcing / replay correctness, quickstart friction, protocol design, Kernel/Living World boundary, Client ideas — not random gameplay feature requests.

## Contribute

Good first issues are labeled on GitHub. Please read `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, and `SECURITY.md`.
