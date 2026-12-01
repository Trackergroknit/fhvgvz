// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
//! In-memory adapter for [`AuthTokenQueryRepository`].
//!
//! Intended for unit tests — not a production substitute for Redis/PostgreSQL.

use std::sync::Mutex;

use crate::auth::errors::AuthTokenRepositoryError;
use crate::auth::models::AuthTokenModel;
use crate::auth::ports::AuthTokenQueryRepository;

/// `Vec`-backed read repository for auth tokens.
#[derive(Debug, Default)]
pub struct InMemoryAuthTokenQueryRepository {
    tokens: Mutex<Vec<AuthTokenModel>>,
}

impl InMemoryAuthTokenQueryRepository {
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert a token fixture.
    pub fn insert(&self, token: AuthTokenModel) {
        self.tokens
            .lock()
            .expect("in-memory token list lock")
            .push(token);
    }
}

impl AuthTokenQueryRepository for InMemoryAuthTokenQueryRepository {
    async fn find_by_value(
        &self,
        value: &str,
    ) -> Result<Option<AuthTokenModel>, AuthTokenRepositoryError> {
        let guard = self.tokens.lock().expect("in-memory token list lock");
        Ok(guard.iter().find(|t| t.value == value).cloned())
    }

    async fn find_valid_by_value(
        &self,
        value: &str,
        now_ns: i64,
    ) -> Result<Option<AuthTokenModel>, AuthTokenRepositoryError> {
        let found = self.find_by_value(value).await?;
        Ok(found.filter(|t| t.valid_due.is_none_or(|due| due >= now_ns)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::enums::AuthEntityTypeEnum;
    use uuid::Uuid;

    fn token(value: &str, valid_due: Option<i64>) -> AuthTokenModel {
        AuthTokenModel {
            id: Uuid::nil(),
            entity_type: AuthEntityTypeEnum::User,
            entity_id: Uuid::nil(),
            value: value.to_owned(),
            created_at: 1,
            valid_due,
        }
    }

    #[tokio::test]
    async fn find_valid_respects_expiry() {
        let repo = InMemoryAuthTokenQueryRepository::new();
        repo.insert(token("expired", Some(10)));
        repo.insert(token("forever", None));

        assert!(
            repo.find_valid_by_value("expired", 11)
                .await
                .expect("query")
                .is_none()
        );
        assert!(
            repo.find_valid_by_value("expired", 10)
                .await
                .expect("query")
                .is_some()
        );
        assert!(
            repo.find_valid_by_value("forever", 999)
                .await
                .expect("query")
                .is_some()
        );
        assert!(
            repo.find_valid_by_value("missing", 1)
                .await
                .expect("query")
                .is_none()
        );
    }
}
