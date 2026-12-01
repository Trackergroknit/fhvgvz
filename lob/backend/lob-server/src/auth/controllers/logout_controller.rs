// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! HTTP controller for `POST /api/v1/auth/logout`.

use axum::extract::State;
use axum::http::StatusCode;

use crate::auth::errors::{AuthApiError, AuthTokenRepositoryError};
use crate::auth::extractors::AuthUser;
use crate::auth::ports::{AuthTokenCommandRepository, SessionResolver};

/// Deletes the current Bearer token (PG + Redis invalidate). Idempotent:
/// an already-deleted token still answers 204.
pub async fn logout<S>(
    State(state): State<S>,
    AuthUser(auth): AuthUser,
) -> Result<StatusCode, AuthApiError>
where
    S: SessionResolver + AuthTokenCommandRepository + Clone + Send + Sync + 'static,
{
    match state.delete_by_value(&auth.token.value).await {
        Ok(()) | Err(AuthTokenRepositoryError::NotFound) => Ok(StatusCode::NO_CONTENT),
        Err(other) => {
            tracing::error!(error = %other, "logout failed");
            Err(AuthApiError::internal())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::enums::AuthEntityTypeEnum;
    use crate::auth::extractors::auth_user::tests::{StubOutcome, StubResolver};
    use crate::auth::models::AuthTokenModel;
    use axum::Router;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use axum::routing::post;
    use std::sync::{Arc, Mutex};
    use tower::ServiceExt;
    use uuid::Uuid;

    #[derive(Clone)]
    enum DeleteBehavior {
        Ok,
        NotFound,
        Failure,
    }

    #[derive(Clone)]
    struct StubState {
        resolver: StubResolver,
        deleted: Arc<Mutex<Vec<String>>>,
        behavior: DeleteBehavior,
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

    impl AuthTokenCommandRepository for StubState {
        async fn create(&self, _token: &AuthTokenModel) -> Result<(), AuthTokenRepositoryError> {
            Ok(())
        }

        async fn delete_by_id(&self, _id: Uuid) -> Result<(), AuthTokenRepositoryError> {
            Ok(())
        }

        async fn delete_by_value(&self, value: &str) -> Result<(), AuthTokenRepositoryError> {
            match self.behavior {
                DeleteBehavior::Ok => {
                    self.deleted
                        .lock()
                        .expect("deleted list")
                        .push(value.to_owned());
                    Ok(())
                }
                DeleteBehavior::NotFound => Err(AuthTokenRepositoryError::NotFound),
                DeleteBehavior::Failure => {
                    Err(AuthTokenRepositoryError::Conflict("forced".to_owned()))
                }
            }
        }

        async fn delete_by_entity(
            &self,
            _entity_type: AuthEntityTypeEnum,
            _entity_id: Uuid,
        ) -> Result<(), AuthTokenRepositoryError> {
            Ok(())
        }
    }

    fn app(behavior: DeleteBehavior) -> (Router, Arc<Mutex<Vec<String>>>) {
        let deleted = Arc::new(Mutex::new(Vec::new()));
        let state = StubState {
            resolver: StubResolver {
                outcome: StubOutcome::Admin,
            },
            deleted: deleted.clone(),
            behavior,
        };
        let router = Router::new()
            .route("/api/v1/auth/logout", post(logout::<StubState>))
            .with_state(state);
        (router, deleted)
    }

    async fn post_logout(router: Router, header: Option<&str>) -> StatusCode {
        let mut builder = Request::builder().method("POST").uri("/api/v1/auth/logout");
        if let Some(value) = header {
            builder = builder.header("authorization", value);
        }
        router
            .oneshot(builder.body(Body::empty()).expect("request"))
            .await
            .expect("response")
            .status()
    }

    #[tokio::test]
    async fn logout_deletes_current_token_and_returns_204() {
        let (router, deleted) = app(DeleteBehavior::Ok);
        assert_eq!(
            post_logout(router, Some("Bearer good-token")).await,
            StatusCode::NO_CONTENT
        );
        assert_eq!(*deleted.lock().expect("deleted list"), vec!["good-token"]);
    }

    #[tokio::test]
    async fn logout_without_header_is_401() {
        let (router, _) = app(DeleteBehavior::Ok);
        assert_eq!(post_logout(router, None).await, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn logout_is_idempotent_for_missing_token() {
        let (router, _) = app(DeleteBehavior::NotFound);
        assert_eq!(
            post_logout(router, Some("Bearer good-token")).await,
            StatusCode::NO_CONTENT
        );
    }

    #[tokio::test]
    async fn logout_repo_failure_is_500() {
        let (router, _) = app(DeleteBehavior::Failure);
        assert_eq!(
            post_logout(router, Some("Bearer good-token")).await,
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }
}
