//! Living World library surface for host controllers and shared lab helpers.

#![forbid(unsafe_code)]

pub mod actions;
pub mod agent_controller;
pub mod bootstrap;
pub mod config;
pub mod creature_controller;
pub mod dispatch;
pub mod host;
pub mod projection;
pub mod session;
pub mod transport;
pub mod wire;

pub use agent_controller::{AgentController, AgentRoster};
pub use bootstrap::{BootstrapReport, bootstrap_living_world};
pub use transport::serve;
