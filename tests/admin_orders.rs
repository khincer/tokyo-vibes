use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn orders_are_listed_newest_first_by_date_then_id(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    order("MIDDLE", "Guest", "pending", "2026-01-02").await?;
    order("NEWEST", "Guest", "pending", "2026-01-03").await?;
    order("OLDEST", "Guest", "pending", "2026-01-01").await?;
    order("TIE", "Guest", "pending", "2026-01-02").await?;
    app.get("/admin/orders")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_header("cache-control", "private, no-store")
        .assert_inertia()
        .equals("orders.0.order_number", "NEWEST")
        .equals("orders.1.order_number", "TIE")
        .equals("orders.2.order_number", "MIDDLE")
        .equals("orders.3.order_number", "OLDEST");
    Ok(())
}

#[laravel::test]
async fn every_order_is_reachable_and_the_page_is_clamped(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    db::query!(
        "INSERT INTO orders (order_number, checkout_session_id, checkout_key, customer_name, customer_phone,
         delivery_address, currency, total_cents, created_at)
         SELECT 'N-' || n, 'test', 'key-' || n, 'Guest', '0000000', 'Test address', 'USD', 0,
         TIMESTAMPTZ '2026-01-01' + n * INTERVAL '1 minute' FROM generate_series(1,140) n"
    )
    .insert()
    .await?;
    app.get("/admin/orders")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("orders", 25)
        .equals("orders.0.order_number", "N-140")
        .equals("pagination.page", 1)
        .equals("pagination.last_page", 6)
        .equals("pagination.total", 140)
        .equals("pagination.from", 1)
        .equals("pagination.to", 25);
    for path in ["/admin/orders?page=6", "/admin/orders?page=99"] {
        app.get(path)
            .acting_as(&admin)
            .await
            .assert_inertia()
            .has_count("orders", 15)
            .equals("orders.14.order_number", "N-1")
            .equals("pagination.page", 6)
            .equals("pagination.from", 126)
            .equals("pagination.to", 140);
    }
    for path in [
        "/admin/orders?page=0",
        "/admin/orders?page=-3",
        "/admin/orders?page=abc",
    ] {
        app.get(path)
            .acting_as(&admin)
            .await
            .assert_inertia()
            .equals("pagination.page", 1)
            .equals("orders.0.order_number", "N-140");
    }
    Ok(())
}

#[laravel::test]
async fn the_short_reference_shown_to_shoppers_finds_the_order(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    order("TV-276d8e4d591d47fab641063b4a446a16", "Ana", "pending", "2026-01-01").await?;
    order("TV-99999999591d47fab641063b4a446a16", "Berta", "pending", "2026-01-02").await?;
    app.get("/admin/orders?search=TV-276D-8E4D")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("orders", 1)
        .equals("orders.0.customer_name", "Ana")
        .equals("counts.pending", 1);
    Ok(())
}

#[laravel::test]
async fn status_filters_the_list_and_counts_follow_the_search(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    order("A-1", "Ana", "pending", "2026-01-01").await?;
    order("A-2", "Ana", "completed", "2026-01-02").await?;
    order("B-1", "Berta", "completed", "2026-01-03").await?;
    order("B-2", "Berta", "cancelled", "2026-01-04").await?;
    app.get("/admin/orders?status=completed")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("orders", 2)
        .equals("filters.status", "completed")
        .equals("counts.pending", 1)
        .equals("counts.completed", 2)
        .equals("counts.cancelled", 1)
        .equals("pagination.total", 2);
    app.get("/admin/orders?status=completed&search=ANA")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("orders", 1)
        .equals("orders.0.order_number", "A-2")
        .equals("counts.pending", 1)
        .equals("counts.completed", 1)
        .equals("counts.cancelled", 0);
    app.get("/admin/orders?search=b-2")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("orders", 1)
        .equals("orders.0.customer_name", "Berta");
    app.get("/admin/orders?status=bogus")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("orders", 4)
        .equals("filters.status", "");
    app.get("/admin/orders?search=nobody")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("orders", 0)
        .equals("pagination.page", 1)
        .equals("pagination.total", 0)
        .equals("pagination.from", 0)
        .equals("pagination.to", 0);
    Ok(())
}

#[laravel::test]
async fn search_wildcards_match_literally_and_long_searches_are_cut(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    order("W-1", "100% Ana", "pending", "2026-01-01").await?;
    order("W-2", "Ana_B", "pending", "2026-01-01").await?;
    order("W-3", r"Ana\C", "pending", "2026-01-01").await?;
    order("W-4", "AnaXD", "pending", "2026-01-01").await?;
    for (search, number) in [("%25", "W-1"), ("_", "W-2"), ("%5C", "W-3")] {
        app.get(format!("/admin/orders?search={search}"))
            .acting_as(&admin)
            .await
            .assert_inertia()
            .has_count("orders", 1)
            .equals("orders.0.order_number", number);
    }
    app.get(format!("/admin/orders?search={}", "a".repeat(101)))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("filters.search", "a".repeat(100));
    Ok(())
}

#[laravel::test]
async fn only_admins_can_list_orders(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    app.get("/admin/orders").await.assert_redirect_to("/admin/login");
    app.get("/admin/orders").acting_as(&member).await.assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn board_columns_list_the_oldest_date_first(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    order("LATER", "Guest", "pending", "2026-01-02").await?;
    order("EARLIER", "Guest", "pending", "2026-01-01").await?;
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("board.pending.0.order_number", "EARLIER")
        .equals("board.pending.1.order_number", "LATER");
    Ok(())
}

async fn admin() -> laravel::Result<User> {
    User::factory().state(|user, _| user.is_admin(true)).create().await
}

async fn order(number: &str, customer: &str, status: &str, date: &str) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO orders (order_number, checkout_session_id, checkout_key, customer_name, customer_phone,
         delivery_address, currency, total_cents, status, created_at, confirmed_at, verification_token)
         VALUES ({number}, {number}, {number}, {customer}, '15551234567', 'Test address', 'NIO', 1200, {status},
         {date}::date,
         CASE WHEN {status} IN ('confirmed', 'dispatched', 'completed') THEN now() END,
         CASE WHEN {status} IN ('confirmed', 'dispatched', 'completed') THEN {number} END)"
    )
    .insert()
    .await?;
    Ok(())
}
