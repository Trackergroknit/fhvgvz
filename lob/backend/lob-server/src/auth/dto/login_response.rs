// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Response DTO for `POST /api/v1/auth/login` (matches frontend `AuthSession`).

use serde::Serialize;

use super::auth_user_dto::AuthUserDto;

/// Successful login payload: opaque Bearer token + public user projection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginResponse {
    pub token: String,
    pub user: AuthUserDto,
}
