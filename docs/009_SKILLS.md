# Nexus Skills and Knowledge Model

> **"Practice changes capability. Knowledge changes possibility."**

---

* Project: Nexus
* Document: 009_SKILLS
* Status: Draft
* Version: 1.1
* Last Updated: 2026-07-14

---

# Abstract

This document defines the conceptual Skills and Knowledge Model of the Nexus Runtime.

Nexus does not use traditional levels, experience points, classes, talent trees, or fixed professions as foundational progression systems.

An Entity does not become a blacksmith because a menu assigned the role.

An Entity becomes capable of forging because it has acquired knowledge, practiced relevant actions, developed techniques, used suitable tools, and produced results recognized by the World.

The Skills and Knowledge Model exists to represent progression as transformation in capability rather than accumulation of arbitrary points.

It distinguishes:

* knowledge;
* practice;
* familiarity;
* technique;
* capability;
* proficiency;
* mastery;
* discovery;
* teaching;
* perception;
* reputation.

Knowledge determines what an Entity understands.

Practice influences how reliably the Entity performs.

Technique defines how an Action is executed.

Capability represents what may be attempted under current conditions.

Reputation represents what others believe about the Entity.

These concepts are related.

They are not interchangeable.

---

# Scope

This document defines:

* knowledge as explicit World state;
* learned and discovered information;
* practice and experiential evidence;
* techniques;
* proficiency;
* mastery;
* Action capability;
* contextual performance;
* teaching;
* observation;
* imitation;
* experimentation;
* failure;
* forgetting;
* knowledge transfer;
* collective knowledge;
* institutional knowledge;
* hidden knowledge;
* skill projections;
* interaction with EARST.

This document does not define:

* exact mathematical progression formulas;
* application-specific professions;
* crafting recipe details;
* user-interface progression bars;
* artificial intelligence learning algorithms;
* database schemas;
* economic valuation of labor;
* reputation derivation;
* authentication or account progression.

Those concerns belong to applications or later documents.

---

# Core Position

Nexus rejects the following foundational model:

```text
Perform Action
    ↓
Gain Experience Points
    ↓
Increase Level
    ↓
Unlock Ability
```

This model compresses different kinds of progression into one arbitrary number.

Nexus instead models progression through distinct concepts:

```text
Observe
    ↓
Understand
    ↓
Attempt
    ↓
Practice
    ↓
Refine Technique
    ↓
Produce Better Outcomes
    ↓
Teach or Discover More
```

Progression is not one value.

It is a change in what an Entity knows, perceives, attempts, and reliably accomplishes.

---

# Skills Are Not Classes

A Skill does not define identity.

An Entity may possess knowledge and practice across many domains.

Examples:

* construction;
* medicine;
* navigation;
* negotiation;
* metallurgy;
* agriculture;
* governance;
* cartography;
* animal care;
* languages;
* engineering.

These do not become permanent classes.

The World may recognize patterns in behavior.

Observers may describe an Entity as:

* builder;
* healer;
* navigator;
* teacher;
* merchant;
* engineer.

Those descriptions emerge from evidence and reputation.

They are not foundational runtime assignments.

---

# Skills Are Not Levels

The foundational model MUST NOT reduce capability to labels such as:

```text
Blacksmith Level 18
Fishing Level 42
Medicine Level 7
```

Applications MAY expose simplified progression summaries as projections.

Those projections MUST remain derived from richer authoritative state.

The runtime MUST preserve the underlying causes of capability.

Examples:

* which techniques are known;
* which materials have been used;
* which Actions have been practiced;
* which outcomes were produced;
* under which conditions success occurred;
* what knowledge was taught or discovered.

---

# Skill

A Skill is a domain-oriented projection describing an Entity's capacity to perform related Actions.

A Skill is not necessarily stored as one authoritative numeric property.

Conceptually:

```text
Knowledge
+
Practice
+
Technique
+
Tools
+
Condition
+
Context
=
Current Capability
```

A Skill projection may answer:

* Can this Entity attempt the Action?
* How reliably can it perform?
* Which techniques can it use?
* What quality can it produce?
* What risks can it perceive?
* What information can it interpret?
* Under which conditions does performance change?

---

# Knowledge

Knowledge is information an Entity or collective possesses and may use in World interactions.

Examples include:

* how to recognize iron ore;
* how to construct a bridge;
* how to treat a specific illness;
* how to navigate by stars;
* how a political institution operates;
* how to communicate in a language;
* how to perform a forging technique;
* where a hidden route exists.

Knowledge may be:

* theoretical;
* practical;
* procedural;
* observational;
* historical;
* social;
* spatial;
* institutional;
* secret;
* incomplete;
* incorrect.

Knowledge MUST be distinguishable from reputation and raw historical truth.

---

# Knowledge Is World State

Knowledge that affects World behavior MUST be represented explicitly.

The runtime MUST NOT infer important knowledge solely from:

* Player memory;
* Client interface;
* hidden flags;
* arbitrary level thresholds;
* external documentation.

If an Entity can perform or perceive something because it knows it, that knowledge belongs to authoritative state.

---

# Knowledge Subject

Knowledge may belong to:

* an individual Entity;
* a collective Entity;
* an institution;
* a settlement;
* a culture;
* a Player participation identity;
* a temporary group;
* a document or artifact;
* an artificial agent.

The ownership boundary MUST be explicit.

A fact known by a Player is not automatically known by every Entity the Player controls.

A fact known by an Entity is not automatically known by its organization.

---

# Knowledge Domain

Knowledge SHOULD be organized into meaningful domains.

Examples include:

* metallurgy;
* architecture;
* herbal medicine;
* navigation;
* agriculture;
* mechanics;
* trade law;
* diplomacy;
* weather interpretation;
* animal behavior;
* language;
* history.

Domains help classify knowledge.

They MUST NOT become rigid profession trees.

Knowledge may cross multiple domains.

---

# Knowledge Unit

A Knowledge Unit is a specific piece of learnable or discoverable information.

Examples:

* iron softens above a particular temperature;
* this herb reduces fever;
* this river floods during winter;
* this joint design improves bridge stability;
* this symbol identifies a specific institution;
* this route avoids a dangerous pass.

A Knowledge Unit MAY include:

* subject;
* domain;
* source;
* confidence;
* conditions;
* prerequisites;
* version;
* known exceptions;
* acquisition time;
* transmission restrictions.

---

# Declarative Knowledge

Declarative Knowledge describes facts.

Examples:

* the northern mine contains iron;
* this plant is poisonous;
* the bridge was built by a particular group;
* this institution controls the harbor.

Declarative Knowledge influences:

* decisions;
* perception;
* planning;
* communication;
* navigation;
* interpretation.

---

# Procedural Knowledge

Procedural Knowledge describes how to perform something.

Examples:

* how to forge a blade;
* how to stabilize a fracture;
* how to construct an arch;
* how to preserve food;
* how to operate a machine;
* how to negotiate a type of contract.

Procedural Knowledge may enable Actions or Techniques.

Knowing how something is done does not guarantee reliable execution.

Practice remains separate.

---

# Tacit Knowledge

Tacit Knowledge represents understanding difficult to reduce to explicit instructions.

Examples:

* sensing when metal is ready;
* reading subtle weather signs;
* recognizing instability in a structure;
* handling an animal under stress;
* judging market tension.

Tacit Knowledge may emerge primarily through practice and observation.

It may be harder to transfer directly through documents or teaching.

---

# Knowledge Confidence

Knowledge may be uncertain.

An Entity may:

* know;
* believe;
* suspect;
* misunderstand;
* remember incorrectly;
* possess incomplete information.

Knowledge SHOULD support confidence or certainty when uncertainty has World meaning.

Example:

```text
Entity believes the plant is medicinal.
Confidence: low.
```

This is distinct from the authoritative fact of whether the plant is medicinal.

---

# False Knowledge

Knowledge possessed by an Entity may be incorrect.

This enables:

* misinformation;
* outdated knowledge;
* superstition;
* failed experiments;
* deceptive teaching;
* propaganda;
* mistaken identification.

The runtime MUST distinguish:

* World truth;
* Entity knowledge;
* observer belief;
* public consensus;
* institutional doctrine.

An Entity may act consistently from false knowledge.

---

# Knowledge Provenance

Knowledge SHOULD preserve how it was acquired.

Possible sources include:

* direct observation;
* teaching;
* written material;
* experimentation;
* imitation;
* institutional training;
* inherited cultural memory;
* artificial analysis;
* testimony;
* discovery;
* rumor.

Provenance enables:

* confidence evaluation;
* attribution;
* teaching reputation;
* historical explanation;
* correction;
* knowledge lineage.

---

# Practice

Practice is accumulated evidence that an Entity has repeatedly participated in related Actions.

Practice is not a generic experience point pool.

It is contextual historical evidence.

Practice may record:

* attempted Actions;
* accepted Actions;
* rejected Actions;
* produced outcomes;
* environmental conditions;
* tools used;
* materials used;
* complexity;
* supervision;
* failures;
* quality.

---

# Practice Is Not Repetition Alone

Repeatedly performing a trivial Action SHOULD NOT automatically produce unlimited mastery.

Practice quality may depend on:

* difficulty;
* novelty;
* attention;
* feedback;
* technique;
* supervision;
* variation;
* success;
* failure analysis.

The model SHOULD avoid encouraging meaningless repetition as the optimal progression path.

---

# Practice Evidence

Practice SHOULD derive from authoritative Events.

Examples:

```text
TreeCut
ToolForged
WoundTreated
BridgeInspected
RouteNavigated
ContractNegotiated
```

The runtime MAY derive practice projections from these Events.

It SHOULD NOT mutate a generic `experience` property as the only record of learning.

---

# Familiarity

Familiarity represents repeated exposure to a specific context, object, material, environment, or process.

Examples:

* familiarity with one forest;
* familiarity with a particular machine;
* familiarity with iron;
* familiarity with one trade route;
* familiarity with a patient's history;
* familiarity with a language dialect.

Familiarity is narrower than broad proficiency.

An Entity may be highly effective in familiar conditions and less reliable elsewhere.

---

# Technique

A Technique is an explicit method for performing an Action.

Examples:

* a forging method;
* a surgical procedure;
* a construction pattern;
* a negotiation strategy;
* a preservation method;
* a sailing maneuver.

A Technique MAY require:

* procedural knowledge;
* suitable tools;
* specific materials;
* environmental conditions;
* coordination;
* minimum familiarity;
* prior techniques.

Techniques expand possibility.

Practice improves execution.

---

# Technique Identity

A Technique may require stable identity when it possesses:

* discoverable history;
* creator;
* variants;
* teaching lineage;
* institutional ownership;
* restrictions;
* evolution.

In such cases, it MAY be represented as an Entity or versioned Knowledge artifact.

Simple techniques may remain structured Values.

---

# Technique Variants

Techniques may evolve.

Examples:

* improved bridge joint;
* regional forging method;
* adapted medical procedure;
* safer mining technique.

Variants SHOULD preserve relationships to their origins.

This enables:

* historical lineage;
* attribution;
* innovation;
* cultural specialization;
* competing schools of practice.

---

# Capability

Capability represents whether an Entity can meaningfully attempt or participate in an Action under current conditions.

Capability is not solely stored on the Entity.

It may emerge from:

```text
Entity Composition
+
Knowledge
+
Practice
+
Technique
+
Tools
+
Relationships
+
World Rules
+
Current State
=
Available Capability
```

This resolves the distinction between structural participation and situational permission.

---

# Capability Is Contextual

An Entity may be capable in one context and incapable in another.

Examples:

* a navigator can cross familiar waters but not an unknown storm;
* a builder can repair wood structures but not stone arches;
* a physician can treat known injuries but not an unfamiliar disease;
* a speaker can understand one dialect but not another.

Capability MUST NOT be treated as one permanent binary flag when context matters.

---

# Structural Capability

Structural Capability represents participation enabled by Entity composition.

Examples:

* possessing manipulators;
* having sensory organs;
* containing a storage component;
* operating as a crafting station;
* being physically mobile.

Structural Capability does not imply knowledge or permission.

---

# Learned Capability

Learned Capability emerges from Knowledge and Practice.

Examples:

* interpreting a map;
* forging a tool;
* identifying disease;
* negotiating a contract;
* reading a language.

Learned Capability may be lost or weakened.

---

# Authorized Capability

Authorized Capability emerges from relationships and rules.

Examples:

* licensed to practice medicine;
* permitted to operate machinery;
* authorized to access an archive;
* granted authority to govern;
* certified to inspect structures.

Authorization does not guarantee skill.

Skill does not guarantee authorization.

---

# Available Action

An Available Action is an observer-specific projection of an Action currently believed to be possible.

It may depend on:

* capability;
* authorization;
* location;
* tools;
* resources;
* knowledge;
* current World State;
* Player control;
* perception;
* rules.

Available Action lists are advisory.

The runtime MUST validate submitted Actions again.

---

# Proficiency

Proficiency is a derived assessment of reliable performance in a domain or Technique.

It may consider:

* practice history;
* complexity of completed Actions;
* quality of outcomes;
* consistency;
* failure rate;
* environmental variety;
* recency;
* tool dependence;
* supervision.

Proficiency SHOULD be contextual and explainable.

---

# Proficiency Is Not Universal

An Entity may have:

* high proficiency with iron;
* low proficiency with bronze;
* high proficiency repairing bridges;
* low proficiency designing new ones;
* high proficiency in calm conditions;
* poor performance under pressure.

The foundational model MUST preserve meaningful context.

---

# Mastery

Mastery represents deep, adaptable capability supported by broad practice, knowledge, and demonstrated outcomes.

Mastery is not a threshold number.

It may involve:

* reliable performance across conditions;
* ability to diagnose unusual failures;
* ability to adapt Techniques;
* ability to teach;
* ability to innovate;
* ability to perceive subtle information;
* production of consistently high-quality outcomes.

Mastery MAY be recognized differently by different institutions.

Actual capability and recognized mastery remain distinct.

---

# Performance

Performance is the result of attempting an Action under specific conditions.

Conceptually:

```text
Capability
+
Technique
+
Current Condition
+
Tools
+
Materials
+
Environment
+
Coordination
+
Explicit Random Input
=
Outcome
```

Performance MUST NOT derive only from a Skill value.

---

# Outcome Quality

Outcome Quality may depend on:

* chosen Technique;
* Entity proficiency;
* material quality;
* tool condition;
* environment;
* time invested;
* collaboration;
* interruptions;
* mistakes;
* explicit uncertainty.

Outcome Quality SHOULD be represented in domain-specific terms.

Examples:

* structural stability;
* purity;
* precision;
* durability;
* treatment effectiveness;
* navigational accuracy.

---

# Failure

Failure is a valid learning outcome.

Failure may reveal:

* missing Knowledge;
* unsuitable Technique;
* poor material;
* environmental risk;
* insufficient practice;
* hidden conditions;
* incorrect assumptions.

Failures SHOULD produce authoritative Events when they have World consequences.

---

# Learning from Failure

Failure does not automatically produce learning.

Learning may require:

* surviving the consequence;
* perceiving the cause;
* receiving feedback;
* reflecting;
* instruction;
* comparing outcomes;
* examining evidence.

The model SHOULD distinguish:

* failure experienced;
* failure understood;
* lesson acquired.

---

# Discovery

Discovery is the acquisition of Knowledge not previously held by the discovering subject or collective.

Discovery may occur through:

* exploration;
* experimentation;
* observation;
* inference;
* accidental outcome;
* analysis;
* combination of known Techniques;
* recovered records.

Discovery MUST distinguish between:

* discovering something already true;
* creating a new Technique;
* revealing hidden information;
* generating new authoritative reality.

---

# Personal Discovery

Personal Discovery changes an Entity's Knowledge.

Example:

```text
Entity discovers a hidden route.
```

The route existed before discovery.

The Entity's knowledge changed.

---

# Collective Discovery

Collective Discovery changes the Knowledge of a group, institution, settlement, or culture.

This may require:

* publication;
* teaching;
* institutional acceptance;
* replication;
* communication infrastructure;
* preservation.

A discovery made by one Entity does not automatically become global knowledge.

---

# Invention

Invention creates a new Technique, process, artifact design, or method.

Invention may depend on:

* existing Knowledge;
* experimentation;
* failure;
* materials;
* environment;
* collaboration;
* explicit randomness.

An invention SHOULD preserve:

* inventor;
* contributors;
* source Knowledge;
* first successful use;
* variants;
* transmission history.

---

# Experimentation

Experimentation is an Action intended to produce information.

It may consume:

* resources;
* time;
* tools;
* risk;
* controlled conditions.

Experimentation may produce:

* KnowledgeAcquired;
* HypothesisRejected;
* TechniqueDiscovered;
* MaterialPropertyObserved;
* ExperimentFailed;
* UnexpectedOutcomeObserved.

The result MUST remain an Event or Knowledge consequence.

---

# Observation

Observation is a method of acquiring Knowledge through permitted perception.

Observation quality may depend on:

* sensory capability;
* proximity;
* environmental conditions;
* tools;
* existing Knowledge;
* attention;
* duration.

Observing an expert perform an Action may provide partial Knowledge.

It does not necessarily provide equivalent proficiency.

---

# Imitation

Imitation is attempting a Technique observed from another Entity without complete formal instruction.

Imitation may allow early experimentation.

It may carry:

* reduced reliability;
* incomplete understanding;
* higher risk;
* local adaptation;
* accidental innovation.

---

# Teaching

Teaching is a World interaction intended to transfer Knowledge or improve Practice.

Teaching involves at least:

* teacher;
* learner;
* subject;
* communication;
* time;
* appropriate conditions.

Teaching does not directly set a Skill level.

It creates opportunities for Knowledge acquisition and guided practice.

---

# Teaching Capability

Teaching effectively may itself require:

* subject mastery;
* communication ability;
* shared language;
* diagnostic understanding;
* suitable materials;
* learner readiness;
* institutional authority.

A highly capable practitioner is not automatically a capable teacher.

---

# Teaching Events

Possible Events include:

```text
InstructionStarted
TechniqueDemonstrated
PracticeSupervised
FeedbackGiven
KnowledgeExplained
KnowledgeAcquired
InstructionFailed
CertificationRecommended
```

The exact Events depend on application rules.

---

# Knowledge Transfer

Knowledge may be transferred through:

* direct instruction;
* demonstration;
* written records;
* diagrams;
* tools;
* artifacts;
* apprenticeship;
* institutions;
* cultural tradition;
* artificial systems.

Transfer effectiveness depends on medium and Knowledge type.

Declarative Knowledge may transfer easily through documents.

Tacit Knowledge may require prolonged practice.

---

# Knowledge Artifacts

Knowledge may be preserved in World Entities such as:

* books;
* maps;
* blueprints;
* manuals;
* recordings;
* monuments;
* encoded devices;
* archives;
* crafted exemplars.

Knowledge artifacts possess:

* identity;
* provenance;
* access conditions;
* durability;
* language;
* completeness;
* accuracy;
* ownership.

Destroying an artifact may remove access to Knowledge without changing historical truth.

---

# Language

Language may constrain Knowledge transfer.

Understanding a Knowledge artifact or teacher may require:

* known language;
* translation;
* symbols;
* literacy;
* cultural context.

Language capability SHOULD remain distinct from subject knowledge.

---

# Apprenticeship

Apprenticeship is a sustained relationship supporting Knowledge transfer and supervised Practice.

It may involve:

* teacher;
* learner;
* duration;
* obligations;
* access;
* tasks;
* evaluation;
* reputation;
* compensation.

An apprenticeship may be represented as a relationship or Entity when it has independent lifecycle.

---

# Certification

Certification is an institutional statement that an Entity has met defined criteria.

Certification is not the Skill itself.

It may serve as:

* evidence;
* authorization;
* reputation input;
* legal requirement;
* economic signal.

An Entity may be skilled without certification.

An Entity may be certified but perform poorly.

---

# Collective Knowledge

A Collective Entity may possess Knowledge.

Examples:

* a guild's crafting methods;
* a city's engineering records;
* a culture's agricultural techniques;
* an institution's legal procedures;
* a ship crew's navigational knowledge.

Collective Knowledge is not automatically possessed by every member.

Access may depend on:

* membership;
* role;
* training;
* location;
* secrecy;
* language;
* permission.

---

# Institutional Knowledge

Institutional Knowledge includes information preserved by an organization independently of specific members.

It may survive:

* leadership changes;
* member death;
* Player departure;
* generational turnover.

Institutional Knowledge may depend on:

* archives;
* procedures;
* teaching;
* infrastructure;
* records;
* cultural continuity.

Institutional collapse may cause Knowledge loss.

---

# Cultural Knowledge

Cultural Knowledge represents shared understanding distributed across a community.

It may include:

* customs;
* language;
* construction methods;
* agriculture;
* law;
* navigation;
* rituals;
* medicine.

Cultural Knowledge MAY be modeled through collective projections rather than one centralized store.

---

# Knowledge Secrecy

Knowledge may be restricted.

Examples:

* guild Techniques;
* military routes;
* ritual knowledge;
* proprietary designs;
* private medical information;
* political intelligence.

Knowledge access MUST respect:

* ownership;
* permissions;
* relationships;
* communication;
* observation;
* security rules.

Clients MUST NOT receive restricted Knowledge and be expected to hide it.

---

# Knowledge Theft

Knowledge may be acquired without authorization through:

* espionage;
* stolen artifacts;
* observation;
* coercion;
* interception;
* infiltration;
* reverse engineering.

Knowledge theft is a World process.

It may create reputation, legal, economic, and political consequences.

---

# Forgetting

Knowledge may weaken or disappear.

Forgetting may depend on:

* time;
* lack of practice;
* Entity condition;
* trauma;
* damaged records;
* institutional collapse;
* isolation;
* application rules.

Forgetting MUST NOT be universal or automatic.

Some Knowledge may remain stable indefinitely.

---

# Skill Decay

Practice-dependent proficiency may decay.

Decay SHOULD be contextual.

Examples:

* fine motor Technique may weaken without use;
* familiar route knowledge may become outdated;
* theoretical Knowledge may remain;
* institutional procedures may change;
* physical capability may decline.

The runtime MUST distinguish loss of:

* Knowledge;
* familiarity;
* physical capability;
* confidence;
* authorization.

---

# Knowledge Correction

Incorrect Knowledge may be corrected through:

* new observation;
* teaching;
* experiment;
* institutional review;
* contradiction;
* recovered evidence.

Correction SHOULD preserve prior belief when historical explanation matters.

Possible Events include:

```text
BeliefRevised
KnowledgeCorrected
TechniqueDeprecated
DoctrineChanged
```

---

# Knowledge Versioning

Knowledge and Techniques may evolve.

Versioning is required when changes affect:

* deterministic Action interpretation;
* compatibility;
* teaching;
* crafting;
* institutional rules;
* historical reconstruction.

An Entity may know an outdated Technique.

The World may contain multiple competing versions.

---

# Skill and Physical Condition

Knowledge does not guarantee physical ability.

Performance may be constrained by:

* injury;
* fatigue;
* age;
* equipment;
* environment;
* embodiment;
* temporary state.

An Entity may understand a Technique but be unable to execute it.

---

# Skill and Tools

Tools may:

* enable Actions;
* improve precision;
* reduce effort;
* expose information;
* compensate for low Practice;
* preserve Techniques;
* automate processes.

Tool access is separate from Knowledge.

Owning a tool does not imply knowing how to use it.

Knowing how to perform an Action does not imply possessing the tool.

---

# Skill and Materials

Performance may depend on familiarity with specific materials.

Examples:

* iron versus bronze;
* one species of wood versus another;
* familiar herbs versus unknown plants;
* known machinery versus unfamiliar designs.

Broad domain proficiency SHOULD NOT erase material-specific differences.

---

# Skill and Environment

Environmental conditions may influence performance.

Examples:

* weather;
* temperature;
* lighting;
* altitude;
* terrain;
* noise;
* pressure;
* danger;
* social conditions.

A Skill projection SHOULD specify relevant assumptions when context changes outcomes.

---

# Skill and Collaboration

Some Actions require multiple Entities.

Collective performance may depend on:

* coordination;
* communication;
* leadership;
* complementary Knowledge;
* timing;
* trust;
* tools;
* institutional process.

The runtime MUST NOT reduce collaborative outcomes to the highest individual Skill value.

---

# Distributed Expertise

A group may accomplish an Action no individual can perform alone.

Example:

```text
Architect provides design.
Miner provides materials.
Smith produces connectors.
Builders construct.
Inspector validates.
```

The resulting structure emerges from combined expertise.

Attribution SHOULD preserve contributions.

---

# Skill and Reputation

Skill and reputation remain distinct.

Skill derives from Knowledge, Practice, and capability evidence.

Reputation derives from observer interpretation.

Examples:

* skilled but unknown;
* skilled but distrusted;
* famous but incompetent;
* certified but inexperienced;
* reliable but not innovative.

Skill-related Events may become reputation evidence.

---

# Skill and Identity

Repeated Actions may influence how the World describes an Entity.

This description is emergent.

Example:

```text
Entity repeatedly builds durable structures.
```

Possible consequences:

* higher construction proficiency;
* builder reputation;
* invitations to projects;
* institutional recognition;
* access to advanced instruction.

No permanent class assignment is required.

---

# Skill and Economy

Skills may influence:

* production quality;
* labor demand;
* price;
* contract eligibility;
* teaching value;
* specialization;
* economic dependency.

The Economy system consumes Skill and reputation projections.

It MUST NOT redefine capability.

---

# Skill and AI

Artificial agents may possess Knowledge, Practice history, Techniques, and capability constraints.

AI controllers MUST NOT receive universal expertise by default.

An AI-controlled Entity follows the same World rules.

The source of decision-making does not bypass learning or authorization.

---

# Skill Projections

A Skill Projection is a read model describing current capability for an observer or system.

It may include:

* known Techniques;
* familiar materials;
* demonstrated outcomes;
* estimated reliability;
* observed limitations;
* certifications;
* recent Practice;
* confidence.

A Skill Projection is not necessarily complete.

---

# Self-Knowledge

An Entity may not perfectly understand its own capability.

It may:

* overestimate;
* underestimate;
* lack feedback;
* misunderstand failure;
* possess hidden aptitude;
* be unaware of outdated Knowledge.

The runtime MAY provide imperfect self-assessment where appropriate.

---

# Available Knowledge Projection

Clients should receive only Knowledge available to the Player or controlled Entity.

The runtime MUST NOT expose undiscovered recipes, hidden Techniques, or inaccessible institutional Knowledge.

---

# Action Discovery

Applications MAY allow Actions to become visible only when an Entity:

* possesses prerequisite Knowledge;
* observes relevant conditions;
* receives instruction;
* experiments;
* sees another Entity perform the Action;
* acquires a suitable tool.

The Action always exists conceptually.

The Entity's awareness of it changes.

---

# Hidden Recipes

A crafting recipe is a form of procedural Knowledge.

It MUST NOT be treated only as a Client-side menu entry.

An Entity may:

* know the recipe;
* partially know it;
* know an incorrect version;
* infer it;
* discover it;
* learn it from another source.

Detailed crafting behavior is defined in `010_CRAFTING.md`.

---

# Practice Granularity

Practice MAY be tracked at different granularities.

Examples:

* broad domain;
* Action family;
* Technique;
* material;
* tool;
* environment;
* target type.

Granularity SHOULD match meaningful differences in World behavior.

Excessive granularity creates noise.

Insufficient granularity removes meaningful specialization.

---

# Progression Curves

Applications MAY define progression curves.

Curves SHOULD model diminishing returns, contextual learning, or Technique acquisition rather than arbitrary level gates.

The runtime MUST NOT prescribe one universal curve.

---

# Thresholds

Some capabilities may require thresholds.

Examples:

* minimum familiarity;
* certification;
* demonstrated reliability;
* known prerequisite Technique.

Thresholds MUST be explainable and domain-specific.

They SHOULD NOT appear solely because a generic level value reached a number.

---

# Unlocking

Unlocking means a new Action, Technique, perception, or interpretation becomes available.

Unlocking SHOULD derive from:

* Knowledge acquisition;
* discovery;
* authorization;
* tool possession;
* relationship;
* physical change;
* World event.

It MUST NOT require one universal experience currency.

---

# Natural Aptitude

Applications MAY model innate or structural aptitudes.

Aptitude may influence:

* learning rate;
* perception;
* physical execution;
* compatibility;
* initial familiarity.

Aptitude MUST NOT become a hidden class system.

It SHOULD remain one factor among many.

---

# Expertise Evidence

Evidence of expertise may include:

* repeated successful outcomes;
* complex completed Actions;
* low failure rates;
* adaptability;
* teaching success;
* innovation;
* independent validation;
* long-term reliability.

Expertise SHOULD be derived from meaningful Events.

---

# Skill State

A Skill-related state model may conceptually include:

```text
Knowledge
├── Known Facts
├── Known Procedures
├── Beliefs
└── Confidence

Practice
├── Action History
├── Familiar Contexts
├── Outcome History
└── Recency

Techniques
├── Known Techniques
├── Variants
└── Restrictions

Capability
├── Structural
├── Learned
├── Authorized
└── Contextual
```

This is conceptual.

It does not imply one aggregate structure.

---

# Events

Skill and Knowledge changes MUST occur through Events.

Possible Events include:

```text
KnowledgeAcquired
KnowledgeShared
KnowledgeCorrected
KnowledgeForgotten
TechniqueLearned
TechniqueDemonstrated
TechniqueDiscovered
TechniqueImproved
PracticeCompleted
OutcomeEvaluated
CertificationGranted
CertificationRevoked
ExperimentConducted
HypothesisRejected
DiscoveryPublished
```

Domain-specific Events are preferred when they preserve stronger meaning.

---

# Practice From Domain Events

The runtime SHOULD derive Practice from domain-specific Events rather than emit generic experience events for every Action.

Preferred:

```text
BridgeCompleted
ToolForged
PatientStabilized
```

Discouraged as the only fact:

```text
ConstructionExperienceGained
SmithingExperienceGained
MedicineExperienceGained
```

The domain Event preserves more meaning.

---

# Determinism

Skill derivation SHOULD be deterministic when historical reconstruction is required.

Given:

* the same Event history;
* the same rule versions;
* the same Knowledge model;
* the same explicit randomness;

the same Skill state SHOULD be produced.

---

# Example: Learning to Forge

Initial state:

```text
Entity knows basic metal heating.
Entity has no blade forging Technique.
Entity has limited familiarity with iron.
```

The Entity observes a smith.

Events:

```text
TechniqueDemonstrated
MaterialBehaviorObserved
```

Knowledge acquired:

```text
BasicBladeForging
```

The Entity attempts forging.

Possible Events:

```text
ForgingAttempted
BladeMalformed
MaterialWasted
FailureCauseObserved
```

After supervised Practice:

```text
PracticeSupervised
TechniqueAdjusted
BladeForged
```

The Entity gradually becomes more capable.

No level increase is required.

---

# Example: Expert in One Context

An Entity has extensive experience navigating one river.

It possesses:

* strong local familiarity;
* knowledge of seasonal currents;
* reliable local performance.

It enters an unfamiliar ocean.

The navigation projection changes:

```text
River Navigation:
High confidence

Ocean Navigation:
Limited capability
```

Broad expertise does not erase context.

---

# Example: Collective Construction Knowledge

A settlement learns to construct stone arches.

One Entity discovers the Technique.

The knowledge spreads through:

```text
TechniqueDiscovered
TechniqueDocumented
ApprenticeshipEstablished
TechniqueTaught
InstitutionalRecordCreated
```

Years later, the original discoverer is gone.

The settlement retains the Technique through institutional Knowledge.

---

# Example: False Medical Knowledge

An Entity believes a plant treats fever.

The belief originated from rumor.

It administers the plant.

The treatment fails.

Events:

```text
TreatmentAdministered
PatientConditionWorsened
BeliefContradicted
```

The Entity may revise its Knowledge.

The World truth and the Entity's prior belief remain historically distinct.

---

# Example: Teaching Without Mastery

A moderately capable Entity teaches a beginner.

The teacher knows the procedure but communicates poorly.

The learner acquires incomplete Knowledge.

Events:

```text
InstructionStarted
TechniqueExplained
InstructionMisunderstood
IncompleteKnowledgeAcquired
```

Teaching outcome depends on more than subject proficiency.

---

# Normative Requirements

The Skills and Knowledge Model:

* MUST NOT use classes as the foundational identity model;
* MUST NOT use levels as the foundational capability model;
* MUST NOT use generic experience points as the sole learning record;
* MUST distinguish Knowledge from Practice;
* MUST distinguish Knowledge from reputation;
* MUST distinguish Skill from authorization;
* MUST distinguish capability from Action availability;
* MUST represent meaningful Knowledge explicitly;
* MUST derive Practice from authoritative World Events;
* MUST allow contextual capability;
* MUST support learning through Action and observation;
* MUST support teaching;
* MUST support discovery;
* MUST support incorrect Knowledge;
* MUST support Knowledge provenance;
* MUST integrate with EARST.

Knowledge:

* MUST belong to an explicit subject;
* MUST distinguish belief from World truth where required;
* MUST change through Events;
* MUST respect visibility and access;
* MUST NOT be assumed globally shared.

Practice:

* MUST derive from meaningful participation;
* MUST preserve relevant context where it affects capability;
* MUST NOT reward meaningless repetition without bound;
* MUST remain separate from raw Action count when outcome quality matters.

Techniques:

* MUST define explicit methods or procedures;
* MUST preserve identity or version where lineage matters;
* MUST NOT guarantee successful execution;
* MUST be distinguishable from broad domain labels.

Capability:

* MUST be evaluated contextually;
* MUST consider World Rules;
* MUST consider Entity state;
* MUST consider Knowledge and Technique;
* MUST remain distinct from control authorization;
* MUST be revalidated before Action acceptance.

The model SHOULD:

* preserve learning provenance;
* preserve Technique lineage;
* support Knowledge correction;
* support forgetting;
* support institutional Knowledge;
* support collective expertise;
* support collaborative performance;
* support explanation of Skill projections;
* support contextual specialization;
* support diminishing returns;
* support learning from failure.

The model MAY:

* expose simplified numeric projections;
* model natural aptitude;
* model partial Knowledge;
* model hidden Techniques;
* support competing schools of practice;
* support cultural Knowledge;
* support artificial learners;
* support procedural experimentation.

---

# Anti-Patterns

## Universal Skill Level

Example:

```text
Engineering: 87
```

Why it fails:

* context disappears;
* materials disappear;
* Techniques disappear;
* evidence disappears;
* capability becomes arbitrary.

---

## Generic Experience Currency

Example:

```text
XP gained: 25
```

used as the only progression fact.

Why it fails:

* domain meaning is lost;
* replay cannot explain mastery;
* unrelated Actions collapse into one number;
* repetition becomes optimal.

---

## Class-Locked Capability

Example:

```text
Only Blacksmith Class may forge.
```

Why it fails:

* identity is selected rather than earned;
* Knowledge and Practice become irrelevant;
* emergent specialization disappears.

---

## Instant Knowledge Transfer

Directly copying complete mastery from teacher to learner.

Why it fails:

* practice becomes irrelevant;
* teaching loses depth;
* tacit Knowledge disappears;
* learning has no World cost.

---

## Tool Equals Skill

Assuming possession of a tool grants capability.

Why it fails:

Tools enable participation.

They do not replace Knowledge or Practice.

---

## Certification Equals Capability

Treating institutional recognition as actual mastery.

Why it fails:

Certification, reputation, authorization, and capability are distinct.

---

## Action Count Equals Mastery

Counting repeated Actions without considering context or outcome.

Why it fails:

* trivial repetition dominates;
* failed or low-quality work becomes equivalent;
* adaptability cannot be represented.

---

## Client-Side Unlocks

Allowing a Client to decide which Skills or recipes an Entity has learned.

Why it fails:

Knowledge becomes representation rather than World State.

---

## Global Knowledge

Automatically sharing every discovery with every Entity.

Why it fails:

* institutions lose meaning;
* geography loses meaning;
* teaching loses meaning;
* information flow disappears.

---

## Hidden Skill Formula

Using capability in authoritative decisions without explainable inputs.

Why it fails:

* Players cannot reason about outcomes;
* testing becomes difficult;
* World rules become opaque.

---

## Skill Equals Reputation

Assuming actual ability means social recognition.

Why it fails:

An unknown expert and a famous amateur become indistinguishable.

---

## Skill Equals Identity

Permanently labeling an Entity based on one progression domain.

Why it fails:

Entities cannot evolve naturally.

---

# Architectural Consequences

## Progression Becomes Historical

Capability emerges from what an Entity learned, attempted, and accomplished.

---

## Identity Remains Emergent

Professions and roles appear through behavior and social interpretation.

---

## Knowledge Becomes Tradable and Destroyable

Books, teachers, institutions, and secrecy acquire real World value.

---

## Worlds Can Forget

Knowledge may disappear when carriers, records, or institutions vanish.

---

## Specialization Becomes Contextual

Entities become valuable because of differentiated experience, not class selection.

---

## Teaching Becomes Gameplay

Knowledge transfer creates dependency and social interaction.

---

## Discovery Creates History

Innovations preserve inventors, contributors, and lineages.

---

## Capability Remains Explainable

The runtime can explain why an Entity can or cannot perform an Action.

---

## Collective Intelligence Becomes Possible

Communities may know more than any individual member.

---

# Design Checklist

Before introducing a Skill or Knowledge feature, answer:

1. Is this Knowledge, Practice, Technique, capability, reputation, or authorization?

2. Who owns the Knowledge?

3. How was it acquired?

4. Is it true, believed, uncertain, or incorrect?

5. Which Events support it?

6. Which context affects performance?

7. Which tools or materials are required?

8. Is capability structural, learned, authorized, or situational?

9. Does Practice reflect meaningful outcomes?

10. Can the Knowledge be taught?

11. Can it be observed or imitated?

12. Can it be forgotten or corrected?

13. Can a collective or institution preserve it?

14. Is the model accidentally introducing a class or level system?

15. Can capability be explained from authoritative facts?

16. Does it preserve the Twelve Laws of Nexus?

---

# Relationship with EARST

EARST means Entity, Action, Resolution, State, and Time (`adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`).

Event is not a separate EARST letter. Accepted Events are produced by Resolution and materialized into State through Reducers.

The Skills and Knowledge Model participates throughout EARST.

```text
Entity
    possesses Knowledge, Practice, and Techniques

Action
    is selected and attempted using current capability

Resolution
    evaluates authorization and domain validity

Event
    records performance, learning, teaching, or discovery

State
    materializes Knowledge and Practice consequences

Time
    enables mastery, decay, forgetting, and institutional continuity
```

Skill does not bypass Action validation.

Knowledge may enable an Action.

Practice may improve outcomes.

Technique may alter execution.

World Rules still decide what becomes fact.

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
* `008_REPUTATION.md`

This document establishes the foundation for:

* `010_CRAFTING.md`
* `011_ECONOMY.md`
* `012_EVENTS.md`
* `014_PERSISTENCE.md`
* `015_AI.md`
* `016_CLIENTS.md`

---

# Final Statement

Knowledge determines what an Entity understands.

Practice shapes what it can reliably perform.

Techniques define how it acts.

Context determines whether capability is sufficient.

The World does not assign professions.

The World observes consequences.

Through learning, practice, failure, teaching, and discovery, an Entity becomes capable of more than it was before.
