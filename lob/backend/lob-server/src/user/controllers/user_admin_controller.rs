//! HTTP controller for admin account management (`/api/v1/admin/users`).

use std::time::{SystemTime, UNIX_EPOCH};

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;

use crate::auth::dto::AuthUserDto;
use crate::auth::errors::AuthApiError;
use crate::auth::extractors::AdminUser;
use crate::auth::ports::SessionResolver;
use crate::user::dto::{CreateUserRequest, CreateUserResponse};
use crate::user::errors::UserAdminError;
use crate::user::ports::CreateUserUseCase;

/// `POST /api/v1/admin/users` — admin-only account creation (Active immediately).
pub async fn create<S>(
    State(state): State<S>,
    AdminUser(_admin): AdminUser,
    Json(body): Json<CreateUserRequest>,
) -> Result<(StatusCode, Json<CreateUserResponse>), AuthApiError>
where
    S: SessionResolver + CreateUserUseCase + Clone + Send + Sync + 'static,
{
    body.validate().map_err(AuthApiError::validation)?;

    let now_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before UNIX epoch")
        .as_nanos() as i64;

    let user = state
        .create_user(&body.email, &body.password, body.role, now_ns)
        .await
        .map_err(map_admin_error)?;

    Ok((
        StatusCode::CREATED,
        Json(CreateUserResponse {
            user: AuthUserDto::from_user(&user),
        }),
    ))
}

fn map_admin_error(err: UserAdminError) -> AuthApiError {
    match err {
        UserAdminError::InvalidEmail => AuthApiError::bad_request("Некорректный формат email"),
        UserAdminError::WeakPassword => {
            AuthApiError::bad_request("Пароль должен быть не короче 10 символов")
        }
        UserAdminError::EmailTaken => AuthApiError::email_taken(),
        other => {
            tracing::error!(error = %other, "admin create user failed");
            AuthApiError::internal()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::extractors::auth_user::tests::{StubOutcome, StubResolver};
    use crate::user::enums::{UserRoleEnum, UserStatusEnum};
    use crate::user::errors::UserRepositoryError;
    use crate::user::models::UserModel;
    use axum::Router;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use axum::routing::post;
    use tower::ServiceExt;
    use uuid::Uuid;

    #[derive(Clone)]
    enum CreateOutcome {
        Created,
        InvalidEmail,
        WeakPassword,
        EmailTaken,
        RepoFailure,
    }

    #[derive(Clone)]
    struct StubState {
        resolver: StubResolver,
        outcome: CreateOutcome,
    }

    impl SessionResolver for StubState {
        async fn resolve(
            &self,
            token_value: &str,
            now_ns: i64,
        ) -> Result<crate::auth::models::AuthUserModel, crate::auth::errors::SessionError> {
            self.resolver.resolve(token_value, now_ns).await
        }
    }

    impl CreateUserUseCase for StubState {
        async fn create_user(
            &self,
            email: &str,
            _password: &str,
            role: UserRoleEnum,
            now_ns: i64,
        ) -> Result<UserModel, UserAdminError> {
            match self.outcome {
                CreateOutcome::Created => {
                    assert_eq!(email, "New@Example.com");
                    Ok(UserModel {
                        id: Uuid::nil(),
                        email: "new@example.com".to_owned(),
                        password_hash: "hash".to_owned(),
                        role,
                        status: UserStatusEnum::Active,
                        created_at: now_ns,
                        deleted_at: None,
                    })
                }
                CreateOutcome::InvalidEmail => Err(UserAdminError::InvalidEmail),
                CreateOutcome::WeakPassword => Err(UserAdminError::WeakPassword),
                CreateOutcome::EmailTaken => Err(UserAdminError::EmailTaken),
                CreateOutcome::RepoFailure => Err(UserAdminError::Repository(
                    UserRepositoryError::Conflict("forced".to_owned()),
                )),
            }
        }
    }

    fn app(role: StubOutcome, outcome: CreateOutcome) -> Router {
        Router::new()
            .route("/api/v1/admin/users", post(create::<StubState>))
            .with_state(StubState {
                resolver: StubResolver { outcome: role },
                outcome,
            })
    }

    const GOOD_BODY: &str =
        r#"{"email":"New@Example.com","password":"long-enough-pass","role":"trader"}"#;

    async fn post_create(
        router: Router,
        header: Option<&str>,
        body: &str,
    ) -> (StatusCode, serde_json::Value) {
        let mut builder = Request::builder()
            .method("POST")
            .uri("/api/v1/admin/users")
            .header("content-type", "application/json");
        if let Some(value) = header {
            builder = builder.header("authorization", value);
        }
        let response = router
            .oneshot(builder.body(Body::from(body.to_owned())).expect("request"))
            .await
            .expect("response");
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        let json = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
        (status, json)
    }

    #[tokio::test]
    async fn create_returns_201_with_safe_projection() {
        let (status, json) = post_create(
            app(StubOutcome::Admin, CreateOutcome::Created),
            Some("Bearer good-token"),
            GOOD_BODY,
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(json["user"]["email"], "new@example.com");
        assert_eq!(json["user"]["displayName"], "new");
        assert!(json["user"].get("passwordHash").is_none());
        assert!(json["user"].get("password_hash").is_none());
    }

    #[tokio::test]
    async fn create_requires_authentication() {
        let (status, _) = post_create(
            app(StubOutcome::Admin, CreateOutcome::Created),
            None,
            GOOD_BODY,
        )
        .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn create_forbids_trader_role() {
        let (status, json) = post_create(
            app(StubOutcome::Trader, CreateOutcome::Created),
            Some("Bearer good-token"),
            GOOD_BODY,
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(json["code"], "forbidden");
    }

    #[tokio::test]
    async fn create_rejects_empty_email() {
        let (status, json) = post_create(
            app(StubOutcome::Admin, CreateOutcome::Created),
            Some("Bearer good-token"),
            r#"{"email":"  ","password":"long-enough-pass","role":"trader"}"#,
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(json["code"], "validation_error");
    }

    #[tokio::test]
    async fn create_maps_service_validation_to_400() {
        for (outcome, fragment) in [
            (CreateOutcome::InvalidEmail, "email"),
            (CreateOutcome::WeakPassword, "10"),
        ] {
            let (status, json) = post_create(
                app(StubOutcome::Admin, outcome),
                Some("Bearer good-token"),
                GOOD_BODY,
            )
            .await;
            assert_eq!(status, StatusCode::BAD_REQUEST);
            assert!(
                json["message"]
                    .as_str()
                    .expect("message")
                    .contains(fragment)
            );
        }
    }

    #[tokio::test]
    async fn create_maps_duplicate_email_to_409() {
        let (status, json) = post_create(
            app(StubOutcome::Admin, CreateOutcome::EmailTaken),
            Some("Bearer good-token"),
            GOOD_BODY,
        )
        .await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(json["code"], "email_taken");
    }

    #[tokio::test]
    async fn create_maps_repo_failure_to_500() {
        let (status, json) = post_create(
            app(StubOutcome::Admin, CreateOutcome::RepoFailure),
            Some("Bearer good-token"),
            GOOD_BODY,
        )
        .await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(json["code"], "internal_error");
    }
}
