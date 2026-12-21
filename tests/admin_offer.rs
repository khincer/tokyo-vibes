use app::models::User;
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn slides_move_one_step_even_with_ties_and_gaps(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    slide("A", 0).await?;
    let b = slide("B", 0).await?;
    let c = slide("C", 900).await?;

    app.patch(position(c))
        .form([("direction", "up")])
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/offer");
    assert_eq!(order().await?, "A1 C2 B3");

    app.patch(position(c))
        .form([("direction", "down")])
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/offer");
    assert_eq!(order().await?, "A1 B2 C3");

    app.patch(position(b))
        .form([("direction", "up")])
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/offer");
    assert_eq!(order().await?, "B1 A2 C3");
    Ok(())
}

#[laravel::test]
async fn moving_past_either_end_changes_nothing(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let a = slide("A", 10).await?;
    let b = slide("B", 20).await?;
    for (id, direction) in [(a, "up"), (b, "down")] {
        app.patch(position(id))
            .form([("direction", direction)])
            .acting_as(&admin)
            .await
            .assert_redirect_to("/admin/offer");
    }
    assert_eq!(order().await?, "A10 B20");
    Ok(())
}

#[laravel::test]
async fn unsafe_move_requests_are_rejected(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let member = User::factory().create().await?;
    slide("A", 1).await?;
    let b = slide("B", 2).await?;
    let form = [("direction", "up")];
    app.patch(position(b))
        .form(form)
        .await
        .assert_redirect_to("/admin/login");
    app.patch(position(b))
        .form(form)
        .acting_as(&member)
        .await
        .assert_forbidden();
    app.patch(position(b + 1000))
        .form(form)
        .acting_as(&admin)
        .await
        .assert_status(404);
    app.patch(position(b))
        .form([("direction", "top")])
        .acting_as(&admin)
        .await
        .assert_invalid(&["direction"]);
    assert_eq!(order().await?, "A1 B2");
    Ok(())
}

#[laravel::test]
async fn product_pictures_are_offered_only_for_visible_products(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    db::query!(
        "INSERT INTO products (name, slug, price_cents, is_active, image_path) VALUES
         ('A shown', 'shown', 1000, true, 'product-images/a.png'),
         ('B hidden', 'hidden', 1000, false, 'product-images/b.png'),
         ('C bare', 'bare', 1000, true, NULL)"
    )
    .insert()
    .await?;

    app.get("/admin/offer")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("products.0.image_path", "/products/shown/image")
        .equals("products.1.image_path", json!(null))
        .equals("products.2.image_path", json!(null));
    Ok(())
}

async fn admin() -> laravel::Result<User> {
    User::factory().state(|user, _| user.is_admin(true)).create().await
}

fn position(id: i64) -> String {
    format!("/admin/offer/slides/{id}/position")
}

async fn slide(title: &str, sort_order: i32) -> laravel::Result<i64> {
    db::query!("INSERT INTO collections (name, slug) VALUES ({title}, {title}) ON CONFLICT (slug) DO NOTHING")
        .insert()
        .await?;
    Ok(db::query!(
        "INSERT INTO offer_slides (title, collection_id, sort_order)
         SELECT {title}, id, {sort_order} FROM collections WHERE slug = {title} RETURNING id"
    )
    .scalar()
    .await?
    .expect("fixture row"))
}

async fn order() -> laravel::Result<String> {
    Ok(
        db::query!("SELECT string_agg(title || sort_order, ' ' ORDER BY sort_order, id) FROM offer_slides")
            .scalar()
            .await?
            .expect("fixture row"),
    )
}
