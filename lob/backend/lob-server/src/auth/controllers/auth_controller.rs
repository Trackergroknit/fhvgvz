// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! HTTP controllers for auth actions.

use std::time::{SystemTime, UNIX_EPOCH};

use axum::Json;
use axum::extract::State;

use crate::auth::dto::{AuthUserDto, LoginRequest, LoginResponse};
use crate::auth::errors::{AuthApiError, AuthServiceError};
use crate::auth::ports::LoginUseCase;
use crate::user::errors::UserServiceError;

/// `POST /api/v1/auth/login` — validate DTO, run the login use-case, map the result.
pub async fn login<S>(
    State(service): State<S>,
    Json(body): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AuthApiError>
where
    S: LoginUseCase + Clone + Send + Sync + 'static,
{
    body.validate().map_err(AuthApiError::validation)?;

    let now_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before UNIX epoch")
        .as_nanos() as i64;

    let session = service
        .login(&body.normalized_email(), &body.password, now_ns)
        .await
        .map_err(map_service_error)?;

    Ok(Json(LoginResponse {
        token: session.token.value,
        user: AuthUserDto::from_user(&session.user),
    }))
}

fn map_service_error(err: AuthServiceError) -> AuthApiError {
    match err {
        AuthServiceError::User(
            UserServiceError::NotFound
            | UserServiceError::InvalidPassword
            | UserServiceError::Inactive,
        ) => AuthApiError::invalid_credentials(),
        other => {
            tracing::error!(error = %other, "login failed");
            AuthApiError::internal()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::enums::AuthEntityTypeEnum;
    use crate::auth::errors::AuthTokenRepositoryError;
    use crate::auth::models::{AuthSessionModel, AuthTokenModel};
    use crate::user::enums::{UserRoleEnum, UserStatusEnum};
    use crate::user::models::UserModel;
    use axum::Router;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use axum::routing::post;
    use tower::ServiceExt;
    use uuid::Uuid;

    #[derive(Clone)]
    enum StubOutcome {
        Success,
        NotFound,
        InvalidPassword,
        Inactive,
        TokenFailure,
    }

    #[derive(Clone)]
    struct StubLoginUseCase {
        outcome: StubOutcome,
    }

    impl LoginUseCase for StubLoginUseCase {
        async fn login(
            &self,
            email: &str,
            _password: &str,
            now_ns: i64,
        ) -> Result<AuthSessionModel, AuthServiceError> {
            match self.outcome {
                StubOutcome::Success => {
                    // Verifies the controller normalizes email before calling the service.
                    assert_eq!(email, "admin@example.com");
                    Ok(AuthSessionModel {
                        user: UserModel {
                            id: Uuid::nil(),
                            email: email.to_owned(),
                            password_hash: "hash".to_owned(),
                            role: UserRoleEnum::Admin,
                            status: UserStatusEnum::Active,
                            created_at: 1,
                            deleted_at: None,
                        },
                        token: AuthTokenModel {
                            id: Uuid::nil(),
                            entity_type: AuthEntityTypeEnum::User,
                            entity_id: Uuid::nil(),
                            value: "stub-token".to_owned(),
                            created_at: now_ns,
                            valid_due: None,
                        },
                    })
                }
                StubOutcome::NotFound => Err(UserServiceError::NotFound.into()),
                StubOutcome::InvalidPassword => Err(UserServiceError::InvalidPassword.into()),
                StubOutcome::Inactive => Err(UserServiceError::Inactive.into()),
                StubOutcome::TokenFailure => Err(AuthServiceError::Token(
                    AuthTokenRepositoryError::Conflict("forced".to_owned()),
                )),
            }
        }
    }

    fn app(outcome: StubOutcome) -> Router {
        Router::new()
            .route("/api/v1/auth/login", post(login::<StubLoginUseCase>))
            .with_state(StubLoginUseCase { outcome })
    }

    async fn post_login(app: Router, body: &str) -> (StatusCode, serde_json::Value) {
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/auth/login")
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_owned()))
                    .expect("build request"),
            )
            .await
            .expect("router response");
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("read body");
        // Rejections (e.g. malformed JSON) may answer with plain text instead of JSON.
        let json = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
        (status, json)
    }

    const GOOD_BODY: &str =
        r#"{"email":" Admin@Example.com ","password":"secret","captchaToken":"cap"}"#;

    #[tokio::test]
    async fn login_success_returns_session_contract() {
        let (status, json) = post_login(app(StubOutcome::Success), GOOD_BODY).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["token"], "stub-token");
        assert_eq!(json["user"]["email"], "admin@example.com");
        assert_eq!(json["user"]["displayName"], "admin");
        assert!(json["user"]["id"].is_string());
        assert!(json["user"].get("passwordHash").is_none());
        assert!(json["user"].get("password_hash").is_none());
    }

    #[tokio::test]
    async fn login_rejects_empty_email() {
        let (status, json) = post_login(
            app(StubOutcome::Success),
            r#"{"email":"  ","password":"x"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(json["code"], "validation_error");
    }

    #[tokio::test]
    async fn login_rejects_malformed_email() {
        let (status, json) = post_login(
            app(StubOutcome::Success),
            r#"{"email":"not-an-email","password":"x"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(json["code"], "validation_error");
    }

    #[tokio::test]
    async fn login_rejects_empty_password() {
        let (status, json) = post_login(
            app(StubOutcome::Success),
            r#"{"email":"a@b.com","password":""}"#,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(json["code"], "validation_error");
    }

    #[tokio::test]
    async fn login_rejects_malformed_json() {
        let (status, _) = post_login(app(StubOutcome::Success), "{not json").await;
        assert!(status.is_client_error());
    }

    #[tokio::test]
    async fn credential_failures_map_to_identical_401() {
        let mut bodies = Vec::new();
        for outcome in [
            StubOutcome::NotFound,
            StubOutcome::InvalidPassword,
            StubOutcome::Inactive,
        ] {
            let (status, json) = post_login(app(outcome), GOOD_BODY).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED);
            bodies.push(json);
        }
        assert_eq!(bodies[0], bodies[1]);
        assert_eq!(bodies[1], bodies[2]);
        assert_eq!(bodies[0]["code"], "invalid_credentials");
    }

    #[tokio::test]
    async fn infrastructure_failure_maps_to_generic_500() {
        let (status, json) = post_login(app(StubOutcome::TokenFailure), GOOD_BODY).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(json["code"], "internal_error");
        assert!(
            !json["message"]
                .as_str()
                .expect("message")
                .contains("forced")
        );
    }
}
