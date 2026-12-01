// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Inbound port for the login use-case (controller depends on this, not on the service).

use std::sync::Arc;

use crate::auth::errors::AuthServiceError;
use crate::auth::models::AuthSessionModel;

/// Authenticates credentials and issues a session; `now_ns` is supplied by the caller.
#[allow(async_fn_in_trait)]
pub trait LoginUseCase {
    async fn login(
        &self,
        email: &str,
        password: &str,
        now_ns: i64,
    ) -> Result<AuthSessionModel, AuthServiceError>;
}

impl<T: LoginUseCase + ?Sized> LoginUseCase for Arc<T> {
    async fn login(
        &self,
        email: &str,
        password: &str,
        now_ns: i64,
    ) -> Result<AuthSessionModel, AuthServiceError> {
        (**self).login(email, password, now_ns).await
    }
}
