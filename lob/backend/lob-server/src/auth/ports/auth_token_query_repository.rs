// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Read-side port for the `auth_tokens` table.

use std::future::Future;
use std::sync::Arc;

use crate::auth::errors::AuthTokenRepositoryError;
use crate::auth::models::AuthTokenModel;

/// CQRS query repository for auth tokens (Redis → PostgreSQL fallback).
/// Futures are `Send` so the port can be awaited inside axum extractors.
pub trait AuthTokenQueryRepository {
    /// Load a token by opaque Bearer value (may be expired).
    fn find_by_value(
        &self,
        value: &str,
    ) -> impl Future<Output = Result<Option<AuthTokenModel>, AuthTokenRepositoryError>> + Send;

    /// Load a token by value and reject rows with `valid_due < now_ns`.
    ///
    /// `valid_due = None` means no expiry.
    fn find_valid_by_value(
        &self,
        value: &str,
        now_ns: i64,
    ) -> impl Future<Output = Result<Option<AuthTokenModel>, AuthTokenRepositoryError>> + Send;
}

impl<T: AuthTokenQueryRepository + Send + Sync + ?Sized> AuthTokenQueryRepository for Arc<T> {
    async fn find_by_value(
        &self,
        value: &str,
    ) -> Result<Option<AuthTokenModel>, AuthTokenRepositoryError> {
        (**self).find_by_value(value).await
    }

    async fn find_valid_by_value(
        &self,
        value: &str,
        now_ns: i64,
    ) -> Result<Option<AuthTokenModel>, AuthTokenRepositoryError> {
        (**self).find_valid_by_value(value, now_ns).await
    }
}
