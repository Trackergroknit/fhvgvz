// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Request DTO for `POST /api/v1/auth/login`.

use serde::Deserialize;

use crate::auth::errors::LoginValidationError;

/// Client login payload (camelCase on the wire).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
    /// Yandex SmartCaptcha token; server-side verification is a later milestone.
    pub captcha_token: Option<String>,
}

impl LoginRequest {
    pub fn validate(&self) -> Result<(), LoginValidationError> {
        let email = self.email.trim();
        if email.is_empty() {
            return Err(LoginValidationError::EmptyEmail);
        }
        if !is_valid_email(email) {
            return Err(LoginValidationError::InvalidEmail);
        }
        if self.password.is_empty() {
            return Err(LoginValidationError::EmptyPassword);
        }
        Ok(())
    }

    pub fn normalized_email(&self) -> String {
        self.email.trim().to_lowercase()
    }
}

fn is_valid_email(email: &str) -> bool {
    if email.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(email: &str, password: &str) -> LoginRequest {
        LoginRequest {
            email: email.to_owned(),
            password: password.to_owned(),
            captcha_token: None,
        }
    }

    #[test]
    fn deserializes_camel_case_payload() {
        let body = r#"{"email":"a@b.com","password":"secret","captchaToken":"cap"}"#;
        let req: LoginRequest = serde_json::from_str(body).expect("valid payload");
        assert_eq!(req.email, "a@b.com");
        assert_eq!(req.captcha_token.as_deref(), Some("cap"));
    }

    #[test]
    fn captcha_token_is_optional() {
        let body = r#"{"email":"a@b.com","password":"secret"}"#;
        let req: LoginRequest = serde_json::from_str(body).expect("valid payload");
        assert!(req.captcha_token.is_none());
    }

    #[test]
    fn validate_accepts_good_payload() {
        assert!(request(" Admin@Example.com ", "secret").validate().is_ok());
    }

    #[test]
    fn validate_rejects_empty_email() {
        assert_eq!(
            request("   ", "secret").validate(),
            Err(LoginValidationError::EmptyEmail)
        );
    }

    #[test]
    fn validate_rejects_malformed_email() {
        for bad in [
            "plain",
            "a@b",
            "@b.com",
            "a@.com",
            "a@b.",
            "a@@b.com",
            "a b@c.com",
        ] {
            assert_eq!(
                request(bad, "secret").validate(),
                Err(LoginValidationError::InvalidEmail),
                "email {bad:?} must be rejected"
            );
        }
    }

    #[test]
    fn validate_rejects_empty_password() {
        assert_eq!(
            request("a@b.com", "").validate(),
            Err(LoginValidationError::EmptyPassword)
        );
    }

    #[test]
    fn normalized_email_trims_and_lowercases() {
        assert_eq!(
            request(" Admin@Example.com ", "x").normalized_email(),
            "admin@example.com"
        );
    }
}
