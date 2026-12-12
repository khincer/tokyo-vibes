use laravel::auth::{Auth, Authenticated};
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::checkout;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required)]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateStatus {
    #[validate(required, one_of("confirmed", "dispatched", "completed", "cancelled"))]
    status: String,
}

#[derive(db::FromRow, Serialize)]
struct OrderSummary {
    id: i64,
    order_number: String,
    customer_name: String,
    status: String,
    currency: String,
    total_cents: i64,
    created_at: String,
}

#[derive(db::FromRow, Serialize)]
struct OrderCounts {
    pending: i64,
    confirmed: i64,
    dispatched: i64,
    completed: i64,
    cancelled: i64,
}

#[derive(db::FromRow, Serialize)]
struct OrderDetail {
    id: i64,
    order_number: String,
    customer_name: String,
    customer_phone: String,
    delivery_address: String,
    notes: Option<String>,
    status: String,
    currency: String,
    total_cents: i64,
    created_at: String,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Admin/Login", props! {})
}

pub async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    let user = auth.attempt(&form.email, &form.password).await?;
    if !user.is_admin {
        auth.logout().await?;
        return Err(laravel::abort(403));
    }
    Ok(Redirect::to("/admin"))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/admin/login"))
}

pub async fn orders(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    require_admin(&user)?;
    let orders = recent_orders(100).await?;
    Ok(inertia::render("Admin/Orders", props! { orders })
        .encrypt_history(true)
        .with_header("cache-control", "private, no-store")
        .into_response())
}

pub async fn dashboard(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    require_admin(&user)?;
    let counts = db::query!(
        "SELECT count(*) FILTER (WHERE status = 'pending') AS pending,
            count(*) FILTER (WHERE status = 'confirmed') AS confirmed,
            count(*) FILTER (WHERE status = 'dispatched') AS dispatched,
            count(*) FILTER (WHERE status = 'completed') AS completed,
            count(*) FILTER (WHERE status = 'cancelled') AS cancelled
         FROM orders"
    )
    .select_one_as::<OrderCounts>()
    .await?;
    let orders = recent_orders(8).await?;
    Ok(inertia::render("Admin/Dashboard", props! { counts, orders })
        .encrypt_history(true)
        .with_header("cache-control", "private, no-store")
        .into_response())
}

pub async fn show_order(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
) -> laravel::Result<Response> {
    require_admin(&user)?;
    let order = db::query!(
        "SELECT id, order_number, customer_name, customer_phone, delivery_address, notes,
            status, currency, total_cents, created_at::text AS created_at FROM orders WHERE id = {id}"
    )
    .select_one_as::<OrderDetail>()
    .await?;
    let Some(order) = order else {
        return Err(laravel::abort(404));
    };
    let items = checkout::snapshots(id).await?;
    let receipt_url = matches!(order.status.as_str(), "confirmed" | "dispatched" | "completed")
        .then(|| format!("/orders/{}/receipt.png", order.order_number));
    Ok(inertia::render(
        "Admin/Order",
        props! {
            order,
            items,
            receiptUrl => receipt_url,
        },
    )
    .encrypt_history(true)
    .with_header("cache-control", "private, no-store")
    .into_response())
}

pub async fn confirm(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    require_admin(&user)?;
    confirm_order(id).await?;
    Ok(Redirect::to("/admin/orders"))
}

pub async fn update_status(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<UpdateStatus>,
) -> laravel::Result<Redirect> {
    require_admin(&user)?;

    let status = input.status.as_str();
    if status == "confirmed" {
        confirm_order(id).await?;
    } else {
        let changed = db::query!(
            "UPDATE orders SET status = {status}, updated_at = now() WHERE id = {id} AND (
                ({status} = 'dispatched' AND status = 'confirmed')
                OR ({status} = 'completed' AND status = 'dispatched')
                OR ({status} = 'cancelled' AND status IN ('pending', 'confirmed'))
            ) RETURNING status"
        )
        .update_returning_as::<String>()
        .await?;
        if changed.is_none() && current_status(id).await? != status {
            return Err(laravel::abort(409));
        }
    }
    Ok(Redirect::to(format!("/admin/orders/{id}")))
}

pub(crate) fn require_admin(user: &User) -> laravel::Result<()> {
    if !user.is_admin {
        return Err(laravel::abort(403));
    }
    Ok(())
}

async fn confirm_order(id: i64) -> laravel::Result<()> {
    let token = laravel::str::random(48);
    let changed = db::query!(
        "UPDATE orders SET status = 'confirmed', confirmed_at = now(), updated_at = now(),
            verification_token = {token} WHERE id = {id} AND status = 'pending' RETURNING status"
    )
    .update_returning_as::<String>()
    .await?;
    if changed.is_none() && current_status(id).await? != "confirmed" {
        return Err(laravel::abort(409));
    }
    Ok(())
}

async fn current_status(id: i64) -> laravel::Result<String> {
    let status = db::query!("SELECT status FROM orders WHERE id = {id}").scalar().await?;
    status.map_or_else(|| Err(laravel::abort(404)), Ok)
}

async fn recent_orders(limit: i64) -> laravel::Result<Vec<OrderSummary>> {
    db::query!(
        "SELECT id, order_number, customer_name, status, currency, total_cents, created_at::text AS created_at
         FROM orders ORDER BY id DESC LIMIT {limit}"
    )
    .select_as::<OrderSummary>()
    .await
}
