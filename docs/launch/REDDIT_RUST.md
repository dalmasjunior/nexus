# r/rust

**Title:** Nexus – experimental Rust runtime for persistent event-sourced worlds (public alpha)

**Body:**

I open-sourced Nexus `v0.1.0-alpha.1`: a local World host in Rust where Clients submit Actions and never touch State. History is append-only Events; State rebuilds from the journal; World Time drives schedules while Clients are offline.

Looking for architecture review more than feature requests:

- EARST loop (Entity → Action → Resolution → State → Time)
- TCP JSON line protocol with resume credentials
- SQLite journal + snapshots as acceleration only
- Host Controllers as ordinary Action proposers (no LLM in-process)

Limitations are intentional: loopback by default, no TLS, no GUI, incomplete Kernel extraction.

Repo / quickstart: https://github.com/dalmasjunior/nexus

Happy to discuss protocol versioning, certification evidence, and what you'd want from a Client crate.
