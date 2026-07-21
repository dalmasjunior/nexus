//! Living World Test laboratory CLI (Horizon V / M20).
//!
//! Usage:
//!   nexus-lwt seed
//!   nexus-lwt tick [--count N]
//!   nexus-lwt verify
//!   nexus-lwt run [--profile smoke|alpha|soak] [--count N]

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use nexus_testing::living_world_test::{
    DEFAULT_TICK_COUNT, LabProfile, data_dir_from_env, run_lab_profile, seed_lab, tick_lab,
    verify_lab,
};

fn main() -> ExitCode {
    let mut args = env::args().skip(1).collect::<Vec<_>>();
    if args.is_empty() {
        print_usage();
        return ExitCode::from(2);
    }
    let command = args.remove(0);
    let data_dir = data_dir_from_env();
    match command.as_str() {
        "seed" => match seed_lab(&data_dir) {
            Ok(()) => {
                println!("seeded lab at {}", data_dir.display());
                ExitCode::SUCCESS
            }
            Err(error) => fail(&error),
        },
        "tick" => {
            let count = parse_count(&args).unwrap_or(DEFAULT_TICK_COUNT);
            match tick_lab(&data_dir, count) {
                Ok(advanced) => {
                    println!("advanced {advanced} tick(s) in {}", data_dir.display());
                    ExitCode::SUCCESS
                }
                Err(error) => fail(&error),
            }
        }
        "verify" => match verify_lab(&data_dir, 0) {
            Ok(report) => {
                println!(
                    "verify ok events={} hash={}",
                    report.event_count, report.state_hash
                );
                ExitCode::SUCCESS
            }
            Err(error) => fail(&error),
        },
        "run" => {
            let profile = parse_profile(&args).unwrap_or(LabProfile::Smoke);
            let count = parse_count(&args).unwrap_or_else(|| profile.tick_count());
            let report_path = env::var("NEXUS_LWT_REPORT").map_or_else(
                |_| PathBuf::from("target/living-world-test/lab-report.json"),
                PathBuf::from,
            );
            match run_lab_profile(&data_dir, count, &report_path, profile.as_str()) {
                Ok(report) => {
                    println!(
                        "lab run ok profile={} ticks={} events={} report={}",
                        report.profile,
                        report.ticks_advanced,
                        report.event_count,
                        report_path.display()
                    );
                    ExitCode::SUCCESS
                }
                Err(error) => fail(&error),
            }
        }
        "help" | "-h" | "--help" => {
            print_usage();
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown command: {other}");
            print_usage();
            ExitCode::from(2)
        }
    }
}

fn parse_count(args: &[String]) -> Option<u64> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--count" {
            return iter.next()?.parse().ok();
        }
        if let Some(value) = arg.strip_prefix("--count=") {
            return value.parse().ok();
        }
    }
    None
}

fn parse_profile(args: &[String]) -> Option<LabProfile> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--profile" {
            return LabProfile::parse(iter.next()?);
        }
        if let Some(value) = arg.strip_prefix("--profile=") {
            return LabProfile::parse(value);
        }
    }
    None
}

fn print_usage() {
    eprintln!(
        "nexus-lwt — Living World Test laboratory\n\
         \n\
         Commands:\n\
           seed              bootstrap durable lab World\n\
           tick [--count N]  advance World Time + agents (default {DEFAULT_TICK_COUNT})\n\
           verify            replay / snapshot / recovery / invariant scan\n\
           run [--profile smoke|alpha|soak] [--count N]\n\
                             seed → tick → controlled reopen → crash kill → tick → verify\n\
                             profiles: smoke=50 (PR), alpha=1000 (release), soak=5000\n\
         \n\
         Env:\n\
           NEXUS_LWT_DATA_DIR   lab data dir (default data/living-world-test)\n\
           NEXUS_LWT_REPORT     report path (default target/living-world-test/lab-report.json)"
    );
}

fn fail(message: &str) -> ExitCode {
    eprintln!("nexus-lwt error: {message}");
    ExitCode::from(1)
}
