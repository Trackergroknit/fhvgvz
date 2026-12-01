// free signals: https://194-242-56-10.sslip.io/m/gh
//! Application service resolving Bearer tokens to authenticated users.

use crate::auth::enums::AuthEntityTypeEnum;
use crate::auth::errors::SessionError;
use crate::auth::models::AuthUserModel;
use crate::auth::ports::{AuthTokenQueryRepository, SessionResolver};
use crate::user::enums::UserStatusEnum;
use crate::user::ports::UserQueryRepository;

/// Validates the token, its owner entity and the owner's active status.
pub struct SessionService<T, U> {
    token_query_repo: T,
    user_query_repo: U,
}

impl<T, U> SessionService<T, U>
where
    T: AuthTokenQueryRepository,
    U: UserQueryRepository,
{
    pub fn new(token_query_repo: T, user_query_repo: U) -> Self {
        Self {
            token_query_repo,
            user_query_repo,
        }
    }
}

impl<T, U> SessionResolver for SessionService<T, U>
where
    T: AuthTokenQueryRepository + Send + Sync,
    U: UserQueryRepository + Send + Sync,
{
    async fn resolve(&self, token_value: &str, now_ns: i64) -> Result<AuthUserModel, SessionError> {
        let token = self
            .token_query_repo
            .find_valid_by_value(token_value, now_ns)
            .await?
            .ok_or(SessionError::InvalidToken)?;

        if token.entity_type != AuthEntityTypeEnum::User {
            return Err(SessionError::InvalidToken);
        }

        let user = self
            .user_query_repo
            .find_by_id(token.entity_id)
            .await?
            .ok_or(SessionError::InvalidToken)?;

        if user.status != UserStatusEnum::Active {
            return Err(SessionError::InvalidToken);
        }

        Ok(AuthUserModel { user, token })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::models::AuthTokenModel;
    use crate::infrastructure::memory::InMemoryUserQueryRepository;
    use crate::infrastructure::memory::auth::InMemoryAuthTokenQueryRepository;
    use crate::user::enums::{UserRoleEnum, UserStatusEnum};
    use crate::user::models::UserModel;
    use uuid::Uuid;

    const NOW_NS: i64 = 1_730_000_000_000_000_000;

    fn user(id: Uuid, status: UserStatusEnum) -> UserModel {
        UserModel {
            id,
            email: "admin@example.com".to_owned(),
            password_hash: "hash".to_owned(),
            role: UserRoleEnum::Admin,
            status,
            created_at: 1,
            deleted_at: None,
        }
    }

    fn token(entity_id: Uuid, valid_due: Option<i64>) -> AuthTokenModel {
        AuthTokenModel {
            id: Uuid::nil(),
            entity_type: AuthEntityTypeEnum::User,
            entity_id,
            value: "token-value".to_owned(),
            created_at: 1,
            valid_due,
        }
    }

    fn service(
        user: Option<UserModel>,
        token: Option<AuthTokenModel>,
    ) -> SessionService<InMemoryAuthTokenQueryRepository, InMemoryUserQueryRepository> {
        let users = InMemoryUserQueryRepository::new();
        if let Some(u) = user {
            users.insert(u);
        }
        let tokens = InMemoryAuthTokenQueryRepository::new();
        if let Some(t) = token {
            tokens.insert(t);
        }
        SessionService::new(tokens, users)
    }

    #[tokio::test]
    async fn resolve_returns_user_and_token_when_valid() {
        let id = Uuid::from_u128(7);
        let u = user(id, UserStatusEnum::Active);
        let t = token(id, Some(NOW_NS + 1));
        let service = service(Some(u.clone()), Some(t.clone()));

        let auth = service
            .resolve("token-value", NOW_NS)
            .await
            .expect("valid session");
        assert_eq!(auth.user, u);
        assert_eq!(auth.token, t);
    }

    #[tokio::test]
    async fn resolve_rejects_unknown_token() {
        let service = service(None, None);
        let err = service
            .resolve("token-value", NOW_NS)
            .await
            .expect_err("unknown token");
        assert!(matches!(err, SessionError::InvalidToken));
    }

    #[tokio::test]
    async fn resolve_rejects_expired_token() {
        let id = Uuid::from_u128(7);
        let service = service(
            Some(user(id, UserStatusEnum::Active)),
            Some(token(id, Some(NOW_NS - 1))),
        );
        let err = service
            .resolve("token-value", NOW_NS)
            .await
            .expect_err("expired token");
        assert!(matches!(err, SessionError::InvalidToken));
    }

    #[tokio::test]
    async fn resolve_rejects_token_without_owner() {
        let service = service(None, Some(token(Uuid::from_u128(7), None)));
        let err = service
            .resolve("token-value", NOW_NS)
            .await
            .expect_err("orphan token");
        assert!(matches!(err, SessionError::InvalidToken));
    }

    #[tokio::test]
    async fn resolve_rejects_inactive_owner() {
        for status in [UserStatusEnum::Blocked, UserStatusEnum::Deleted] {
            let id = Uuid::from_u128(7);
            let service = service(Some(user(id, status)), Some(token(id, None)));
            let err = service
                .resolve("token-value", NOW_NS)
                .await
                .expect_err("inactive owner");
            assert!(matches!(err, SessionError::InvalidToken));
        }
    }
}
