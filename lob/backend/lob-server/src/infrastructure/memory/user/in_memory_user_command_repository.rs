// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! In-memory adapter for [`UserCommandRepository`].
//!
//! Intended for unit tests — not a production substitute for PostgreSQL.

use std::sync::Mutex;

use uuid::Uuid;

use crate::user::enums::UserStatusEnum;
use crate::user::errors::UserRepositoryError;
use crate::user::models::UserModel;
use crate::user::ports::UserCommandRepository;

/// `Vec`-backed write repository for users (enforces email uniqueness like PG).
#[derive(Debug, Default)]
pub struct InMemoryUserCommandRepository {
    users: Mutex<Vec<UserModel>>,
}

impl InMemoryUserCommandRepository {
    pub fn new() -> Self {
        Self::default()
    }

    /// Snapshot of stored users for test assertions.
    pub fn users(&self) -> Vec<UserModel> {
        self.users.lock().expect("in-memory user list lock").clone()
    }
}

impl UserCommandRepository for InMemoryUserCommandRepository {
    async fn create(&self, user: &UserModel) -> Result<(), UserRepositoryError> {
        let mut guard = self.users.lock().expect("in-memory user list lock");
        if guard.iter().any(|u| u.email == user.email) {
            return Err(UserRepositoryError::Conflict(format!(
                "email {}",
                user.email
            )));
        }
        guard.push(user.clone());
        Ok(())
    }

    async fn update(&self, user: &UserModel) -> Result<(), UserRepositoryError> {
        let mut guard = self.users.lock().expect("in-memory user list lock");
        let slot = guard
            .iter_mut()
            .find(|u| u.id == user.id)
            .ok_or(UserRepositoryError::NotFound)?;
        *slot = user.clone();
        Ok(())
    }

    async fn soft_delete(&self, id: Uuid, deleted_at: i64) -> Result<(), UserRepositoryError> {
        let mut guard = self.users.lock().expect("in-memory user list lock");
        let slot = guard
            .iter_mut()
            .find(|u| u.id == id)
            .ok_or(UserRepositoryError::NotFound)?;
        slot.status = UserStatusEnum::Deleted;
        slot.deleted_at = Some(deleted_at);
        Ok(())
    }
}
