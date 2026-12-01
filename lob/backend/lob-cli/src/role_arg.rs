//! CLI role argument mapped to the domain enum.

use clap::ValueEnum;
use lob_server::user::enums::UserRoleEnum;

/// Account role selectable on the command line.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum RoleArg {
    Admin,
    Trader,
}

impl From<RoleArg> for UserRoleEnum {
    fn from(value: RoleArg) -> Self {
        match value {
            RoleArg::Admin => Self::Admin,
            RoleArg::Trader => Self::Trader,
        }
    }
}
