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
            print_help();
            CommandOutcome::Continue
        }
        "look" | "status" | "l" => {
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
                    println!("cannot go there: {reason}");
                }
                Err(error) => println!("move failed: {error}"),
            }
            CommandOutcome::Continue
        }
        "harvest" => {
            report_simple(session.harvest(), "harvested wood", "cannot harvest");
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
            report_simple(
                session.build_shelter(),
                "started shelter build",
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

fn print_help() {
    println!("commands:");
    println!("  look            request a projection from the World host");
    println!("  sync            resynchronize subscription from current cursor");
    println!("  go <place>      submit a movement Action (village | forest)");
    println!("  harvest         gather wood from a Tree here");
    println!("  learn           acquire shelter recipe Knowledge");
    println!("  build           start a timed shelter Crafting Process");
    println!("  cancel-build    interrupt the Process (materials stay consumed)");
    println!("  teach <id>      teach shelter recipe to another Entity");
    println!("  observe         watch an active build for Knowledge only");
    println!("  resolve <id>    resolve a previously submitted Action outcome");
    println!("  help            show this help");
    println!("  quit            disconnect the Client");
}
