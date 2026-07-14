# Nexus Economy Model

> **"Value is not assigned by the runtime. It emerges from need, scarcity, labor, trust, and exchange."**

---

* Project: Nexus
* Document: 011_ECONOMY
* Status: Draft
* Version: 1.1
* Last Updated: 2026-07-14

---

# Abstract

This document defines the conceptual Economy Model of the Nexus Runtime.

Nexus does not define an economy as a global store, a fixed price table, an infinite currency supply, or a collection of non-player vendors.

An economy emerges when World participants:

* possess resources;
* require resources;
* transform resources;
* control access;
* exchange value;
* transport goods;
* assume risk;
* create obligations;
* establish institutions;
* interpret information differently.

The runtime provides authoritative mechanisms for ownership, possession, transfer, production, contracts, obligations, currency, markets, logistics, and economic history.

It does not determine what every object is worth.

Value is contextual.

Prices are historical outcomes of negotiation, competition, scarcity, policy, information, location, and time.

The Economy Model exists to support persistent player-driven and agent-driven economies without granting artificial privilege to merchants, currencies, institutions, or automated systems.

---

# Scope

This document defines:

* economic value;
* scarcity;
* utility;
* ownership;
* possession;
* custody;
* control;
* transfer;
* exchange;
* barter;
* currency;
* money;
* prices;
* markets;
* orders;
* negotiation;
* contracts;
* debt;
* credit;
* collateral;
* labor;
* compensation;
* production;
* consumption;
* logistics;
* storage;
* taxation;
* institutions;
* inflation;
* economic information;
* economic events;
* interaction with EARST.

This document does not define:

* one mandatory currency;
* exact pricing algorithms;
* application-specific tax rates;
* auction user interfaces;
* banking regulations;
* graphical market screens;
* detailed inventory storage;
* combat loot;
* real-money transactions;
* platform billing;
* cryptocurrency integration;
* database schemas;
* network payloads.

Those concerns belong to applications, platform services, or later documents.

---

# Core Position

Nexus rejects the following foundational model:

```text id="eco01"
Item
    has
Fixed Price

Player
    sells to
Infinite Vendor

Currency
    appears or disappears
without World cause
```

This model removes:

* scarcity;
* negotiation;
* logistics;
* information;
* risk;
* trust;
* production;
* institutional power;
* local variation;
* economic history.

Nexus instead models economy as relationships and consequences:

```text id="eco02"
Need
+
Scarcity
+
Production
+
Ownership
+
Information
+
Location
+
Risk
+
Negotiation
=
Exchange
```

The runtime records what was exchanged.

It does not declare one universally correct price.

---

# Definition of Economy

An Economy is the network of World processes through which resources, goods, services, labor, rights, obligations, and information are:

* produced;
* transformed;
* controlled;
* allocated;
* exchanged;
* transported;
* consumed;
* financed;
* regulated;
* remembered.

An economy may exist at different scales:

* household;
* workshop;
* settlement;
* institution;
* region;
* trade network;
* World.

There is no requirement for one unified global economy.

---

# Economic Subject

An Economic Subject is an Entity capable of holding rights, obligations, resources, or participating in exchange.

Economic subjects may include:

* individuals;
* organizations;
* settlements;
* governments;
* markets;
* companies;
* households;
* institutions;
* automated production systems;
* artificial agents.

A Player is not directly an economic subject unless the application defines a Player-level economy outside World Reality.

World economic attribution SHOULD normally attach to World Entities.

---

# Economic Object

An Economic Object is anything to which economic meaning may be attached.

Examples include:

* material;
* item;
* structure;
* currency;
* service;
* labor;
* permission;
* access right;
* contract;
* debt;
* knowledge;
* transportation capacity;
* storage space;
* institutional membership;
* future production.

Not every Economic Object requires Entity identity.

Identity is required when lifecycle, ownership, history, provenance, or independent reference matters.

---

# Value

Value is the significance assigned to an Economic Object by a subject or context.

Value may depend on:

* utility;
* scarcity;
* urgency;
* location;
* quality;
* provenance;
* trust;
* law;
* culture;
* information;
* risk;
* future expectation;
* relationship;
* replacement cost;
* production cost;
* symbolic meaning.

Value is not one universal property of an Entity.

---

# Subjective Value

Different subjects may value the same object differently.

Example:

```text id="eco03"
Water during rainfall:
Low value to a river settlement.

Water during drought:
High value to an isolated settlement.
```

The World contains water and environmental conditions.

Subjects interpret value.

---

# Exchange Value

Exchange Value represents what a subject expects an Economic Object may obtain in exchange.

It is an expectation.

It is not an authoritative fact until an exchange occurs.

---

# Historical Price

A Historical Price is the recorded consideration accepted in a completed exchange.

Example:

```text id="eco04"
10 units of grain exchanged for 2 units of iron.
```

The event proves that this exchange happened.

It does not establish a permanent universal price.

---

# Price

A Price is a proposed, requested, quoted, or historical exchange ratio.

A price may be:

* asking price;
* bid;
* negotiated price;
* institutional price;
* regulated price;
* estimated price;
* historical average;
* private quote.

Price MUST remain distinguishable from Value.

---

# Scarcity

Scarcity exists when available supply is limited relative to demand or need.

Scarcity may result from:

* natural limits;
* production constraints;
* transport failure;
* storage loss;
* institutional restriction;
* conflict;
* information asymmetry;
* ownership concentration;
* seasonal change;
* deliberate withholding;
* consumption.

Scarcity SHOULD emerge from authoritative World State.

It MUST NOT exist solely as a Client-side multiplier.

---

# Artificial Scarcity

Institutions or Entities may create scarcity through:

* monopoly;
* hoarding;
* access restriction;
* destruction;
* quota;
* licensing;
* territorial control;
* secrecy;
* market manipulation.

Artificial scarcity is valid World behavior when it follows World Rules.

---

# Abundance

Abundance may reduce exchange value without eliminating utility.

An abundant resource may still require:

* labor;
* transportation;
* processing;
* storage;
* Knowledge;
* permission.

Availability at one location does not imply availability everywhere.

---

# Utility

Utility is the capacity of an Economic Object to satisfy a need or enable an Action.

Utility may depend on:

* observer Knowledge;
* physical condition;
* compatibility;
* location;
* ownership;
* legal status;
* timing;
* skill;
* relationships.

A subject may not recognize the utility of an object.

---

# Ownership

Ownership is an authoritative relationship defining recognized economic rights over an Entity or resource.

Ownership may include rights to:

* use;
* transfer;
* exclude;
* modify;
* consume;
* derive income;
* delegate control;
* destroy.

Not every ownership system grants every right.

Ownership rights MUST be explicit or governed by explicit institutional rules.

---

# Ownership Forms

Applications MAY define:

* individual ownership;
* shared ownership;
* institutional ownership;
* communal ownership;
* state ownership;
* temporary ownership;
* disputed ownership;
* conditional ownership;
* trustee ownership;
* no ownership.

The runtime MUST NOT assume one universal ownership model.

---

# Ownership Is Not Possession

Ownership answers:

> Who holds recognized rights?

Possession answers:

> Who physically or operationally holds the object?

Example:

```text id="eco05"
Paulo owns a tool.
Ana currently carries it.
A workshop is authorized to use it.
```

All may be valid simultaneously.

---

# Custody

Custody is responsibility for holding or protecting an Economic Object.

A custodian may not own or control every use of the object.

Custody may create:

* obligations;
* liability;
* access rights;
* maintenance responsibility;
* return conditions.

---

# Control

Control determines who may submit Actions through or against an Entity.

Control and ownership are related only when World Rules connect them.

An owner may lack current control.

A controller may lack ownership.

---

# Economic Rights

Economic rights SHOULD be modeled explicitly when they matter.

Examples include:

* right to use;
* right to harvest;
* right to cross;
* right to collect income;
* right to sell;
* right to reproduce a Design;
* right to occupy;
* right to extract;
* right to govern.

Rights may be:

* transferable;
* temporary;
* revocable;
* divisible;
* inherited;
* restricted;
* exclusive;
* non-exclusive.

---

# Transfer

A Transfer changes an economic relationship.

Transfer may affect:

* ownership;
* possession;
* custody;
* control;
* rights;
* debt;
* access;
* responsibility.

A Transfer MUST define which relationship changes.

The runtime MUST NOT use one ambiguous `transfer` operation for every economic meaning.

---

# Transfer Preconditions

Transfer validation may consider:

* transfer authority;
* current ownership;
* possession;
* contractual obligation;
* restrictions;
* target eligibility;
* item state;
* capacity;
* location;
* taxation;
* sanctions;
* expected revisions.

---

# Gift

A Gift is a transfer without direct required consideration.

A gift may still create:

* reputation consequences;
* social obligation;
* tax liability;
* political meaning;
* implied reciprocity.

The runtime records transfer facts.

Social interpretation belongs to reputation and relationships.

---

# Exchange

An Exchange is a coordinated set of transfers accepted as one economic operation.

An Exchange may involve:

* goods;
* currency;
* labor;
* services;
* rights;
* debt;
* information;
* future obligations.

An Exchange SHOULD define one consistency boundary.

Either all required transfers occur, or the defined failure outcome occurs.

---

# Barter

Barter exchanges one Economic Object directly for another without requiring currency.

Example:

```text id="eco06"
Grain
    exchanged for
Tool Repair
```

Barter MUST be supported by the foundational model.

Currency is optional.

---

# Consideration

Consideration is what each party promises, provides, or accepts in an agreement.

It may include:

* immediate transfer;
* future payment;
* labor;
* access;
* protection;
* information;
* debt cancellation;
* political support.

---

# Offer

An Offer is a proposal to exchange under defined terms.

An Offer is not a completed exchange.

It may include:

* offeror;
* requested consideration;
* provided consideration;
* quantity;
* quality;
* expiration;
* location;
* delivery terms;
* accepted counterparties;
* conditions;
* revocation rules.

An Offer SHOULD become an Entity when it has lifecycle, identity, or partial fulfillment.

---

# Acceptance

Acceptance expresses agreement to an Offer.

Acceptance does not guarantee completion.

The runtime must validate:

* Offer validity;
* authority;
* resources;
* state;
* conditions;
* concurrency;
* expiration.

Accepted terms may create a Contract or immediate Exchange.

---

# Negotiation

Negotiation is the process through which parties propose and revise terms.

Negotiation may occur through:

* direct communication;
* Offers;
* Counteroffers;
* auctions;
* institutional procedures;
* automated agents.

Negotiation history may remain private or become part of World history according to application rules.

---

# Contract

A Contract is an Entity representing enforceable or socially recognized obligations between parties.

A Contract may contain:

* parties;
* consideration;
* obligations;
* conditions;
* deadlines;
* jurisdiction;
* collateral;
* penalties;
* status;
* evidence;
* signatures;
* dispute process.

Contracts are more than text.

They participate in World Reality.

---

# Contract Lifecycle

A generic Contract lifecycle may include:

```text id="eco07"
Proposed
    ↓
Negotiated
    ↓
Accepted
    ↓
Active
    ↓
Fulfilled

Alternative outcomes:
Rejected
Expired
Breached
Cancelled
Disputed
Invalidated
```

Transitions MUST occur through Events.

---

# Obligation

An Obligation is a requirement for a subject to perform, provide, refrain, repay, or maintain something.

Examples include:

* deliver goods;
* provide labor;
* repay debt;
* protect property;
* maintain infrastructure;
* refrain from entering territory;
* pay tax.

An Obligation may exist independently or as part of a Contract.

---

# Fulfillment

Fulfillment occurs when authoritative World facts satisfy an Obligation.

A Client declaration is insufficient.

Example:

A delivery obligation is fulfilled when required goods are authoritatively transferred under the Contract conditions.

---

# Breach

Breach occurs when an active obligation is not satisfied according to its terms.

Breach may require evaluation of:

* deadline;
* performance;
* exceptions;
* force majeure;
* partial fulfillment;
* jurisdiction;
* institutional judgment.

The runtime MUST NOT assume every missed expectation is automatically a formal breach.

---

# Enforcement

Contracts may be enforced by:

* trust;
* reputation;
* collateral;
* institution;
* government;
* automated escrow;
* social pressure;
* physical control;
* no mechanism.

Nexus MUST NOT assume all Contracts are automatically enforced.

Enforcement is a World system.

---

# Currency

Currency is an Economic Object widely accepted as a medium of exchange, unit of account, store of value, or settlement instrument.

A World may have:

* no currency;
* one currency;
* multiple currencies;
* commodity currencies;
* institutional currencies;
* local currencies;
* credit instruments;
* digital or symbolic currencies.

Nexus MUST NOT require one global currency.

---

# Currency Identity

A currency SHOULD have explicit issuer, rules, and unit definition when these matter.

A currency may be represented as:

* fungible Value;
* identifiable batch;
* token Entity;
* ledger claim;
* institutional liability;
* commodity.

The representation depends on economic and provenance requirements.

---

# Currency Issuance

Currency MUST have an explicit source.

Possible issuers include:

* government;
* institution;
* bank;
* community;
* protocol;
* commodity production;
* administrative World creation.

Currency MUST NOT appear without an authoritative Event or defined initial state.

---

# Currency Destruction

Currency removal MUST have explicit cause.

Examples include:

* redemption;
* taxation;
* burning;
* expiration;
* institutional cancellation;
* lost physical tokens;
* debt settlement.

A generic invisible currency sink SHOULD NOT be foundational.

Applications may define fees or destruction mechanisms through explicit World Rules.

---

# Money Supply

Money Supply is the quantity of a currency considered economically available within a scope.

Supply may be affected by:

* issuance;
* destruction;
* hoarding;
* loss;
* credit;
* geographic isolation;
* institutional reserves;
* inaccessible accounts.

The runtime SHOULD distinguish total issued supply from circulating supply when relevant.

---

# Fungibility

Currency or goods may be fungible when equivalent units are interchangeable.

Fungibility may be reduced by:

* provenance;
* damage;
* contamination;
* legal status;
* issuer;
* location;
* counterfeit risk;
* expiration.

---

# Counterfeit Currency

Applications MAY support counterfeit currency.

The runtime MUST distinguish:

* authoritative object properties;
* observer recognition;
* institutional acceptance;
* suspected authenticity.

Counterfeit detection is a perception and Knowledge process.

---

# Ledger Currency

A Ledger Currency represents claims recorded by an institution or protocol rather than physical tokens.

A ledger entry MUST have:

* account or holder;
* currency;
* amount;
* issuer or system;
* transaction history;
* authorization rules.

Ledger mutation MUST occur through Events.

---

# Commodity Currency

Commodity Currency derives exchange use from a material or good with non-monetary utility.

Examples include:

* metal;
* grain;
* fuel;
* standardized tools.

Commodity currency remains subject to storage, degradation, transport, and quality.

---

# Price Formation

Prices emerge from interactions between:

* supply;
* demand;
* scarcity;
* urgency;
* location;
* information;
* negotiation;
* competition;
* trust;
* regulation;
* expected future conditions;
* transport cost;
* storage;
* quality.

The runtime MUST NOT require a universal price function.

---

# Asking Price

An Asking Price is the consideration a seller requests.

It is not authoritative value.

---

# Bid

A Bid is consideration a buyer offers.

It is not a completed price until accepted and settled.

---

# Spread

The difference between available asking prices and bids may represent:

* uncertainty;
* low liquidity;
* risk;
* information asymmetry;
* negotiation margin.

---

# Market

A Market is a mechanism, institution, location, or network that facilitates exchange and price discovery.

A Market may be:

* physical;
* local;
* institutional;
* distributed;
* private;
* regulated;
* informal;
* automated.

A Market SHOULD be an Entity when it has:

* identity;
* rules;
* membership;
* history;
* location;
* governance;
* fees;
* reputation;
* lifecycle.

---

# Market Is Not Global

A World may contain multiple Markets.

Each may have different:

* participants;
* information;
* prices;
* currencies;
* laws;
* inventory;
* reputation;
* access;
* liquidity.

Nexus MUST NOT provide one universal auction house as a foundational assumption.

---

# Market Access

Participation may depend on:

* location;
* membership;
* reputation;
* licensing;
* currency;
* ownership;
* communication;
* institutional permission;
* legal status.

---

# Order

An Order is a structured Offer submitted to a Market.

An Order may be:

* buy;
* sell;
* service request;
* transport request;
* conditional;
* limited;
* partial;
* expiring.

An Order is not an Event of exchange.

It is active economic State until fulfilled, cancelled, or expired.

---

# Order Book

An Order Book is a projection of active compatible Orders.

It may be:

* public;
* private;
* delayed;
* incomplete;
* institution-specific.

The Order Book is not the Market itself.

---

# Matching

Automated Markets MAY match compatible Orders.

Matching MUST follow explicit Market Rules.

Matching does not bypass transfer validation or settlement.

---

# Auction

An Auction is a Market Process that allocates an Economic Object through competitive Offers.

Applications MAY define:

* open ascending auction;
* sealed bid;
* descending auction;
* multi-unit auction;
* institutional tender.

Auction state MUST be authoritative.

---

# Liquidity

Liquidity represents the ability to exchange an Economic Object without substantial delay or price change.

Liquidity is contextual and derived.

It may depend on:

* active participants;
* compatible Orders;
* transport;
* currency availability;
* information;
* trust;
* market rules.

---

# Market Depth

Market Depth describes available supply and demand across proposed prices.

It is a projection.

It may be incomplete or observer-specific.

---

# Economic Information

Economic decisions depend on information.

Relevant information may include:

* prices;
* inventory;
* demand;
* production;
* weather;
* risk;
* reputation;
* route conditions;
* policy;
* expected scarcity.

Information MUST obey World communication and Knowledge Rules.

---

# Information Asymmetry

Different subjects may possess different economic information.

This enables:

* negotiation;
* speculation;
* arbitrage;
* fraud;
* discovery;
* market advantage;
* uncertainty.

The runtime MUST NOT globally reveal every price, inventory, and economic fact.

---

# Price Discovery

Price Discovery is the process through which exchange expectations become visible through:

* completed transactions;
* Offers;
* bids;
* auctions;
* negotiation;
* institutional publication;
* observation.

Historical prices may inform expectations.

They do not dictate future prices.

---

# Index

An Economic Index is a derived projection summarizing prices or activity.

Examples include:

* regional grain price;
* construction cost estimate;
* currency exchange index;
* labor rate average.

Indexes MUST identify:

* scope;
* data source;
* period;
* methodology;
* currency or unit;
* confidence.

---

# Trade

Trade is exchange across participants, locations, institutions, or regions.

Trade may require:

* transportation;
* storage;
* financing;
* insurance;
* permission;
* communication;
* security;
* currency exchange.

---

# Trade Route

A Trade Route is a repeated logistical and economic relationship between locations.

A route may acquire:

* identity;
* history;
* capacity;
* risk;
* infrastructure;
* reputation;
* ownership;
* political control.

A route MAY become an Entity when these properties matter.

---

# Logistics

Logistics is the movement, storage, coordination, and delivery of Economic Objects.

Logistics connects local economies.

It may include:

* transport;
* warehousing;
* scheduling;
* packaging;
* handling;
* route selection;
* risk management;
* delivery verification.

---

# Transportation Cost

Transportation cost may derive from:

* distance;
* terrain;
* vehicle;
* fuel;
* labor;
* risk;
* tariffs;
* weather;
* route capacity;
* time;
* spoilage.

Transportation costs SHOULD emerge from World systems rather than fixed arbitrary percentages.

---

# Shipment

A Shipment is an Entity or Process representing goods designated for transportation.

A Shipment may contain:

* cargo;
* owner;
* sender;
* recipient;
* carrier;
* route;
* deadlines;
* condition;
* insurance;
* customs status;
* current location.

---

# Delivery

Delivery is an authoritative transfer of possession, custody, or ownership under defined terms.

Arrival at a location may not be sufficient.

The recipient may need to accept, inspect, or verify the shipment.

---

# Storage

Storage creates economic value by preserving availability across time.

Storage may require:

* space;
* containers;
* environmental control;
* security;
* maintenance;
* labor;
* ownership;
* fees.

Stored goods remain in World Reality.

---

# Storage Risk

Stored goods may be affected by:

* spoilage;
* theft;
* fire;
* contamination;
* damage;
* institutional seizure;
* abandonment;
* capacity limits.

---

# Inventory

Inventory is a projection of contained Economic Objects.

Inventory is not an abstract economic balance unless the objects are ledger claims.

Physical goods SHOULD remain tied to explicit containment and location.

---

# Production

Production transforms inputs into economically useful outputs.

Production is defined by the Crafting and Transformation Model.

The Economy Model interprets:

* cost;
* ownership;
* labor;
* supply;
* demand;
* exchange;
* profit;
* risk.

Economy MUST NOT duplicate crafting logic.

---

# Production Cost

Production Cost may include:

* materials;
* labor;
* tools;
* workstation use;
* energy;
* transport;
* storage;
* financing;
* risk;
* taxes;
* waste;
* opportunity cost.

Cost is contextual.

It may differ by producer.

---

# Consumption

Consumption uses, degrades, transforms, or removes an Economic Object to satisfy a need or perform an Action.

Consumption may include:

* eating food;
* burning fuel;
* using material;
* expending ammunition;
* occupying storage;
* consuming a service;
* using tool durability.

Consumption MUST be represented through authoritative World consequences.

---

# Demand

Demand represents willingness and capacity to acquire an Economic Object under specific conditions.

Demand may emerge from:

* survival needs;
* production needs;
* social status;
* institutional obligations;
* speculation;
* replacement;
* population;
* policy;
* risk.

Demand is a derived economic condition.

---

# Labor

Labor is economically recognized effort performed by Entities.

Labor may be:

* physical;
* intellectual;
* social;
* administrative;
* creative;
* supervisory;
* logistical.

Labor is not a generic commodity detached from World capability.

Its value may depend on:

* Skill;
* reputation;
* scarcity;
* location;
* conditions;
* risk;
* authorization;
* tools;
* relationships.

---

# Employment

Employment is a relationship or Contract through which one subject provides labor under agreed conditions.

Employment may include:

* compensation;
* role;
* schedule;
* authority;
* duties;
* workplace;
* duration;
* termination;
* liability.

When complex, Employment SHOULD be modeled as an Entity.

---

# Compensation

Compensation may include:

* currency;
* goods;
* housing;
* access;
* ownership share;
* future obligation;
* reputation;
* protection;
* training;
* debt cancellation.

Compensation MUST NOT be limited to currency.

---

# Wage

A Wage is agreed compensation for labor measured by time, task, outcome, or another unit.

A Wage is a Contract term.

It is not the universal value of labor.

---

# Service

A Service is an Action or Process performed for another subject.

Services may include:

* repair;
* transport;
* teaching;
* protection;
* inspection;
* medicine;
* design;
* negotiation;
* storage.

Service completion MUST derive from authoritative Events.

---

# Commissioned Production

A Commission connects Contract, Crafting, and Economy.

It may specify:

* desired outcome;
* quality;
* materials;
* payment;
* deadline;
* ownership;
* inspection;
* penalties.

---

# Debt

Debt is an obligation to provide value in the future.

Debt may arise from:

* loan;
* deferred payment;
* damages;
* tax;
* contract;
* institutional judgment;
* unpaid wage.

Debt SHOULD have explicit creditor, debtor, amount or obligation, terms, and lifecycle.

---

# Loan

A Loan transfers control or ownership of value with an obligation of future repayment or return.

A Loan may include:

* principal;
* currency or object;
* interest;
* maturity;
* collateral;
* guarantor;
* repayment schedule;
* default conditions.

---

# Interest

Interest is additional consideration associated with credit over time or risk.

Nexus does not define one interest mechanism.

Interest may be:

* fixed;
* variable;
* negotiated;
* institutional;
* prohibited;
* replaced by fees or profit sharing.

---

# Credit

Credit represents willingness to provide value based on expected future fulfillment.

Credit decisions may depend on:

* reputation;
* collateral;
* institutional guarantee;
* income;
* relationship;
* law;
* past repayment;
* risk.

Credit is not one universal score.

---

# Creditworthiness

Creditworthiness is an observer-specific economic reputation projection.

It MUST remain separate from actual debt and authoritative assets.

---

# Collateral

Collateral is an Economic Object or right pledged to support an Obligation.

Collateral may be:

* transferred;
* reserved;
* locked;
* controlled by escrow;
* seized upon default.

Collateral rules MUST be explicit.

---

# Default

Default occurs when a debt obligation is not fulfilled under its terms.

Default may produce:

* penalties;
* collateral transfer;
* reputation evidence;
* legal process;
* renegotiation;
* institutional loss.

---

# Escrow

Escrow is an Entity or institutional arrangement that temporarily controls Economic Objects until conditions are met.

Escrow may support:

* trade;
* Contracts;
* auctions;
* employment;
* commissions;
* dispute resolution.

Escrow MUST follow normal authority and transfer Rules.

---

# Guarantee

A Guarantee is an obligation by a third party to satisfy another party's obligation under defined conditions.

Guarantees create economic relationships and risk.

---

# Insurance

Insurance is a Contract that transfers defined risk in exchange for consideration.

Insurance may require:

* insured subject;
* covered risk;
* premium;
* policy period;
* evidence;
* claim;
* exclusions;
* payout conditions.

Claims MUST be validated against authoritative World Events.

---

# Risk

Economic Risk is uncertainty regarding future loss, cost, delivery, value, or fulfillment.

Risk may derive from:

* weather;
* violence;
* route conditions;
* fraud;
* market volatility;
* institution failure;
* spoilage;
* production failure;
* political change;
* information gaps.

Risk is contextual and may be perceived differently.

---

# Profit

Profit is a derived comparison between acquired value and expended value over a defined scope and period.

Profit is not one universal authoritative number because valuation may differ.

Financial systems MAY calculate standardized profit projections.

---

# Loss

Loss is a reduction in economic position according to a defined valuation perspective.

Physical destruction is authoritative.

Its economic valuation is contextual.

---

# Wealth

Wealth is a projection of controlled or owned economic rights and objects.

Wealth MUST identify:

* valuation method;
* scope;
* currency or unit;
* liquidity assumptions;
* liabilities;
* access;
* World Time.

A wealthy subject may possess valuable but illiquid assets.

---

# Income

Income is value received during a period.

Income may arise from:

* labor;
* trade;
* rent;
* production;
* interest;
* ownership;
* tax;
* transfer;
* gift.

Income is a projection over Events.

---

# Expense

Expense is value transferred, consumed, or obligated during a period under a defined accounting perspective.

---

# Accounting

Accounting is an institutional projection that organizes Economic Events into records.

Different institutions may use different accounting rules.

Accounting records MUST NOT replace authoritative World Events.

---

# Balance

A Balance is a projection of claims, obligations, or fungible units associated with an identity.

A physical inventory is not automatically a balance.

A ledger balance is authoritative only within the issuing institution or system.

---

# Banking

A Bank is an institution that may provide:

* custody;
* ledger currency;
* loans;
* payments;
* exchange;
* guarantees;
* settlement;
* risk transformation.

A Bank SHOULD be an Entity when it possesses identity, rules, assets, liabilities, membership, and lifecycle.

Nexus does not grant banks architectural privilege.

---

# Deposit

A Deposit may represent:

* custody of physical goods;
* claim against an institution;
* ledger credit;
* collateral.

The exact economic relationship MUST be explicit.

---

# Bank Failure

An institution may fail.

If deposits are liabilities rather than physically segregated objects, depositors may face loss.

The World Model must preserve institutional risk.

---

# Currency Exchange

Currency Exchange trades one currency for another.

Exchange rates emerge from Offers, demand, supply, institutional policy, or regulation.

There is no mandatory global exchange rate.

---

# Tax

A Tax is an Obligation imposed by an authorized institution under World Rules.

Taxes may apply to:

* trade;
* ownership;
* income;
* production;
* transport;
* land;
* inheritance;
* market access.

Tax authority MUST be explicit.

---

# Tax Collection

Tax collection may occur through:

* payment;
* withholding;
* automated settlement;
* physical collection;
* debt creation;
* seizure;
* voluntary compliance.

The runtime MUST NOT silently remove currency without an authoritative tax Event.

---

# Fee

A Fee is consideration required for a service, permission, or transaction.

Examples include:

* Market fee;
* transport toll;
* storage fee;
* licensing fee;
* banking fee.

---

# Tariff

A Tariff is a charge applied to movement or trade across a boundary, jurisdiction, or institutional context.

Tariffs require explicit topology and authority.

---

# Subsidy

A Subsidy is value provided to support an activity, subject, or outcome.

It may influence production and market behavior.

The source of subsidy value MUST be explicit.

---

# Regulation

Regulation defines economic permissions, prohibitions, standards, reporting, or conditions.

Examples include:

* price controls;
* licensing;
* quality standards;
* import restrictions;
* currency rules;
* labor protections;
* anti-monopoly rules.

Regulation is enforced through institutions and World Actions.

---

# Price Control

An institution may establish:

* maximum price;
* minimum price;
* fixed price;
* rationing;
* mandatory purchase.

A declared price control does not guarantee compliance.

Enforcement remains a World process.

---

# Monopoly

A Monopoly exists when one subject or coordinated group controls sufficient supply, access, or authority to dominate a market.

Monopoly SHOULD emerge from ownership, topology, production, or institutions.

It MUST NOT be merely a label.

---

# Competition

Competition exists when multiple subjects seek compatible demand, resources, authority, or exchange opportunities.

Competition may influence:

* prices;
* quality;
* innovation;
* wages;
* supply;
* reputation.

---

# Cartel

A Cartel is an agreement between economic subjects to coordinate market behavior.

It may involve:

* price fixing;
* supply restriction;
* territory division;
* shared purchasing;
* information exchange.

A Cartel SHOULD be represented as a relationship, Contract, or institutional Entity where persistent.

---

# Hoarding

Hoarding is accumulation or withholding of Economic Objects.

It may affect scarcity and price.

Hoarding is not inherently prohibited.

Its interpretation depends on World Rules and observers.

---

# Speculation

Speculation involves acquiring or withholding value based on expected future conditions.

Speculation depends on:

* information;
* risk;
* storage;
* liquidity;
* future expectations.

---

# Arbitrage

Arbitrage exploits price differences across Markets, locations, currencies, or time.

Arbitrage requires:

* information;
* access;
* logistics;
* sufficient difference;
* manageable risk.

Local prices make arbitrage possible.

---

# Inflation

Inflation is a sustained increase in prices according to a defined index, currency, region, and period.

Inflation is not identical to currency issuance.

It may result from:

* increased money supply;
* reduced production;
* scarcity;
* transport disruption;
* demand change;
* loss of trust;
* policy;
* currency devaluation.

Inflation MUST be a derived projection.

---

# Deflation

Deflation is a sustained decrease in prices according to a defined economic projection.

It may result from:

* increased production;
* reduced demand;
* currency shortage;
* debt contraction;
* population change;
* improved logistics.

---

# Currency Devaluation

Devaluation represents reduced exchange acceptance or purchasing power of a currency.

It may be:

* institutional;
* market-driven;
* legal;
* regional.

---

# Economic Crisis

An Economic Crisis is a significant breakdown or disruption of economic relationships.

Examples include:

* currency collapse;
* banking failure;
* famine;
* trade route failure;
* debt crisis;
* production collapse;
* institutional loss of trust.

Crises SHOULD emerge from interacting World systems.

---

# Poverty

Poverty is inability to access resources considered necessary within a defined context.

It is not equivalent to low currency balance.

A subject may lack:

* food;
* shelter;
* rights;
* tools;
* access;
* social support;
* transportation;
* credit.

Poverty is a derived social and economic condition.

---

# Economic Inequality

Inequality describes distribution differences in wealth, income, access, ownership, or economic power.

It is a projection requiring defined scope and measurement.

---

# Commons

A Commons is a resource governed for shared use.

Examples include:

* forest;
* water source;
* pasture;
* public infrastructure;
* shared Knowledge.

Commons require rules for:

* access;
* contribution;
* maintenance;
* consumption;
* conflict;
* stewardship.

---

# Externality

An Externality is a consequence imposed on subjects not directly represented in an Exchange.

Examples include:

* pollution;
* noise;
* congestion;
* environmental damage;
* improved infrastructure;
* public Knowledge.

Externalities MUST remain World consequences.

They MUST NOT disappear because they are outside the transaction.

---

# Public Good

A Public Good is difficult to exclude subjects from using and may support multiple users.

Examples include:

* road;
* defense;
* public Knowledge;
* clean environment;
* navigation signal.

Public goods create coordination and funding challenges.

---

# Economic Institutions

Economic Institutions define persistent rules, records, authority, and processes.

Examples include:

* Market;
* bank;
* guild;
* government treasury;
* court;
* currency issuer;
* trade association;
* insurance organization;
* cooperative.

Institutions are World Entities when they possess identity and lifecycle.

---

# Treasury

A Treasury is an institutional economic context controlling assets, claims, and obligations.

Treasury assets MUST have explicit source and authority.

---

# Cooperative

A Cooperative is a collective Entity whose members share ownership, governance, labor, or returns.

Its rules MUST be explicit.

---

# Economic Reputation

Economic decisions may consume reputation projections such as:

* reliability;
* creditworthiness;
* quality;
* delivery history;
* institutional legitimacy.

Reputation informs validation or willingness.

It does not automatically mutate ownership or prices.

---

# Economic Skills

Economic Actions may depend on:

* negotiation Knowledge;
* accounting;
* appraisal;
* logistics;
* law;
* production;
* market familiarity;
* language.

Skill affects perception and performance.

It does not define universal Value.

---

# Economic AI

Artificial agents may participate as economic subjects or controllers.

They MUST:

* possess authorized agency;
* observe permitted projections;
* submit Actions;
* follow transfer and market Rules;
* bear World consequences.

AI MUST NOT receive infinite resources or privileged market information unless explicitly authorized by application rules.

---

# Automated Markets

Automated Markets may:

* match Orders;
* calculate fees;
* settle transfers;
* publish projections;
* maintain escrow.

Automation does not make the Market authoritative beyond its defined institutional authority.

---

# Economic Events

Possible economic Events include:

```text id="eco08"
OwnershipTransferred
PossessionTransferred
CustodyTransferred
RightGranted
RightRevoked
OfferCreated
OfferModified
OfferAccepted
OfferRejected
OfferExpired
ExchangeCompleted
ExchangeFailed
ContractProposed
ContractAccepted
ContractFulfilled
ContractBreached
ObligationCreated
ObligationFulfilled
DebtCreated
DebtRepaid
DebtDefaulted
CollateralPledged
CollateralReleased
CollateralSeized
CurrencyIssued
CurrencyDestroyed
OrderPlaced
OrderMatched
OrderCancelled
AuctionStarted
BidPlaced
AuctionCompleted
ShipmentCreated
ShipmentDispatched
ShipmentDelivered
ShipmentLost
TaxAssessed
TaxPaid
TaxDefaulted
WagePaid
ServiceCompleted
MarketFounded
MarketSuspended
InstitutionInsolvent
```

Domain-specific Events are preferred.

---

# Economic Actions

Possible Actions include:

```text id="eco09"
OfferExchange
AcceptOffer
RejectOffer
CancelOffer
TransferOwnership
TransferPossession
CreateContract
FulfillObligation
IssueCurrency
DestroyCurrency
PlaceOrder
CancelOrder
PlaceBid
CreateShipment
AcceptDelivery
RequestLoan
GrantLoan
RepayDebt
PledgeCollateral
AssessTax
PayTax
HireEntity
ProvideService
```

Applications SHOULD define more precise Actions.

---

# Transaction

The term Transaction may refer to:

* a business exchange;
* a consistency boundary;
* a persistence operation.

These meanings MUST remain distinguishable.

An Economic Transaction is a coordinated domain operation.

A database transaction is an implementation mechanism.

---

# Settlement

Settlement finalizes the transfers and obligations required by an Economic Exchange.

Settlement may be:

* immediate;
* delayed;
* conditional;
* institutional;
* physical;
* ledger-based;
* partial.

Completed negotiation does not imply completed settlement.

---

# Atomic Settlement

Some Exchanges require atomic settlement.

Example:

```text id="eco10"
Ownership of Item
    exchanged for
Currency claim
```

The runtime SHOULD prevent one side from completing without the other unless the Contract explicitly allows credit or partial fulfillment.

---

# Deferred Settlement

Deferred settlement creates obligations.

Example:

Goods are delivered now.

Payment is due later.

The delivery and debt creation are separate Events.

---

# Partial Fulfillment

Contracts and Orders may support partial fulfillment.

The remaining obligation MUST remain explicit.

---

# Economic State

Conceptually, economic State may include:

```text id="eco11"
Ownership
Possession
Custody
Rights
Active Offers
Orders
Contracts
Obligations
Debts
Currencies
Ledger Claims
Markets
Shipments
Institutional Assets
Economic Projections
```

This is conceptual.

It does not imply one aggregate or database.

---

# Economic Projections

Useful projections may include:

* current holdings;
* available inventory;
* historical prices;
* active Orders;
* debts;
* obligations;
* estimated wealth;
* regional supply;
* delivery status;
* currency exchange rates;
* production costs.

Projections MUST identify scope, source, and time.

---

# Observer-Specific Economic Information

Different observers may see different:

* prices;
* Orders;
* inventories;
* Contracts;
* credit assessments;
* institutional records;
* ownership claims.

The runtime MUST enforce visibility.

Clients MUST NOT receive private economic information merely because they display a Market interface.

---

# Economic Privacy

Private economic information may include:

* account balances;
* negotiated terms;
* debt;
* private inventory;
* trade secrets;
* production cost;
* institutional reserves;
* bids.

Visibility depends on World Rules, relationships, and authority.

---

# Economic Fraud

Fraud may involve:

* false representation;
* counterfeit goods;
* hidden defects;
* forged records;
* non-delivery;
* identity deception;
* market manipulation;
* unauthorized transfer;
* false collateral.

The runtime MUST preserve authoritative facts and observer beliefs separately.

Fraud is not a special error category.

It emerges through Actions, information, and interpretation.

---

# Theft

Theft is an unauthorized transfer or control of Economic Objects under a legal or social context.

The physical Action and the institutional classification are distinct.

Example:

```text id="eco12"
Item taken from container.
```

This is a fact.

Whether it constitutes theft depends on ownership, permission, jurisdiction, and law.

---

# Seizure

Seizure is an authority-driven transfer of possession, control, or ownership.

It may be:

* legal;
* contested;
* unlawful;
* temporary;
* punitive.

Authority and jurisdiction MUST be explicit.

---

# Economic Dispute

Disputes may concern:

* ownership;
* quality;
* fulfillment;
* price;
* debt;
* fraud;
* damage;
* delivery;
* authority.

A dispute is a World process.

It MUST NOT silently overwrite historical facts.

---

# Economic Correction

Incorrect records may require correction.

Corrections MUST preserve auditability.

Possible Events include:

```text id="eco13"
OwnershipRecordCorrected
LedgerEntryReversed
ContractInterpretationRevised
PaymentMisattributionResolved
```

---

# Economic Time

Time affects:

* Contract deadlines;
* interest;
* storage;
* spoilage;
* production;
* transport;
* demand;
* currency;
* debt;
* taxation;
* market sessions;
* expectations.

Economic time MUST use World Time for World consequences.

---

# Scheduled Economic Consequences

Possible scheduled consequences include:

* debt payment due;
* Offer expiration;
* Contract deadline;
* auction close;
* shipment arrival;
* wage payment;
* tax due;
* interest accrual;
* insurance expiration.

When scheduled time arrives, current reality MUST be reevaluated.

---

# Example: Local Grain Trade

World facts:

* grain is abundant in the southern region;
* a storm blocks the northern trade route;
* the northern settlement has low grain storage.

Effects:

* southern grain remains locally inexpensive;
* northern Offers increase;
* transport becomes risky;
* carriers request higher compensation;
* historical northern prices rise.

The runtime does not set `grain_price = 20`.

It records production, inventory, route state, Offers, transport, and exchanges.

Prices emerge.

---

# Example: Barter

Ana needs a repaired plow.

Paulo needs grain.

Offer:

```text id="eco14"
Paulo repairs Ana's plow.

Ana transfers 30 units of grain.
```

The repair completes through Crafting Events.

The Contract verifies the required condition.

The grain transfer settles the Exchange.

No currency is required.

---

# Example: Credit Transaction

A merchant delivers tools to a settlement.

Payment is due in thirty World days.

Events:

```text id="eco15"
GoodsDelivered
OwnershipTransferred
DebtCreated
```

Later:

```text id="eco16"
DebtRepaid
```

or:

```text id="eco17"
DebtDefaulted
```

The original Exchange and future Obligation remain distinct.

---

# Example: Multiple Currencies

A port accepts:

* local city currency;
* foreign silver coins;
* bank ledger claims;
* grain barter.

Different participants value each differently.

A Market publishes observed exchange rates.

These rates are projections based on completed exchanges and active Offers.

No global conversion table is required.

---

# Example: Market Manipulation

An organization buys most available iron.

It then withholds supply.

World consequences:

* available Market inventory falls;
* active asking prices rise;
* producers search for new sources;
* competitors attempt imports;
* observers form reputational interpretations;
* government may investigate.

The runtime does not apply a generic manipulation debuff.

The economy responds to altered reality.

---

# Example: Shipment Loss

A Shipment of medicine travels to another settlement.

A bridge collapses.

The Shipment cannot complete its route.

Possible consequences:

* delivery obligation remains open;
* medicine may spoil;
* buyer faces shortage;
* carrier reputation changes;
* insurer receives a claim;
* alternative route demand increases.

One World Event affects multiple economic systems.

---

# Example: Public Infrastructure

A city funds a bridge through taxation.

Events include:

```text id="eco18"
TaxAssessed
TaxPaid
TreasuryAllocated
ConstructionCommissioned
BridgeCompleted
```

The bridge reduces transport time and cost.

This may alter regional trade.

Economic change emerges from topology and production.

---

# Determinism

Economic state transitions MUST be deterministic when replay is required.

Given:

* identical prior State;
* identical ordered Events;
* identical rule versions;
* identical explicit external outcomes;

the resulting economic State SHOULD match.

Derived prices and indexes MUST identify their methodology and source versions.

---

# Concurrency

Economic operations frequently involve contested resources.

The runtime MUST preserve invariants such as:

* one exclusive ownership transfer cannot complete twice;
* one currency balance cannot spend the same funds twice;
* one Order cannot be overfilled;
* one collateral object cannot support incompatible exclusive obligations;
* one shipment cannot be delivered twice.

---

# Idempotency

Retried Actions MUST NOT duplicate:

* payment;
* ownership transfer;
* currency issuance;
* debt creation;
* tax payment;
* Order placement;
* settlement;
* shipment creation.

Economic Actions SHOULD include stable request or correlation identifiers.

---

# Invariants

Examples of economic invariants include:

* exclusive ownership has at most one recognized owner;
* transferred quantities cannot exceed available quantities;
* ledger balances follow issuer rules;
* fulfilled obligations cannot be fulfilled again;
* expired Offers cannot be accepted without explicit renewal;
* currency cannot be issued without authorized issuer;
* escrow cannot release the same asset to multiple exclusive recipients.

Invariants MUST be validated within suitable consistency boundaries.

---

# Normative Requirements

The Economy Model:

* MUST treat value as contextual;
* MUST NOT define one universal price for every Economic Object;
* MUST support barter;
* MUST support multiple currencies or no currency;
* MUST represent ownership explicitly;
* MUST distinguish ownership from possession;
* MUST distinguish possession from custody;
* MUST distinguish control from ownership;
* MUST define authoritative transfer consequences;
* MUST preserve economic history through Events;
* MUST model significant obligations explicitly;
* MUST support Contracts;
* MUST support local Markets;
* MUST preserve location and logistics where economically meaningful;
* MUST preserve material and production consequences;
* MUST integrate with Crafting rather than duplicate production;
* MUST integrate with Reputation without replacing it;
* MUST integrate with EARST;
* MUST remain independent of Client representation.

Economic Exchanges:

* MUST identify participating subjects;
* MUST identify consideration;
* MUST validate authority;
* MUST validate current holdings or obligations;
* MUST prevent duplicate settlement;
* MUST preserve transfer history;
* MUST define failure and partial fulfillment behavior;
* MUST NOT rely on Client-calculated balances.

Currencies:

* MUST have explicit identity or definition;
* MUST have explicit issuance authority or source;
* MUST change only through Events;
* MUST NOT appear or disappear without World cause;
* MUST preserve issuer and unit semantics.

Markets:

* MUST have explicit scope;
* MUST preserve active Offer and Order state;
* MUST treat prices as proposals or historical outcomes;
* MUST enforce information visibility;
* MUST not imply global access.

The model SHOULD:

* support debt;
* support credit;
* support collateral;
* support escrow;
* support institutions;
* support taxation;
* support auctions;
* support logistics;
* support storage;
* support economic privacy;
* support local currencies;
* support market projections;
* support fraud and disputed claims;
* support economic history reconstruction;
* support zero-player economic processes;
* support automated agents without privilege.

The model MAY:

* support banking;
* support insurance;
* support currency exchange;
* support derivatives or future obligations;
* support regulated prices;
* support commodity currency;
* support ledger currency;
* support economic sanctions;
* support institutional accounting;
* support multiple competing ownership systems.

---

# Anti-Patterns

## Global Fixed Price

```text id="eco19"
Iron Sword Price: 100
```

Why it fails:

* location disappears;
* quality disappears;
* supply disappears;
* negotiation disappears;
* history disappears.

---

## Infinite Vendor

An NPC buys every item at a fixed price and generates unlimited currency.

Why it fails:

* supply and demand become irrelevant;
* production has guaranteed value;
* currency loses source;
* economic risk disappears.

---

## Currency From Nothing

Rewarding currency without an issuer, source, or World Event.

Why it fails:

* money supply becomes incoherent;
* inflation has no causal basis;
* historical reconstruction fails.

---

## Universal Auction House

Making every Market globally accessible with complete information and instant delivery.

Why it fails:

* topology disappears;
* logistics disappear;
* local economies disappear;
* information asymmetry disappears.

---

## Balance as Physical Reality

Representing every good only as a number in a wallet-like balance.

Why it fails:

* location;
* storage;
* quality;
* provenance;
* damage;
* possession;

all disappear.

---

## Owner Equals Holder

Assuming ownership means current possession.

Why it fails:

Loans, storage, theft, transport, custody, and delegated use become impossible to model correctly.

---

## Price Equals Value

Treating the last completed price as the object's universal worth.

Why it fails:

Value is subjective and contextual.

---

## Automatic Contract Enforcement

Completing obligations without World mechanisms.

Why it fails:

Trust, law, collateral, risk, and breach become meaningless.

---

## Reputation Equals Credit

Using one reputation score as universal lending authority.

Why it fails:

Credit is observer-specific and depends on debt, collateral, risk, and relationships.

---

## Free Logistics

Moving Economic Objects instantly between Markets.

Why it fails:

Distance, infrastructure, risk, storage, and transportation lose value.

---

## Invisible Tax Sink

Removing currency periodically without authority or Events.

Why it fails:

The World cannot explain where value went or who imposed the obligation.

---

## Client-Calculated Settlement

Allowing the Client to calculate price, balance, transfer, or completion.

Why it fails:

Server authority and consistency are violated.

---

## Economic State Without Provenance

Storing only current balances and ownership without transfer history.

Why it fails:

Disputes, auditing, reputation, and causal explanation become impossible.

---

## One Economy Per World

Assuming all participants share one Market, currency, information set, and price system.

Why it fails:

Local institutions, cultures, geography, and politics disappear.

---

# Architectural Consequences

## Prices Become Historical

The runtime records exchanges and Offers rather than declaring universal value.

---

## Geography Matters

Production, transport, storage, and Market access create regional economies.

---

## Institutions Matter

Banks, Markets, governments, guilds, and courts gain real economic roles.

---

## Trust Matters

Credit, Contracts, delivery, and cooperation depend on reputation and relationships.

---

## Production Has Consequences

Economic supply emerges from Crafting, extraction, labor, and infrastructure.

---

## Currency Becomes World State

Money has issuer, history, supply, and institutional risk.

---

## Economic Failure Is Possible

Contracts can be breached.

Banks can fail.

Shipments can be lost.

Currencies can lose acceptance.

---

## Information Has Value

Price knowledge, route information, inventory, and production plans may create advantage.

---

## Local Worlds Remain Distinct

Markets, currencies, laws, and scarcity can differ across regions.

---

## Infrastructure Shapes Economy

Roads, bridges, storage, communication, and institutions alter economic possibilities.

---

# Design Checklist

Before introducing an economic feature, answer:

1. Which Economic Subjects participate?

2. Which Economic Objects are involved?

3. Is this ownership, possession, custody, control, or another right?

4. What creates Value for each party?

5. Is the proposed price an Offer, Bid, regulated price, estimate, or historical result?

6. What consideration is exchanged?

7. Is currency required?

8. Where did the currency or Economic Object originate?

9. Which transfers must occur atomically?

10. Are there future Obligations?

11. Does the arrangement require a Contract Entity?

12. Which authority validates the transfer?

13. Which location and Market apply?

14. What information can each party observe?

15. What logistics, storage, time, or risk affect the exchange?

16. How do quality and provenance affect interpretation?

17. Which reputation projections influence the decision?

18. Which Actions and Events represent the process?

19. How are duplicate payments or transfers prevented?

20. What happens on partial fulfillment, failure, breach, or default?

21. What happens when no Players are connected?

22. Is the design introducing infinite resources, universal prices, or global information?

23. Can the current economic state be explained from authoritative history?

24. Does it preserve the Twelve Laws of Nexus?

---

# Relationship with EARST

EARST means Entity, Action, Resolution, State, and Time (`adrs/ADR-0001_CANONICAL_EARST_SEMANTICS.md`).

Event is not a separate EARST letter. Accepted Events are produced by Resolution and materialized into State through Reducers.

The Economy Model follows the EARST Execution Model.

```text id="eco20"
Entity
    owns, owes, produces, offers, transports, or exchanges

Action
    requests an economic change

Resolution
    evaluates authorization and domain validity

Event
    records accepted transfer, agreement, production, payment, or breach

State
    materializes ownership, Contracts, Orders, debts, Markets, and balances

Time
    governs deadlines, transport, storage, interest, scarcity, and expectation
```

Value is interpreted.

Actions are requested.

Events are factual.

Economic State changes only through accepted Events.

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
* `010_CRAFTING.md`

This document establishes the foundation for:

* `012_EVENTS.md`
* `013_NETWORK_PROTOCOL.md`
* `014_PERSISTENCE.md`
* `015_AI.md`
* `016_CLIENTS.md`
* `017_SECURITY.md`
* `018_TESTING.md`

---

# Final Statement

The Nexus Runtime does not decide what things are worth.

It records what exists.

It records who controls it.

It records what was produced.

It records what was promised.

It records what was delivered.

It records what was lost.

From those facts, inhabitants create economies.

A road may create a Market.

A drought may create scarcity.

A promise may create credit.

A betrayal may destroy it.

Currency may facilitate exchange.

It does not create value by itself.

Value emerges because something is needed, difficult to obtain, costly to produce, risky to transport, trusted by others, or meaningful to those who live in the World.
