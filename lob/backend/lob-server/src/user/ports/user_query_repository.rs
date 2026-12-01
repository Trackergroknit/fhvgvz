// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Read-side port for the `users` table.

use std::future::Future;
use std::sync::Arc;

use uuid::Uuid;

use crate::user::errors::UserRepositoryError;
use crate::user::models::UserModel;

/// CQRS query repository for users (PostgreSQL reads).
/// Futures are `Send` so the port can be awaited inside axum extractors.
pub trait UserQueryRepository {
    /// Load a user by primary key.
    fn find_by_id(
        &self,
        id: Uuid,
    ) -> impl Future<Output = Result<Option<UserModel>, UserRepositoryError>> + Send;

    /// Load a user by unique email.
    fn find_by_email(
        &self,
        email: &str,
    ) -> impl Future<Output = Result<Option<UserModel>, UserRepositoryError>> + Send;

    /// List non-deleted users with pagination.
    fn list(
        &self,
        limit: i64,
        offset: i64,
    ) -> impl Future<Output = Result<Vec<UserModel>, UserRepositoryError>> + Send;
}

impl<T: UserQueryRepository + Send + Sync + ?Sized> UserQueryRepository for Arc<T> {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<UserModel>, UserRepositoryError> {
        (**self).find_by_id(id).await
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<UserModel>, UserRepositoryError> {
        (**self).find_by_email(email).await
    }

    async fn list(&self, limit: i64, offset: i64) -> Result<Vec<UserModel>, UserRepositoryError> {
        (**self).list(limit, offset).await
    }
}
