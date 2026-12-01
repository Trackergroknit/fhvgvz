// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Auth feature module (Bearer tokens for LOB admin).

pub mod controllers;
pub mod dto;
pub mod enums;
pub mod errors;
pub mod extractors;
pub mod models;
pub mod ports;
pub mod services;

pub use dto::{AuthUserDto, LoginRequest, LoginResponse};
pub use enums::AuthEntityTypeEnum;
pub use errors::{
    AuthApiError, AuthServiceError, AuthTokenRepositoryError, LoginValidationError, SessionError,
};
pub use extractors::{AdminUser, AuthUser};
pub use models::{AuthSessionModel, AuthTokenModel, AuthUserModel};
pub use ports::{
    AuthTokenCommandRepository, AuthTokenQueryRepository, LoginUseCase, SessionResolver,
    TokenGenerator,
};
pub use services::{AuthService, SESSION_TTL_NS, SessionService};
