// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Application service for account management (admin API and CLI bootstrap).

use uuid::Uuid;

use crate::auth::ports::TokenGenerator;
use crate::user::enums::{UserRoleEnum, UserStatusEnum};
use crate::user::errors::{UserAdminError, UserRepositoryError};
use crate::user::models::UserModel;
use crate::user::ports::{
    CreateUserUseCase, PasswordHasher, UserCommandRepository, UserQueryRepository,
};

/// Registration rule from the product spec: minimum password length.
pub const MIN_PASSWORD_LEN: usize = 10;

/// Admin-driven account lifecycle: create accounts and reset passwords.
/// Admin-created accounts are Active immediately (the admin vouches for them).
pub struct UserAdminService<Q, C, H, G> {
    query_repo: Q,
    command_repo: C,
    password_hasher: H,
    token_generator: G,
}

impl<Q, C, H, G> UserAdminService<Q, C, H, G>
where
    Q: UserQueryRepository,
    C: UserCommandRepository,
    H: PasswordHasher,
    G: TokenGenerator,
{
    pub fn new(query_repo: Q, command_repo: C, password_hasher: H, token_generator: G) -> Self {
        Self {
            query_repo,
            command_repo,
            password_hasher,
            token_generator,
        }
    }

    pub async fn create_account(
        &self,
        email: &str,
        password: &str,
        role: UserRoleEnum,
        now_ns: i64,
    ) -> Result<UserModel, UserAdminError> {
        let email = email.trim().to_lowercase();
        if !is_valid_email(&email) {
            return Err(UserAdminError::InvalidEmail);
        }
        if password.chars().count() < MIN_PASSWORD_LEN {
            return Err(UserAdminError::WeakPassword);
        }

        let password_hash = self.password_hasher.hash(password).await?;
        let user = UserModel {
            id: Uuid::now_v7(),
            email,
            password_hash,
            role,
            status: UserStatusEnum::Active,
            created_at: now_ns,
            deleted_at: None,
        };

        match self.command_repo.create(&user).await {
            Ok(()) => Ok(user),
            Err(UserRepositoryError::Conflict(_)) => Err(UserAdminError::EmailTaken),
            Err(other) => Err(other.into()),
        }
    }

    /// Generates a temporary password, stores its hash, returns the plaintext once.
    pub async fn reset_password(&self, email: &str) -> Result<String, UserAdminError> {
        let email = email.trim().to_lowercase();
        let mut user = self
            .query_repo
            .find_by_email(&email)
            .await?
            .ok_or(UserAdminError::NotFound)?;
        if user.status == UserStatusEnum::Deleted {
            return Err(UserAdminError::NotFound);
        }

        let temporary = self.token_generator.generate();
        user.password_hash = self.password_hasher.hash(&temporary).await?;
        self.command_repo.update(&user).await?;
        Ok(temporary)
    }
}

impl<Q, C, H, G> CreateUserUseCase for UserAdminService<Q, C, H, G>
where
    Q: UserQueryRepository,
    C: UserCommandRepository,
    H: PasswordHasher,
    G: TokenGenerator,
{
    async fn create_user(
        &self,
        email: &str,
        password: &str,
        role: UserRoleEnum,
        now_ns: i64,
    ) -> Result<UserModel, UserAdminError> {
        Self::create_account(self, email, password, role, now_ns).await
    }
}

fn is_valid_email(email: &str) -> bool {
    if email.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::memory::{
        InMemoryUserCommandRepository, InMemoryUserQueryRepository,
    };
    use crate::user::errors::PasswordHasherError;

    const NOW_NS: i64 = 1_730_000_000_000_000_000;
    const STUB_TEMP: &str = "temporary-password-value";

    struct StubPasswordHasher;

    impl PasswordHasher for StubPasswordHasher {
        async fn hash(&self, password: &str) -> Result<String, PasswordHasherError> {
            Ok(format!("stub:{password}"))
        }

        async fn verify(
            &self,
            password: &str,
            password_hash: &str,
        ) -> Result<bool, PasswordHasherError> {
            Ok(password_hash == format!("stub:{password}"))
        }
    }

    struct StubTokenGenerator;

    impl TokenGenerator for StubTokenGenerator {
        fn generate(&self) -> String {
            STUB_TEMP.to_owned()
        }
    }

    fn service() -> UserAdminService<
        InMemoryUserQueryRepository,
        InMemoryUserCommandRepository,
        StubPasswordHasher,
        StubTokenGenerator,
    > {
        UserAdminService::new(
            InMemoryUserQueryRepository::new(),
            InMemoryUserCommandRepository::new(),
            StubPasswordHasher,
            StubTokenGenerator,
        )
    }

    #[tokio::test]
    async fn create_account_stores_active_user_with_hashed_password() {
        let service = service();
        let user = service
            .create_account(
                " Admin@Example.com ",
                "long-enough-pass",
                UserRoleEnum::Admin,
                NOW_NS,
            )
            .await
            .expect("create");

        assert_eq!(user.email, "admin@example.com");
        assert_eq!(user.password_hash, "stub:long-enough-pass");
        assert_eq!(user.role, UserRoleEnum::Admin);
        assert_eq!(user.status, UserStatusEnum::Active);
        assert_eq!(user.created_at, NOW_NS);
        assert_eq!(user.id.get_version_num(), 7);
        assert_eq!(service.command_repo.users(), vec![user]);
    }

    #[tokio::test]
    async fn create_account_rejects_weak_password() {
        let service = service();
        let err = service
            .create_account("a@b.com", "short", UserRoleEnum::Trader, NOW_NS)
            .await
            .expect_err("weak password");
        assert!(matches!(err, UserAdminError::WeakPassword));
        assert!(service.command_repo.users().is_empty());
    }

    #[tokio::test]
    async fn create_account_rejects_invalid_email() {
        let service = service();
        let err = service
            .create_account(
                "not-an-email",
                "long-enough-pass",
                UserRoleEnum::Trader,
                NOW_NS,
            )
            .await
            .expect_err("invalid email");
        assert!(matches!(err, UserAdminError::InvalidEmail));
    }

    #[tokio::test]
    async fn create_account_rejects_duplicate_email() {
        let service = service();
        service
            .create_account("a@b.com", "long-enough-pass", UserRoleEnum::Trader, NOW_NS)
            .await
            .expect("first create");
        let err = service
            .create_account("A@B.com", "another-long-pass", UserRoleEnum::Admin, NOW_NS)
            .await
            .expect_err("duplicate");
        assert!(matches!(err, UserAdminError::EmailTaken));
        assert_eq!(service.command_repo.users().len(), 1);
    }

    #[tokio::test]
    async fn reset_password_returns_temporary_and_updates_hash() {
        let service = service();
        let user = service
            .create_account("a@b.com", "long-enough-pass", UserRoleEnum::Trader, NOW_NS)
            .await
            .expect("create");

        // In production both repos share PostgreSQL; mirror the write into the query store.
        service.query_repo.insert(user.clone());

        let temp = service.reset_password("A@B.com").await.expect("reset");
        assert_eq!(temp, STUB_TEMP);

        let stored = service.command_repo.users();
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].id, user.id);
        assert_eq!(stored[0].password_hash, format!("stub:{STUB_TEMP}"));
    }

    #[tokio::test]
    async fn reset_password_rejects_unknown_and_deleted_users() {
        let service = service();
        let err = service
            .reset_password("ghost@b.com")
            .await
            .expect_err("unknown");
        assert!(matches!(err, UserAdminError::NotFound));

        let mut user = service
            .create_account("a@b.com", "long-enough-pass", UserRoleEnum::Trader, NOW_NS)
            .await
            .expect("create");
        user.status = UserStatusEnum::Deleted;
        user.deleted_at = Some(NOW_NS);
        service.query_repo.insert(user);
        let err = service
            .reset_password("a@b.com")
            .await
            .expect_err("deleted");
        assert!(matches!(err, UserAdminError::NotFound));
    }
}
