// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Errors returned by account-management use cases (`UserAdminService`).

use super::password_hasher_error::PasswordHasherError;
use super::user_repository_error::UserRepositoryError;

/// Failure while creating an account or resetting a password.
#[derive(Debug, thiserror::Error)]
pub enum UserAdminError {
    #[error("email format is invalid")]
    InvalidEmail,

    #[error("password must be at least 10 characters")]
    WeakPassword,

    #[error("email is already taken")]
    EmailTaken,

    #[error("user not found")]
    NotFound,

    #[error(transparent)]
    Repository(#[from] UserRepositoryError),

    #[error(transparent)]
    Password(#[from] PasswordHasherError),
}
