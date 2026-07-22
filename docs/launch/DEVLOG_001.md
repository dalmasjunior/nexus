# Devlog 001 — Why State is not Reality in Nexus

Public alpha companion note for `v0.1.0-alpha.1`.

## The trap

It is tempting to treat the live object graph as the world. Mutate a field, render a frame, call it truth. That works until disconnect, crash, or a second Client arrives with a conflicting story.

## Reality as history

In Nexus, **Reality is the Event journal**. State is a projection rebuilt from Events (optionally accelerated by Snapshots). Clients never write State. They submit Actions; the host Resolves; accepted outcomes become Events; Time matures schedules.

That is EARST: Entity → Action → Resolution → State → Time.

## Why it matters for “living” worlds

If State is primary, offline time is fiction. If Events and Time are primary, a gatherer Controller, a wolf, or a deferred debt can progress while the human Client is gone — and a reconnecting Player resumes the same body without inventing a new history.

## What the alpha proves (and does not)

It proves the loop locally: journal durability, wire sessions with resume tokens, Lens projections, timed processes, and local-workspace certification evidence.

It does not prove production multiplayer, TLS, geographic partitioning, or a finished Kernel extraction. Those are later tracks, not marketing footnotes.

## Invitation

Run the quickstart. Break the protocol. Question the ADRs. Prefer precise critiques of authority, replay, and onboarding over feature laundry lists.
