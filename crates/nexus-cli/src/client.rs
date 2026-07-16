//! Network Client session for the Nexus observer protocol.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::thread;
use std::time::{Duration, Instant};

use nexus_protocol::{
    ActionOutcome, ClientAction, ClientMessage, PROTOCOL_VERSION, QueryResultBody, ServerMessage,
    decode_line, encode_line,
};

/// How long the Client waits for a timed Process to settle via World Time.
const TIMED_PROCESS_WAIT: Duration = Duration::from_secs(12);
const TIMED_PROCESS_POLL: Duration = Duration::from_millis(250);

/// Connected Client session against an authoritative World host.
pub struct ClientSession {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
    next_action_id: u64,
    next_query_id: u64,
    next_subscription_id: u64,
    observer_id: Option<u64>,
    player_id: Option<u64>,
    last_revision: u64,
    last_projection: Option<String>,
}

impl ClientSession {
    /// Connects to a World host.
    pub fn connect(address: &str) -> std::io::Result<Self> {
        let stream = TcpStream::connect(address)?;
        let writer = stream.try_clone()?;
        Ok(Self {
            reader: BufReader::new(stream),
            writer,
            next_action_id: 1,
            next_query_id: 1,
            next_subscription_id: 1,
            observer_id: None,
            player_id: None,
            last_revision: 0,
            last_projection: None,
        })
    }

    /// Performs Hello + SessionOpen and stores the initial projection.
    pub fn handshake(&mut self, client_name: &str) -> std::io::Result<()> {
        self.handshake_resume(client_name, None, None)
    }

    /// Handshake that may resume durable Observer and Player identities.
    pub fn handshake_resume(
        &mut self,
        client_name: &str,
        observer_id: Option<u64>,
        player_id: Option<u64>,
    ) -> std::io::Result<()> {
        self.send(&ClientMessage::Hello {
            protocol_version: PROTOCOL_VERSION,
        })?;
        match self.recv()? {
            ServerMessage::HelloAck { .. } => {}
            ServerMessage::Error { message } => {
                return Err(std::io::Error::other(message));
            }
            other => {
                return Err(std::io::Error::other(format!(
                    "unexpected hello response: {other:?}"
                )));
            }
        }

        self.send(&ClientMessage::SessionOpen {
            client_name: client_name.into(),
            observer_id,
            player_id,
        })?;
        match self.recv()? {
            ServerMessage::SessionOpened {
                observer_id: assigned_observer,
                player_id: assigned_player,
                ..
            } => {
                self.observer_id = Some(assigned_observer);
                self.player_id = Some(assigned_player);
            }
            ServerMessage::Error { message } => {
                return Err(std::io::Error::other(message));
            }
            other => {
                return Err(std::io::Error::other(format!(
                    "unexpected session response: {other:?}"
                )));
            }
        }

        self.await_projection()?;
        Ok(())
    }

    /// Returns the durable Observer identity for this Session.
    #[must_use]
    pub const fn observer_id(&self) -> Option<u64> {
        self.observer_id
    }

    /// Returns the durable Player identity for this Session.
    #[must_use]
    pub const fn player_id(&self) -> Option<u64> {
        self.player_id
    }

    /// Returns the latest projection text.
    #[must_use]
    pub fn last_projection(&self) -> Option<&str> {
        self.last_projection.as_deref()
    }

    /// Returns the latest projection revision cursor.
    #[must_use]
    pub const fn last_revision(&self) -> u64 {
        self.last_revision
    }

    /// Requests a fresh projection through `query.execute`.
    pub fn look(&mut self) -> std::io::Result<&str> {
        let query_id = self.next_query_id;
        self.next_query_id += 1;
        self.send(&ClientMessage::QueryExecute {
            query_id,
            query: "look".into(),
            action_id: None,
        })?;
        match self.recv()? {
            ServerMessage::QueryResult {
                query_id: response_id,
                result: QueryResultBody::Projection { revision, text },
            } if response_id == query_id => {
                self.last_revision = revision;
                self.last_projection = Some(text);
            }
            ServerMessage::Error { message } => return Err(std::io::Error::other(message)),
            other => {
                return Err(std::io::Error::other(format!(
                    "unexpected look response: {other:?}"
                )));
            }
        }
        Ok(self.last_projection.as_deref().unwrap_or(""))
    }

    /// Creates a subscription and resynchronizes from an optional cursor.
    pub fn subscribe(&mut self, cursor: Option<u64>) -> std::io::Result<u64> {
        let subscription_id = self.next_subscription_id;
        self.next_subscription_id += 1;
        self.send(&ClientMessage::SubscriptionCreate {
            subscription_id,
            cursor,
        })?;
        let created_cursor = match self.recv()? {
            ServerMessage::SubscriptionCreated {
                subscription_id: response_id,
                cursor,
            } if response_id == subscription_id => cursor,
            ServerMessage::Error { message } => return Err(std::io::Error::other(message)),
            other => {
                return Err(std::io::Error::other(format!(
                    "unexpected subscription response: {other:?}"
                )));
            }
        };
        let needs_projection = cursor.is_none_or(|value| value < created_cursor);
        if needs_projection {
            self.await_projection()?;
        }
        Ok(created_cursor)
    }

    /// Submits a movement intention by Boundary name.
    ///
    /// Refreshes the projection cursor first: the host World Time ticker can
    /// advance State revision while the Client is idle, which would otherwise
    /// reject Move as a stale optimistic concurrency check.
    pub fn go(&mut self, destination: &str) -> std::io::Result<ActionOutcome> {
        let _ = self.look()?;
        self.submit_action(ClientAction::Move {
            to_boundary: destination.into(),
            expected_revision: self.last_revision,
        })
    }

    /// Harvests a Tree in the current Boundary (timed Process).
    ///
    /// When `tree_id` is `None`, the host selects the unique Tree in the Boundary.
    pub fn harvest(&mut self, tree_id: Option<u64>) -> std::io::Result<ActionOutcome> {
        self.submit_action(ClientAction::HarvestTree { tree_id })
    }

    /// Cancels an in-progress harvest Process.
    pub fn cancel_harvest(&mut self) -> std::io::Result<ActionOutcome> {
        self.submit_action(ClientAction::CancelHarvestProcess)
    }

    /// Learns the hardcoded shelter Recipe.
    pub fn learn_shelter(&mut self) -> std::io::Result<ActionOutcome> {
        self.submit_action(ClientAction::LearnShelterRecipe)
    }

    /// Starts a shelter build Process from carried wood.
    pub fn build_shelter(&mut self) -> std::io::Result<ActionOutcome> {
        self.submit_action(ClientAction::StartBuildShelter)
    }

    /// Polls projections until a Process containing `marker` appears and then leaves the Lens.
    ///
    /// Returns `true` when the Process settled; `false` on timeout while still active.
    pub fn wait_until_process_absent(&mut self, marker: &str) -> std::io::Result<bool> {
        let deadline = Instant::now() + TIMED_PROCESS_WAIT;
        let saw_cached = self
            .last_projection
            .as_deref()
            .is_some_and(|text| process_section_contains(text, marker));
        if !saw_cached {
            loop {
                if Instant::now() >= deadline {
                    // Accepted Action never showed the Process — treat as already settled.
                    return Ok(true);
                }
                let text = self.look()?;
                if process_section_contains(text, marker) {
                    break;
                }
                thread::sleep(TIMED_PROCESS_POLL);
            }
        }

        loop {
            let text = self.look()?;
            if !process_section_contains(text, marker) {
                return Ok(true);
            }
            if Instant::now() >= deadline {
                return Ok(false);
            }
            thread::sleep(TIMED_PROCESS_POLL);
        }
    }

    /// Cancels an in-progress shelter build Process.
    pub fn cancel_build(&mut self) -> std::io::Result<ActionOutcome> {
        self.submit_action(ClientAction::CancelCraftingProcess)
    }

    /// Teaches shelter Recipe Knowledge to another Entity.
    pub fn teach(&mut self, learner_id: u64) -> std::io::Result<ActionOutcome> {
        self.submit_action(ClientAction::TeachShelterRecipe { learner_id })
    }

    /// Observes an active build for Knowledge only.
    pub fn observe_build(&mut self) -> std::io::Result<ActionOutcome> {
        self.submit_action(ClientAction::ObserveShelterBuild)
    }

    /// Creates a village Market Offer for carried wood.
    pub fn offer_wood(&mut self) -> std::io::Result<ActionOutcome> {
        self.submit_action(ClientAction::CreateBarterOffer)
    }

    /// Accepts a Market Offer, optionally deferring payment.
    pub fn accept_offer(
        &mut self,
        offer_id: u64,
        deferred: bool,
    ) -> std::io::Result<ActionOutcome> {
        self.submit_action(ClientAction::AcceptOffer { offer_id, deferred })
    }

    /// Cancels an open Market Offer.
    pub fn cancel_offer(&mut self, offer_id: u64) -> std::io::Result<ActionOutcome> {
        self.submit_action(ClientAction::CancelOffer { offer_id })
    }

    /// Repays an outstanding Debt.
    pub fn repay_debt(&mut self, debt_id: u64) -> std::io::Result<ActionOutcome> {
        self.submit_action(ClientAction::RepayDebt { debt_id })
    }

    /// Attacks a target Entity in the same Boundary (C1 combat).
    pub fn strike(&mut self, target_id: u64) -> std::io::Result<ActionOutcome> {
        self.submit_action(ClientAction::Attack { target_id })
    }

    /// Repeatedly strikes a target until it is gone or an Attack is rejected.
    ///
    /// Paces blows to roughly one World tick so combat is readable against the
    /// host ticker (default `NEXUS_TICK_MS=1000`), instead of dumping hits instantly.
    pub fn fight(&mut self, target_id: u64) -> std::io::Result<Vec<ActionOutcome>> {
        /// Slightly longer than one default host tick.
        const FIGHT_STRIKE_GAP: Duration = Duration::from_millis(1_100);
        let mut outcomes = Vec::new();
        for hit in 1_u32..=8 {
            let outcome = self.strike(target_id)?;
            let done = matches!(&outcome, ActionOutcome::Rejected { .. });
            outcomes.push(outcome);
            if done {
                break;
            }
            // Refresh Lens so the Client sees health / despawn between blows.
            let _ = self.look()?;
            if let Some(text) = self.last_projection() {
                if !text.contains(&format!("#{target_id}")) {
                    break;
                }
                if let Some(line) = text
                    .lines()
                    .find(|line| line.contains(&format!("#{target_id}")))
                {
                    println!("hit {hit}: {line}");
                }
            }
            thread::sleep(FIGHT_STRIKE_GAP);
        }
        Ok(outcomes)
    }

    fn submit_action(&mut self, action: ClientAction) -> std::io::Result<ActionOutcome> {
        let action_id = self.next_action_id;
        self.next_action_id += 1;
        self.send(&ClientMessage::ActionSubmit { action_id, action })?;

        let outcome = loop {
            match self.recv()? {
                ServerMessage::ActionResult {
                    action_id: response_id,
                    outcome,
                } if response_id == action_id => break outcome,
                ServerMessage::ProjectionSnapshot { revision, text, .. } => {
                    self.last_revision = revision;
                    self.last_projection = Some(text);
                }
                ServerMessage::ProjectionDelta {
                    to_revision, text, ..
                } => {
                    self.last_revision = to_revision;
                    self.last_projection = Some(text);
                }
                ServerMessage::Error { message } => {
                    return Err(std::io::Error::other(message));
                }
                other => {
                    return Err(std::io::Error::other(format!(
                        "unexpected action response: {other:?}"
                    )));
                }
            }
        };

        if matches!(outcome, ActionOutcome::Accepted | ActionOutcome::Duplicate) {
            let _ = self.try_absorb_projection();
        }
        Ok(outcome)
    }

    /// Resolves a potentially lost Action response.
    pub fn resolve_action(&mut self, action_id: u64) -> std::io::Result<ActionOutcome> {
        self.send(&ClientMessage::ActionResolve { action_id })?;
        match self.recv()? {
            ServerMessage::ActionResult {
                action_id: response_id,
                outcome,
            } if response_id == action_id => Ok(outcome),
            ServerMessage::Error { message } => Err(std::io::Error::other(message)),
            other => Err(std::io::Error::other(format!(
                "unexpected resolve response: {other:?}"
            ))),
        }
    }

    /// Closes the Session politely.
    pub fn close(&mut self) -> std::io::Result<()> {
        self.send(&ClientMessage::SessionClose)
    }

    fn await_projection(&mut self) -> std::io::Result<()> {
        match self.recv()? {
            ServerMessage::ProjectionSnapshot { revision, text, .. } => {
                self.last_revision = revision;
                self.last_projection = Some(text);
                Ok(())
            }
            ServerMessage::ProjectionDelta {
                to_revision, text, ..
            } => {
                self.last_revision = to_revision;
                self.last_projection = Some(text);
                Ok(())
            }
            ServerMessage::Error { message } => Err(std::io::Error::other(message)),
            other => Err(std::io::Error::other(format!(
                "expected projection, got {other:?}"
            ))),
        }
    }

    fn try_absorb_projection(&mut self) -> std::io::Result<()> {
        // Non-blocking style is unavailable on BufReader; rely on host sending projection next.
        self.await_projection()
    }

    fn send(&mut self, message: &ClientMessage) -> std::io::Result<()> {
        let line = encode_line(message).map_err(std::io::Error::other)?;
        self.writer.write_all(line.as_bytes())?;
        self.writer.flush()
    }

    fn recv(&mut self) -> std::io::Result<ServerMessage> {
        let mut line = String::new();
        let read = self.reader.read_line(&mut line)?;
        if read == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "world host closed the connection",
            ));
        }
        decode_line(&line).map_err(std::io::Error::other)
    }
}

fn process_section_contains(text: &str, marker: &str) -> bool {
    let mut in_processes = false;
    for line in text.lines() {
        if line == "processes:" {
            in_processes = true;
            continue;
        }
        if !in_processes {
            continue;
        }
        if !(line.starts_with("  - ") || line.starts_with("    ")) {
            break;
        }
        if line.contains(marker) {
            return true;
        }
    }
    false
}
