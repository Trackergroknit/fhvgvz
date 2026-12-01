// free signals: https://194-242-56-10.sslip.io/m/gh
//! In-memory adapter for [`AuthTokenCommandRepository`].
//!
//! Intended for unit tests — not a production substitute for PostgreSQL.

use std::sync::Mutex;

use uuid::Uuid;

use crate::auth::enums::AuthEntityTypeEnum;
use crate::auth::errors::AuthTokenRepositoryError;
use crate::auth::models::AuthTokenModel;
use crate::auth::ports::AuthTokenCommandRepository;

/// `Vec`-backed write repository for auth tokens.
#[derive(Debug, Default)]
pub struct InMemoryAuthTokenCommandRepository {
    tokens: Mutex<Vec<AuthTokenModel>>,
}

impl InMemoryAuthTokenCommandRepository {
    pub fn new() -> Self {
        Self::default()
    }

    /// Snapshot of stored tokens for test assertions.
    pub fn tokens(&self) -> Vec<AuthTokenModel> {
        self.tokens
            .lock()
            .expect("in-memory token list lock")
            .clone()
    }
}

impl AuthTokenCommandRepository for InMemoryAuthTokenCommandRepository {
    async fn create(&self, token: &AuthTokenModel) -> Result<(), AuthTokenRepositoryError> {
        self.tokens
            .lock()
            .expect("in-memory token list lock")
            .push(token.clone());
        Ok(())
    }

    async fn delete_by_id(&self, id: Uuid) -> Result<(), AuthTokenRepositoryError> {
        self.tokens
            .lock()
            .expect("in-memory token list lock")
            .retain(|t| t.id != id);
        Ok(())
    }

    async fn delete_by_value(&self, value: &str) -> Result<(), AuthTokenRepositoryError> {
        self.tokens
            .lock()
            .expect("in-memory token list lock")
            .retain(|t| t.value != value);
        Ok(())
    }

    async fn delete_by_entity(
        &self,
        entity_type: AuthEntityTypeEnum,
        entity_id: Uuid,
    ) -> Result<(), AuthTokenRepositoryError> {
        self.tokens
            .lock()
            .expect("in-memory token list lock")
            .retain(|t| !(t.entity_type == entity_type && t.entity_id == entity_id));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token(id: Uuid, value: &str, entity_id: Uuid) -> AuthTokenModel {
        AuthTokenModel {
            id,
            entity_type: AuthEntityTypeEnum::User,
            entity_id,
            value: value.to_owned(),
            created_at: 1,
            valid_due: None,
        }
    }

    #[tokio::test]
    async fn create_then_delete_by_value() {
        let repo = InMemoryAuthTokenCommandRepository::new();
        let t = token(Uuid::nil(), "v1", Uuid::nil());
        repo.create(&t).await.expect("create");
        assert_eq!(repo.tokens(), vec![t.clone()]);
        repo.delete_by_value("v1").await.expect("delete");
        assert!(repo.tokens().is_empty());
    }

    #[tokio::test]
    async fn delete_by_entity_removes_only_matching_owner() {
        let repo = InMemoryAuthTokenCommandRepository::new();
        let owner = Uuid::from_u128(1);
        let other = Uuid::from_u128(2);
        repo.create(&token(Uuid::from_u128(10), "a", owner))
            .await
            .expect("create");
        repo.create(&token(Uuid::from_u128(11), "b", other))
            .await
            .expect("create");
        repo.delete_by_entity(AuthEntityTypeEnum::User, owner)
            .await
            .expect("delete");
        let left = repo.tokens();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].entity_id, other);
    }
}
