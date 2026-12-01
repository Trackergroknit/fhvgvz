// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
//! Public user projection returned by auth endpoints.

use serde::Serialize;
use uuid::Uuid;

use crate::user::models::UserModel;

/// Safe user fields for the client (no password hash, no status).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthUserDto {
    pub id: Uuid,
    pub email: String,
    pub display_name: String,
}

impl AuthUserDto {
    pub fn from_user(user: &UserModel) -> Self {
        let display_name = user
            .email
            .split_once('@')
            .map(|(local, _)| local)
            .unwrap_or(&user.email)
            .to_owned();
        Self {
            id: user.id,
            email: user.email.clone(),
            display_name,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::user::enums::{UserRoleEnum, UserStatusEnum};

    #[test]
    fn display_name_is_email_local_part() {
        let user = UserModel {
            id: Uuid::nil(),
            email: "admin@example.com".to_owned(),
            password_hash: "hash".to_owned(),
            role: UserRoleEnum::Admin,
            status: UserStatusEnum::Active,
            created_at: 1,
            deleted_at: None,
        };
        let dto = AuthUserDto::from_user(&user);
        assert_eq!(dto.display_name, "admin");
        assert_eq!(dto.email, "admin@example.com");
    }

    #[test]
    fn serializes_camel_case() {
        let dto = AuthUserDto {
            id: Uuid::nil(),
            email: "a@b.com".to_owned(),
            display_name: "a".to_owned(),
        };
        let json = serde_json::to_value(&dto).expect("serialize");
        assert!(json.get("displayName").is_some());
        assert!(json.get("display_name").is_none());
    }
}
