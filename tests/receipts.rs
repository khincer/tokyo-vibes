use laravel::db;
use laravel::testing::prelude::*;
use serde_json::json;

const TOKEN: &str = "0123456789abcdef0123456789abcdef";
const CANCELLED_TOKEN: &str = "abcdef0123456789abcdef0123456789";
const ALTERED_TOKEN: &str = "1123456789abcdef0123456789abcdef";

#[db::seeder]
async fn issued_orders() -> laravel::Result<()> {
    for (reference, status, token) in [
        ("TV-CONFIRMED", "confirmed", TOKEN),
        ("TV-CANCELLED", "cancelled", CANCELLED_TOKEN),
    ] {
        db::query!(
            "INSERT INTO orders (order_number, checkout_session_id, checkout_key,
                customer_name, customer_phone, delivery_address, status, currency,
                total_cents, confirmed_at, verification_token)
             VALUES ({reference}, 'test-session', {reference}, 'Private Customer',
                '5551234567', 'Private Address', {status}, 'USD', 2500, NOW(), {token})"
        )
        .statement()
        .await?;
    }
    db::query!(
        "WITH item AS (
             INSERT INTO products (name, slug, price_cents)
             VALUES ('Shirt', 'receipt-fixture-shirt', 2500) RETURNING id
         )
         INSERT INTO order_items (order_id, product_id, product_name_snapshot,
            unit_price_cents, quantity, line_total_cents)
         SELECT orders.id, item.id, 'Shirt', 2500, 1, 2500
         FROM orders CROSS JOIN item WHERE orders.order_number = 'TV-CONFIRMED'"
    )
    .statement()
    .await?;
    db::query!(
        "INSERT INTO orders (order_number, checkout_session_id, checkout_key,
            customer_name, customer_phone, delivery_address, currency, total_cents)
         VALUES ('TV-PENDING', 'test-session', 'pending-key', 'Guest',
            '5551234567', 'Test Address', 'USD', 2500)"
    )
    .statement()
    .await?;
    Ok(())
}

#[laravel::test]
async fn the_checkout_session_can_download_the_png(app: Application) {
    app.seed(issued_orders).await;
    app.get("/orders/TV-CONFIRMED/receipt.png")
        .with_session(json!({ "store": { "checkout_session_id": "test-session" } }))
        .await
        .assert_ok()
        .assert_download("TV-CONFIRMED.png")
        .assert_header("content-type", "image/png")
        .assert_header_contains("cache-control", "no-store");

    app.get("/orders/TV-PENDING/receipt.png")
        .with_session(json!({ "store": { "checkout_session_id": "test-session" } }))
        .await
        .assert_not_found();
}

#[laravel::test]
async fn a_valid_receipt_code_opens_the_order_page(app: Application) {
    app.seed(issued_orders).await;

    let verified = app.get(format!("/receipts/verify?token={TOKEN}")).await;
    verified
        .assert_redirect_to("/orders/TV-CONFIRMED/confirmation")
        .assert_header_contains("cache-control", "no-store")
        .assert_header("referrer-policy", "no-referrer");
}

#[laravel::test]
async fn the_order_link_opens_without_the_checkout_session(app: Application) {
    app.seed(issued_orders).await;

    app.get("/orders/TV-CONFIRMED/confirmation")
        .await
        .assert_ok()
        .assert_header_contains("cache-control", "no-store")
        .assert_header("referrer-policy", "no-referrer")
        .assert_header("x-robots-tag", "noindex, nofollow")
        .assert_dont_see("Private Customer")
        .assert_dont_see("Private Address")
        .assert_dont_see("5551234567")
        .assert_inertia()
        .equals("order.phone_hint", "5551")
        .equals("items.0.image_url", serde_json::Value::Null);
    app.get("/orders/TV-CONFIRMED/receipt.png").await.assert_ok();
    app.get("/orders/TV-PENDING/receipt.png").await.assert_not_found();
    app.get("/orders/TV-UNKNOWN/confirmation").await.assert_not_found();
}

#[laravel::test]
async fn cancelled_and_unknown_receipts_do_not_validate(app: Application) {
    app.seed(issued_orders).await;

    for token in [CANCELLED_TOKEN, ALTERED_TOKEN, "unknown", ""] {
        app.get(format!("/receipts/verify?token={token}"))
            .await
            .assert_not_found()
            .assert_header_contains("cache-control", "no-store")
            .assert_dont_see("TV-CANCELLED");
    }
}
