use laravel::console::{Console, command};
use laravel::{db, hash};

/// Create a new administrator without changing existing accounts.
#[command("admin:create")]
async fn create_admin(
    /// Display name for the administrator.
    name: String,
    /// Email address for the new account.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let name = name.trim();
    let email = email.trim().to_ascii_lowercase();
    if name.is_empty() || name.chars().count() > 255 || !valid_email(&email) {
        console.error("Enter a name of 1–255 characters and a valid email address.");
        return Ok(1);
    }

    let existing: bool = db::query!("SELECT EXISTS (SELECT 1 FROM users WHERE lower(email) = {email})")
        .scalar()
        .await?
        .unwrap_or(false);
    if existing {
        console.error("A user with that email already exists.");
        return Ok(1);
    }

    let password = console.password("Choose an admin password").required(true).await?;
    if password.chars().count() < 15 || password.len() > 72 {
        console.error("Use at least 15 characters and no more than 72 bytes.");
        return Ok(1);
    }
    let confirmation = console.password("Confirm the admin password").required(true).await?;
    if password != confirmation {
        console.error("The passwords did not match.");
        return Ok(1);
    }

    let password = hash::make(password).await?;
    let password = password.as_str();
    let created = db::query!(
        "INSERT INTO users (name, email, password, is_admin, created_at, updated_at)
         SELECT {name}, {email}, {password}, true, now(), now()
         WHERE NOT EXISTS (SELECT 1 FROM users WHERE lower(email) = {email})
         ON CONFLICT (email) DO NOTHING
         RETURNING id"
    )
    .insert_returning_id()
    .await?;
    if created.is_none() {
        console.error("A user with that email already exists.");
        return Ok(1);
    }

    console.success("Administrator created.");
    Ok(0)
}

fn valid_email(email: &str) -> bool {
    email.len() <= 254
        && email
            .chars()
            .all(|character| !character.is_whitespace() && !character.is_control())
        && email.split_once('@').is_some_and(|(user, domain)| {
            !user.is_empty()
                && domain
                    .split_once('.')
                    .is_some_and(|(first, rest)| !first.is_empty() && !rest.is_empty())
                && !domain.contains('@')
        })
}
