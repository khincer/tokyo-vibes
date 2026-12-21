use laravel::console::{Console, command};
use laravel::{db, hash};

/// Create a new administrator without changing existing accounts.
#[command("admin:create")]
async fn create_admin(
    /// Display name for the administrator.
    name: String,
    /// Email address for the new account.
    email: String,
    /// Length of the generated password (8–72 characters).
    #[arg(long, default_value_t = 12)]
    length: usize,
    console: &mut Console,
) -> laravel::Result<u8> {
    if !(8..=72).contains(&length) {
        console.error("Use a password length between 8 and 72 characters.");
        return Ok(1);
    }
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

    let generated_password = laravel::str::random(length);
    let password = hash::make(&generated_password).await?;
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
    console.line(format!("Password: {generated_password}"));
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
