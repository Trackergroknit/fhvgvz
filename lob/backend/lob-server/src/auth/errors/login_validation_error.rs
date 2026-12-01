// free signals: https://194-242-56-10.sslip.io/m/gh
//! Validation failures for the login request DTO.

/// Client-side input problems mapped to HTTP 400.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LoginValidationError {
    #[error("email is empty")]
    EmptyEmail,

    #[error("email format is invalid")]
    InvalidEmail,

    #[error("password is empty")]
    EmptyPassword,
}
