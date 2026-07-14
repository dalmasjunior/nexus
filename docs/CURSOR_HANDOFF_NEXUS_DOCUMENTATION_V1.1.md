# Cursor Handoff — Nexus Documentation v1.1

---

- Project: Nexus
- Document: CURSOR_HANDOFF_NEXUS_DOCUMENTATION_V1.1
- Status: Integrated
- Version: 1.0
- Last Updated: 2026-07-14

---

# Objective

Integrate the corrected Nexus documentation into the repository before implementing Milestones 0 through 2.

The supplied Markdown files are the authoritative corrected versions for this documentation revision.

Do not reinterpret the corrections as permission to redesign the model during integration.

---

# Integration Status

The constitutional consolidation for EARST, Law III, rejection semantics, Living World terminology, Index ADR catalog, and ADR encoding has been applied in-repository.

# Original Required Repository Changes

1. Replace the existing numbered documents `000` through `019` with the supplied versions.
2. Add `ADR-0001_CANONICAL_EARST_SEMANTICS.md` to the repository ADR location.
3. Preserve the document filenames unless the repository uses a dedicated `docs/adr/` path for ADRs.
4. Remove any orphaned `Untitled` file if it exists and contains no intentional project material.
5. Run Markdown link, metadata, and code-fence validation.
6. Do not begin domain implementation until ADR-0001 is present and referenced by the architecture documents.

---

# Canonical EARST Decision

EARST means:

```text
E — Entity
A — Action
R — Resolution
S — State
T — Time
```

Event is not a separate letter in EARST.

Events are immutable facts produced by accepted Resolution and materialized into State through deterministic Reducers.

---

# Required Action Outcome Semantics

```text
ResolutionOutcome
├── Accepted
│   └── one or more candidate domain Events
│
└── Rejected
    ├── Action Result
    ├── optional private feedback
    ├── optional audit record
    └── optional domain-specific Event only when the attempt became a World fact
```

`ActionRejected` is an Action Result by default.

Transport responses and audit records are not automatically World Events.

---

# Required Reducer Boundary

Conceptually:

```text
New State = Reducer(Current State, Accepted Event)
```

Reducers must be:

- deterministic;
- free of external I/O;
- independent of hidden wall-clock time;
- independent of hidden randomness;
- independent of AI and external services;
- version-aware where replay requires it.

No authoritative State mutation may bypass accepted Events and Reducers.

---

# Identity and Agency Boundary

- Entity is the first EARST dimension.
- Identity is a stable property, not an EARST stage.
- Player, AI controller, Client, Account, Session, and integration may exist outside World Reality.
- The World Actor is normally an Entity.
- External requester identity and Entity Actor identity must remain distinguishable.
- Control authorization and domain validation are separate questions inside Resolution.

---

# Observation Boundary

Observers do not receive universal raw Reality.

They receive authorized projections constrained by:

- perception;
- Entity Knowledge;
- privacy;
- security;
- control scope;
- observer context.

Different permitted projections may represent the same authoritative World.

---

# Time Boundary

A scheduled consequence is not a future Event.

When due, it must be reevaluated through Resolution before it can produce an accepted Event.

---

# Living World Terminology

- `Living World` means the first application built on Nexus.
- `Living World Test` means the enduring laboratory capability used for longevity and invariant verification.
- Earlier Horizons may use smaller continuous Test Worlds.
- The mature Living World Test is established by Milestone 20.

---

# Additional Repair

The supplied `007_PLAYER_MODEL.md` restores a previously truncated ending and now includes:

- normative requirements;
- anti-patterns;
- architectural consequences;
- design checklist;
- Relationship with EARST;
- Relationship with Other Documents;
- final statement.

Do not retain the truncated repository version ending in `semantic partic`.

---

# Validation Performed

The corrected collection was checked for:

- one Project, Document, and Status metadata entry per file;
- standardized metadata bullet syntax;
- balanced fenced code blocks;
- valid local Markdown links;
- ADR-0001 references in architecture and domain documents;
- Resolution terminology across documents `004` through `019`;
- removal of unconditional rejection-as-Event language;
- separation of Living World and Living World Test;
- removal of the truncated `007_PLAYER_MODEL.md` ending.

---

# Implementation Order After Integration

1. Complete Milestone 0 repository and engineering foundation.
2. Treat ADR-0001 as the required accepted ADR for Milestone 0.
3. Implement Milestone 1 World and Entity bootstrap.
4. Implement Milestone 2 minimal EARST execution.
5. Add at least one observable Reality Invariant and one demonstrable artifact per milestone.

Do not attempt to implement the complete documentation set as one feature.
