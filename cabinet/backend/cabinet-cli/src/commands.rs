// free signals: https://194-242-56-10.sslip.io/m/gh
//! Top-level CLI commands for `cabinet-cli`.

use clap::Subcommand;

/// Subcommands exposed by the cabinet CLI.
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Print package version.
    Version,
    /// Run database migrations (stub in M0).
    Migrate,
}
