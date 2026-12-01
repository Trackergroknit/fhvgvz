// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Errors returned while resolving a Bearer token to an authenticated user.

use super::auth_token_repository_error::AuthTokenRepositoryError;
use crate::user::errors::UserRepositoryError;

/// Session resolution failure. `InvalidToken` covers every client-facing reason
/// (unknown/expired token, missing or inactive user) to avoid leaking account state.
#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error("invalid or expired token")]
    InvalidToken,

    #[error(transparent)]
    Token(#[from] AuthTokenRepositoryError),

    #[error(transparent)]
    User(#[from] UserRepositoryError),
}
