// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Inbound port for admin-driven account creation.

use std::sync::Arc;

use crate::user::enums::UserRoleEnum;
use crate::user::errors::UserAdminError;
use crate::user::models::UserModel;

/// Creates an Active account; `now_ns` is supplied by the caller.
#[allow(async_fn_in_trait)]
pub trait CreateUserUseCase {
    async fn create_user(
        &self,
        email: &str,
        password: &str,
        role: UserRoleEnum,
        now_ns: i64,
    ) -> Result<UserModel, UserAdminError>;
}

impl<T: CreateUserUseCase + Send + Sync + ?Sized> CreateUserUseCase for Arc<T> {
    async fn create_user(
        &self,
        email: &str,
        password: &str,
        role: UserRoleEnum,
        now_ns: i64,
    ) -> Result<UserModel, UserAdminError> {
        (**self).create_user(email, password, role, now_ns).await
    }
}
