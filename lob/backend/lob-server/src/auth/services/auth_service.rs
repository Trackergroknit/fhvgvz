//! Application service orchestrating login: credential check + token issuance.

use uuid::Uuid;

use crate::auth::enums::AuthEntityTypeEnum;
use crate::auth::errors::AuthServiceError;
use crate::auth::models::{AuthSessionModel, AuthTokenModel};
use crate::auth::ports::{AuthTokenCommandRepository, LoginUseCase, TokenGenerator};
use crate::user::ports::{PasswordHasher, UserQueryRepository};
use crate::user::services::UserService;

/// Session lifetime: 24 hours, in nanoseconds.
pub const SESSION_TTL_NS: i64 = 24 * 60 * 60 * 1_000_000_000;

/// Login use-case: delegates credential verification to `UserService`,
/// then issues an opaque Bearer token bound to the user.
/// Time is passed in by the caller so the service stays deterministic in tests.
pub struct AuthService<Q, H, T, G> {
    user_service: UserService<Q, H>,
    token_repo: T,
    token_generator: G,
}

impl<Q, H, T, G> AuthService<Q, H, T, G>
where
    Q: UserQueryRepository,
    H: PasswordHasher,
    T: AuthTokenCommandRepository,
    G: TokenGenerator,
{
    pub fn new(user_service: UserService<Q, H>, token_repo: T, token_generator: G) -> Self {
        Self {
            user_service,
            token_repo,
            token_generator,
        }
    }

    pub async fn login(
        &self,
        email: &str,
        password: &str,
        now_ns: i64,
    ) -> Result<AuthSessionModel, AuthServiceError> {
        let user = self.user_service.authenticate(email, password).await?;

        let token = AuthTokenModel {
            id: Uuid::now_v7(),
            entity_type: AuthEntityTypeEnum::User,
            entity_id: user.id,
            value: self.token_generator.generate(),
            created_at: now_ns,
            valid_due: Some(now_ns + SESSION_TTL_NS),
        };
        self.token_repo.create(&token).await?;

        Ok(AuthSessionModel { user, token })
    }
}

impl<Q, H, T, G> LoginUseCase for AuthService<Q, H, T, G>
where
    Q: UserQueryRepository,
    H: PasswordHasher,
    T: AuthTokenCommandRepository,
    G: TokenGenerator,
{
    async fn login(
        &self,
        email: &str,
        password: &str,
        now_ns: i64,
    ) -> Result<AuthSessionModel, AuthServiceError> {
        Self::login(self, email, password, now_ns).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::errors::AuthTokenRepositoryError;
    use crate::infrastructure::memory::{
        InMemoryAuthTokenCommandRepository, InMemoryUserQueryRepository,
    };
    use crate::user::enums::{UserRoleEnum, UserStatusEnum};
    use crate::user::errors::{PasswordHasherError, UserServiceError};
    use crate::user::models::UserModel;

    const NOW_NS: i64 = 1_730_000_000_000_000_000;
    const STUB_TOKEN: &str = "fixed-token-value";

    struct StubPasswordHasher;

    impl PasswordHasher for StubPasswordHasher {
        async fn hash(&self, password: &str) -> Result<String, PasswordHasherError> {
            Ok(format!("stub:{password}"))
        }

        async fn verify(
            &self,
            password: &str,
            _password_hash: &str,
        ) -> Result<bool, PasswordHasherError> {
            Ok(password == "ok")
        }
    }

    struct StubTokenGenerator;

    impl TokenGenerator for StubTokenGenerator {
        fn generate(&self) -> String {
            STUB_TOKEN.to_owned()
        }
    }

    struct FailingTokenRepository;

    impl AuthTokenCommandRepository for FailingTokenRepository {
        async fn create(&self, _token: &AuthTokenModel) -> Result<(), AuthTokenRepositoryError> {
            Err(AuthTokenRepositoryError::Conflict(
                "forced failure".to_owned(),
            ))
        }

        async fn delete_by_id(&self, _id: Uuid) -> Result<(), AuthTokenRepositoryError> {
            Ok(())
        }

        async fn delete_by_value(&self, _value: &str) -> Result<(), AuthTokenRepositoryError> {
            Ok(())
        }

        async fn delete_by_entity(
            &self,
            _entity_type: AuthEntityTypeEnum,
            _entity_id: Uuid,
        ) -> Result<(), AuthTokenRepositoryError> {
            Ok(())
        }
    }

    fn active_user(email: &str) -> UserModel {
        UserModel {
            id: Uuid::from_u128(42),
            email: email.to_owned(),
            password_hash: "stub:ok".to_owned(),
            role: UserRoleEnum::Admin,
            status: UserStatusEnum::Active,
            created_at: 1,
            deleted_at: None,
        }
    }

    fn service_with(
        user: Option<UserModel>,
    ) -> AuthService<
        InMemoryUserQueryRepository,
        StubPasswordHasher,
        InMemoryAuthTokenCommandRepository,
        StubTokenGenerator,
    > {
        let repo = InMemoryUserQueryRepository::new();
        if let Some(user) = user {
            repo.insert(user);
        }
        AuthService::new(
            UserService::new(repo, StubPasswordHasher),
            InMemoryAuthTokenCommandRepository::new(),
            StubTokenGenerator,
        )
    }

    #[tokio::test]
    async fn login_issues_token_bound_to_user_with_24h_ttl() {
        let user = active_user("admin@example.com");
        let service = service_with(Some(user.clone()));

        let session = service
            .login("admin@example.com", "ok", NOW_NS)
            .await
            .expect("login should succeed");

        assert_eq!(session.user, user);
        assert_eq!(session.token.entity_type, AuthEntityTypeEnum::User);
        assert_eq!(session.token.entity_id, user.id);
        assert_eq!(session.token.value, STUB_TOKEN);
        assert_eq!(session.token.created_at, NOW_NS);
        assert_eq!(session.token.valid_due, Some(NOW_NS + SESSION_TTL_NS));
        assert_eq!(session.token.id.get_version_num(), 7);
    }

    #[tokio::test]
    async fn login_persists_token_via_command_repository() {
        let service = service_with(Some(active_user("admin@example.com")));
        let session = service
            .login("admin@example.com", "ok", NOW_NS)
            .await
            .expect("login");

        let stored = service.token_repo.tokens();
        assert_eq!(stored, vec![session.token]);
    }

    #[tokio::test]
    async fn login_with_wrong_password_issues_no_token() {
        let service = service_with(Some(active_user("admin@example.com")));

        let err = service
            .login("admin@example.com", "wrong", NOW_NS)
            .await
            .expect_err("bad password must fail");

        assert!(matches!(
            err,
            AuthServiceError::User(UserServiceError::InvalidPassword)
        ));
        assert!(service.token_repo.tokens().is_empty());
    }

    #[tokio::test]
    async fn login_with_unknown_email_issues_no_token() {
        let service = service_with(None);

        let err = service
            .login("missing@example.com", "ok", NOW_NS)
            .await
            .expect_err("missing user must fail");

        assert!(matches!(
            err,
            AuthServiceError::User(UserServiceError::NotFound)
        ));
        assert!(service.token_repo.tokens().is_empty());
    }

    #[tokio::test]
    async fn login_with_inactive_user_issues_no_token() {
        let mut user = active_user("blocked@example.com");
        user.status = UserStatusEnum::Blocked;
        let service = service_with(Some(user));

        let err = service
            .login("blocked@example.com", "ok", NOW_NS)
            .await
            .expect_err("blocked user must fail");

        assert!(matches!(
            err,
            AuthServiceError::User(UserServiceError::Inactive)
        ));
        assert!(service.token_repo.tokens().is_empty());
    }

    #[tokio::test]
    async fn login_propagates_token_repository_failure() {
        let repo = InMemoryUserQueryRepository::new();
        repo.insert(active_user("admin@example.com"));
        let service = AuthService::new(
            UserService::new(repo, StubPasswordHasher),
            FailingTokenRepository,
            StubTokenGenerator,
        );

        let err = service
            .login("admin@example.com", "ok", NOW_NS)
            .await
            .expect_err("repository failure must propagate");

        assert!(matches!(err, AuthServiceError::Token(_)));
    }
}
