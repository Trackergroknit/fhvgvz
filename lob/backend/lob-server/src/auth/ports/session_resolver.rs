// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Inbound port: resolve an opaque Bearer value to an authenticated user.

use std::future::Future;
use std::sync::Arc;

use crate::auth::errors::SessionError;
use crate::auth::models::AuthUserModel;

/// `now_ns` is supplied by the caller so resolution stays deterministic in tests.
/// Futures are `Send` so the port can be awaited inside axum extractors.
pub trait SessionResolver {
    fn resolve(
        &self,
        token_value: &str,
        now_ns: i64,
    ) -> impl Future<Output = Result<AuthUserModel, SessionError>> + Send;
}

impl<T: SessionResolver + Send + Sync + ?Sized> SessionResolver for Arc<T> {
    async fn resolve(&self, token_value: &str, now_ns: i64) -> Result<AuthUserModel, SessionError> {
        (**self).resolve(token_value, now_ns).await
    }
}
