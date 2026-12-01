// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Redis adapters for the auth domain.

mod auth_token_redis_repository;

pub use auth_token_redis_repository::{AuthTokenRedisRepository, DEFAULT_TOKEN_CACHE_TTL_SECS};
