use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_board_groups_open_orders_oldest_first_with_closed_history(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    order("P-1", "pending", "NIO").await?;
    order("P-2", "pending", "USD").await?;
    order("C-1", "confirmed", "NIO").await?;
    order("D-1", "dispatched", "NIO").await?;
    for number in ["X-1", "X-2", "X-3", "X-4", "X-5"] {
        order(number, "completed", "NIO").await?;
    }
    order("X-6", "cancelled", "USD").await?;
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("board.pending", 2)
        .equals("board.pending.0.order_number", "P-1")
        .equals("board.pending.1.order_number", "P-2")
        .equals("board.pending.1.currency", "USD")
        .has_count("board.confirmed", 1)
        .has_count("board.dispatched", 1)
        .has_count("closed", 5)
        .equals("closed.0.order_number", "X-6")
        .equals("closed.4.order_number", "X-2")
        .equals("counts.completed", 5);
    Ok(())
}

#[laravel::test]
async fn a_column_is_capped_at_20_while_counts_stay_true(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    for index in 1..=22 {
        order(&format!("P-{index}"), "pending", "NIO").await?;
    }
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("board.pending", 20)
        .equals("board.pending.0.order_number", "P-1")
        .equals("board.pending.19.order_number", "P-20")
        .equals("counts.pending", 22);
    Ok(())
}

#[laravel::test]
async fn board_actions_return_to_the_dashboard_and_walk_every_transition(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let id = order("P-1", "pending", "NIO").await?;
    for status in ["confirmed", "dispatched", "completed"] {
        app.patch(format!("/admin/orders/{id}/status"))
            .form([("status", status), ("from", "board")])
            .acting_as(&admin)
            .await
            .assert_redirect_to("/admin");
        assert_eq!(status_of(id).await?, status);
    }
    let token: Option<String> = db::query!("SELECT verification_token FROM orders WHERE id = {id}")
        .scalar()
        .await?;
    assert!(token.is_some_and(|token| token.len() >= 32));
    Ok(())
}

#[laravel::test]
async fn stale_and_unknown_requests_are_rejected(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let member = User::factory().create().await?;
    let id = order("P-1", "pending", "NIO").await?;
    let path = format!("/admin/orders/{id}/status");
    let form = [("status", "confirmed"), ("from", "board")];
    app.patch(&path).form(form).await.assert_redirect_to("/admin/login");
    app.patch(&path).form(form).acting_as(&member).await.assert_forbidden();
    app.patch(&path)
        .form([("status", "completed"), ("from", "board")])
        .acting_as(&admin)
        .await
        .assert_status(409);
    app.patch(&path)
        .form([("status", "confirmed"), ("from", "https://example.test")])
        .acting_as(&admin)
        .await
        .assert_invalid(&["from"]);
    assert_eq!(status_of(id).await?, "pending");
    Ok(())
}

async fn admin() -> laravel::Result<User> {
    User::factory().state(|user, _| user.is_admin(true)).create().await
}

async fn order(number: &str, status: &str, currency: &str) -> laravel::Result<i64> {
    Ok(db::query!(
        "INSERT INTO orders (order_number, checkout_session_id, checkout_key, customer_name, customer_phone,
         delivery_address, currency, total_cents, status, confirmed_at, verification_token)
         VALUES ({number}, {number}, {number}, 'Guest', '15551234567', 'Test address', {currency}, 1200, {status},
         CASE WHEN {status} IN ('confirmed', 'dispatched', 'completed') THEN now() END,
         CASE WHEN {status} IN ('confirmed', 'dispatched', 'completed') THEN {number} END)
         RETURNING id"
    )
    .scalar()
    .await?
    .expect("fixture row"))
}

async fn status_of(id: i64) -> laravel::Result<String> {
    Ok(db::query!("SELECT status FROM orders WHERE id = {id}")
        .scalar()
        .await?
        .expect("fixture row"))
}
