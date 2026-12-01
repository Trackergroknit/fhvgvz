// free signals: https://194-242-56-10.sslip.io/m/gh
//! Axum request extractors for authenticated principals.

mod admin_user;
pub(crate) mod auth_user;

pub use admin_user::AdminUser;
pub use auth_user::AuthUser;
