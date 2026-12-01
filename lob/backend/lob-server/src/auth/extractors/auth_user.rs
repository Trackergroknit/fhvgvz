// free signals: https://194-242-56-10.sslip.io/m/gh
//! Axum extractor: authenticated user from the `Authorization: Bearer` header.

use std::time::{SystemTime, UNIX_EPOCH};

use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::auth::errors::{AuthApiError, SessionError};
use crate::auth::models::AuthUserModel;
use crate::auth::ports::SessionResolver;

/// Resolves the Bearer token via [`SessionResolver`]; rejects with 401/500.
#[derive(Debug, Clone)]
pub struct AuthUser(pub AuthUserModel);

impl<S> FromRequestParts<S> for AuthUser
where
    S: SessionResolver + Send + Sync,
{
    type Rejection = AuthApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(AuthApiError::unauthorized)?;

        let (scheme, value) = header
            .split_once(' ')
            .ok_or_else(AuthApiError::unauthorized)?;
        if !scheme.eq_ignore_ascii_case("bearer") || value.trim().is_empty() {
            return Err(AuthApiError::unauthorized());
        }

        let now_ns = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock is before UNIX epoch")
            .as_nanos() as i64;

        let auth = state
            .resolve(value.trim(), now_ns)
            .await
            .map_err(map_session_error)?;
        Ok(Self(auth))
    }
}

fn map_session_error(err: SessionError) -> AuthApiError {
    match err {
        SessionError::InvalidToken => AuthApiError::unauthorized(),
        other => {
            tracing::error!(error = %other, "session resolution failed");
            AuthApiError::internal()
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::auth::enums::AuthEntityTypeEnum;
    use crate::auth::errors::AuthTokenRepositoryError;
    use crate::auth::models::AuthTokenModel;
    use crate::user::enums::{UserRoleEnum, UserStatusEnum};
    use crate::user::models::UserModel;
    use axum::Router;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use axum::routing::get;
    use tower::ServiceExt;
    use uuid::Uuid;

    #[derive(Clone)]
    pub(crate) struct StubResolver {
        pub outcome: StubOutcome,
    }

    #[derive(Clone)]
    pub(crate) enum StubOutcome {
        Admin,
        Trader,
        InvalidToken,
        RepoFailure,
    }

    impl SessionResolver for StubResolver {
        async fn resolve(
            &self,
            token_value: &str,
            _now_ns: i64,
        ) -> Result<AuthUserModel, SessionError> {
            match self.outcome {
                StubOutcome::InvalidToken => Err(SessionError::InvalidToken),
                StubOutcome::RepoFailure => Err(SessionError::Token(
                    AuthTokenRepositoryError::Conflict("forced".to_owned()),
                )),
                StubOutcome::Admin | StubOutcome::Trader => {
                    assert_eq!(token_value, "good-token");
                    let role = if matches!(self.outcome, StubOutcome::Admin) {
                        UserRoleEnum::Admin
                    } else {
                        UserRoleEnum::Trader
                    };
                    Ok(AuthUserModel {
                        user: UserModel {
                            id: Uuid::nil(),
                            email: "admin@example.com".to_owned(),
                            password_hash: "hash".to_owned(),
                            role,
                            status: UserStatusEnum::Active,
                            created_at: 1,
                            deleted_at: None,
                        },
                        token: AuthTokenModel {
                            id: Uuid::nil(),
                            entity_type: AuthEntityTypeEnum::User,
                            entity_id: Uuid::nil(),
                            value: token_value.to_owned(),
                            created_at: 1,
                            valid_due: None,
                        },
                    })
                }
            }
        }
    }

    async fn whoami(AuthUser(auth): AuthUser) -> String {
        auth.user.email
    }

    pub(crate) fn app(outcome: StubOutcome) -> Router {
        Router::new()
            .route("/whoami", get(whoami))
            .with_state(StubResolver { outcome })
    }

    pub(crate) async fn get_with_auth(app: Router, header: Option<&str>) -> StatusCode {
        let mut builder = Request::builder().uri("/whoami");
        if let Some(value) = header {
            builder = builder.header("authorization", value);
        }
        app.oneshot(builder.body(Body::empty()).expect("request"))
            .await
            .expect("response")
            .status()
    }

    #[tokio::test]
    async fn valid_bearer_passes() {
        assert_eq!(
            get_with_auth(app(StubOutcome::Admin), Some("Bearer good-token")).await,
            StatusCode::OK
        );
    }

    #[tokio::test]
    async fn missing_or_malformed_header_is_401() {
        for header in [
            None,
            Some("good-token"),
            Some("Basic good-token"),
            Some("Bearer "),
            Some("Bearer"),
        ] {
            assert_eq!(
                get_with_auth(app(StubOutcome::Admin), header).await,
                StatusCode::UNAUTHORIZED,
                "header {header:?}"
            );
        }
    }

    #[tokio::test]
    async fn invalid_token_is_401() {
        assert_eq!(
            get_with_auth(app(StubOutcome::InvalidToken), Some("Bearer good-token")).await,
            StatusCode::UNAUTHORIZED
        );
    }

    #[tokio::test]
    async fn repo_failure_is_500() {
        assert_eq!(
            get_with_auth(app(StubOutcome::RepoFailure), Some("Bearer good-token")).await,
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }
}
