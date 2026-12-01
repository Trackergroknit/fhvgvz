// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
//! Response DTO for `POST /api/v1/admin/users` (201 Created).

use serde::Serialize;

use crate::auth::dto::AuthUserDto;

/// Created account projection (no password material).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserResponse {
    pub user: AuthUserDto,
}
