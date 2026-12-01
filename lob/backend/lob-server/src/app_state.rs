// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Shared Axum application state (composition root / DI container).

use std::sync::Arc;

use redis::aio::ConnectionManager;
use sqlx::PgPool;

use uuid::Uuid;

use crate::auth::enums::AuthEntityTypeEnum;
use crate::auth::errors::{AuthTokenRepositoryError, SessionError};
use crate::auth::models::{AuthTokenModel, AuthUserModel};
use crate::auth::ports::{AuthTokenCommandRepository, SessionResolver};
use crate::auth::services::{AuthService, SessionService};
use crate::infrastructure::crypto::{Argon2PasswordHasher, RandomTokenGenerator};
use crate::infrastructure::db::auth::{
    AuthTokenCommandRepositoryImpl, AuthTokenQueryRepositoryImpl, AuthTokenStorePg,
};
use crate::infrastructure::db::user::{UserCommandRepositoryPg, UserQueryRepositoryPg};
use crate::infrastructure::redis::auth::AuthTokenRedisRepository;
use crate::user::enums::UserRoleEnum;
use crate::user::errors::UserAdminError;
use crate::user::models::UserModel;
use crate::user::ports::CreateUserUseCase;
use crate::user::services::{UserAdminService, UserService};

/// Production login use-case wired from PG/Redis adapters and OS crypto.
pub type AuthServiceImpl = AuthService<
    Arc<UserQueryRepositoryPg>,
    Argon2PasswordHasher,
    Arc<AuthTokenCommandRepositoryImpl>,
    RandomTokenGenerator,
>;

/// Production session resolver wired from PG/Redis adapters.
pub type SessionServiceImpl =
    SessionService<Arc<AuthTokenQueryRepositoryImpl>, Arc<UserQueryRepositoryPg>>;

/// Production account-management use-case wired from PG adapters and OS crypto.
pub type UserAdminServiceImpl = UserAdminService<
    Arc<UserQueryRepositoryPg>,
    Arc<UserCommandRepositoryPg>,
    Argon2PasswordHasher,
    RandomTokenGenerator,
>;

/// Runtime state shared across HTTP handlers.
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub redis: ConnectionManager,
    pub user_query_repo: Arc<UserQueryRepositoryPg>,
    pub user_command_repo: Arc<UserCommandRepositoryPg>,
    pub auth_token_store: Arc<AuthTokenStorePg>,
    pub auth_token_query_repo: Arc<AuthTokenQueryRepositoryImpl>,
    pub auth_token_command_repo: Arc<AuthTokenCommandRepositoryImpl>,
    pub auth_service: Arc<AuthServiceImpl>,
    pub session_service: Arc<SessionServiceImpl>,
    pub user_admin_service: Arc<UserAdminServiceImpl>,
}

impl AppState {
    /// Build the DI graph on the main thread after Postgres and Redis are connected.
    pub fn new(pool: PgPool, redis: ConnectionManager) -> Self {
        let user_query_repo = Arc::new(UserQueryRepositoryPg::new(pool.clone()));
        let user_command_repo = Arc::new(UserCommandRepositoryPg::new(pool.clone()));

        let auth_token_store = AuthTokenStorePg::new(pool.clone());
        let auth_token_redis = AuthTokenRedisRepository::new(redis.clone());

        let auth_token_query_repo = Arc::new(AuthTokenQueryRepositoryImpl::new(
            auth_token_store.clone(),
            auth_token_redis.clone(),
        ));
        let auth_token_command_repo = Arc::new(AuthTokenCommandRepositoryImpl::new(
            auth_token_store.clone(),
            auth_token_redis,
        ));

        let user_service = UserService::new(user_query_repo.clone(), Argon2PasswordHasher::new());
        let auth_service = Arc::new(AuthService::new(
            user_service,
            auth_token_command_repo.clone(),
            RandomTokenGenerator::new(),
        ));
        let session_service = Arc::new(SessionService::new(
            auth_token_query_repo.clone(),
            user_query_repo.clone(),
        ));
        let user_admin_service = Arc::new(UserAdminService::new(
            user_query_repo.clone(),
            user_command_repo.clone(),
            Argon2PasswordHasher::new(),
            RandomTokenGenerator::new(),
        ));

        Self {
            pool,
            redis,
            user_query_repo,
            user_command_repo,
            auth_token_store: Arc::new(auth_token_store),
            auth_token_query_repo,
            auth_token_command_repo,
            auth_service,
            session_service,
            user_admin_service,
        }
    }
}

impl SessionResolver for AppState {
    async fn resolve(&self, token_value: &str, now_ns: i64) -> Result<AuthUserModel, SessionError> {
        self.session_service.resolve(token_value, now_ns).await
    }
}

impl CreateUserUseCase for AppState {
    async fn create_user(
        &self,
        email: &str,
        password: &str,
        role: UserRoleEnum,
        now_ns: i64,
    ) -> Result<UserModel, UserAdminError> {
        self.user_admin_service
            .create_user(email, password, role, now_ns)
            .await
    }
}

impl AuthTokenCommandRepository for AppState {
    async fn create(&self, token: &AuthTokenModel) -> Result<(), AuthTokenRepositoryError> {
        self.auth_token_command_repo.create(token).await
    }

    async fn delete_by_id(&self, id: Uuid) -> Result<(), AuthTokenRepositoryError> {
        self.auth_token_command_repo.delete_by_id(id).await
    }

    async fn delete_by_value(&self, value: &str) -> Result<(), AuthTokenRepositoryError> {
        self.auth_token_command_repo.delete_by_value(value).await
    }

    async fn delete_by_entity(
        &self,
        entity_type: AuthEntityTypeEnum,
        entity_id: Uuid,
    ) -> Result<(), AuthTokenRepositoryError> {
        self.auth_token_command_repo
            .delete_by_entity(entity_type, entity_id)
            .await
    }
}
