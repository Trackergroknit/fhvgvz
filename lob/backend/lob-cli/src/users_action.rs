// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
//! Subcommands under `lob-cli users`.

use clap::Subcommand;

use crate::role_arg::RoleArg;

/// Account-management actions (admin bootstrap / break-glass).
#[derive(Debug, Subcommand)]
pub enum UsersAction {
    /// Create an account (Active immediately); password is prompted hidden.
    Create {
        /// Account email (normalized to lowercase).
        #[arg(long)]
        email: String,
        /// Account role.
        #[arg(long, value_enum, default_value = "admin")]
        role: RoleArg,
    },
    /// Generate a temporary password and print it once.
    ResetPassword {
        /// Account email.
        #[arg(long)]
        email: String,
    },
}
