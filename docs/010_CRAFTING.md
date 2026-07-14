# Nexus Crafting and Transformation Model

> **"Crafting is not the creation of items. It is the transformation of reality through knowledge and work."**

---

* Project: Nexus
* Document: 010_CRAFTING
* Status: Draft
* Version: 1.1
* Last Updated: 2026-07-14

---

# Abstract

This document defines the conceptual Crafting and Transformation Model of the Nexus Runtime.

Nexus does not model crafting as a menu where predefined ingredients disappear and a finished item immediately appears.

Crafting is a World process through which Entities transform materials, components, energy, information, and existing structures into new states of reality.

A crafting outcome may depend on:

* materials;
* provenance;
* Knowledge;
* Techniques;
* Practice;
* tools;
* workstations;
* environmental conditions;
* time;
* collaboration;
* planning;
* intermediate products;
* execution quality;
* interruptions;
* explicit uncertainty;
* World Rules.

Crafting may produce:

* new Entities;
* transformed Entities;
* repaired Entities;
* assembled structures;
* consumed resources;
* waste;
* by-products;
* discovered Techniques;
* Knowledge;
* reputation evidence;
* economic value;
* environmental consequences.

The Crafting Model exists to support meaningful production without introducing classes, arbitrary level gates, universal recipes, or direct Client-controlled item creation.

---

# Scope

This document defines:

* crafting as authoritative World transformation;
* inputs and outputs;
* materials;
* components;
* resources;
* recipes;
* designs;
* Techniques;
* processes;
* steps;
* work;
* tools;
* workstations;
* environmental conditions;
* intermediate products;
* quality;
* defects;
* waste;
* repair;
* maintenance;
* disassembly;
* recycling;
* collaborative production;
* construction;
* automation;
* provenance;
* authorship;
* experimentation;
* crafting Actions and Events;
* interaction with EARST.

This document does not define:

* specific item catalogs;
* exact crafting formulas;
* graphical crafting interfaces;
* application-specific professions;
* market pricing;
* resource extraction rules;
* detailed inventory implementation;
* artificial intelligence planning;
* persistence schemas;
* network payload formats.

Those concerns belong to applications or later documents.

---

# Core Position

Nexus rejects the following foundational model:

```text id="cft01"
Select Recipe
    ↓
Consume Ingredients
    ↓
Create Item
```

This model removes:

* time;
* process;
* skill;
* failure;
* environment;
* provenance;
* collaboration;
* intermediate state;
* material differences;
* authorship;
* World consequences.

Nexus instead models crafting as a sequence of authoritative transformations:

```text id="cft02"
Intent
    ↓
Preparation
    ↓
Validation
    ↓
Work
    ↓
Intermediate State
    ↓
Evaluation
    ↓
Transformation
    ↓
Outcome
```

Crafting is not a transaction performed outside reality.

Crafting happens inside the World.

---

# Definition of Crafting

Crafting is an intentional process that transforms one or more parts of World State into a different material, structural, functional, informational, or organizational state.

Crafting may include:

* manufacturing;
* assembly;
* construction;
* cooking;
* forging;
* tailoring;
* medicine preparation;
* repair;
* maintenance;
* refinement;
* disassembly;
* recycling;
* artistic production;
* document creation;
* machine configuration;
* infrastructure development.

Crafting is broader than item creation.

A bridge, medicine, contract document, cultivated field, repaired machine, and prepared meal may all be crafting outcomes.

---

# Transformation

Transformation is the foundational concept beneath crafting.

A Transformation changes:

* matter;
* structure;
* composition;
* condition;
* function;
* ownership;
* configuration;
* information;
* relationships;
* topology.

Examples:

```text id="cft03"
Ore
    ↓ refinement
Metal Ingot
```

```text id="cft04"
Wooden Beams
+
Metal Fasteners
+
Labor
    ↓ construction
Bridge
```

```text id="cft05"
Damaged Tool
+
Replacement Component
+
Repair Work
    ↓ repair
Functional Tool
```

Not every Transformation is crafting.

Natural decay, weather, combustion, and biological growth may transform reality without intentional production.

Crafting specifically involves purposeful Action or coordinated World process.

---

# Crafting Subject

A Crafting Subject is the Entity or collective responsible for initiating or performing the crafting process.

The subject may be:

* one individual Entity;
* multiple collaborating Entities;
* an institution;
* an automated machine;
* a workshop;
* a production organization;
* an artificial agent controlling a World Entity.

The initiating Player is not necessarily the World-visible crafter.

World attribution SHOULD attach to the acting Entities and institutions.

---

# Crafting Target

A Crafting Target is the Entity, material set, project, structure, or state being transformed.

Examples include:

* raw materials;
* unfinished object;
* damaged item;
* building site;
* existing structure;
* prepared ingredients;
* document;
* machine configuration;
* production batch.

The target may already exist.

Crafting does not always create new identity.

---

# Creation Versus Transformation

The runtime MUST distinguish:

* creating a new Entity;
* changing an existing Entity;
* consuming an Entity;
* splitting one Entity into several;
* combining several Entities into one;
* producing Values from Entities;
* producing Entities from Values.

Examples:

```text id="cft06"
Repairing a sword:
Same Entity identity may remain.
```

```text id="cft07"
Melting a sword into raw metal:
Sword terminates.
Metal output may receive new identity.
```

```text id="cft08"
Assembling a machine:
Components may remain identifiable inside the new Entity.
```

```text id="cft09"
Cooking vegetables into soup:
Inputs may be consumed into one new product Entity or batch.
```

Identity consequences MUST be domain-defined and explicit.

---

# Inputs

Crafting Inputs are parts of current World Reality consumed, modified, referenced, or required by a process.

Inputs may include:

* material Entities;
* material Values;
* components;
* energy;
* fuel;
* water;
* tools;
* workstations;
* Knowledge;
* Techniques;
* plans;
* labor;
* permissions;
* time;
* environmental conditions;
* existing structures.

Not every input is consumed.

The model MUST distinguish:

* consumed inputs;
* transformed inputs;
* retained tools;
* catalysts;
* reusable templates;
* informational inputs;
* environmental requirements.

---

# Material

A Material describes substance used in transformation.

Examples include:

* iron;
* wood;
* stone;
* clay;
* cloth;
* water;
* herbs;
* fuel;
* composite substances.

Materials may possess properties such as:

* mass;
* purity;
* hardness;
* flexibility;
* moisture;
* temperature;
* contamination;
* origin;
* durability;
* age;
* grade.

Materials with identical type names may produce different outcomes because their properties differ.

---

# Material Identity

Material may be represented as a Value when:

* individual identity is irrelevant;
* provenance is unnecessary;
* quantities are interchangeable;
* no independent lifecycle exists.

Material SHOULD be represented as an Entity or identifiable batch when:

* origin matters;
* contamination matters;
* ownership matters;
* quality varies;
* transformation history matters;
* traceability is required;
* partial consumption must be recorded;
* the batch may split or merge.

---

# Material Batch

A Material Batch is an identifiable quantity of material with shared provenance or properties.

A batch MAY contain:

* material type;
* quantity;
* origin;
* purity;
* quality;
* extraction time;
* storage history;
* owner;
* contamination;
* transformations.

Batches support:

* traceability;
* quality control;
* recall;
* economic differentiation;
* crafting provenance;
* partial consumption.

---

# Material Conservation

Applications SHOULD explicitly define conservation rules.

Crafting MUST NOT create matter or value without a defined World source.

Possible sources include:

* consumed materials;
* environmental extraction;
* energy conversion;
* biological production;
* authorized administrative creation;
* application-defined nonphysical systems.

The runtime MUST avoid unexplained resource creation.

Where strict physical conservation is not appropriate, application rules MUST still define the transformation source.

---

# Components

A Component is a distinct part intended to participate in a larger structure or product.

Examples include:

* blade;
* handle;
* wheel;
* beam;
* circuit;
* lock;
* page;
* mechanical assembly.

Components may preserve identity after assembly.

Example:

```text id="cft10"
Machine
├── Motor Entity
├── Frame Entity
├── Control Unit Entity
└── Energy Cell Entity
```

Whether component identity remains independently accessible is domain-specific.

---

# Ingredient

An Ingredient is an input whose role is primarily consumptive within a production process.

Ingredients are common in:

* cooking;
* medicine;
* chemistry;
* agriculture;
* composite manufacturing.

Ingredient identity may disappear into the resulting product.

Provenance SHOULD remain available when meaningful.

---

# Catalyst

A Catalyst participates in a Transformation without being fully consumed.

Examples include:

* chemical catalyst;
* reusable mold;
* fermentation culture;
* pattern template;
* specialized device.

Catalysts may still degrade.

The process MUST define whether they are:

* unchanged;
* damaged;
* contaminated;
* partially consumed;
* reusable.

---

# Energy

Crafting may require Energy.

Energy sources may include:

* physical labor;
* heat;
* electricity;
* chemical fuel;
* mechanical force;
* biological energy;
* application-defined systems.

Energy MUST NOT be treated as an invisible free input when it has World consequences.

Energy use may produce:

* cost;
* heat;
* pollution;
* fatigue;
* noise;
* depletion;
* risk.

---

# Labor

Labor is purposeful effort contributed by acting Entities or machines.

Labor may vary by:

* duration;
* intensity;
* proficiency;
* coordination;
* physical condition;
* tools;
* environment;
* Technique.

Labor is not equivalent to elapsed time.

Two processes may take equal time but require different effort.

---

# Recipe

A Recipe is structured procedural Knowledge describing a possible transformation.

A Recipe may define:

* required input categories;
* proportions;
* process steps;
* Techniques;
* conditions;
* tools;
* workstations;
* expected outputs;
* possible by-products;
* risks;
* tolerances;
* known variations.

A Recipe is Knowledge.

It is not an authoritative crafting command.

Knowing a Recipe does not guarantee capability or success.

---

# Recipe Identity

A Recipe may have identity when it possesses:

* discoverable origin;
* inventor;
* version;
* regional variants;
* legal ownership;
* secrecy;
* teaching lineage;
* institutional recognition.

Simple recipes may remain versioned Values.

Historically significant or proprietary recipes SHOULD be represented through identifiable Knowledge artifacts or Entities.

---

# Recipe Is Not Exact Truth

Recipes may be:

* correct;
* incomplete;
* outdated;
* approximate;
* adapted;
* fraudulent;
* misunderstood;
* context-dependent.

The runtime MUST allow Entities to know incorrect Recipes.

World truth remains separate from Entity Knowledge.

---

# Design

A Design describes the intended structure or function of a crafted result.

Examples include:

* architectural plan;
* machine blueprint;
* garment pattern;
* ship design;
* tool geometry;
* institutional document template.

A Design answers:

> What should be produced?

A Recipe or Process answers:

> How may it be produced?

These concepts may overlap but MUST remain distinguishable when necessary.

---

# Specification

A Specification defines required properties of an outcome.

Examples:

* minimum load capacity;
* target purity;
* required dimensions;
* legal clauses;
* acceptable contamination;
* expected durability;
* interoperability requirements.

A crafted outcome may be complete but fail its Specification.

---

# Technique

A Technique defines how a particular crafting step is performed.

Examples include:

* hammering pattern;
* joint construction;
* stitching method;
* heating process;
* preservation method;
* calibration procedure.

Techniques are defined conceptually in `009_SKILLS.md`.

Crafting consumes or applies Techniques but does not own the Knowledge Model.

---

# Process

A Crafting Process is the authoritative lifecycle of a specific transformation attempt.

A process may contain:

* identity;
* initiator;
* participants;
* target;
* Recipe or Design;
* planned steps;
* completed steps;
* reserved resources;
* current condition;
* location;
* tools;
* elapsed World Time;
* interruptions;
* expected outcomes;
* provenance.

A process SHOULD become an Entity when it possesses independent lifecycle, state, relationships, or history.

---

# Process Identity

Long-running, collaborative, interruptible, or economically significant crafting SHOULD have stable process identity.

Examples include:

* constructing a bridge;
* forging a major artifact;
* producing a ship;
* repairing infrastructure;
* manufacturing a batch;
* conducting a complex medical preparation.

Simple immediate transformations MAY not require a persistent Process Entity.

---

# Process Lifecycle

A generic Crafting Process lifecycle may include:

```text id="cft11"
Proposed
    ↓
Prepared
    ↓
Started
    ↓
In Progress
    ↓
Paused
    ↓
Completed

Alternative outcomes:
Failed
Cancelled
Abandoned
Invalidated
```

Applications MAY define additional states.

Lifecycle transitions MUST occur through Events.

---

# Preparation

Preparation establishes the conditions required before work begins.

Preparation may include:

* selecting a Design;
* gathering inputs;
* reserving materials;
* preparing a workstation;
* acquiring permissions;
* assigning participants;
* verifying Knowledge;
* inspecting tools;
* choosing Technique;
* stabilizing the environment.

Preparation is part of the World.

It MUST NOT exist only as Client UI state when it has authoritative consequences.

---

# Reservation

Resources may be reserved for a Crafting Process.

Reservation does not necessarily transfer ownership or physically move the resource.

A Reservation SHOULD define:

* reserved Entity or quantity;
* Process;
* reserving authority;
* expiration;
* exclusivity;
* release conditions;
* consumption conditions.

Reservation MUST remain distinct from possession and ownership.

---

# Crafting Step

A Crafting Step is one meaningful stage of a Process.

Examples include:

* heat material;
* shape component;
* assemble parts;
* cure mixture;
* inspect structure;
* apply finish;
* test result.

A Step may require:

* inputs;
* Technique;
* tool;
* participant;
* duration;
* environmental condition;
* prior Step completion.

---

# Step Dependency

Steps may form a graph rather than a simple list.

```text id="cft12"
Prepare Foundation
      │
      ├── Build Support A
      ├── Build Support B
      └── Prepare Deck
               │
               ▼
          Assemble Bridge
```

Parallel and dependent work SHOULD be expressible.

The model MUST NOT require every crafting process to be linear.

---

# Intermediate Product

An Intermediate Product is a partially transformed result.

Examples include:

* unfinished blade;
* unbaked pottery;
* unassembled machine;
* prepared dough;
* partially built structure;
* chemical mixture;
* draft document.

Intermediate Products may:

* possess identity;
* degrade;
* be transported;
* be stolen;
* be traded;
* be repaired;
* be completed by another Entity;
* preserve contributor history.

---

# Work in Progress

Work in Progress is authoritative state.

A Player disconnecting MUST NOT make unfinished work disappear.

A Process may continue, pause, decay, or fail according to World Rules.

Work in Progress MAY require:

* storage;
* maintenance;
* environmental protection;
* supervision;
* continued resource supply.

---

# Time

Crafting occurs in World Time.

Duration may depend on:

* process complexity;
* participant count;
* proficiency;
* tools;
* automation;
* environmental conditions;
* interruptions;
* material behavior;
* coordination.

Crafting MUST NOT depend on rendering frames.

Long-running work SHOULD use Scheduled Consequences and explicit reevaluation.

---

# Scheduled Crafting Consequences

A Crafting Process may schedule future evaluation.

Examples include:

* material cooling;
* mixture fermenting;
* structure curing;
* machine completing an automated cycle;
* food baking;
* crop product drying.

When scheduled time arrives, current reality MUST be reevaluated.

Example:

A furnace cycle is scheduled to finish.

Before completion, fuel is removed.

The runtime MUST NOT blindly produce `MetalRefined`.

It may produce:

```text id="cft13"
RefinementInterrupted
MaterialPartiallyProcessed
BatchRuined
```

Scheduled consequences remain possibilities until validated.

---

# Tools

A Tool is an Entity used to enable, modify, or improve crafting.

Tools may affect:

* Action availability;
* precision;
* speed;
* energy cost;
* output quality;
* risk;
* material waste;
* perception;
* repeatability.

Possessing a Tool does not guarantee Knowledge.

Knowing a Technique does not guarantee Tool access.

---

# Tool Condition

Tool condition may include:

* durability;
* sharpness;
* calibration;
* cleanliness;
* temperature;
* contamination;
* charge;
* alignment.

Tool condition SHOULD influence relevant outcomes.

Tool use may generate:

* wear;
* damage;
* maintenance requirement;
* contamination;
* calibration drift.

---

# Tool Compatibility

A Tool may be suitable for:

* specific materials;
* specific Techniques;
* specific Process Steps;
* specific scales;
* specific environments.

Broad labels such as `Hammer` SHOULD NOT imply universal compatibility.

---

# Workstation

A Workstation is an Entity or Boundary configured to support crafting.

Examples include:

* forge;
* kitchen;
* laboratory;
* workshop;
* construction site;
* loom;
* assembly line;
* medical facility.

A Workstation may provide:

* tools;
* energy;
* controlled environment;
* storage;
* safety;
* permissions;
* automation;
* quality measurement.

---

# Workstation State

Workstation state may include:

* availability;
* occupancy;
* cleanliness;
* temperature;
* calibration;
* maintenance;
* capacity;
* ownership;
* permissions;
* damage.

A workstation MAY become a bottleneck in production.

---

# Environment

Crafting may depend on environmental conditions.

Examples include:

* temperature;
* humidity;
* wind;
* pressure;
* light;
* contamination;
* terrain;
* weather;
* stability;
* noise;
* legal jurisdiction.

Environmental conditions are authoritative World State.

Clients MUST NOT calculate authoritative crafting conditions independently.

---

# Permissions

Crafting may require authorization.

Examples include:

* access to workshop;
* legal certification;
* ownership permission;
* building permit;
* institutional membership;
* use of protected Knowledge;
* environmental license.

Authorization remains distinct from capability.

An Entity may know how to craft something but lack permission.

---

# Safety

Crafting may create risk.

Risks may include:

* injury;
* fire;
* explosion;
* contamination;
* structural collapse;
* poisoning;
* environmental damage;
* tool destruction;
* material loss.

Safety may depend on:

* Technique;
* preparation;
* equipment;
* environment;
* supervision;
* Process complexity.

---

# Crafting Attempt

A Crafting Attempt is the execution of one Action or Step intended to advance a Process or produce a Transformation.

An Attempt may produce:

* success;
* partial success;
* failure;
* defect;
* waste;
* Knowledge;
* no change;
* unintended consequence.

Attempts MUST be validated against current World State.

---

# Success

Success means the intended transformation occurred within accepted tolerances.

Success does not require perfect quality.

A Process may succeed while producing a low-quality outcome.

Success criteria MUST derive from:

* Recipe;
* Design;
* Specification;
* World Rules;
* Process goals.

---

# Partial Success

Partial Success occurs when some intended transformation is achieved.

Examples:

* structure completed with reduced durability;
* medicine produced with lower potency;
* component functional but imprecise;
* food edible but poor quality;
* repair restores limited function.

Partial outcomes SHOULD remain explicit.

---

# Failure

Failure means the intended transformation did not complete as required.

Failure may still produce:

* changed materials;
* damaged tools;
* waste;
* by-products;
* Knowledge;
* hazards;
* intermediate products;
* reputation evidence.

Failure MUST NOT automatically return inputs to their previous state.

Crafting happens in reality.

Consequences remain.

---

# Catastrophic Failure

A Catastrophic Failure creates consequences beyond the target Process.

Examples include:

* fire;
* explosion;
* collapse;
* contamination;
* injury;
* destruction of nearby Entities;
* environmental damage.

Catastrophic failure MUST follow normal World Events and Rules.

It MUST NOT be represented solely as a crafting error message.

---

# Outcome

A Crafting Outcome is the authoritative result of a Process or Attempt.

The outcome may contain:

* created Entities;
* transformed Entities;
* terminated Entities;
* consumed inputs;
* returned tools;
* changed tools;
* waste;
* by-products;
* quality measurements;
* defects;
* provenance;
* authorship;
* contributions;
* environmental effects.

---

# Quality

Quality is a domain-specific description of how well an outcome satisfies relevant properties.

There is no universal Nexus Quality score.

Examples include:

* structural stability;
* sharpness;
* purity;
* durability;
* taste;
* fit;
* precision;
* efficiency;
* potency;
* reliability;
* aesthetic coherence.

Applications MAY expose summarized Quality ratings.

The underlying properties SHOULD remain available.

---

# Quality Is Multidimensional

A crafted item may be:

* durable but heavy;
* precise but fragile;
* effective but expensive;
* beautiful but inefficient;
* pure but low-yield;
* safe but slow.

One numeric quality value SHOULD NOT replace meaningful trade-offs.

---

# Quality Factors

Quality may depend on:

* material properties;
* Recipe;
* Design;
* Technique;
* proficiency;
* tool condition;
* workstation state;
* environment;
* time;
* interruptions;
* collaboration;
* inspection;
* explicit randomness.

The result SHOULD be explainable from authoritative inputs.

---

# Defect

A Defect is an unintended property or condition of a crafted outcome.

Defects may be:

* visible;
* hidden;
* cosmetic;
* functional;
* structural;
* dangerous;
* correctable;
* permanent.

Defects SHOULD derive from Process Events and conditions.

A defect may be discovered later.

---

# Hidden Defects

A crafted outcome may contain defects unknown to its creator or observers.

The World retains authoritative defect state.

Perception determines whether it is recognized.

Inspection may produce:

```text id="cft14"
DefectDetected
DefectMisdiagnosed
InspectionCompleted
```

---

# Tolerance

Tolerance defines acceptable variation.

Different Designs and institutions may define different tolerances.

An outcome may be valid for one purpose and invalid for another.

Example:

A rough metal component may be acceptable for a farm tool but unacceptable for a precision machine.

---

# Inspection

Inspection is an Action that evaluates an outcome or Process.

Inspection may require:

* Knowledge;
* tools;
* access;
* time;
* permission;
* environmental conditions.

Inspection may reveal:

* quality;
* defects;
* provenance;
* material composition;
* compliance;
* risk.

Inspection conclusions may be uncertain or incorrect.

---

# Verification

Verification is a formal evaluation against a Specification, Design, contract, or institutional standard.

Verification may produce:

```text id="cft15"
ProductVerified
SpecificationRejected
CertificationRecommended
DefectRecorded
```

Verification does not change actual quality.

It changes Knowledge, records, authorization, or reputation.

---

# Waste

Waste is output not intended as the primary result.

Waste may include:

* scrap;
* residue;
* damaged material;
* emissions;
* heat;
* contaminated water;
* unusable intermediate products.

Waste MUST remain part of World Reality when it has consequences.

It MUST NOT disappear merely because it has no immediate use.

---

# By-Product

A By-Product is a secondary output that may retain value.

Examples include:

* sawdust;
* slag;
* ash;
* heat;
* secondary chemicals;
* food residue;
* reusable scrap.

By-products may create new economic and crafting opportunities.

---

# Yield

Yield describes the proportion of input transformed into useful output.

Yield may depend on:

* Technique;
* proficiency;
* material quality;
* tool condition;
* Process control;
* environment.

Higher proficiency may improve yield rather than merely reduce crafting duration.

---

# Repair

Repair is a Transformation intended to restore function, condition, or integrity.

Repair normally preserves Entity identity.

Repair may require:

* diagnosis;
* replacement materials;
* compatible components;
* tools;
* Technique;
* access;
* time.

Repair may leave:

* scars;
* replaced components;
* changed performance;
* reduced maximum durability;
* improved design;
* new provenance.

---

# Maintenance

Maintenance is preventive work intended to reduce failure, wear, or degradation.

Examples include:

* cleaning;
* lubrication;
* calibration;
* reinforcement;
* inspection;
* component replacement.

Maintenance may create little visible immediate benefit but alter future risk.

---

# Restoration

Restoration attempts to return an Entity toward a prior condition while preserving identity and historical significance.

Restoration differs from replacement.

Applications SHOULD define which historical properties must remain.

---

# Modification

Modification intentionally changes an existing Entity's structure or function.

Examples include:

* adding a component;
* changing capacity;
* improving insulation;
* altering appearance;
* adapting a tool to a material;
* upgrading a machine.

Modification MUST preserve provenance and changed composition.

---

# Upgrade

Upgrade is a socially or functionally positive interpretation of modification.

The runtime SHOULD model actual changes rather than universal upgrade tiers.

A change may improve one property while reducing another.

---

# Disassembly

Disassembly separates an Entity into components, materials, or recoverable parts.

Disassembly may:

* preserve component identities;
* terminate original Entity identity;
* damage parts;
* reveal defects;
* produce waste;
* enable repair or recycling.

Disassembly is not the reverse of crafting unless the domain explicitly supports reversibility.

---

# Recycling

Recycling transforms discarded or terminated Entities into reusable materials or components.

Recycling may preserve partial provenance.

It may produce lower-quality or differently classified materials.

---

# Salvage

Salvage recovers useful parts or materials from damaged, abandoned, or terminated Entities.

Salvage may require:

* ownership rights;
* legal permission;
* tools;
* hazard management;
* inspection;
* extraction Techniques.

---

# Construction

Construction is crafting applied to persistent structures, topology, or boundaries.

Examples include:

* buildings;
* bridges;
* roads;
* walls;
* irrigation;
* communication infrastructure;
* settlements.

Construction may alter:

* spatial topology;
* traversal;
* ownership;
* local rules;
* capacity;
* environment;
* economic routes.

---

# Construction Project

A Construction Project SHOULD normally be a persistent Process Entity.

It may contain:

* site;
* Design;
* contributors;
* materials;
* phases;
* permissions;
* ownership plan;
* funding;
* progress;
* risks;
* schedule;
* quality requirements.

---

# Structural Contribution

Multiple Entities may contribute:

* labor;
* materials;
* design;
* inspection;
* tools;
* financing;
* authority;
* land.

Contribution MUST remain attributable when it affects provenance, reputation, ownership, or contracts.

---

# Collaborative Crafting

Crafting may involve multiple participants with complementary roles.

Examples:

```text id="cft16"
Designer
    defines structure

Material Supplier
    provides inputs

Craftsperson
    performs transformation

Inspector
    validates quality

Institution
    authorizes use
```

The runtime MUST NOT reduce collaborative performance to one Entity's proficiency.

---

# Coordination

Coordination may affect:

* speed;
* error rate;
* resource use;
* safety;
* quality;
* task parallelism.

Coordination may depend on:

* communication;
* leadership;
* shared Knowledge;
* trust;
* scheduling;
* organizational structure.

---

# Contribution Attribution

A Process SHOULD record meaningful contributions.

Possible contribution categories include:

* design;
* discovery;
* labor;
* materials;
* tools;
* inspection;
* supervision;
* funding;
* authorization;
* maintenance.

Attribution supports:

* provenance;
* reputation;
* ownership;
* compensation;
* historical summaries;
* disputes.

---

# Authorship

Authorship represents substantial creative or productive origin.

Authorship may be:

* individual;
* collective;
* institutional;
* anonymous;
* disputed.

Authorship MUST remain distinct from:

* ownership;
* possession;
* control;
* funding;
* material supply.

---

# Maker Mark

Applications MAY allow creators or institutions to attach a Maker Mark.

A Maker Mark is a World-visible claim.

It does not automatically prove authorship.

Authoritative provenance determines actual creation history.

Marks may be:

* forged;
* removed;
* copied;
* hidden;
* recognized.

---

# Provenance

Crafting provenance describes how an outcome came into existence.

Provenance MAY include:

* Process identity;
* creators;
* contributors;
* Recipe;
* Design;
* Techniques;
* source materials;
* material batches;
* tools;
* workstation;
* location;
* World Time;
* transformations;
* inspections;
* repairs;
* ownership history.

Provenance is a core World-memory mechanism.

---

# Provenance Depth

Applications MAY preserve different levels of provenance.

Examples:

* direct creator only;
* full material lineage;
* Process summary;
* complete Event chain;
* institutional certificate;
* public attribution.

Required depth depends on:

* economic value;
* regulation;
* reputation;
* gameplay importance;
* persistence cost.

---

# Provenance Must Derive From Events

Clients MUST NOT directly declare authoritative provenance.

Provenance derives from:

* material transfer;
* Process participation;
* crafting Events;
* ownership;
* inspection;
* repair;
* transformation.

---

# Experimental Crafting

Crafting may occur without a known complete Recipe.

Experimental crafting may involve:

* hypothesis;
* chosen inputs;
* guessed Technique;
* controlled conditions;
* unknown outcome;
* risk;
* observation.

Experimentation may create:

* new Recipe;
* Technique;
* Knowledge;
* failure;
* unexpected product;
* hazard.

---

# Recipe Discovery

A Recipe may be discovered when an Entity understands a repeatable relationship between inputs, conditions, Process, and output.

One accidental success does not necessarily produce complete Knowledge.

Discovery may require:

* observation;
* replication;
* analysis;
* documentation;
* comparison;
* teaching.

---

# Reverse Engineering

Reverse Engineering derives Knowledge or Design information from an existing Entity.

It may require:

* inspection;
* disassembly;
* measurement;
* testing;
* subject Knowledge;
* specialized tools.

Reverse engineering may be:

* incomplete;
* destructive;
* restricted;
* inaccurate;
* legally prohibited.

---

# Innovation

Innovation alters or creates:

* Recipe;
* Design;
* Technique;
* Process;
* tool;
* material application;
* production organization.

Innovation SHOULD preserve:

* innovator;
* contributors;
* source Knowledge;
* prior versions;
* first successful use;
* transmission history.

---

# Standardization

Institutions may standardize Designs, Specifications, Recipes, or Processes.

Standardization can improve:

* interoperability;
* quality;
* training;
* trade;
* safety;
* mass production.

It may reduce:

* local variation;
* experimentation;
* flexibility;
* secrecy.

Standards are institutional Knowledge and rules.

---

# Crafting Knowledge

Crafting depends on the Skills and Knowledge Model.

Knowledge may include:

* Recipes;
* Designs;
* material properties;
* tool use;
* safety;
* process diagnosis;
* defect recognition;
* environmental requirements.

Crafting MUST NOT duplicate the foundational Knowledge model.

---

# Crafting and Skills

Practice in crafting may improve:

* Technique execution;
* material familiarity;
* quality consistency;
* waste reduction;
* defect recognition;
* planning;
* repair diagnosis;
* teaching.

Skill does not directly generate items.

It influences Actions and outcomes under current conditions.

---

# Crafting and Reputation

Crafting Events may become reputation evidence.

Examples include:

* durable structures;
* failed products;
* fulfilled commissions;
* abandoned projects;
* innovative Techniques;
* unsafe practices;
* high-quality repairs.

Reputation remains observer interpretation.

Actual crafted quality remains World State.

---

# Crafting and Economy

Crafting transforms economic resources.

It may create:

* goods;
* infrastructure;
* scarcity;
* demand;
* waste;
* specialization;
* labor markets;
* dependencies;
* production chains.

The Economy system consumes crafting facts.

Crafting MUST NOT assign universal prices.

---

# Crafting and Ownership

Input ownership does not automatically determine output ownership.

Output ownership may depend on:

* contract;
* law;
* institution;
* Process agreement;
* material provider;
* labor provider;
* workstation owner;
* Design ownership;
* World Rules.

Ownership transfer MUST be explicit.

---

# Commission

A Commission is an agreement to produce, modify, or repair something.

A Commission may define:

* requester;
* provider;
* Design;
* Specification;
* materials;
* payment;
* deadline;
* ownership;
* quality;
* liability;
* cancellation.

Commissions belong to contracts and economy but may create Crafting Processes.

---

# Mass Production

Mass Production repeats a Process with standardized inputs and conditions.

Mass production may introduce:

* batching;
* automation;
* quality sampling;
* production lines;
* maintenance;
* throughput;
* systemic defects;
* supply dependencies.

The runtime MUST NOT assume every crafted Entity is individually handcrafted.

---

# Production Batch

A Production Batch groups outputs created through one coordinated Process.

A batch MAY share:

* materials;
* Recipe version;
* workstation;
* participants;
* conditions;
* defects;
* provenance;
* quality profile.

Batch identity supports traceability and recall.

---

# Automation

Automation performs crafting steps through machines, software, institutions, or scheduled processes.

Automation does not bypass EARST.

An automated production Entity:

1. possesses or receives authority;
2. observes relevant state;
3. submits or triggers Actions;
4. consumes resources;
5. produces Events;
6. changes State.

---

# Automated Process

Automated Processes may continue without connected Players.

They require:

* energy;
* inputs;
* operating conditions;
* maintenance;
* authorization;
* scheduling;
* storage.

Automation may fail.

---

# Machine Knowledge

A machine may encode procedural behavior.

This does not necessarily mean the machine possesses Knowledge in the same sense as a reasoning Entity.

Applications MAY model:

* configured Process;
* embedded Design;
* control program;
* operational parameters.

The distinction should remain explicit.

---

# Crafting Queue

A workstation or automated Entity MAY maintain a queue of planned work.

Queued work is not completed reality.

Each queued entry remains:

* an intention;
* reservation;
* scheduled Action;
* planned Process.

Current World State MUST be reevaluated before execution.

---

# Storage

Crafting frequently depends on storage for:

* inputs;
* intermediate products;
* outputs;
* waste;
* tools;
* fuel;
* Knowledge artifacts.

Storage capacity, conditions, ownership, and access are World concerns.

---

# Spoilage and Degradation

Inputs and intermediate products may degrade.

Examples include:

* food spoils;
* metal oxidizes;
* mixture separates;
* wood absorbs moisture;
* unfinished structure weakens;
* medicine loses potency.

Degradation may alter crafting outcomes or invalidate a Process.

---

# Interruption

Crafting may be interrupted by:

* disconnection;
* participant departure;
* tool failure;
* missing energy;
* weather;
* attack;
* legal intervention;
* material shortage;
* Process cancellation.

Interruption MUST have explicit consequences.

---

# Pause

A Process may pause safely when its current state supports it.

Not all Processes are safely pausable.

Examples:

* a planned building may pause;
* molten metal may not;
* active chemical reaction may not;
* surgery may not;
* fermentation continues despite absence.

Pause semantics are domain-specific.

---

# Cancellation

Cancellation ends an intended Process before completion.

Cancellation may produce:

* released reservations;
* consumed materials;
* waste;
* unfinished products;
* contractual consequences;
* reputation evidence;
* ownership disputes.

Cancellation MUST NOT silently restore reality.

---

# Abandonment

Abandonment occurs when a Process is no longer actively managed but remains in the World.

An abandoned Process may:

* decay;
* become salvageable;
* be completed by others;
* create hazards;
* affect reputation;
* block a site.

---

# Process Takeover

Another Entity may assume responsibility for an unfinished Process.

Takeover may require:

* authority;
* knowledge;
* access;
* contract;
* transfer of ownership;
* inspection.

Contributor and Process history MUST remain intact.

---

# Crafting Actions

Possible crafting Actions include:

```text id="cft17"
ProposeProcess
PrepareProcess
ReserveInput
ReleaseInput
StartProcess
PerformStep
PauseProcess
ResumeProcess
CancelProcess
InspectProcess
ContributeMaterial
ContributeLabor
ApplyTechnique
RepairEntity
ModifyEntity
DisassembleEntity
RecycleMaterial
CompleteProcess
```

Applications SHOULD define stronger domain-specific Actions.

---

# Crafting Events

Possible Events include:

```text id="cft18"
ProcessProposed
InputReserved
InputReleased
ProcessStarted
StepStarted
StepCompleted
StepFailed
MaterialConsumed
MaterialTransformed
ComponentAssembled
ToolDamaged
WorkstationOccupied
ProcessInterrupted
ProcessPaused
ProcessResumed
ProcessCancelled
IntermediateProductCreated
ProductCompleted
ProductRejected
DefectIntroduced
DefectDetected
WasteProduced
ByProductProduced
EntityRepaired
EntityModified
EntityDisassembled
MaterialRecovered
RecipeDiscovered
TechniqueImproved
```

Domain-specific Events are preferred.

---

# Domain Events Over Generic Progress

Preferred:

```text id="cft19"
BladeForged
BridgeSupportCompleted
MedicinePrepared
MachineCalibrated
```

Discouraged as the only authoritative fact:

```text id="cft20"
CraftingProgressIncreased
```

Generic progress may exist as a projection.

Domain Events preserve meaning.

---

# Progress

Long-running Processes may expose progress.

Progress is not always a percentage.

Meaningful progress may include:

* completed Steps;
* installed components;
* validated milestones;
* material transformed;
* structure sections completed;
* curing state.

A universal percentage MAY be misleading.

---

# Crafting State Mutation

Crafting state changes only through Events.

Conceptually:

```text id="cft21"
Current Process State
        +
Crafting Event
        =
New Process State
```

Reducers MUST be deterministic.

They MUST NOT:

* query external services;
* generate hidden randomness;
* perform authorization;
* mutate unrelated Worlds;
* create side effects outside event application.

---

# Validation

Crafting validation may consider:

* actor control;
* Process lifecycle;
* target state;
* input availability;
* ownership;
* reservations;
* Knowledge;
* Technique;
* capability;
* tools;
* workstation;
* environment;
* permissions;
* World Rules;
* concurrency;
* expected versions.

Validation MUST NOT mutate state.

---

# Concurrency

Multiple Actors may attempt to use the same:

* material;
* tool;
* workstation;
* Process;
* construction site;
* target Entity.

The runtime MUST preserve invariants.

Examples:

* one exclusive material batch cannot be fully consumed twice;
* one workstation cannot exceed capacity;
* one component cannot occupy incompatible assemblies;
* one Process cannot complete twice.

---

# Optimistic Concurrency

Crafting Actions SHOULD support expected revisions where stale state creates risk.

An Action may be rejected because:

* input was consumed;
* tool was damaged;
* Process changed;
* ownership transferred;
* workstation became occupied;
* environment changed.

---

# Idempotency

Network retries MUST NOT duplicate crafting outcomes.

Actions that create or consume resources SHOULD carry stable request or correlation identity.

The runtime MUST prevent duplicate:

* material consumption;
* output creation;
* Process completion;
* ownership assignment;
* contribution recording.

---

# Determinism

Given:

* the same initial State;
* the same ordered Events;
* the same rule versions;
* the same explicit random inputs;
* the same World Time semantics;

the same crafting State SHOULD result.

Randomness MUST be explicit.

---

# Explicit Randomness

Uncertainty may influence:

* defects;
* yield;
* quality;
* failure;
* discovery;
* material variation.

Random outcomes MUST be captured in Events when required for replay.

A reducer MUST NOT generate new random results.

---

# Crafting Projections

Clients and systems may consume projections such as:

* available Processes;
* known Recipes;
* required inputs;
* Process status;
* perceived quality;
* available tools;
* estimated duration;
* risks;
* contribution history.

Projections are advisory.

The runtime revalidates Actions.

---

# Observer-Specific Crafting Information

Different observers may know different information.

Examples:

* creator knows exact Recipe;
* customer sees expected Specification;
* inspector sees defects;
* competitor sees only public design;
* administrator sees complete Process history.

Clients MUST receive only authorized projections.

---

# Hidden Recipes and Processes

A Process may exist without every observer knowing:

* its Recipe;
* its participants;
* its purpose;
* its quality;
* its inputs;
* its output.

Secrecy is enforced by server-side projection rules.

---

# Example: Forging a Blade

Inputs:

```text id="cft22"
Iron Batch
Wooden Handle
Fuel
```

Required:

```text id="cft23"
Forge Workstation
Heating Technique
Shaping Technique
Blade Design
```

Process:

```text id="cft24"
Prepare Forge
    ↓
Heat Iron
    ↓
Shape Blade
    ↓
Cool Blade
    ↓
Attach Handle
    ↓
Inspect
```

Possible Events:

```text id="cft25"
ForgePrepared
FuelConsumed
MetalHeated
BladeShaped
ToolDamaged
BladeCooled
HandleAttached
BladeInspected
BladeForged
```

Outcome may contain:

* new Blade Entity;
* material provenance;
* maker attribution;
* quality dimensions;
* defects;
* consumed fuel;
* produced waste;
* tool wear.

---

# Example: Collaborative Bridge Construction

Entities:

```text id="cft26"
Construction Project
Bridge Design
Material Batches
Construction Site
Contributors
```

Contributions:

```text id="cft27"
Paulo provides design.
Ana provides timber.
Carlos provides metal.
Builders contribute labor.
Inspector verifies supports.
City grants permission.
```

The Project changes topology only after relevant completion Events.

The resulting Bridge may become:

* an Entity;
* a traversal connection;
* an authored structure;
* an owned asset;
* a maintenance obligation;
* reputation evidence.

---

# Example: Failed Medicine Preparation

Inputs:

```text id="cft28"
Herbs
Water
Container
Heat
```

The acting Entity uses an incorrect Recipe.

Events:

```text id="cft29"
IngredientsCombined
MixtureHeated
ContaminationIntroduced
MedicinePrepared
```

The product exists.

It is ineffective or harmful.

The Client MUST NOT replace this outcome with a generic `craft failed` response.

The World contains the prepared substance and its actual properties.

---

# Example: Repairing a Historic Tool

Existing Entity:

```text id="cft30"
Tool
├── Original Maker
├── Previous Repairs
├── Worn Component
└── Historical Significance
```

Repair:

* replaces one component;
* restores functionality;
* preserves Tool identity;
* adds repair provenance;
* may change value or reputation.

The runtime MUST preserve distinction between original authorship and repair contribution.

---

# Example: Automated Production

A workshop machine receives a production order.

The queue contains:

```text id="cft31"
Produce 20 metal fasteners.
```

The machine requires:

* material batch;
* energy;
* calibration;
* available output storage.

No Player is connected.

Scheduled Events continue evaluating the Process.

If energy fails, production stops through explicit Events.

---

# Example: Process Abandonment

A ship construction Process reaches 40%.

Contributors leave.

The Process remains.

Over time:

* exposed wood degrades;
* reserved materials expire;
* ownership becomes disputed;
* another group salvages components.

The abandoned Process becomes World history.

---

# Normative Requirements

The Crafting Model:

* MUST model crafting as authoritative World transformation;
* MUST integrate with EARST;
* MUST NOT allow Clients to directly create authoritative outputs;
* MUST distinguish creation from transformation;
* MUST distinguish Recipe from execution;
* MUST distinguish Design from Process;
* MUST distinguish tools from consumed inputs;
* MUST distinguish Knowledge from capability;
* MUST model meaningful time explicitly;
* MUST preserve material consumption;
* MUST preserve significant provenance;
* MUST represent failure consequences;
* MUST support intermediate state;
* MUST support collaborative contribution;
* MUST support repair and modification;
* MUST remain independent of rendering;
* MUST remain independent of application-specific professions.

A Crafting Process:

* MUST have explicit lifecycle when persistent;
* MUST change only through Events;
* MUST validate current reality before each authoritative transition;
* MUST preserve input and output relationships;
* MUST prevent duplicate consumption and completion;
* MUST preserve contributor attribution when meaningful;
* MUST reevaluate scheduled consequences;
* MUST NOT assume completion merely because time elapsed.

Crafting Outcomes:

* MUST derive from authoritative Events;
* MUST preserve identity consequences;
* MUST preserve material consequences;
* MUST preserve World-visible waste when relevant;
* MUST preserve defects where generated;
* MUST distinguish actual quality from perceived quality;
* MUST NOT rely solely on one universal quality score.

The model SHOULD:

* support Material Batches;
* support Recipe and Design versioning;
* support Process interruption;
* support partial success;
* support disassembly;
* support recycling;
* support standardization;
* support experimentation;
* support automation;
* support batch production;
* preserve causal provenance;
* expose explainable outcomes;
* support multidimensional quality;
* support hidden defects;
* support institutional inspection.

The model MAY:

* support instant atomic transformations for simple Actions;
* support nonphysical crafting;
* support proprietary Recipes;
* support automated factories;
* support procedural Recipe discovery;
* support culturally specific Techniques;
* support legal restrictions;
* support symbolic or artistic production.

---

# Anti-Patterns

## Recipe Button Crafting

```text id="cft32"
Click Recipe
Output Appears
```

Why it fails:

* Process disappears;
* time disappears;
* World state is bypassed;
* failure becomes cosmetic;
* collaboration loses meaning.

---

## Universal Crafting Level

```text id="cft33"
Crafting Level 30 required.
```

Why it fails:

* Knowledge, Technique, tools, materials, and context collapse into one number;
* classes reappear indirectly;
* capability becomes arbitrary.

---

## Ingredient Names Without Properties

Treating all iron, wood, or herbs as identical.

Why it fails:

* material origin loses meaning;
* quality chains disappear;
* provenance becomes irrelevant;
* specialization weakens.

---

## Instant Material Refund

Returning every input unchanged after failure or cancellation.

Why it fails:

Crafting occurred in reality.

Consumed or transformed materials cannot be restored without explicit reverse Transformation.

---

## Client-Side Quality

Allowing the Client to calculate outcome Quality.

Why it fails:

* server authority is violated;
* hidden properties leak;
* outcomes diverge;
* cheating becomes possible.

---

## One-Dimensional Quality

```text id="cft34"
Quality: 87
```

as the only authoritative representation.

Why it fails:

Trade-offs and meaningful properties disappear.

---

## Creator Equals Owner

Automatically assigning output ownership to the crafter.

Why it fails:

Material ownership, contracts, institutions, and commissions may define different outcomes.

---

## Tool Equals Capability

Possessing a tool automatically enables expert production.

Why it fails:

Knowledge, Practice, authorization, and context remain relevant.

---

## Recipe Equals Knowledge Mastery

Knowing a Recipe guarantees success.

Why it fails:

Procedural Knowledge and execution capability are distinct.

---

## Process Equals Timer

Representing long work only as:

```text id="cft35"
Completes At: 12:00
```

Why it fails:

Input changes, interruption, environmental conditions, and partial progress cannot be represented.

---

## Crafting Without Waste

Making every input become perfect useful output.

Why it fails:

Yield, efficiency, pollution, and secondary economies disappear.

---

## Hidden Intermediate State

Keeping unfinished work only in temporary server memory or Client state.

Why it fails:

Persistence and recovery become impossible.

---

## Generic Progress Event as History

Storing only:

```text id="cft36"
CraftingProgress +10
```

Why it fails:

The World cannot explain what was actually built or transformed.

---

## Profession-Locked Crafting

Only Entities with a fixed profession label may perform an Action.

Why it fails:

Identity is selected rather than earned.

---

## Automated Privilege

Allowing machines or AI to create outputs outside normal rules.

Why it fails:

Automation becomes a second, inconsistent reality.

---

# Architectural Consequences

## Production Becomes World History

Crafted outcomes retain creators, materials, processes, and transformations.

---

## Material Supply Matters

Resource quality, scarcity, storage, and origin influence production.

---

## Knowledge Creates Dependency

Recipes, Designs, Techniques, teachers, and institutions become valuable.

---

## Failure Creates Content

Defects, waste, accidents, and abandoned projects remain in the World.

---

## Collaboration Becomes Structural

Large outcomes can require complementary Knowledge, materials, labor, and authority.

---

## Identity Emerges Through Work

Repeated productive consequences create Skill evidence and reputation without class selection.

---

## Infrastructure Changes Reality

Construction can alter topology, access, economy, and local rules.

---

## Repair Extends History

Entities evolve instead of being replaced whenever damaged.

---

## Automation Remains Accountable

Machines and production systems consume resources and produce authoritative Events.

---

## Economy Gains Physical Foundations

Goods and infrastructure emerge from traceable production chains rather than arbitrary spawning.

---

# Design Checklist

Before introducing a crafting feature, answer:

1. What part of reality is being transformed?

2. Does the outcome require new Entity identity?

3. Which inputs are consumed, transformed, retained, or degraded?

4. Are materials Values, Batches, Components, or Entities?

5. Which Knowledge, Recipe, Design, and Techniques are involved?

6. Which tools and workstations are required?

7. Which environmental conditions matter?

8. Does the Process require persistent identity?

9. Can the Process be interrupted, paused, cancelled, or abandoned?

10. Which intermediate products exist?

11. How does World Time affect the Process?

12. Which scheduled consequences require reevaluation?

13. Which quality dimensions matter?

14. Which defects may occur?

15. What waste or by-products are produced?

16. Who contributed materials, labor, design, authority, or inspection?

17. Who owns the output?

18. Which provenance must survive?

19. Which Actions and Events represent the Process?

20. What happens when no Players are connected?

21. How are duplicate Actions prevented?

22. Can the outcome be explained from authoritative facts?

23. Is the design accidentally introducing classes, levels, or generic XP?

24. Does it preserve the Twelve Laws of Nexus?

---

# Relationship with EARST

EARST means Entity, Action, Resolution, State, and Time (`adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`).

Event is not a separate EARST letter. Accepted Events are produced by Resolution and materialized into State through Reducers.

Crafting is a specialized expression of the EARST Execution Model.

```text id="cft37"
Entity
    participates in a Crafting Process

Action
    requests preparation, work, transformation, inspection, or completion

Resolution
    evaluates authorization and domain validity

Event
    records what materially happened

State
    represents Process progress, transformed inputs, outputs, defects, and provenance

Time
    governs duration, scheduling, degradation, curing, interruption, and completion
```

No crafted outcome bypasses EARST.

A Recipe describes possibility.

An Action requests execution.

Validation evaluates reality.

Events record transformation.

State materializes the result.

Time determines progression and consequence.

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
* `009_SKILLS.md`

This document establishes the foundation for:

* `011_ECONOMY.md`
* `012_EVENTS.md`
* `014_PERSISTENCE.md`
* `015_AI.md`
* `016_CLIENTS.md`
* `017_SECURITY.md`
* `018_TESTING.md`

---

# Final Statement

Crafting is not a shortcut from ingredients to output.

It is a sequence of choices, work, transformations, risks, and consequences occurring inside persistent reality.

Materials remember where they came from.

Objects remember how they were made.

Structures remember who contributed.

Failures leave waste.

Repairs leave history.

Knowledge changes what may be attempted.

Practice changes what may be achieved.

The Client may display a button.

The World must still perform the work.
