// free signals: https://194-242-56-10.sslip.io/m/gh
//! Redis infrastructure (config, connection, domain drivers).

pub mod auth;
mod config;
mod connection;

pub use config::RedisConfig;
pub use connection::connect;
