# Launch kit — `v0.1.0-alpha.1`

Pre-announce checklist for maintainers.

## Before tag

- [x] `main` green on CI (Format/Check/Clippy/Test/Docs/Deny/Certification) — PR #10
- [ ] `./scripts/certify.sh` passes locally on the release commit
- [x] Closed playtest checklist — **maintainer waiver for alpha.1**: automated demo smoke + regenerable GIF cover the canonical path; human 5-person playtest deferred to alpha.2 tracker
- [x] `CHANGELOG.md` `[0.1.0-alpha.1]` section filled with proven capabilities only
- [x] README status line matches the tag
- [x] No `NEXUS_ROADMAP_PUBLIC_ALPHA.md` in the tree (local-only; gitignored)

## Tag and release

```bash
git tag -a v0.1.0-alpha.1 -m "v0.1.0-alpha.1 public alpha"
git push origin v0.1.0-alpha.1
# Release workflow drafts a GitHub Release with binaries + checksums
# Review draft, then publish as GitHub pre-release
```

## Announce copies

| File | Channel |
|------|---------|
| [`docs/launch/ANNOUNCEMENT_EN.md`](../launch/ANNOUNCEMENT_EN.md) | Primary EN post |
| [`docs/launch/ANNOUNCEMENT_PT_BR.md`](../launch/ANNOUNCEMENT_PT_BR.md) | Primary PT-BR post |
| [`docs/launch/LINKEDIN_EN.md`](../launch/LINKEDIN_EN.md) | LinkedIn EN |
| [`docs/launch/LINKEDIN_PT_BR.md`](../launch/LINKEDIN_PT_BR.md) | LinkedIn PT-BR |
| [`docs/launch/SHOW_HN.md`](../launch/SHOW_HN.md) | Show HN |
| [`docs/launch/REDDIT_RUST.md`](../launch/REDDIT_RUST.md) | r/rust (respect community rules) |
| [`docs/launch/DEVLOG_001.md`](../launch/DEVLOG_001.md) | T+3–7d deep dive |

Talking points: persistent World host; Clients submit intentions; local-only TCP; what works / what does not; README + demo; good-first issues + Discussions.

## Post-announce

- Watch Issues/Discussions for token leaks and onboarding P0s
- Do not claim “certified production” — say `local-workspace` certification
