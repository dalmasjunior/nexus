# Nexus Philosophy

> **"Simulate worlds. Never script stories."**

---

- Project: Nexus
- Document: 000_PHILOSOPHY
- Status: Draft
- Version: 1.1
- Last Updated: 2026-07-14

---

# Abstract

Nexus is a runtime for persistent emergent worlds.

It is not a game.

It is not an MMORPG engine.

It is not a MUD server.

Games are applications built on top of Nexus.

The responsibility of Nexus is not to create entertainment.

Its responsibility is to simulate coherent worlds whose inhabitants naturally create stories.

Living World is the first application built on top of Nexus.

The architecture of Nexus must remain generic enough to support entirely different kinds of persistent worlds.

---

# Why Nexus Exists

Modern multiplayer games are largely content-driven.

Developers write quests.

Developers define classes.

Developers create progression.

Players consume that content.

Eventually the content ends.

Nexus rejects this philosophy.

Instead of creating stories for players, Nexus creates worlds capable of generating stories indefinitely.

Content is finite.

Systems are infinite.

The purpose of Nexus is to maximize the amount of meaningful interaction produced by a minimal set of rules.

---

# World First

Traditional games place the player at the center of reality.

NPCs wait.

Events wait.

Bosses wait.

Entire kingdoms wait.

Nothing exists unless the player is nearby.

Nexus considers this fundamentally wrong.

The world exists independently of every player.

Players are temporary visitors.

The world existed before they arrived.

The world continues after they leave.

The player is important.

The world is essential.

---

# Emergence Over Scripts

Nexus should never attempt to script interesting situations.

Instead, it should define consistent systems capable of producing unexpected situations.

Example:

Wrong:

A quest asks players to repair a bridge.

Correct:

A river blocks movement.

A bridge can be built.

Players may decide to build it.

Or not.

The engine never chooses outcomes.

Players do.

---

# Identity Is Earned

Identity is never selected.

There are no classes.

No predefined professions.

No permanent archetypes.

Players begin with equivalent potential.

Their behavior defines their identity.

The world observes actions.

The world remembers actions.

Eventually the world begins describing players differently.

Identity is recognition.

Not configuration.

---

# Knowledge Is More Valuable Than Experience

Nexus rejects traditional level systems.

Knowledge should unlock possibilities.

Practice should improve mastery.

Experience points are numbers.

Knowledge changes decisions.

Progression should primarily affect:

- perception
- efficiency
- precision
- quality
- understanding

Never simply increase statistics.

---

# Reputation Is More Valuable Than Power

Power disappears.

Reputation remains.

Objects remember their creators.

Buildings remember their builders.

Communities remember their heroes.

Communities remember their traitors.

The world itself remembers.

The strongest player should not necessarily become the most important player.

---

# Persistence Is Sacred

Persistence is one of the defining characteristics of Nexus.

Nothing important should cease to exist because no player is watching.

The world continues evolving.

Weather changes.

Resources regenerate.

Communities evolve.

Economies fluctuate.

Time never stops.

Persistence should be considered a design constraint, not an optional feature.

---

# Systems Before Content

Whenever a new feature is proposed, the following question must be answered:

Does this introduce a reusable system?

Or merely more content?

Systems create exponential possibilities.

Content creates exponential maintenance.

Nexus always prefers systems.

---

# Multiplayer Is The Default

Every subsystem must assume multiple simultaneous participants.

Single-player mode exists exclusively for development and testing.

The engine should never contain logic that only works because a single player exists.

---

# Headless By Nature

Nexus has no concept of graphics.

No concept of cameras.

No concept of sprites.

No concept of animation.

Rendering belongs entirely to clients.

The runtime understands only:

- entities
- components
- actions
- events
- world state

Everything else is representation.

---

# The Server Is Reality

Clients never decide.

Clients never validate.

Clients never own game rules.

Clients send intentions.

The server evaluates reality.

The server produces events.

The server owns truth.

---

# Simplicity Enables Evolution

Complexity should emerge from composition.

Never from clever abstractions.

Never from inheritance chains.

Never from hidden behavior.

Every subsystem should remain understandable in isolation.

Simple systems survive longer.

---

# What Nexus Is Not

Nexus is not:

- a rendering engine
- a game engine
- a physics engine
- an MMORPG framework
- a scripting platform
- a collection of gameplay mechanics

Those belong to applications built on top of the runtime.

---

# Architectural Test

Every architectural decision should answer four questions.

1. Does this make the world feel more alive?

2. Does this increase meaningful interaction between players?

3. Does this create reusable systems instead of scripted content?

4. Does this preserve world persistence?

If the answer to every question is "no", the proposal should not exist.

---

# The Twelve Laws of Nexus

The following laws are the constitutional principles of the project.

Every feature, ADR, Pull Request and architectural decision must reinforce at least one of these laws.

Any proposal that violates one or more laws requires explicit architectural justification.

## I. The World Comes First

Players exist inside the world.

The world never exists for the players.

---

## II. Identity Must Be Earned

Identity emerges from behavior.

It is never selected from a menu.

---

## III. Everything That Exists Independently Is an Entity

Everything that exists independently within World Reality is represented as an Entity.

Concepts without independent identity are Values or composition.

Nothing that exists independently receives special treatment outside this model.

---

## IV. Everything Happens Through Events

Authoritative World State changes only through accepted Events.

Events are the language of accepted Reality.

Ordinary rejected Actions produce Action Results; they become Events only when the attempt itself becomes a World fact.

---

## V. Persistence Is Sacred

The world continues existing regardless of player presence.

Time never pauses.

---

## VI. Systems Outlive Content

Reusable systems are always preferred over handcrafted content.

---

## VII. Knowledge Is Better Than Levels

Understanding should unlock possibilities.

Not arbitrary numbers.

---

## VIII. Reputation Is Better Than Power

The world should remember actions more strongly than statistics.

---

## IX. Clients Observe. Servers Decide.

Clients visualize.

Servers simulate.

Truth exists only on the server.

---

## X. Worlds Must Emerge

Interesting situations should arise naturally from interacting systems.

Never from scripted sequences.

---

## XI. Simplicity Enables Evolution

Simple systems compose.

Complex systems collapse.

Always choose simplicity.

---

## XII. Every Feature Must Create Stories

Features should increase the number of meaningful stories players can experience.

Never merely increase the amount of content.

---

# Final Statement

Nexus does not attempt to simulate players.

Nexus simulates worlds.

Players simply happen to live inside them.

If the world is coherent, stories will emerge naturally.

Those stories belong to the players.

Not to the engine.