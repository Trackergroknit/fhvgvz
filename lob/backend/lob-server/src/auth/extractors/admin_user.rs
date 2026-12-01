// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Axum extractor: authenticated user with the Admin role.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::auth::errors::AuthApiError;
use crate::auth::extractors::AuthUser;
use crate::auth::models::AuthUserModel;
use crate::auth::ports::SessionResolver;
use crate::user::enums::UserRoleEnum;

/// Like [`AuthUser`] but rejects non-admin accounts with 403.
#[derive(Debug, Clone)]
pub struct AdminUser(pub AuthUserModel);

impl<S> FromRequestParts<S> for AdminUser
where
    S: SessionResolver + Send + Sync,
{
    type Rejection = AuthApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let AuthUser(auth) = AuthUser::from_request_parts(parts, state).await?;
        if auth.user.role != UserRoleEnum::Admin {
            return Err(AuthApiError::forbidden());
        }
        Ok(Self(auth))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::extractors::auth_user::tests::{StubOutcome, StubResolver, get_with_auth};
    use axum::Router;
    use axum::routing::get;

    async fn admin_only(AdminUser(auth): AdminUser) -> String {
        auth.user.email
    }

    fn app(outcome: StubOutcome) -> Router {
        Router::new()
            .route("/whoami", get(admin_only))
            .with_state(StubResolver { outcome })
    }

    #[tokio::test]
    async fn admin_passes() {
        assert_eq!(
            get_with_auth(app(StubOutcome::Admin), Some("Bearer good-token")).await,
            axum::http::StatusCode::OK
        );
    }

    #[tokio::test]
    async fn trader_is_403() {
        assert_eq!(
            get_with_auth(app(StubOutcome::Trader), Some("Bearer good-token")).await,
            axum::http::StatusCode::FORBIDDEN
        );
    }

    #[tokio::test]
    async fn unauthenticated_is_401_not_403() {
        assert_eq!(
            get_with_auth(app(StubOutcome::Admin), None).await,
            axum::http::StatusCode::UNAUTHORIZED
        );
    }
}
