// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Errors returned by the login use-case (`AuthService`).

use super::auth_token_repository_error::AuthTokenRepositoryError;
use crate::user::errors::UserServiceError;

/// Failure while authenticating a user or issuing a session token.
#[derive(Debug, thiserror::Error)]
pub enum AuthServiceError {
    #[error(transparent)]
    User(#[from] UserServiceError),

    #[error(transparent)]
    Token(#[from] AuthTokenRepositoryError),
}
