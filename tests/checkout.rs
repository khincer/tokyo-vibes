use app::models::User;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn cart_dropdown_uses_private_json_and_mutations_return_to_the_current_shop_page(
    app: Application,
) -> laravel::Result<()> {
    app.get("/cart").await.assert_redirect_to("/?cart=1");
    app.get("/checkout").await.assert_redirect_to("/?checkout=1");
    let id = product().await?;
    let id_field = id.to_string();
    let product_page = "/products/shirt";
    let catalog_page = "/products?sort=recent";
    let added = app
        .post("/cart/items")
        .from(product_page)
        .header("X-Store-Overlay", "1")
        .form([("product_id", id_field.as_str()), ("quantity", "1")])
        .await;
    added.assert_redirect_to(product_page);
    let line = format!("/cart/items/{id}-0");
    let updated = app
        .patch(&line)
        .with_cookies_from(&added)
        .from(catalog_page)
        .header("X-Store-Overlay", "1")
        .form([("quantity", "2")])
        .await;
    updated.assert_redirect_to(catalog_page);
    app.get("/")
        .with_cookies_from(&updated)
        .await
        .assert_inertia()
        .equals("cartCount", 2);
    let dropdown = app
        .get("/cart")
        .header("accept", "application/json")
        .with_cookies_from(&updated)
        .await;
    dropdown
        .assert_ok()
        .assert_header("cache-control", "private, no-store")
        .assert_json_path("items.0.quantity", 2)
        .assert_json_path("items.0.image_url", serde_json::Value::Null)
        .assert_json_path("currency", "NIO")
        .assert_json_path("totalCents", 2400)
        .assert_json_missing_path("checkoutKey");
    app.get("/cart")
        .header("accept", "application/json")
        .await
        .assert_json_count_at("items", 0);
    let removed = app
        .delete(&line)
        .with_cookies_from(&dropdown)
        .from("https://external.example/products")
        .header("X-Store-Overlay", "1")
        .await;
    removed.assert_redirect_to("/?cart=1");
    app.get("/cart")
        .header("accept", "application/json")
        .with_cookies_from(&removed)
        .await
        .assert_json_count_at("items", 0);
    Ok(())
}

#[laravel::test]
async fn a_checkout_retry_returns_the_same_order_link(app: Application) -> laravel::Result<()> {
    let id = product().await?.to_string();
    let cart = app
        .post("/cart/items")
        .form([("product_id", id.as_str()), ("quantity", "2")])
        .await;
    cart.assert_redirect_to("/cart");
    let review = app
        .get("/checkout")
        .header("accept", "application/json")
        .with_cookies_from(&cart)
        .await;
    let key = review.session("store.checkout_review").expect("review session")["key"]
        .as_str()
        .expect("checkout key")
        .to_owned();
    let first = app
        .post("/checkout")
        .with_cookies_from(&review)
        .form(details(&key))
        .await;
    first.assert_redirect();
    let receipt = first.header("location").expect("order link");
    app.post("/checkout")
        .with_cookies_from(&first)
        .form(details(&key))
        .await
        .assert_redirect_to(receipt);
    let count: i64 = db::query!("SELECT COUNT(*) FROM orders")
        .scalar()
        .await?
        .expect("fixture row");
    assert_eq!(count, 1);
    let total: i64 = db::query!("SELECT total_cents FROM orders")
        .scalar()
        .await?
        .expect("fixture row");
    assert_eq!(total, 2400);
    app.assert_database_has("orders", serde_json::json!({"currency":"NIO","total_cents":2400}))
        .await;
    app.get(receipt).with_cookies_from(&first).await.assert_ok();
    app.get(receipt).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn a_price_change_requires_a_new_checkout_review(app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let id = product.to_string();
    let cart = app
        .post("/cart/items")
        .form([("product_id", id.as_str()), ("quantity", "1")])
        .await;
    let review = app
        .get("/checkout")
        .header("accept", "application/json")
        .with_cookies_from(&cart)
        .await;
    let key = review.session("store.checkout_review").expect("review session")["key"]
        .as_str()
        .expect("checkout key")
        .to_owned();
    db::query!("UPDATE products SET price_cents = 1300 WHERE id = {product}")
        .update()
        .await?;
    let page = "/products/shirt";
    let stale = app
        .post("/checkout")
        .with_cookies_from(&review)
        .from(page)
        .header("X-Store-Overlay", "1")
        .form(details(&key))
        .await;
    stale.assert_redirect_to(page).assert_session_has(
        "status",
        "Your cart changed. Review the items and total before placing your order.",
    );
    let count: i64 = db::query!("SELECT COUNT(*) FROM orders")
        .scalar()
        .await?
        .expect("fixture row");
    assert_eq!(count, 0);
    let latest = app
        .get("/checkout")
        .header("accept", "application/json")
        .with_cookies_from(&stale)
        .await;
    let new_key = latest.session("store.checkout_review").expect("updated review session")["key"]
        .as_str()
        .expect("checkout key");
    assert_ne!(new_key, key);
    latest
        .assert_ok()
        .assert_json_path("checkoutKey", new_key)
        .assert_json_path("totalCents", 1300);
    let finished = app
        .post("/checkout")
        .with_cookies_from(&latest)
        .from(page)
        .header("X-Store-Overlay", "1")
        .form(details(new_key))
        .await;
    finished.assert_redirect();
    assert!(
        finished
            .header("location")
            .is_some_and(|url| url.ends_with("/confirmation"))
    );
    Ok(())
}

#[laravel::test]
async fn checkout_rejects_a_product_deactivated_after_review(app: Application) -> laravel::Result<()> {
    let product = product().await?;
    let id = product.to_string();
    let cart = app
        .post("/cart/items")
        .form([("product_id", id.as_str()), ("quantity", "1")])
        .await;
    let review = app
        .get("/checkout")
        .header("accept", "application/json")
        .with_cookies_from(&cart)
        .await;
    let key = review.session("store.checkout_review").expect("review session")["key"]
        .as_str()
        .expect("checkout key");
    db::query!("UPDATE products SET is_active = false WHERE id = {product}")
        .update()
        .await?;

    app.post("/checkout")
        .with_cookies_from(&review)
        .form(details(key))
        .await
        .assert_redirect_to("/checkout");
    app.assert_database_count("orders", 0).await;
    let empty = app
        .get("/checkout")
        .header("accept", "application/json")
        .with_cookies_from(&review)
        .await;
    empty
        .assert_ok()
        .assert_json_count_at("items", 0)
        .assert_json_path("checkoutKey", serde_json::Value::Null)
        .assert_json_path("unavailableCount", 1);
    app.get("/cart")
        .header("accept", "application/json")
        .with_cookies_from(&empty)
        .await
        .assert_ok()
        .assert_json_count_at("items", 0);
    Ok(())
}

#[laravel::test]
async fn adding_to_a_cart_line_cannot_exceed_the_quantity_limit(app: Application) -> laravel::Result<()> {
    let id = product().await?.to_string();
    let line = app
        .post("/cart/items")
        .form([("product_id", id.as_str()), ("quantity", "99")])
        .await;
    line.assert_redirect_to("/cart");
    let overflow = app
        .post("/cart/items")
        .with_cookies_from(&line)
        .form([("product_id", id.as_str()), ("quantity", "1")])
        .await;
    overflow
        .assert_redirect_to("/cart")
        .assert_session_has("status", "The cart quantity limit has been reached.");
    app.get("/cart")
        .header("accept", "application/json")
        .with_cookies_from(&overflow)
        .await
        .assert_ok()
        .assert_json_count_at("items", 1)
        .assert_json_path("items.0.quantity", 99);
    Ok(())
}

#[laravel::test]
async fn adding_a_distinct_option_cannot_exceed_the_cart_line_limit(app: Application) -> laravel::Result<()> {
    #[derive(db::FromRow)]
    struct VariantId {
        id: i64,
    }

    let product: i64 = db::query!(
        "INSERT INTO products (name, slug, price_cents, requires_variant)
         VALUES ('Shirt', 'many-options', 1200, true) RETURNING id"
    )
    .scalar()
    .await?
    .expect("product fixture");
    db::query!(
        "INSERT INTO product_variants (product_id, name)
         SELECT {product}, 'Option ' || series FROM generate_series(1, 31) AS series"
    )
    .insert()
    .await?;
    let variants = db::query!("SELECT id FROM product_variants WHERE product_id = {product} ORDER BY id")
        .select_as::<VariantId>()
        .await?;
    let product = product.to_string();
    let mut cart = app.get("/cart").header("accept", "application/json").await;
    for variant in &variants[..30] {
        cart = app
            .post("/cart/items")
            .with_cookies_from(&cart)
            .form([
                ("product_id", product.as_str()),
                ("variant_id", &variant.id.to_string()),
                ("quantity", "1"),
            ])
            .await;
        cart.assert_redirect_to("/cart");
    }
    let overflow = app
        .post("/cart/items")
        .with_cookies_from(&cart)
        .form([
            ("product_id", product.as_str()),
            ("variant_id", &variants[30].id.to_string()),
            ("quantity", "1"),
        ])
        .await;
    overflow.assert_session_has("status", "The cart quantity limit has been reached.");
    app.get("/cart")
        .header("accept", "application/json")
        .with_cookies_from(&overflow)
        .await
        .assert_ok()
        .assert_json_count_at("items", 30);
    Ok(())
}

#[laravel::test]
async fn only_admins_confirm_and_repeated_confirmation_keeps_one_token(app: Application) -> laravel::Result<()> {
    let order: i64 = db::query!(
        "INSERT INTO orders (order_number, checkout_session_id, checkout_key, customer_name, customer_phone, delivery_address, currency, total_cents)
         VALUES ('TV-X', 'session-x', 'checkout-x', 'Guest', '15551234567', 'Test address', 'USD', 1200) RETURNING id"
    ).scalar().await?.expect("fixture row");
    let path = format!("/admin/orders/{order}/confirm");
    let member = create!(User {
        name: "Member",
        email: "member@example.test",
        password: "password"
    })
    .await?;
    let admin = create!(User {
        name: "Admin",
        email: "admin@example.test",
        password: "password"
    })
    .await?;
    let id = admin.id;
    db::query!("UPDATE users SET is_admin = true WHERE id = {id}")
        .update()
        .await?;
    let admin = User::find_or_fail(id).await?;

    app.post(&path).await.assert_redirect_to("/admin/login");
    app.post(&path).acting_as(&member).await.assert_forbidden();
    app.post(&path)
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/orders");
    let first: String = db::query!("SELECT verification_token FROM orders WHERE id = {order}")
        .scalar()
        .await?
        .expect("fixture row");
    app.post(&path)
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/orders");
    let second: String = db::query!("SELECT verification_token FROM orders WHERE id = {order}")
        .scalar()
        .await?
        .expect("fixture row");
    assert_eq!(first, second);
    assert!(first.len() >= 32);
    app.patch(format!("/admin/orders/{order}/status"))
        .form([("status", "completed")])
        .acting_as(&admin)
        .await
        .assert_status(409);
    app.patch(format!("/admin/orders/{order}/status"))
        .form([("status", "cancelled")])
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/admin/orders/{order}"));
    app.post(&path).acting_as(&admin).await.assert_status(409);
    Ok(())
}

#[laravel::test]
async fn two_inflight_submissions_return_the_same_order(app: Application) -> laravel::Result<()> {
    let id = product().await?.to_string();
    let cart = app
        .post("/cart/items")
        .form([("product_id", id.as_str()), ("quantity", "2")])
        .await;
    let review = app
        .get("/checkout")
        .header("accept", "application/json")
        .with_cookies_from(&cart)
        .await;
    let key = review.session("store.checkout_review").expect("review session")["key"]
        .as_str()
        .expect("checkout key");
    let first = app.post("/checkout").with_cookies_from(&review).form(details(key));
    let second = app.post("/checkout").with_cookies_from(&review).form(details(key));
    let (first, second) = tokio::join!(first, second);
    first.assert_redirect();
    let receipt = first.header("location").expect("receipt location");
    assert!(receipt.ends_with("/confirmation"));
    second.assert_redirect_to(receipt);
    let count: i64 = db::query!("SELECT COUNT(*) FROM orders")
        .scalar()
        .await?
        .expect("fixture row");
    assert_eq!(count, 1);
    Ok(())
}

#[laravel::test]
async fn a_failed_snapshot_insert_rolls_back_the_order_and_preserves_the_cart(app: Application) -> laravel::Result<()> {
    let id = product().await?.to_string();
    let cart = app
        .post("/cart/items")
        .form([("product_id", id.as_str()), ("quantity", "2")])
        .await;
    let review = app
        .get("/checkout")
        .header("accept", "application/json")
        .with_cookies_from(&cart)
        .await;
    let key = review.session("store.checkout_review").expect("review session")["key"]
        .as_str()
        .expect("checkout key");
    db::default_connection()?
        .query(
            "CREATE FUNCTION pg_temp.reject_snapshot() RETURNS trigger LANGUAGE plpgsql AS
                $$ BEGIN RAISE EXCEPTION 'test snapshot failure'; END; $$;
             CREATE TRIGGER reject_snapshot BEFORE INSERT ON order_items FOR EACH ROW
                EXECUTE FUNCTION pg_temp.reject_snapshot()",
        )
        .unprepared()
        .await?;
    app.post("/checkout")
        .with_cookies_from(&review)
        .form(details(key))
        .await
        .assert_status(500);
    let count: i64 = db::query!("SELECT COUNT(*) FROM orders")
        .scalar()
        .await?
        .expect("fixture row");
    assert_eq!(count, 0);
    app.get("/checkout")
        .header("accept", "application/json")
        .with_cookies_from(&review)
        .await
        .assert_ok()
        .assert_session_has("store.checkout_review.key", key);
    Ok(())
}

#[laravel::test]
async fn non_admins_cannot_open_admin_dashboard(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Member",
        email: "member@example.test",
        password: "password"
    })
    .await?;
    app.get("/admin").await.assert_redirect_to("/admin/login");
    app.get("/admin").acting_as(&user).await.assert_forbidden();
    let id = user.id;
    db::query!("UPDATE users SET is_admin = true WHERE id = {id}")
        .update()
        .await?;
    let user = User::find_or_fail(id).await?;
    app.get("/admin")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("counts.pending", 0)
        .has("board");
    Ok(())
}

async fn product() -> laravel::Result<i64> {
    Ok(
        db::query!("INSERT INTO products (name, slug, price_cents) VALUES ('Shirt', 'shirt', 1200) RETURNING id")
            .scalar()
            .await?
            .expect("fixture row"),
    )
}

fn details(key: &str) -> [(&str, &str); 4] {
    [
        ("checkout_key", key),
        ("customer_name", "Test shopper"),
        ("customer_phone", "88123456"),
        ("delivery_address", "Test address"),
    ]
}

#[laravel::test]
async fn checkout_rejects_placeholder_and_malformed_phone_numbers(app: Application) -> laravel::Result<()> {
    let key = "k".repeat(48);
    for phone in [
        "00000000",
        "1111 1111",
        "12345678",
        "87654321",
        "8812345",
        "881234567",
        "+505 8812 3456",
        "(505) 8812 3456",
        "8812-abcd",
        "88+123456",
    ] {
        let mut fields = details(&key);
        fields[2] = ("customer_phone", phone);
        app.post("/checkout")
            .form(fields)
            .await
            .assert_invalid(&["customer_phone"]);
    }
    for phone in ["88123456", "8812 3456", "8812-3456"] {
        let mut fields = details(&key);
        fields[2] = ("customer_phone", phone);
        app.post("/checkout")
            .form(fields)
            .await
            .assert_valid(&["customer_phone"]);
    }
    Ok(())
}

#[laravel::test]
async fn checkout_rejects_names_without_letters_and_addresses_too_short_to_deliver(
    app: Application,
) -> laravel::Result<()> {
    let key = "k".repeat(48);
    for name in ["12345", "J", "--"] {
        let mut fields = details(&key);
        fields[1] = ("customer_name", name);
        app.post("/checkout")
            .form(fields)
            .await
            .assert_invalid(&["customer_name"]);
    }
    let mut fields = details(&key);
    fields[3] = ("delivery_address", "casa");
    app.post("/checkout")
        .form(fields)
        .await
        .assert_invalid(&["delivery_address"]);
    let mut fields = details(&key);
    fields[1] = ("customer_name", "Li Ñu");
    app.post("/checkout")
        .form(fields)
        .await
        .assert_valid(&["customer_name", "delivery_address"]);
    Ok(())
}
