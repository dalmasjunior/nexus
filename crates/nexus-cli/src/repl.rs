//! Interactive terminal UI over a remote World Session.

use std::io::{self, Write};

use nexus_protocol::ActionOutcome;

use crate::client::ClientSession;

/// Runs the interactive Client loop until quit.
pub fn run(session: &mut ClientSession) {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    loop {
        print!("> ");
        let _ = stdout.flush();

        let mut line = String::new();
        if stdin.read_line(&mut line).expect("read stdin") == 0 {
            println!();
            break;
        }

        let command = line.trim();
        if command.is_empty() {
            continue;
        }

        match handle_command(session, command) {
            CommandOutcome::Continue => {}
            CommandOutcome::Quit => break,
        }
    }

    let _ = session.close();
    println!("Client disconnected. The World host continues independently.");
}

enum CommandOutcome {
    Continue,
    Quit,
}

#[allow(clippy::too_many_lines)]
fn handle_command(session: &mut ClientSession, command: &str) -> CommandOutcome {
    let mut parts = command.split_whitespace();
    let Some(verb) = parts.next() else {
        return CommandOutcome::Continue;
    };

    match verb.to_ascii_lowercase().as_str() {
        "help" | "?" => {
            if let Some(topic) = parts.next() {
                print_help_topic(topic);
            } else {
                print_help();
            }
            CommandOutcome::Continue
        }
        "whoami" => {
            println!("{}", session.whoami());
            CommandOutcome::Continue
        }
        "status" => {
            println!("{}", session.whoami());
            println!(
                "credential={}",
                if session.resumed() { "resumed" } else { "new" }
            );
            match session.look() {
                Ok(text) => println!("{text}"),
                Err(error) => println!("status look failed: {error}"),
            }
            CommandOutcome::Continue
        }
        "map" => {
            match session.look() {
                Ok(text) => print_map_from_projection(text),
                Err(error) => println!("map failed: {error}"),
            }
            CommandOutcome::Continue
        }
        "look" | "l" => {
            match session.look() {
                Ok(text) => println!("{text}"),
                Err(error) => println!("look failed: {error}"),
            }
            CommandOutcome::Continue
        }
        "sync" | "subscribe" => {
            match session.subscribe(Some(session.last_revision())) {
                Ok(cursor) => {
                    println!(
                        "subscribed (observer {:?}, player {:?}, cursor {cursor})",
                        session.observer_id(),
                        session.player_id()
                    );
                    if let Some(text) = session.last_projection() {
                        println!("{text}");
                    }
                }
                Err(error) => println!("sync failed: {error}"),
            }
            CommandOutcome::Continue
        }
        "resolve" => {
            let Some(action_id) = parts.next().and_then(|value| value.parse::<u64>().ok()) else {
                println!("usage: resolve <action_id>");
                return CommandOutcome::Continue;
            };
            match session.resolve_action(action_id) {
                Ok(ActionOutcome::Accepted) => println!("action {action_id}: accepted"),
                Ok(ActionOutcome::Duplicate) => println!("action {action_id}: duplicate"),
                Ok(ActionOutcome::Rejected { reason }) => {
                    println!("action {action_id}: rejected ({reason})");
                }
                Err(error) => println!("resolve failed: {error}"),
            }
            CommandOutcome::Continue
        }
        "go" | "move" => {
            let Some(destination) = parts.next() else {
                println!("usage: go <village|forest>");
                return CommandOutcome::Continue;
            };
            match session.go(destination) {
                Ok(ActionOutcome::Accepted) => {
                    println!("You travel to {destination}.");
                    if let Some(text) = session.last_projection() {
                        println!("{text}");
                    }
                }
                Ok(ActionOutcome::Duplicate) => {
                    println!("that action was already processed");
                }
                Ok(ActionOutcome::Rejected { reason }) => {
                    if reason.contains("stale revision") {
                        println!("cannot go there: stale revision (try `look` then `go` again)");
                    } else {
                        println!("cannot go there: {reason}");
                    }
                }
                Err(error) => println!("move failed: {error}"),
            }
            CommandOutcome::Continue
        }
        "harvest" => {
            let tree_id = match parts.next() {
                None => None,
                Some(value) if value.eq_ignore_ascii_case("tree") => None,
                Some(value) => {
                    if let Ok(id) = value.parse::<u64>() {
                        Some(id)
                    } else {
                        println!("usage: harvest [<tree_entity_id>]");
                        return CommandOutcome::Continue;
                    }
                }
            };
            let result = session.harvest(tree_id);
            report_timed_process(
                session,
                result,
                "harvesting",
                "started harvest",
                "harvest complete",
                "cannot harvest",
            );
            CommandOutcome::Continue
        }
        "cancel-harvest" => {
            report_simple(
                session.cancel_harvest(),
                "cancelled harvest",
                "cannot cancel harvest",
            );
            CommandOutcome::Continue
        }
        "learn" => {
            report_simple(
                session.learn_shelter(),
                "learned shelter recipe",
                "cannot learn",
            );
            CommandOutcome::Continue
        }
        "build" => {
            let result = session.build_shelter();
            report_timed_process(
                session,
                result,
                "building",
                "started shelter build",
                "shelter build complete",
                "cannot build",
            );
            CommandOutcome::Continue
        }
        "cancel-build" => {
            report_simple(
                session.cancel_build(),
                "cancelled shelter build",
                "cannot cancel",
            );
            CommandOutcome::Continue
        }
        "teach" => {
            let Some(learner_id) = parts.next().and_then(|value| value.parse::<u64>().ok()) else {
                println!("usage: teach <learner_entity_id>");
                return CommandOutcome::Continue;
            };
            report_simple(session.teach(learner_id), "taught recipe", "cannot teach");
            CommandOutcome::Continue
        }
        "observe" => {
            report_simple(
                session.observe_build(),
                "observed build (knowledge only)",
                "cannot observe",
            );
            CommandOutcome::Continue
        }
        "offer" => {
            report_simple(
                session.offer_wood(),
                "posted wood offer at village market",
                "cannot offer",
            );
            CommandOutcome::Continue
        }
        "accept" => {
            let Some(offer_id) = parts.next().and_then(|value| value.parse::<u64>().ok()) else {
                println!("usage: accept <offer_id> [deferred]");
                return CommandOutcome::Continue;
            };
            let deferred = parts
                .next()
                .is_some_and(|value| value.eq_ignore_ascii_case("deferred"));
            report_simple(
                session.accept_offer(offer_id, deferred),
                if deferred {
                    "accepted offer with deferred debt"
                } else {
                    "accepted offer"
                },
                "cannot accept",
            );
            CommandOutcome::Continue
        }
        "cancel-offer" => {
            let Some(offer_id) = parts.next().and_then(|value| value.parse::<u64>().ok()) else {
                println!("usage: cancel-offer <offer_id>");
                return CommandOutcome::Continue;
            };
            report_simple(
                session.cancel_offer(offer_id),
                "cancelled offer",
                "cannot cancel offer",
            );
            CommandOutcome::Continue
        }
        "repay" => {
            let Some(debt_id) = parts.next().and_then(|value| value.parse::<u64>().ok()) else {
                println!("usage: repay <debt_id>");
                return CommandOutcome::Continue;
            };
            report_simple(session.repay_debt(debt_id), "repaid debt", "cannot repay");
            CommandOutcome::Continue
        }
        "strike" => {
            let Some(target_id) = parts.next().and_then(|value| value.parse::<u64>().ok()) else {
                println!("usage: strike <entity_id>");
                return CommandOutcome::Continue;
            };
            report_simple(session.strike(target_id), "struck target", "cannot strike");
            CommandOutcome::Continue
        }
        "fight" => {
            let Some(target_id) = parts.next().and_then(|value| value.parse::<u64>().ok()) else {
                println!("usage: fight <entity_id>");
                return CommandOutcome::Continue;
            };
            match session.fight(target_id) {
                Ok(outcomes) => {
                    let hits = outcomes
                        .iter()
                        .filter(|outcome| {
                            matches!(outcome, ActionOutcome::Accepted | ActionOutcome::Duplicate)
                        })
                        .count();
                    println!("fight finished after {hits} hit(s).");
                    if let Some(text) = session.last_projection() {
                        println!("{text}");
                    }
                }
                Err(error) => println!("cannot fight: {error}"),
            }
            CommandOutcome::Continue
        }
        "quit" | "exit" | "q" => CommandOutcome::Quit,
        "events" => {
            println!("event history is owned by the World host; Clients receive projections only");
            CommandOutcome::Continue
        }
        other => {
            println!("unknown command: {other}. Type `help`.");
            CommandOutcome::Continue
        }
    }
}

fn report_simple(result: std::io::Result<ActionOutcome>, accepted: &str, rejected_prefix: &str) {
    match result {
        Ok(ActionOutcome::Accepted) => {
            println!("{accepted}.");
        }
        Ok(ActionOutcome::Duplicate) => println!("that action was already processed"),
        Ok(ActionOutcome::Rejected { reason }) => {
            println!("{rejected_prefix}: {reason}");
        }
        Err(error) => println!("{rejected_prefix}: {error}"),
    }
}

fn report_timed_process(
    session: &mut ClientSession,
    result: std::io::Result<ActionOutcome>,
    process_marker: &str,
    started: &str,
    finished: &str,
    rejected_prefix: &str,
) {
    match result {
        Ok(ActionOutcome::Accepted | ActionOutcome::Duplicate) => {
            println!("{started}.");
            println!("waiting for World Time…");
            match session.wait_until_process_absent(process_marker) {
                Ok(true) => {
                    println!("{finished}.");
                    if let Some(text) = session.last_projection() {
                        println!("{text}");
                    }
                }
                Ok(false) => {
                    println!("still in progress; type `look` to check.");
                }
                Err(error) => println!("wait failed: {error}"),
            }
        }
        Ok(ActionOutcome::Rejected { reason }) => {
            println!("{rejected_prefix}: {reason}");
        }
        Err(error) => println!("{rejected_prefix}: {error}"),
    }
}

fn print_help() {
    println!("commands:");
    println!("  look            request a projection from the World host");
    println!("  status          whoami + look");
    println!("  map             list Boundaries visible in the current Lens");
    println!("  sync            resynchronize subscription from current cursor");
    println!("  go <place>      submit a movement Action (village | forest)");
    println!("  harvest [id]    start timed harvest (unique Tree, or by Entity id)");
    println!("  cancel-harvest  interrupt harvest (Tree remains)");
    println!("  learn           acquire shelter recipe Knowledge");
    println!("  build           start a timed shelter Crafting Process");
    println!("  cancel-build    interrupt the Process (materials stay consumed)");
    println!("  teach <id>      teach shelter recipe to another Entity");
    println!("  observe         watch an active build for Knowledge only");
    println!("  offer           post carried wood as a village Market Offer");
    println!("  accept <id> [deferred]  accept a Market Offer");
    println!("  cancel-offer <id>       cancel your open Offer");
    println!("  repay <id>      repay an outstanding Debt");
    println!("  strike <id>     attack a Creature once (same Boundary)");
    println!("  fight <id>      paced strikes (~1 tick apart) until gone or rejected");
    println!("  resolve <id>    resolve a previously submitted Action outcome");
    println!("  whoami          show player/observer ids (never the resume token)");
    println!("  help [command]  show this help or one command");
    println!("  quit            disconnect the Client");
}

fn print_help_topic(topic: &str) {
    match topic.to_ascii_lowercase().as_str() {
        "go" => {
            println!("go <village|forest>");
            println!("  example: go forest");
            println!("  rejects with stale revision if State moved; type look and retry");
        }
        "harvest" => {
            println!("harvest [tree_id]");
            println!("  example: harvest");
            println!("  example: harvest 3");
            println!("  if multiple Trees share your Boundary, id is required");
        }
        "look" | "status" | "map" | "whoami" => {
            println!("{topic}: observation only; does not submit Actions");
        }
        "help" => print_help(),
        other => println!("no detailed help for `{other}`; type `help`"),
    }
}

fn print_map_from_projection(text: &str) {
    let mut found = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("boundaries:") || trimmed.starts_with("boundary:") {
            println!("{trimmed}");
            found = true;
            continue;
        }
        if found && (trimmed.starts_with('-') || trimmed.contains('↔') || trimmed.contains("<->"))
        {
            println!("{trimmed}");
        }
    }
    if !found {
        // Fallback: print lines that look like place names from Lens.
        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.contains("village") || trimmed.contains("forest") {
                println!("{trimmed}");
                found = true;
            }
        }
    }
    if !found {
        println!("no Boundary summary in Lens; try `look`");
    }
}
