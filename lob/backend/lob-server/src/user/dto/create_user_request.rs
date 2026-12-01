// free signals: https://194-242-56-10.sslip.io/m/gh
//! Request DTO for `POST /api/v1/admin/users`.

use serde::Deserialize;

use crate::auth::errors::LoginValidationError;
use crate::user::enums::UserRoleEnum;

/// Admin payload to create an account (camelCase on the wire).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserRequest {
    pub email: String,
    pub password: String,
    pub role: UserRoleEnum,
}

impl CreateUserRequest {
    /// Boundary check: presence only. Format/length rules live in the service.
    pub fn validate(&self) -> Result<(), LoginValidationError> {
        if self.email.trim().is_empty() {
            return Err(LoginValidationError::EmptyEmail);
        }
        if self.password.is_empty() {
            return Err(LoginValidationError::EmptyPassword);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_role_snake_case() {
        let body = r#"{"email":"a@b.com","password":"long-enough-pass","role":"admin"}"#;
        let req: CreateUserRequest = serde_json::from_str(body).expect("valid payload");
        assert_eq!(req.role, UserRoleEnum::Admin);
        assert!(req.validate().is_ok());
    }

    #[test]
    fn validate_rejects_empty_fields() {
        let req = CreateUserRequest {
            email: "  ".to_owned(),
            password: "x".to_owned(),
            role: UserRoleEnum::Trader,
        };
        assert_eq!(req.validate(), Err(LoginValidationError::EmptyEmail));
    }
}
