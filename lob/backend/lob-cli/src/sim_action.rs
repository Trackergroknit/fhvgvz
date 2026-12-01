// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Simulation-related CLI subcommands.

use clap::Subcommand;

/// Actions under `lob-cli sim`.
#[derive(Debug, Subcommand)]
pub enum SimAction {
    /// Execute a simulation run.
    Run {
        /// Dataset key or path.
        dataset: String,
    },
}
