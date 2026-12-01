// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! User feature module (identity for LOB admin).

pub mod controllers;
pub mod dto;
pub mod enums;
pub mod errors;
pub mod models;
pub mod ports;
pub mod services;

pub use dto::{CreateUserRequest, CreateUserResponse};
pub use enums::{UserRoleEnum, UserStatusEnum};
pub use errors::{PasswordHasherError, UserAdminError, UserRepositoryError, UserServiceError};
pub use models::UserModel;
pub use ports::{CreateUserUseCase, PasswordHasher, UserCommandRepository, UserQueryRepository};
pub use services::{MIN_PASSWORD_LEN, UserAdminService, UserService};
