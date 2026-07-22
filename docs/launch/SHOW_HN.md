# Show HN

**Title:** Show HN: Nexus – an experimental Rust runtime for persistent worlds

**Body:**

Nexus is a local-only World host where Clients never mutate State directly. They observe through a Lens and submit Actions; the host resolves them into Events. World Time advances schedules even after you disconnect.

This alpha (`v0.1.0-alpha.1`) includes a terminal Client, durable SQLite journal, reconnect credentials (nexus-wire v4), crafting/market/creatures, deterministic host Controllers, and a local-workspace certification path. It is not a hosted MMO and not a graphics engine.

Repo: https://github.com/dalmasjunior/nexus

I'm around for technical questions on EARST, protocol, replay, and the Kernel vs Living World boundary.
