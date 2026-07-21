//! Living World library surface for host controllers and shared lab helpers.

#![forbid(unsafe_code)]

pub mod agent_controller;
pub mod bootstrap;

pub use agent_controller::{AgentController, AgentRoster};
pub use bootstrap::{BootstrapReport, bootstrap_living_world};
