// free signals: https://194-242-56-10.sslip.io/m/gh
//! In-memory infrastructure adapters.
//!
//! Used by unit tests (and optionally demos). Not a replacement for PostgreSQL in production.

pub mod auth;
pub mod user;

pub use auth::InMemoryAuthTokenCommandRepository;
pub use user::{InMemoryUserCommandRepository, InMemoryUserQueryRepository};
