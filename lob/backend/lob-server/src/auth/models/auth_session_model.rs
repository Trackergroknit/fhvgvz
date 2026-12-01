// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
//! Result of a successful login: authenticated user + issued Bearer token.

use crate::auth::models::AuthTokenModel;
use crate::user::models::UserModel;

/// Application-level session returned by the login use-case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthSessionModel {
    pub user: UserModel,
    pub token: AuthTokenModel,
}
