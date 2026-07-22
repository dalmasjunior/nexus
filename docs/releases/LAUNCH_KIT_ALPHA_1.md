# Launch kit — `v0.1.0-alpha.1`

Pre-announce checklist for maintainers.

## Before tag

- [ ] `main` green on CI (Format/Check/Clippy/Test/Docs/Deny/Certification)
- [ ] `./scripts/certify.sh` passes locally
- [ ] Closed playtest checklist signed off (`docs/demo/PLAYTEST_CHECKLIST.md`) **or** explicit maintainer waiver recorded in the tracker issue
- [ ] `CHANGELOG.md` `[0.1.0-alpha.1]` section filled with proven capabilities only
- [ ] README status line matches the tag
- [ ] No `NEXUS_ROADMAP_PUBLIC_ALPHA.md` in the tree (local-only planning doc)

## Tag and release

```bash
git tag -a v0.1.0-alpha.1 -m "v0.1.0-alpha.1 public alpha"
git push origin v0.1.0-alpha.1
# Release workflow drafts a GitHub Release with binaries + checksums
```

## Announce (EN / PT)

Talking points:

- Persistent World host; Clients submit intentions
- Local-only TCP; not a public multiplayer service
- What works: journal, time, crafting/market/creatures/agents
- What does not: TLS/prod auth, ADR-0002 geography, scale/HA, GUI, LLM-in-host
- How to try: README quickstart + demo scenario
- How to help: good first issues + Discussions

## Post-announce

- Watch Issues/Discussions for token leaks and onboarding P0s
- Do not claim “certified production” — say `local-workspace` certification
