use laravel::auth::{Auth, Authenticated};
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::checkout;
use crate::models::User;

const ORDERS_PER_PAGE: i64 = 25;
const ORDER_STATUSES: [&str; 5] = ["pending", "confirmed", "dispatched", "completed", "cancelled"];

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
    #[validate(one_of("board"))]
    from: Option<String>,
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

#[derive(Default, db::FromRow, Serialize)]
struct OrderCounts {
    pending: i64,
    confirmed: i64,
    dispatched: i64,
    completed: i64,
    cancelled: i64,
}

impl OrderCounts {
    /// An empty status counts every order.
    fn matching(&self, status: &str) -> i64 {
        match status {
            "pending" => self.pending,
            "confirmed" => self.confirmed,
            "dispatched" => self.dispatched,
            "completed" => self.completed,
            "cancelled" => self.cancelled,
            _ => self.pending + self.confirmed + self.dispatched + self.completed + self.cancelled,
        }
    }
}

#[derive(Serialize)]
struct AppliedFilters {
    status: String,
    search: String,
}

#[derive(Serialize)]
struct Pagination {
    page: i64,
    last_page: i64,
    total: i64,
    from: i64,
    to: i64,
}

#[derive(Serialize)]
struct Board {
    pending: Vec<OrderSummary>,
    confirmed: Vec<OrderSummary>,
    dispatched: Vec<OrderSummary>,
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

#[laravel::query]
pub struct OrderFilters {
    status: Option<String>,
    search: Option<String>,
    page: Option<String>,
}

pub async fn orders(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<OrderFilters>,
) -> laravel::Result<Response> {
    require_admin(&user)?;
    let status = filters
        .status
        .filter(|status| ORDER_STATUSES.contains(&status.as_str()))
        .unwrap_or_default();
    let search: String = filters.search.unwrap_or_default().trim().chars().take(100).collect();
    let counts = order_counts(&search).await?;
    let total = counts.matching(&status);
    let last_page = ((total + ORDERS_PER_PAGE - 1) / ORDERS_PER_PAGE).max(1);
    let requested = filters.page.and_then(|page| page.parse::<i64>().ok()).unwrap_or(1);
    let page = requested.clamp(1, last_page);
    let offset = (page - 1) * ORDERS_PER_PAGE;
    let orders = orders_page(&status, &search, offset).await?;
    let to = offset + orders.len() as i64;
    let from = if orders.is_empty() { 0 } else { offset + 1 };
    Ok(inertia::render(
        "Admin/Orders",
        props! {
            orders,
            counts,
            filters => AppliedFilters { status, search },
            pagination => Pagination { page, last_page, total, from, to },
        },
    )
    .encrypt_history(true)
    .with_header("cache-control", "private, no-store")
    .into_response())
}

pub async fn dashboard(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    require_admin(&user)?;
    let counts = order_counts("").await?;
    let board = Board {
        pending: open_orders("pending").await?,
        confirmed: open_orders("confirmed").await?,
        dispatched: open_orders("dispatched").await?,
    };
    let closed = closed_orders().await?;
    let has_products: bool = db::query!("SELECT EXISTS (SELECT 1 FROM products WHERE currency = 'NIO')")
        .scalar()
        .await?
        .unwrap_or(false);
    Ok(inertia::render(
        "Admin/Dashboard",
        props! { counts, board, closed, hasProducts => has_products },
    )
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
    if input.from.is_some() {
        return Ok(Redirect::to("/admin"));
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

async fn order_counts(search: &str) -> laravel::Result<OrderCounts> {
    let counts = db::query!(
        "SELECT count(*) FILTER (WHERE status = 'pending') AS pending,
            count(*) FILTER (WHERE status = 'confirmed') AS confirmed,
            count(*) FILTER (WHERE status = 'dispatched') AS dispatched,
            count(*) FILTER (WHERE status = 'completed') AS completed,
            count(*) FILTER (WHERE status = 'cancelled') AS cancelled
         FROM orders
         WHERE position(replace(lower({search}), '-', '') in replace(lower(order_number), '-', '')) > 0
            OR position(lower({search}) in lower(customer_name)) > 0"
    )
    .select_one_as::<OrderCounts>()
    .await?;
    Ok(counts.unwrap_or_default())
}

// `position` rather than `LIKE` so that `%`, `_` and `\` in a search match literally.
async fn orders_page(status: &str, search: &str, offset: i64) -> laravel::Result<Vec<OrderSummary>> {
    db::query!(
        "SELECT id, order_number, customer_name, status, currency, total_cents, created_at::text AS created_at
         FROM orders
         WHERE ({status} = '' OR status = {status})
            AND (position(replace(lower({search}), '-', '') in replace(lower(order_number), '-', '')) > 0
                OR position(lower({search}) in lower(customer_name)) > 0)
         ORDER BY orders.created_at DESC, id DESC LIMIT {ORDERS_PER_PAGE} OFFSET {offset}"
    )
    .select_as::<OrderSummary>()
    .await
}

async fn open_orders(status: &str) -> laravel::Result<Vec<OrderSummary>> {
    db::query!(
        "SELECT id, order_number, customer_name, status, currency, total_cents, created_at::text AS created_at
         FROM orders WHERE status = {status} ORDER BY orders.created_at, id LIMIT 20"
    )
    .select_as::<OrderSummary>()
    .await
}

async fn closed_orders() -> laravel::Result<Vec<OrderSummary>> {
    db::query!(
        "SELECT id, order_number, customer_name, status, currency, total_cents, created_at::text AS created_at
         FROM orders WHERE status IN ('completed', 'cancelled') ORDER BY updated_at DESC, id DESC LIMIT 5"
    )
    .select_as::<OrderSummary>()
    .await
}
