use laravel::http::Download;
use laravel::prelude::*;
use laravel::{auth::Auth, db};

use crate::http::handlers::store::CHECKOUT_SESSION_KEY;
use crate::models::User;

#[path = "../../store/receipt_image.rs"]
mod receipt_image;
use receipt_image::{ReceiptImage, ReceiptImageLine, render_receipt};

const PRIVACY_HEADERS: [(&str, &str); 3] = [
    ("cache-control", "private, no-store"),
    ("referrer-policy", "no-referrer"),
    ("x-robots-tag", "noindex, nofollow"),
];

#[laravel::query]
pub struct VerifyQuery {
    token: Option<String>,
}

pub async fn verify(Query(query): Query<VerifyQuery>) -> laravel::Result<Response> {
    let Some(token) = query
        .token
        .filter(|token| (32..=160).contains(&token.len()) && token.bytes().all(|byte| byte.is_ascii_alphanumeric()))
    else {
        return Ok(invalid());
    };

    let reference = db::query!(
        "SELECT order_number FROM orders WHERE verification_token = {token}
         AND status IN ('confirmed', 'dispatched', 'completed')"
    )
    .scalar::<String>()
    .await?;

    Ok(match reference {
        Some(reference) => format!("Valid receipt\nOrder reference: {reference}\n").with_headers(PRIVACY_HEADERS),
        None => invalid(),
    })
}

pub async fn download(
    Params(reference): Params<String>,
    session: Session,
    auth: Auth<User>,
) -> laravel::Result<Response> {
    let checkout_session_id = session.get::<String>(CHECKOUT_SESSION_KEY);
    let is_admin = auth.user().await?.is_some_and(|user| user.is_admin);
    let order = db::query!(
        "SELECT id, currency, total_cents, verification_token,
                TO_CHAR(confirmed_at AT TIME ZONE 'UTC', 'YYYY-MM-DD') AS confirmed_date
         FROM orders WHERE order_number = {reference}
         AND ({is_admin} OR checkout_session_id = {checkout_session_id})
         AND status IN ('confirmed', 'dispatched', 'completed')"
    )
    .select_one_as::<IssuedOrder>()
    .await?
    .or_abort(404)?;

    let items = db::query!(
        "SELECT product_name_snapshot, variant_name_snapshot, quantity, line_total_cents
         FROM order_items WHERE order_id = {order.id} ORDER BY id"
    )
    .select_as::<IssuedItem>()
    .await?;

    let verification_url = format!(
        "{}/receipts/verify?token={}",
        laravel::config().app.url.trim_end_matches('/'),
        order.verification_token
    );
    let filename = format!("{reference}.png");
    let png = tokio::task::spawn_blocking(move || {
        let descriptions: Vec<_> = items
            .iter()
            .map(|item| match &item.variant_name_snapshot {
                Some(variant) => format!("{} ({variant})", item.product_name_snapshot),
                None => item.product_name_snapshot.clone(),
            })
            .collect();
        let lines: Vec<_> = items
            .iter()
            .zip(&descriptions)
            .map(|(item, description)| ReceiptImageLine {
                description,
                quantity: item.quantity as u32,
                total_minor: item.line_total_cents,
            })
            .collect();
        render_receipt(&ReceiptImage {
            order_reference: &reference,
            confirmed_date: &order.confirmed_date,
            currency: &order.currency,
            total_minor: order.total_cents,
            lines: &lines,
            verification_url: &verification_url,
        })
    })
    .await
    .map_err(|_| laravel::abort(500))?
    .map_err(|_| laravel::abort(500))?;

    Ok(Download::new(filename, png)
        .with_headers(PRIVACY_HEADERS)
        .into_response())
}

fn invalid() -> Response {
    (StatusCode::NOT_FOUND, "Receipt could not be verified.\n").with_headers(PRIVACY_HEADERS)
}

#[derive(db::FromRow)]
struct IssuedOrder {
    id: i64,
    currency: String,
    total_cents: i64,
    verification_token: String,
    confirmed_date: String,
}

#[derive(db::FromRow)]
struct IssuedItem {
    product_name_snapshot: String,
    variant_name_snapshot: Option<String>,
    quantity: i32,
    line_total_cents: i64,
}
