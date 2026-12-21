mod admin;
mod inspire;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
}

#[cfg(test)]
mod tests {
    use laravel::db;
    use laravel::testing::prelude::*;

    #[laravel::test(app = crate::testing::create)]
    async fn provisioning_generates_and_displays_a_password(app: Application) -> laravel::Result<()> {
        let result = app
            .command_args(["admin:create", "Shop Admin", "ADMIN@example.com"])
            .await;
        result.assert_successful();
        let password = result
            .output()
            .trim()
            .strip_prefix("Password: ")
            .expect("generated password");
        assert_eq!(password.len(), 12);
        assert!(password.bytes().all(|byte| byte.is_ascii_alphanumeric()));
        result.assert_error_output_missing(password);

        app.assert_database_has("users", json!({ "email": "admin@example.com", "is_admin": true }))
            .await;
        let stored: String = db::query!("SELECT password FROM users WHERE email = 'admin@example.com'")
            .scalar()
            .await?
            .expect("admin password stored");
        assert!(laravel::hash::check(password, &stored).await);
        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn provisioning_accepts_an_eight_character_password(app: Application) -> laravel::Result<()> {
        let result = app
            .command_args(["admin:create", "Shop Admin", "admin@example.com", "--length", "8"])
            .await;
        result.assert_successful();
        let password = result
            .output()
            .trim()
            .strip_prefix("Password: ")
            .expect("generated password");
        assert_eq!(password.len(), 8);
        let stored: String = db::query!("SELECT password FROM users WHERE email = 'admin@example.com'")
            .scalar()
            .await?
            .expect("admin password stored");
        assert!(laravel::hash::check(password, &stored).await);
        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn provisioning_rejects_invalid_password_lengths(app: Application) -> laravel::Result<()> {
        for length in ["0", "7", "73"] {
            app.command_args(["admin:create", "Shop Admin", "admin@example.com", "--length", length])
                .await
                .assert_failed()
                .assert_output_missing("Password:")
                .assert_error_output_contains("Use a password length between 8 and 72 characters.");
        }
        app.assert_database_count("users", 0).await;
        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn provisioning_does_not_promote_or_replace_an_existing_user(app: Application) -> laravel::Result<()> {
        db::query!(
            "INSERT INTO users (name, email, password, created_at, updated_at)
                    VALUES ('Existing User', 'Owner@example.com', 'unchanged', now(), now())"
        )
        .insert()
        .await?;

        app.command_args(["admin:create", "Shop Admin", "owner@example.com"])
            .await
            .assert_failed()
            .assert_output_missing("Password:")
            .assert_error_output_contains("A user with that email already exists.");
        app.assert_database_has(
            "users",
            json!({ "email": "Owner@example.com", "password": "unchanged", "is_admin": false }),
        )
        .await;
        app.assert_database_missing("users", json!({ "email": "owner@example.com" }))
            .await;
        Ok(())
    }

    #[laravel::test(app = crate::testing::create)]
    async fn demo_catalog_can_be_seeded_twice_without_creating_users(app: Application) -> laravel::Result<()> {
        for _ in 0..2 {
            app.command("db:seed demo_catalog").await.assert_successful();
        }
        app.assert_database_count("products", 2).await;
        app.assert_database_count("product_variants", 8).await;
        app.assert_database_count("users", 0).await;
        Ok(())
    }
}
