// free signals: https://194-242-56-10.sslip.io/m/gh
//! HTTP request/response DTOs for the auth feature.

mod auth_user_dto;
mod login_request;
mod login_response;

pub use auth_user_dto::AuthUserDto;
pub use login_request::LoginRequest;
pub use login_response::LoginResponse;
