use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn one_checkout_key_maps_to_one_order_in_a_session(_app: Application) -> laravel::Result<()> {
    create_order("TV-001", "session-a", "checkout").await?;
    create_order("TV-002", "session-b", "checkout").await?;

    let error = create_order("TV-003", "session-a", "checkout")
        .await
        .expect_err("the retry must not create a second order");
    assert!(format!("{error:?}").contains("orders_session_checkout_key_unique"));
    Ok(())
}

#[laravel::test]
async fn a_variant_cannot_be_snapshotted_under_a_different_product(_app: Application) -> laravel::Result<()> {
    let first = create_product("first-shirt").await?;
    let second = create_product("second-shirt").await?;
    let variant: i64 =
        db::query!("INSERT INTO product_variants (product_id, name) VALUES ({second}, 'Small') RETURNING id")
            .scalar()
            .await?
            .expect("the inserted variant has an ID");
    let order = create_order("TV-001", "session-a", "checkout").await?;

    let error = db::query!(
        "INSERT INTO order_items
         (order_id, product_id, variant_id, product_name_snapshot, variant_name_snapshot, unit_price_cents, quantity, line_total_cents)
         VALUES ({order}, {first}, {variant}, 'First shirt', 'Small', 1000, 1, 1000)"
    )
    .insert()
    .await
    .expect_err("an order item must not reference another product's variant");
    assert!(format!("{error:?}").contains("order_items_variant_product_fk"));
    Ok(())
}

#[laravel::test]
async fn an_order_item_cannot_have_zero_quantity(_app: Application) -> laravel::Result<()> {
    let product = create_product("shirt").await?;
    let order = create_order("TV-001", "session-a", "checkout").await?;

    let error = db::query!(
        "INSERT INTO order_items
         (order_id, product_id, product_name_snapshot, unit_price_cents, quantity, line_total_cents)
         VALUES ({order}, {product}, 'Shirt', 1000, 0, 0)"
    )
    .insert()
    .await
    .expect_err("an order item must have at least one unit");
    assert!(format!("{error:?}").contains("order_items_quantity_range"));
    Ok(())
}

#[laravel::test]
async fn a_confirmed_order_must_have_receipt_metadata(_app: Application) -> laravel::Result<()> {
    let order = create_order("TV-001", "session-a", "checkout").await?;
    let error = db::query!("UPDATE orders SET status = 'confirmed' WHERE id = {order}")
        .update()
        .await
        .expect_err("an order must be confirmed and issued atomically");
    assert!(format!("{error:?}").contains("orders_receipt_status_valid"));
    Ok(())
}

async fn create_product(slug: &str) -> laravel::Result<i64> {
    Ok(
        db::query!("INSERT INTO products (name, slug, price_cents) VALUES ('Shirt', {slug}, 1000) RETURNING id")
            .scalar()
            .await?
            .expect("the inserted product has an ID"),
    )
}

async fn create_order(number: &str, session: &str, key: &str) -> laravel::Result<i64> {
    Ok(db::query!(
        "INSERT INTO orders
         (order_number, checkout_session_id, checkout_key, customer_name, customer_phone, delivery_address, currency, total_cents)
         VALUES ({number}, {session}, {key}, 'Test Shopper', '15551234567', 'Test Address', 'USD', 1000)
         RETURNING id"
    )
    .scalar()
    .await?
    .expect("the inserted order has an ID"))
}
