//! Handler for `lob-cli users`: talks to PostgreSQL only (no Redis needed).

use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Context;
use lob_server::infrastructure::crypto::{Argon2PasswordHasher, RandomTokenGenerator};
use lob_server::infrastructure::db::user::{UserCommandRepositoryPg, UserQueryRepositoryPg};
use lob_server::user::services::UserAdminService;
use lob_server::{DbConfig, create_pool, load_env_file, run_migrations};

use crate::users_action::UsersAction;

pub async fn run(action: UsersAction) -> anyhow::Result<()> {
    load_env_file();
    let config = DbConfig::from_env().context("DB config from env")?;
    let pool = create_pool(&config).await?;
    run_migrations(&pool).await?;

    let service = UserAdminService::new(
        UserQueryRepositoryPg::new(pool.clone()),
        UserCommandRepositoryPg::new(pool.clone()),
        Argon2PasswordHasher::new(),
        RandomTokenGenerator::new(),
    );
    let now_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock is before UNIX epoch")
        .as_nanos() as i64;

    match action {
        UsersAction::Create { email, role } => {
            let password = rpassword::prompt_password("Password (min 10 chars): ")
                .context("password prompt")?;
            let user = service
                .create_account(&email, &password, role.into(), now_ns)
                .await
                .context("create account")?;
            println!(
                "Created {} id={} role={} status=active",
                user.email, user.id, user.role
            );
        }
        UsersAction::ResetPassword { email } => {
            let temporary = service
                .reset_password(&email)
                .await
                .context("reset password")?;
            println!("Temporary password for {email} (shown once, change after login):");
            println!("{temporary}");
        }
    }

    Ok(())
}
