# Nexus Reputation Model

> **"Reputation is the memory of consequences."**

---

* Project: Nexus
* Document: 008_REPUTATION
* Status: Draft
* Version: 1.1
* Last Updated: 2026-07-14

---

# Abstract

This document defines the conceptual Reputation Model of the Nexus Runtime.

Reputation represents how Entities, communities, institutions, and observers interpret the historical actions and relationships associated with an identity.

Reputation is not a universal score.

It is not morality.

It is not popularity.

It is not power.

It is not an intrinsic property of an Entity.

Reputation is a contextual conclusion derived from facts.

The World records what happened.

Observers, communities, institutions, and rules interpret those facts differently.

One Entity may be trusted by merchants, feared by travelers, respected by builders, and condemned by a government at the same time.

The Reputation Model exists to ensure that the World remembers consequences without reducing complex history to a single numerical value.

---

# Scope

This document defines:

* reputation as derived World interpretation;
* the distinction between reputation, fame, trust, authority, morality, and identity;
* reputation subjects and observers;
* contextual reputation;
* evidence and provenance;
* reputation derivation;
* confidence and uncertainty;
* public and private reputation;
* institutional memory;
* decay and persistence;
* propagation;
* disputes;
* anonymity and recognition;
* reputation projections;
* interaction with EARST.

This document does not define:

* specific reputation algorithms;
* user-interface representations;
* social media mechanics;
* moderation scoring;
* platform trust and safety systems;
* account-level abuse prevention;
* exact persistence schemas;
* artificial intelligence reasoning implementation;
* skill progression;
* economic prices.

Those concerns belong to applications or later documents.

---

# Definition of Reputation

Reputation is a contextual interpretation of historical evidence associated with an identity.

Conceptually:

```text
Historical Facts
        +
Observer Context
        +
Interpretation Rules
        +
Confidence
        =
Reputation
```

Reputation answers questions such as:

* Is this Entity considered trustworthy?
* Is this craftsperson known for quality?
* Does this institution honor agreements?
* Is this traveler feared in this region?
* Is this organization considered legitimate?
* Is this builder associated with durable structures?
* Is this merchant known for fair transactions?

Reputation does not answer what objectively happened.

Events answer that question.

Reputation answers how historical facts are interpreted.

---

# Reputation Is Derived

Reputation MUST derive from authoritative facts.

Examples of relevant facts include:

* contracts fulfilled;
* contracts broken;
* items crafted;
* structures completed;
* debts repaid;
* debts defaulted;
* communities assisted;
* property damaged;
* people harmed;
* resources contributed;
* promises kept;
* ownership transferred;
* institutions founded;
* public decisions made.

Applications MAY derive reputation from event history, materialized evidence, verified testimony, institutional records, or a combination of these.

Reputation MUST NOT be created solely from arbitrary client declarations.

A Client may express an opinion.

The runtime decides whether that opinion becomes authoritative evidence.

---

# Reputation Is Not a Score

A single global reputation score is prohibited as the foundational model.

Example of an invalid foundational design:

```text
Reputation: 742
```

This value does not explain:

* reputation with whom;
* reputation for what;
* based on which evidence;
* in which location;
* during which period;
* with what confidence;
* whether the reputation is positive or negative to a particular observer.

Nexus MUST model reputation as multidimensional and contextual.

Applications MAY expose simplified scores as projections.

Those scores MUST remain derived views, not authoritative truth.

---

# Reputation Is Not Morality

The runtime MUST NOT define a universal moral alignment.

Actions may be interpreted differently by different communities.

Example:

```text
An Entity destroyed a government checkpoint.
```

Possible interpretations:

* rebels consider the Entity heroic;
* the government considers the Entity criminal;
* merchants consider the Entity dangerous;
* nearby residents consider the Entity protective;
* historians consider the Entity politically significant.

The historical fact remains the same.

Reputation differs by perspective.

---

# Reputation Is Not Fame

Fame represents how widely an identity or event is known.

Reputation represents how it is evaluated.

An Entity may be:

* famous and respected;
* famous and despised;
* famous but misunderstood;
* trusted locally and unknown globally;
* infamous in one region and celebrated in another.

Fame SHOULD be modeled separately from evaluative reputation.

Conceptually:

```text
Fame:
How many relevant observers know?

Reputation:
What do those observers believe?
```

---

# Reputation Is Not Trust

Trust is a relationship-specific expectation.

Reputation may influence trust.

It does not replace it.

Example:

A merchant may have a strong public reputation for honest trade.

A specific customer may still distrust that merchant due to a personal dispute.

Trust may derive from:

* direct interaction;
* social relationships;
* institutional guarantees;
* reputation;
* contracts;
* risk;
* recent behavior.

Trust SHOULD be modeled as a relationship or derived relationship state.

---

# Reputation Is Not Authority

Authority represents legitimate power to make decisions or control resources.

Reputation may support authority.

Authority may also exist without positive reputation.

Examples:

* an unpopular governor retains legal authority;
* a respected builder has no political authority;
* a feared institution controls a region;
* a trusted mediator possesses informal authority.

Authority MUST remain explicit in governance, ownership, control, or institutional relationships.

Reputation MUST NOT automatically grant authority unless World rules explicitly create that consequence.

---

# Reputation Is Not Identity

Identity answers:

> Who is this?

Reputation answers:

> What is believed about this identity?

An Entity remains the same Entity when its reputation changes.

Reputation may influence presentation.

It MUST NOT replace stable identity.

---

# Reputation Subject

A Reputation Subject is the identity being evaluated.

A subject may be:

* an individual Entity;
* an organization;
* a settlement;
* an institution;
* a crafted object;
* a product lineage;
* a family;
* a government;
* a trade route;
* a market;
* a collective project.

The subject MUST have stable identity or a stable referential definition.

---

# Reputation Observer

A Reputation Observer is the identity or context performing the evaluation.

An observer may be:

* an individual Entity;
* a community;
* an institution;
* an organization;
* a settlement;
* a government;
* a market;
* a cultural group;
* a Player-specific projection;
* an artificial agent.

Reputation does not exist without a perspective.

Even apparently global reputation is a projection aggregated across many observers or institutions.

---

# Reputation Context

A Reputation Context defines the domain in which evidence is interpreted.

Examples include:

* craftsmanship;
* trade;
* governance;
* reliability;
* medicine;
* construction;
* exploration;
* loyalty;
* violence;
* teaching;
* negotiation;
* environmental stewardship;
* legal compliance;
* religious standing.

An Entity may have different reputations across different contexts.

Example:

```text
Subject: Paulo

Construction:
Highly respected

Trade:
Unknown

Government:
Distrusted

Local community:
Trusted

Northern merchants:
Mixed
```

---

# Reputation Dimension

A Reputation Dimension represents one interpretive quality within a context.

Examples include:

* reliable;
* generous;
* dangerous;
* precise;
* exploitative;
* innovative;
* lawful;
* disloyal;
* skilled;
* wasteful;
* protective;
* destructive.

Dimensions SHOULD remain domain-specific.

The runtime MUST NOT require one universal list for every World.

Applications define relevant dimensions.

---

# Reputation Statement

A Reputation Statement is a structured claim about a subject from an observer or institutional perspective.

Conceptually:

```text
Observer:
Northern Builders Guild

Subject:
Paulo

Context:
Construction

Assessment:
Reliable contributor

Confidence:
High

Evidence:
12 completed structures
2 repaired bridges
0 abandoned contracts

Valid At:
World Time 1742-03-18
```

A Reputation Statement may be materialized for efficient access.

It remains derived from evidence and interpretation rules.

---

# Evidence

Evidence is information used to derive or support reputation.

Evidence may include:

* authoritative events;
* object provenance;
* completed contracts;
* direct observations;
* institutional records;
* verified testimony;
* public declarations;
* relationship history;
* legal judgments;
* economic records.

Evidence MUST preserve source attribution.

Evidence SHOULD preserve causal references when meaningful.

---

# Direct Evidence

Direct Evidence originates from facts the observer experienced or authoritatively recorded.

Examples:

* an Entity received a crafted item and evaluated its quality;
* a merchant completed a trade with the subject;
* a city recorded a completed public project;
* an institution witnessed a contract violation.

Direct Evidence generally carries higher confidence than rumor.

Applications MAY define otherwise.

---

# Indirect Evidence

Indirect Evidence comes from other observers or records.

Examples:

* testimony;
* public reports;
* reputation transmitted through social relationships;
* institutional archives;
* market reviews;
* historical narratives.

Indirect Evidence MUST preserve its source where possible.

The runtime SHOULD support confidence reduction across transmission.

---

# Testimony

Testimony is an assertion made by an Entity or institution.

Testimony is not automatically factual.

Example:

```text
Entity A claims Entity B stole an item.
```

The claim itself may be an authoritative event:

```text
AccusationMade
```

The theft is not established merely because the accusation exists.

Reputation systems MUST distinguish:

* event fact;
* testimony;
* allegation;
* judgment;
* observer conclusion.

This distinction is essential for worlds containing deception, politics, propaganda, and unreliable information.

---

# Verified Evidence

Evidence may become verified through:

* institutional validation;
* corroborating events;
* signed records;
* direct observation;
* object provenance;
* contractual proof;
* judicial process;
* application-defined verification.

Verification is contextual.

Different institutions may disagree about which evidence is valid.

---

# Evidence Provenance

Evidence SHOULD preserve:

* source identity;
* origin event;
* acquisition time;
* World Time;
* transmission path;
* verification status;
* transformation history;
* access scope.

Reputation without evidence provenance becomes arbitrary.

---

# Interpretation Rules

Interpretation Rules transform evidence into Reputation Statements.

Example:

```text
Evidence:
Three contracts completed before deadline.

Interpretation:
Reliable contractor.
```

Different observers may use different rules.

Example:

A government may value legal compliance.

A rebel organization may value resistance.

A merchant association may value predictable delivery.

Interpretation Rules MUST be explicit and versioned when they affect persistent reputation reconstruction.

---

# Reputation Policy

A Reputation Policy defines how an observer or institution interprets evidence.

A policy MAY include:

* relevant event types;
* evidence weights;
* time windows;
* confidence requirements;
* local values;
* relationship modifiers;
* legal definitions;
* decay behavior;
* contradiction resolution.

Policies are not universal runtime morality.

They are World rules belonging to specific observers or contexts.

---

# Reputation Derivation

Reputation SHOULD be derived through deterministic rules when replay or reconstruction is required.

Conceptually:

```text
Evidence Set
    +
Reputation Policy
    +
World Time
    =
Reputation Projection
```

Derivation MAY occur:

* on demand;
* incrementally after events;
* periodically;
* through materialized projections;
* through institutional processes.

The method is an implementation detail.

The conceptual result MUST remain explainable.

---

# Explainability

A Reputation Statement SHOULD be explainable.

The World SHOULD be able to answer:

* Why is this Entity considered reliable?
* Which events influenced this conclusion?
* Which observer holds this opinion?
* How old is the evidence?
* How confident is the observer?
* Which policy produced the interpretation?

A reputation system that cannot explain its conclusions risks becoming hidden scoring logic.

Hidden scoring violates explicit-state principles.

---

# Confidence

Confidence represents how strongly an observer supports a Reputation Statement.

Confidence may depend on:

* evidence quality;
* evidence quantity;
* source reliability;
* recency;
* corroboration;
* direct observation;
* institutional authority;
* contradiction;
* uncertainty.

Confidence MUST remain distinct from positive or negative assessment.

An observer may be highly confident that an Entity is dangerous.

Another may weakly suspect the same.

---

# Uncertainty

Reputation may be uncertain.

The system MUST support states such as:

* unknown;
* insufficient evidence;
* disputed;
* mixed;
* outdated;
* contradictory;
* unverified.

Unknown MUST NOT be treated as neutral.

Absence of evidence is not evidence of average behavior.

---

# Contradictory Evidence

Evidence may conflict.

Example:

* one institution records a fulfilled contract;
* another reports fraud;
* direct witnesses disagree;
* old positive history conflicts with recent negative actions.

The Reputation Model MUST preserve contradiction where meaningful.

It MUST NOT force every case into one definitive score.

Applications MAY resolve contradictions through explicit policies.

---

# Reputation Scope

Reputation may exist at different scopes.

Examples:

```text
Personal
Local
Regional
Institutional
Cultural
Professional
Economic
Political
Global
```

A subject may have strong local reputation and no recognition elsewhere.

Scope MUST be explicit.

---

# Local Reputation

Local Reputation is associated with a specific community, region, institution, or social network.

It may spread gradually through:

* travel;
* trade;
* communication;
* migration;
* testimony;
* institutional exchange;
* public records.

Local reputation SHOULD NOT become globally visible without an explicit propagation mechanism.

---

# Public Reputation

Public Reputation consists of reputation information broadly accessible within a defined scope.

Examples:

* public professional records;
* published institutional judgments;
* widely known historical acts;
* market ratings;
* public titles;
* official sanctions.

Public does not necessarily mean globally accessible.

Visibility still depends on World communication and knowledge systems.

---

# Private Reputation

Private Reputation is held by a specific observer or restricted group.

Examples:

* personal trust;
* confidential institutional assessment;
* private suspicion;
* secret intelligence;
* internal guild evaluation.

Private reputation MUST NOT be exposed through public projections.

---

# Institutional Reputation

Institutions may maintain structured memory about Entities.

Examples include:

* membership standing;
* contract reliability;
* legal status;
* professional certification;
* disciplinary history;
* contribution history;
* political loyalty.

Institutional Reputation SHOULD derive from records and policies controlled by the institution.

It may differ from public opinion.

---

# Collective Reputation

Groups may possess reputation independently from their members.

Examples:

* a guild known for quality;
* a family known for political influence;
* a company known for exploitation;
* a settlement known for hospitality.

Collective reputation MAY influence how members are initially perceived.

It MUST NOT erase individual evidence.

---

# Inherited Reputation

An Entity may be affected by the reputation of associated identities.

Examples:

* membership in an organization;
* family association;
* ownership of a known business;
* use of a famous maker's product;
* affiliation with a government.

Inherited Reputation MUST remain distinguishable from direct Reputation.

The system SHOULD be able to explain that an assessment originated from association rather than personal action.

---

# Object Reputation

Items and structures may possess reputation.

Examples:

* a sword known for reliability;
* a bridge known to be unsafe;
* a market known for fraud;
* a ship known for surviving storms;
* a workshop known for quality tools.

Object reputation may derive from:

* provenance;
* performance;
* creators;
* owners;
* users;
* failures;
* repairs;
* public events.

---

# Maker Reputation

Crafted Entities may contribute to the reputation of their creators.

Example:

```text
Tool broke during ordinary use.
```

This may influence:

* reputation of the tool;
* reputation of the maker;
* reputation of the workshop;
* reputation of the material supplier.

Causal attribution MUST remain explicit.

The runtime MUST avoid assigning responsibility without defined rules.

---

# Reputation Propagation

Reputation information may move through the World.

Propagation mechanisms may include:

* direct communication;
* written records;
* trade networks;
* institutions;
* media;
* travelers;
* social relationships;
* public events;
* official announcements;
* rumors.

Propagation MUST respect World topology, communication rules, and observer knowledge.

Reputation MUST NOT teleport globally unless the application explicitly supports global information systems.

---

# Rumor

Rumor is unverified reputation-bearing information transmitted between observers.

Rumor may:

* mutate;
* lose confidence;
* become exaggerated;
* gain corroboration;
* become institutionalized;
* disappear;
* conflict with authoritative records.

Rumor SHOULD be modeled separately from verified evidence.

A rumor may influence behavior even when false.

The fact that a rumor exists is itself part of World Reality.

---

# Reputation Transmission

A transmission event may include:

```text
Source
Recipient
Subject
Claim
Context
Confidence
Evidence References
World Time
```

Applications MAY model reputation transmission through communication events rather than direct reputation mutation.

This allows information flow to remain part of World simulation.

---

# Reputation Decay

Reputation may weaken over time.

Decay is contextual.

Examples:

* minor commercial reliability may become irrelevant after years;
* historical betrayal may remain remembered for generations;
* local fame may disappear when witnesses leave;
* institutional records may preserve reputation indefinitely.

The runtime MUST NOT impose one global decay rate.

Decay policies belong to observers, institutions, and contexts.

---

# Reputation Persistence

Some reputation persists because evidence persists.

Examples:

* authored structures;
* signed contracts;
* public monuments;
* institutional archives;
* surviving witnesses;
* object provenance.

Other reputation may disappear when its information carriers disappear.

This creates a distinction between:

* historical truth;
* surviving evidence;
* current reputation.

An event may remain in authoritative history while no living observer knows it.

---

# Forgetting

Forgetting is the reduction or loss of accessible reputation evidence.

Forgetting may occur through:

* passage of time;
* death of witnesses;
* destroyed records;
* institutional collapse;
* communication isolation;
* deliberate suppression;
* privacy requirements;
* information overload.

Forgetting SHOULD be explicit when it has World meaning.

The runtime MUST distinguish forgotten information from events that never occurred.

---

# Reputation Revision

Observers may revise their conclusions.

Examples:

* new evidence appears;
* prior testimony is disproven;
* an institution changes policy;
* the subject changes behavior;
* historical records are recovered;
* a judgment is overturned.

Reputation revision SHOULD preserve previous interpretations when historical explanation matters.

---

# Redemption and Deterioration

The runtime MUST support reputation changing over time.

A negative reputation is not necessarily permanent.

A positive reputation is not necessarily permanent.

Applications MAY define contexts where historical actions remain highly influential.

Reputation change MUST emerge from new evidence, changed policies, or explicit institutional processes.

It MUST NOT require arbitrary score resets.

---

# Reputation and Recognition

Reputation requires subject recognition.

An observer may possess reputation information about an identity without recognizing the currently observed Entity as that identity.

Example:

```text
Observer knows:
Paulo is a trusted builder.

Observer sees:
An unknown traveler.
```

Until recognition occurs, the reputation may not influence perception.

Recognition and reputation MUST remain separate.

---

# Pseudonyms

An Entity may be known through multiple names or identities.

Applications MAY support:

* pseudonyms;
* titles;
* hidden identities;
* institutional identities;
* anonymous actions;
* mistaken identity.

Reputation may attach to:

* stable Entity identity;
* recognized Persona;
* pseudonym;
* institution;
* public role.

The relationship between these identities MUST be explicit.

---

# Anonymous Actions

Some Actions may not publicly reveal their Actor.

The authoritative runtime SHOULD preserve attribution when required for security and causality.

World observers may receive:

```text
Unknown Entity damaged the bridge.
```

An authorized administrative projection may know the responsible Entity.

Anonymity is a projection property.

It MUST NOT require destruction of authoritative attribution unless the application explicitly models truly untraceable actions.

---

# Mistaken Identity

Observers may associate evidence with the wrong subject.

This is valid World behavior when supported by the application.

The runtime MUST distinguish:

* authoritative Actor;
* observer belief;
* institutional conclusion;
* public reputation.

A mistaken belief may influence reputation without changing historical truth.

---

# Reputation and Player Identity

Reputation SHOULD normally attach to World identities.

Examples:

* Entity;
* Persona;
* organization;
* institution;
* public role.

Hidden Account identity SHOULD NOT automatically receive World-visible reputation.

Platform-level trust and abuse records are separate from World reputation.

The Player Model defines these identity boundaries.

---

# Reputation and Skills

Skill and reputation are distinct.

Skill represents demonstrated or acquired capability.

Reputation represents interpretation of evidence.

An Entity may be:

* highly skilled but unknown;
* highly skilled but distrusted;
* poorly skilled but famous;
* trusted despite limited expertise;
* falsely believed to be skilled.

Skill evidence may influence reputation.

Reputation MUST NOT automatically determine actual capability.

---

# Reputation and Economy

Reputation may influence economic behavior.

Examples:

* credit access;
* contract availability;
* pricing;
* required collateral;
* trade willingness;
* partnership;
* market access;
* insurance;
* employment.

Economic systems SHOULD consume reputation projections rather than embed universal reputation logic.

The Economy document defines economic consequences in greater detail.

---

# Reputation and Governance

Reputation may influence:

* elections;
* appointments;
* legitimacy;
* influence;
* testimony credibility;
* access to institutions;
* leadership opportunities.

Reputation does not automatically create governance authority.

Governance rules decide how reputation affects authority.

---

# Reputation and Artificial Intelligence

Artificial agents may use reputation as input for decisions.

AI systems MUST receive observer-appropriate reputation projections.

They MUST NOT receive complete global reputation truth unless authorized.

AI-generated conclusions MUST remain distinguishable from authoritative historical facts.

An AI may form an opinion.

Its opinion is not reality merely because it was generated computationally.

---

# Reputation Events

Reputation itself is usually derived.

However, reputation-related World facts may produce events.

Examples include:

```text
TestimonyGiven
AccusationMade
JudgmentIssued
CertificationGranted
CertificationRevoked
RecordPublished
RecordDestroyed
RumorShared
IdentityRecognized
PublicTitleGranted
SanctionImposed
```

These events influence reputation.

They do not directly define universal reputation truth.

---

# Reputation Projections

A Reputation Projection is a read model generated for an observer or context.

Example:

```text
Observer:
Northern Merchant Guild

Subject:
Entity 42

Projection:
- reliable in delivery
- unknown in creditworthiness
- disputed legal status
- moderate regional recognition
```

Projections MAY be:

* textual;
* structured;
* numerical;
* categorical;
* confidence-based;
* evidence-linked.

They are non-authoritative interpretations.

---

# Available Reputation Information

An observer's reputation projection may depend on:

```text
Observer Knowledge
+
Available Evidence
+
Communication Access
+
Institutional Records
+
Interpretation Policy
+
World Time
```

Two observers may produce different projections from the same World.

This is expected.

---

# Reputation Caching

Implementations MAY cache reputation projections.

Cached projections MUST identify:

* observer or policy context;
* subject;
* evidence version;
* policy version;
* World Time or derivation time;
* confidence;
* invalidation conditions.

Cached reputation MUST NOT be treated as permanent truth.

---

# Reputation Consistency

Reputation interpretation may be eventually consistent.

Historical facts remain authoritative.

Different projections may update at different times.

The runtime MUST prevent projection delay from altering authoritative Event history.

Applications MUST define where strong consistency is required.

Examples:

* public election eligibility may require current institutional standing;
* casual social description may tolerate delay.

---

# Reputation Disputes

Subjects may dispute reputation-bearing claims.

A dispute may produce:

* denial;
* evidence submission;
* institutional review;
* public response;
* legal process;
* reputation consequences.

Disputes SHOULD remain part of World history.

The runtime MUST NOT silently overwrite disputed claims.

---

# Reputation Correction

Incorrect records may require correction.

Corrections MUST preserve auditability.

Possible events include:

```text
RecordCorrected
JudgmentOverturned
TestimonyRetracted
IdentityMisattributionResolved
```

The original event may remain historically visible under appropriate permissions.

---

# Reputation Manipulation

Entities may attempt to manipulate reputation through:

* propaganda;
* bribery;
* false testimony;
* staged events;
* record destruction;
* identity concealment;
* impersonation;
* coordinated rumor;
* institutional capture.

These behaviors should be modeled through World systems.

The runtime MUST NOT assume reputation evidence is always honest.

---

# Reputation Security

Reputation-bearing data may affect valuable outcomes.

The system MUST protect against:

* unauthorized evidence creation;
* forged institutional records;
* duplicate reputation events;
* identity spoofing;
* manipulated provenance;
* unauthorized projection access;
* policy tampering;
* replay attacks;
* artificial inflation.

Security controls are defined in `017_SECURITY.md`.

---

# Reputation and Privacy

Some reputation evidence may be private or restricted.

Examples:

* confidential testimony;
* sealed institutional records;
* private trust relationships;
* sensitive personal history;
* hidden investigations.

The runtime MUST enforce visibility before transmitting reputation data.

Clients MUST NOT receive restricted evidence and be expected to hide it.

---

# Example: Builder Reputation

Events:

```text
BridgeCompleted
actor: entity_42

StructureRepaired
actor: entity_42

ConstructionAbandoned
actor: entity_42
```

Observer:

```text
Northern Builders Guild
```

Policy:

```text
Completed structures increase reliability.
Repairs increase craftsmanship standing.
Abandoned contracts reduce reliability.
Recent events carry greater weight.
```

Projection:

```text
Entity 42 is considered a capable builder with mixed contract reliability.
```

The World does not store:

```text
Builder Reputation = 78
```

unless that value is a derived cache.

---

# Example: Conflicting Political Reputation

Fact:

```text
CheckpointDestroyed
actor: entity_91
```

Government projection:

```text
Criminal and destabilizing.
```

Rebel projection:

```text
Courageous and liberating.
```

Merchant projection:

```text
Introduces regional risk.
```

Local villagers' projection:

```text
Mixed; some experienced improved access, others fear retaliation.
```

One event supports multiple contextual reputations.

---

# Example: Rumor Propagation

Initial event:

```text
ToolFailed
maker: entity_42
```

Direct observer concludes:

```text
The tool was poorly maintained.
```

Rumor transmitted:

```text
Entity 42 produces unreliable tools.
```

After multiple transmissions:

```text
Entity 42 is a fraudulent craftsperson.
```

The runtime preserves:

* original event;
* maintenance history;
* testimony chain;
* rumor transmissions;
* observer conclusions.

The false rumor may still affect behavior.

---

# Example: Reputation Without Recognition

A traveler enters a village.

Authoritative identity:

```text
entity_42
```

Village records contain:

```text
entity_42 repaired the northern bridge.
```

The villagers do not initially recognize the traveler.

Projection:

```text
Unknown traveler.
```

After recognition:

```text
The builder who repaired the northern bridge.
```

Reputation existed in records before it influenced perception.

---

# Example: Institutional Certification

A guild evaluates a craftsperson.

Events:

```text
CertificationRequested
WorkInspected
CertificationGranted
```

The certification is an institutional fact.

Other observers may:

* trust the guild;
* distrust the guild;
* ignore the certification;
* value it highly.

Certification affects reputation through observer policy.

It is not universal proof of quality.

---

# Normative Requirements

Reputation:

* MUST derive from evidence or explicit observer belief;
* MUST be contextual;
* MUST identify a subject;
* MUST identify an observer, policy, or interpretation context;
* MUST remain distinct from historical fact;
* MUST remain distinct from fame;
* MUST remain distinct from trust;
* MUST remain distinct from authority;
* MUST remain distinct from skill;
* MUST NOT use one universal score as the foundational model;
* MUST preserve evidence provenance where required;
* MUST support uncertainty;
* MUST support contradictory interpretations;
* MUST respect knowledge and visibility boundaries;
* MUST remain explainable when used for authoritative consequences.

The Reputation Model:

* MUST support individual and collective subjects;
* MUST support institutional interpretation;
* MUST support local reputation;
* MUST support observer-specific projections;
* MUST distinguish testimony from verified events;
* MUST distinguish public from private reputation;
* MUST allow reputation to change over time;
* MUST integrate with authoritative Event history;
* MUST remain independent of Client representation;
* MUST preserve identity boundaries defined by the Player Model.

The Reputation Model SHOULD:

* preserve causal evidence;
* preserve confidence;
* support rumor propagation;
* support policy versioning;
* support reputation disputes;
* support correction and revision;
* support reputation decay;
* support object and maker reputation;
* support explanation of derived assessments;
* allow historical reputation reconstruction.

The Reputation Model MAY:

* expose simplified scores as projections;
* support procedural social interpretation;
* support reputation inheritance through association;
* support pseudonymous reputation;
* support artificial observer policies;
* support worlds with deception and misinformation.

---

# Anti-Patterns

## Universal Karma Score

Example:

```text
Good: +100
Evil: -100
```

Why it fails:

* assumes universal morality;
* removes observer context;
* collapses complex history;
* prevents cultural disagreement.

---

## Reputation as Mutable Property

Example:

```text
entity.reputation += 10
```

Why it fails:

* evidence is lost;
* explanation becomes impossible;
* observer perspective disappears;
* policy changes cannot be replayed.

---

## Fame Equals Reputation

Treating widely known Entities as positively respected.

Why it fails:

Fame measures reach.

Reputation measures interpretation.

---

## Skill Equals Reputation

Assuming a high skill value means everyone knows or trusts the Entity.

Why it fails:

Capability, recognition, and trust are different concepts.

---

## Authority Equals Reputation

Automatically granting power to well-regarded Entities.

Why it fails:

Governance and control require explicit rules and relationships.

---

## Global Information Propagation

Making every reputation event instantly known to every observer.

Why it fails:

* World topology becomes irrelevant;
* communication systems lose meaning;
* local history disappears;
* observer knowledge is violated.

---

## Client-Submitted Reputation Truth

Allowing Clients to directly set authoritative reputation values.

Why it fails:

* manipulation becomes trivial;
* evidence provenance disappears;
* server authority is violated.

---

## Testimony Equals Fact

Treating accusations or reports as proven historical events.

Why it fails:

Deception, error, conflict, and politics become impossible to model correctly.

---

## Reputation Without Observer

Storing:

```text
Entity 42 is trustworthy.
```

without defining who believes it.

Why it fails:

Trustworthiness is contextual.

---

## Hidden Reputation Algorithm

Using reputation for access or authority without explainable evidence and policy.

Why it fails:

* World rules become opaque;
* debugging becomes difficult;
* Players cannot understand consequences;
* institutional legitimacy is weakened.

---

## Permanent Immutable Reputation

Preventing reputation from changing despite new evidence or changed interpretations.

Why it fails:

The World cannot model redemption, deterioration, correction, or political change.

---

# Architectural Consequences

## History Produces Social Meaning

Events become more than persistence records.

They become evidence interpreted by World participants.

---

## Reputation Remains Plural

Different observers can hold different valid interpretations.

---

## Deception Becomes Possible

The system can represent rumors, false accusations, propaganda, and mistaken identity without changing historical truth.

---

## Local Worlds Remain Local

Reputation spreads through communication and relationships rather than appearing globally.

---

## Institutions Gain Memory

Guilds, governments, markets, and communities can maintain distinct reputational policies.

---

## World Identity Becomes Valuable

Stable Entity identity allows consequences to remain attributable over time.

---

## Reputation Is Recomputable

Policy changes can generate new interpretations without rewriting historical events.

---

## AI Reasoning Becomes Grounded

Artificial agents can reason from evidence and observer-specific reputation rather than arbitrary global scores.

---

# Design Checklist

Before introducing a reputation feature, answer:

1. Who or what is the Reputation Subject?

2. Which observer or institution holds the reputation?

3. What is the reputation context?

4. Which evidence supports it?

5. Is the evidence direct, indirect, verified, disputed, or rumored?

6. What is the evidence provenance?

7. Which interpretation policy applies?

8. What is the confidence level?

9. Is the reputation public, private, or restricted?

10. How did the information reach the observer?

11. Does recognition of the subject exist?

12. Can contradictory evidence remain visible?

13. Can the reputation change?

14. Can the conclusion be explained?

15. Is skill, fame, trust, morality, or authority being confused with reputation?

16. Does the model preserve the Twelve Laws of Nexus?

---

# Relationship with EARST

EARST means Entity, Action, Resolution, State, and Time (`adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`).

Event is not a separate EARST letter. Accepted Events are produced by Resolution and materialized into State through Reducers.

Reputation is not an additional stage of EARST.

It is a derived interpretation of facts produced through EARST.

```text
Entity
    performs or participates in

Action
    which may produce

Resolution
    evaluates authorization and domain validity

Event
    becoming evidence within

State
    interpreted by observers over

Time
    producing reputation
```

Reputation MUST NOT bypass Events to directly alter authoritative state.

When reputation produces domain consequences, those consequences require new Actions and Events.

Example:

```text
Institutional reputation qualifies Entity for membership.

MembershipRequested
    ↓
Reputation Projection Evaluated
    ↓
MembershipGranted
```

The reputation projection informs validation.

The resulting membership remains an explicit Event and relationship.

---

# Relationship with Other Documents

This document depends on:

* `000_PHILOSOPHY.md`
* `002_VISION.md`
* `003_PRINCIPLES.md`
* `004_NEXUS_ARCHITECTURE.md`
* `adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`
* `005_WORLD_MODEL.md`
* `006_ENTITY_SYSTEM.md`
* `007_PLAYER_MODEL.md`

This document establishes the foundation for:

* `009_SKILLS.md`
* `010_CRAFTING.md`
* `011_ECONOMY.md`
* `012_EVENTS.md`
* `014_PERSISTENCE.md`
* `015_AI.md`
* `016_CLIENTS.md`
* `017_SECURITY.md`

---

# Final Statement

The World records facts.

Observers interpret those facts.

Reputation is the memory created by that interpretation.

It is contextual.

It is disputable.

It is incomplete.

It changes as evidence travels and history accumulates.

Power may disappear.

Possessions may change hands.

Names may be forgotten.

Consequences remain.
