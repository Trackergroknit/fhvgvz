// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
//! HTTP error responses for auth endpoints.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

use super::login_validation_error::LoginValidationError;

/// Client-safe error: stable machine code + human message, no internal details.
#[derive(Debug)]
pub struct AuthApiError {
    status: StatusCode,
    code: &'static str,
    message: String,
}

impl AuthApiError {
    pub fn validation(err: LoginValidationError) -> Self {
        let message = match err {
            LoginValidationError::EmptyEmail => "Укажите email",
            LoginValidationError::InvalidEmail => "Некорректный формат email",
            LoginValidationError::EmptyPassword => "Укажите пароль",
        };
        Self {
            status: StatusCode::BAD_REQUEST,
            code: "validation_error",
            message: message.to_owned(),
        }
    }

    /// Single response for unknown email / wrong password / inactive account
    /// so attackers cannot probe which accounts exist.
    pub fn invalid_credentials() -> Self {
        Self {
            status: StatusCode::UNAUTHORIZED,
            code: "invalid_credentials",
            message: "Неверный email или пароль".to_owned(),
        }
    }

    /// Boundary validation failure with a client-safe reason.
    pub fn bad_request(message: &str) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            code: "validation_error",
            message: message.to_owned(),
        }
    }

    /// Unique-constraint conflict (e.g. email already registered).
    pub fn email_taken() -> Self {
        Self {
            status: StatusCode::CONFLICT,
            code: "email_taken",
            message: "Email уже занят".to_owned(),
        }
    }

    /// Missing/invalid/expired credentials on a protected route.
    pub fn unauthorized() -> Self {
        Self {
            status: StatusCode::UNAUTHORIZED,
            code: "unauthorized",
            message: "Требуется авторизация".to_owned(),
        }
    }

    /// Authenticated but lacking the required role.
    pub fn forbidden() -> Self {
        Self {
            status: StatusCode::FORBIDDEN,
            code: "forbidden",
            message: "Недостаточно прав".to_owned(),
        }
    }

    pub fn internal() -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            code: "internal_error",
            message: "Внутренняя ошибка сервиса".to_owned(),
        }
    }
}

impl IntoResponse for AuthApiError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(json!({ "code": self.code, "message": self.message })),
        )
            .into_response()
    }
}
