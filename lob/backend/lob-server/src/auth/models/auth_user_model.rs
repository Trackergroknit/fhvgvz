// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Authenticated principal resolved from a Bearer token.

use crate::auth::models::AuthTokenModel;
use crate::user::models::UserModel;

/// Request-scoped identity: the active user plus the token that authenticated them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthUserModel {
    pub user: UserModel,
    pub token: AuthTokenModel,
}
