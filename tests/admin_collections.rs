use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn collections_count_every_nio_product_and_leave_out_legacy_usd(app: Application) -> laravel::Result<()> {
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;
    db::query!(
        "INSERT INTO products (name, slug, price_cents, is_active, currency) VALUES
         ('Shown', 'shown', 1000, true, 'NIO'), ('Hidden', 'hidden', 1000, false, 'NIO'),
         ('Legacy', 'legacy', 1000, false, 'USD')"
    )
    .insert()
    .await?;
    db::query!(
        "INSERT INTO collections (name, slug, is_active) VALUES ('Drop', 'drop', true), ('Empty', 'empty', false)"
    )
    .insert()
    .await?;
    db::query!(
        "INSERT INTO collection_products (product_id, collection_id)
         SELECT p.id, c.id FROM products p, collections c WHERE c.slug = 'drop'"
    )
    .insert()
    .await?;

    app.get("/admin/collections")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("collections", 2)
        .equals("collections.0.slug", "drop")
        .equals("collections.0.product_count", 2)
        .equals("collections.1.product_count", 0);
    app.get("/collections")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("collections", 1)
        .missing("collections.0.product_count");
    Ok(())
}

#[laravel::test]
async fn only_admins_can_open_collections(app: Application) -> laravel::Result<()> {
    app.get("/admin/collections").await.assert_redirect_to("/admin/login");
    let user = User::factory().create().await?;
    app.get("/admin/collections").acting_as(&user).await.assert_forbidden();
    Ok(())
}
