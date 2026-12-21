use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn visibility_counts_follow_search_and_collection_but_not_the_chosen_tab(
    app: Application,
) -> laravel::Result<()> {
    let admin = admin().await?;
    db::query!(
        "INSERT INTO products (name, slug, price_cents, is_active) VALUES
         ('Doom Tee', 'doom-tee', 1000, true), ('Doom Cap', 'doom-cap', 1000, false),
         ('Doom Mug', 'doom-mug', 1000, true), ('Other', 'other', 1000, false)"
    )
    .insert()
    .await?;
    db::query!("INSERT INTO collections (name, slug) VALUES ('Drop', 'drop')")
        .insert()
        .await?;
    db::query!(
        "INSERT INTO collection_products (product_id, collection_id)
         SELECT p.id, c.id FROM products p, collections c WHERE p.slug IN ('doom-tee', 'doom-cap', 'other')"
    )
    .insert()
    .await?;

    app.get("/admin/products?search=doom&status=inactive")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("counts.all", 3)
        .equals("counts.active", 2)
        .equals("counts.inactive", 1)
        .equals("pagination.total", 1)
        .has_count("products", 1);
    app.get("/admin/products?search=doom&collection=drop")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("counts.all", 2)
        .equals("counts.active", 1)
        .equals("counts.inactive", 1);
    Ok(())
}

#[laravel::test]
async fn product_pages_report_their_range_and_clamp_out_of_bounds_requests(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    app.get("/admin/products")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("pagination.from", 0)
        .equals("pagination.to", 0);
    db::query!(
        "INSERT INTO products (name, slug, price_cents)
         SELECT 'Tee ' || n, 'tee-' || n, 1000 FROM generate_series(1, 40) n"
    )
    .insert()
    .await?;
    for path in ["/admin/products?page=3", "/admin/products?page=99"] {
        app.get(path)
            .acting_as(&admin)
            .await
            .assert_inertia()
            .equals("pagination.page", 3)
            .equals("pagination.from", 31)
            .equals("pagination.to", 40);
    }
    for path in [
        "/admin/products",
        "/admin/products?page=0",
        "/admin/products?page=-3",
        "/admin/products?page=abc",
    ] {
        app.get(path)
            .acting_as(&admin)
            .await
            .assert_ok()
            .assert_inertia()
            .equals("pagination.page", 1)
            .equals("pagination.from", 1)
            .equals("pagination.to", 15);
    }
    Ok(())
}

async fn admin() -> laravel::Result<User> {
    User::factory().state(|user, _| user.is_admin(true)).create().await
}
