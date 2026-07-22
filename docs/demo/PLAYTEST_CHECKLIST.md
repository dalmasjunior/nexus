# Closed playtest checklist (`v0.1.0-alpha.1`)

Human gate before public announcement (Milestone 6.4).

## Sample

- [ ] ≥5 people unfamiliar with the architecture
- [ ] ≥2 Windows, ≥2 Linux/macOS, ≥1 Docker if available

## Script

1. Send **only** the repository URL.
2. Ask them to follow README quickstart + [`SCENARIO_ALPHA_1.md`](SCENARIO_ALPHA_1.md).
3. Record: time to host up, time to first `look`, abandonment points.
4. Confirm harvest → build → restart → reconnect.
5. Ask for one-sentence “what is Nexus?”
6. Ask them to open a practice issue with the bug template (no tokens).

## Pass criteria

- [ ] 4/5 start the host within 10 minutes
- [ ] 4/5 complete the essential scenario without live help
- [ ] No resume tokens pasted into issues/logs
- [ ] P0 findings fixed before announce; P1/P2 triaged

## No-go

If fewer than 4 complete the path, fix onboarding and retest with ≥3 new people before announcing.
