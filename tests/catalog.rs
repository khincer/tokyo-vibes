use app::models::User;
use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use laravel::{db, storage};

#[laravel::test]
async fn dashboard_setup_tracks_inventory_independently_of_orders(app: Application) -> laravel::Result<()> {
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("hasProducts", false);
    product("draft", false).await?;
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("hasProducts", true);
    Ok(())
}

#[laravel::test]
async fn the_status_filter_applies_before_paging(app: Application) -> laravel::Result<()> {
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;
    db::query!(
        "INSERT INTO orders (order_number, checkout_session_id, checkout_key, customer_name, customer_phone,
         delivery_address, currency, total_cents, status)
         SELECT 'TEST-' || n, 'test', 'key-' || n, 'Guest', '0000000', 'Test address', 'USD', 0,
         CASE WHEN n = 1 THEN 'pending' ELSE 'cancelled' END FROM generate_series(1,101) n ORDER BY n"
    )
    .insert()
    .await?;
    app.get("/admin/orders?status=pending")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filters.status", "pending")
        .has_count("orders", 1)
        .equals("orders.0.order_number", "TEST-1");
    app.get("/admin/orders")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filters.status", "")
        .equals("pagination.total", 101)
        .has_count("orders", 25);
    Ok(())
}

#[laravel::test]
async fn storefront_lists_only_active_products_and_variants(app: Application) -> laravel::Result<()> {
    let active = product("live-shirt", true).await?;
    product("hidden-shirt", false).await?;
    db::query!(
        "INSERT INTO product_variants (product_id, name, is_active)
         VALUES ({active}, 'Large', true), ({active}, 'Small', false)"
    )
    .insert()
    .await?;

    let index = app.get("/products").await.assert_ok().assert_inertia();
    assert_eq!(index.page().component, "Catalog/Index");
    index
        .has_count("products", 1)
        .equals("products.0.slug", "live-shirt")
        .has_count("products.0.variants", 1);
    let show = app.get("/products/live-shirt").await.assert_ok().assert_inertia();
    assert_eq!(show.page().component, "Catalog/Show");
    show.equals("product.variants.0.name", "Large");
    app.get("/products/hidden-shirt").await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn admin_catalog_rejects_an_authenticated_non_admin(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = product("protected-shirt", true).await?;
    app.get("/admin/products").acting_as(&user).await.assert_forbidden();
    app.post("/admin/products")
        .acting_as(&user)
        .form([("name", "A shirt"), ("slug", "a-shirt"), ("price_cents", "1000")])
        .await
        .assert_forbidden();
    app.patch(format!("/admin/products/{product}"))
        .acting_as(&user)
        .form([("price_cents", "1200")])
        .await
        .assert_forbidden();
    app.assert_database_has("products", serde_json::json!({ "id": product, "price_cents": 1000 }))
        .await;
    Ok(())
}

#[laravel::test]
async fn a_cart_requires_an_active_variant_belonging_to_the_product(app: Application) -> laravel::Result<()> {
    let target = product("selected-shirt", true).await?;
    let other = product("other-shirt", true).await?;
    db::query!("UPDATE products SET requires_variant = true WHERE id = {target}")
        .update()
        .await?;
    let active = variant(target, "Medium", true).await?.to_string();
    let inactive = variant(target, "Large", false).await?.to_string();
    let mismatched = variant(other, "Small", true).await?.to_string();
    let target = target.to_string();
    let path = "/products/selected-shirt";
    let missing = app
        .post("/cart/items")
        .from(path)
        .form([("product_id", target.as_str()), ("quantity", "1")])
        .await;
    missing
        .assert_redirect_back()
        .assert_session_has("status", "This product or option is not available.");
    for variant in [&inactive, &mismatched] {
        app.post("/cart/items")
            .with_cookies_from(&missing)
            .from(path)
            .form([
                ("product_id", target.as_str()),
                ("variant_id", variant),
                ("quantity", "1"),
            ])
            .await
            .assert_redirect_back()
            .assert_session_has("status", "This product or option is not available.");
    }
    app.get("/cart")
        .header("accept", "application/json")
        .with_cookies_from(&missing)
        .await
        .assert_ok()
        .assert_json_count_at("items", 0);
    let cart = app
        .post("/cart/items")
        .with_cookies_from(&missing)
        .form([
            ("product_id", target.as_str()),
            ("variant_id", &active),
            ("quantity", "1"),
        ])
        .await;
    cart.assert_redirect_to("/cart");
    app.get("/cart")
        .header("accept", "application/json")
        .with_cookies_from(&cart)
        .await
        .assert_ok()
        .assert_json_count_at("items", 1)
        .assert_json_path("items.0.variant_name", "Medium");
    Ok(())
}

#[laravel::test]
async fn admins_update_and_deactivate_catalog_entries_without_deleting_them(app: Application) -> laravel::Result<()> {
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;
    app.post("/admin/products")
        .acting_as(&admin)
        .form([
            ("name", "A shirt"),
            ("slug", "a-shirt"),
            ("price_cents", "1000"),
            ("category", "mug"),
        ])
        .await
        .assert_redirect_to("/admin/products");
    let product: i64 = db::query!("SELECT id FROM products WHERE slug = 'a-shirt'")
        .scalar()
        .await?
        .expect("product was created");
    let detail = format!("/admin/products/{product}");
    app.patch(&detail)
        .acting_as(&admin)
        .form([("price_cents", "1200")])
        .await
        .assert_redirect_to("/admin/products");
    app.post(format!("{detail}/variants"))
        .acting_as(&admin)
        .form([("name", "Large")])
        .await
        .assert_redirect_to("/admin/products");
    let variant: i64 = db::query!("SELECT id FROM product_variants WHERE product_id = {product}")
        .scalar()
        .await?
        .expect("variant was created");
    let variant_path = format!("{detail}/variants/{variant}");
    app.patch(&variant_path)
        .acting_as(&admin)
        .form([("name", "Extra large")])
        .await
        .assert_redirect_to("/admin/products");
    app.delete(&variant_path)
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/products");
    app.delete(&detail)
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/products");

    let catalog = app
        .get("/admin/products")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia();
    assert_eq!(catalog.page().component, "Admin/Products");
    catalog
        .equals("products.0.price_cents", 1200)
        .equals("products.0.is_active", false)
        .equals("products.0.variants.0.name", "Extra large")
        .equals("products.0.variants.0.is_active", false);
    Ok(())
}

async fn product(slug: &str, active: bool) -> laravel::Result<i64> {
    Ok(db::query!(
        "INSERT INTO products (name, slug, price_cents, is_active)
         VALUES ('A shirt', {slug}, 1000, {active})
         RETURNING id"
    )
    .scalar()
    .await?
    .expect("product was inserted"))
}

async fn variant(product: i64, name: &str, active: bool) -> laravel::Result<i64> {
    Ok(db::query!(
        "INSERT INTO product_variants (product_id, name, is_active)
         VALUES ({product}, {name}, {active}) RETURNING id"
    )
    .scalar()
    .await?
    .expect("variant was inserted"))
}

#[laravel::test]
async fn admins_can_replace_and_remove_a_public_product_image(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;
    let id = product("photo-shirt", true).await?;
    let endpoint = format!("/admin/products/{id}/image");
    app.post(&endpoint)
        .acting_as(&admin)
        .attach("image", Attachment::fake_image("first.png", 32, 24))
        .await
        .assert_redirect_to("/admin/products");
    let first = db::query!("SELECT image_path FROM products WHERE id = {id}")
        .scalar::<String>()
        .await?
        .expect("image path is stored");
    assert!(disk.exists(&first).await?);
    assert!(first.starts_with("product-images/"));
    assert!(!first.ends_with("first.png"));

    let page = app.get("/products/photo-shirt").await.assert_ok().assert_inertia();
    page.equals("product.image_path", "/products/photo-shirt/image");
    app.get("/products/photo-shirt/image")
        .await
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header("x-content-type-options", "nosniff");

    app.post(&endpoint)
        .acting_as(&admin)
        .attach("image", Attachment::fake_image("second.png", 24, 32))
        .await
        .assert_redirect_to("/admin/products");
    assert!(!disk.exists(&first).await?);

    db::query!("UPDATE products SET is_active = false WHERE id = {id}")
        .update()
        .await?;
    app.get("/products/photo-shirt/image").await.assert_not_found();
    app.delete(&endpoint)
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/products");
    let has_image = db::query!("SELECT image_path IS NOT NULL FROM products WHERE id = {id}")
        .scalar::<bool>()
        .await?;
    assert_eq!(has_image, Some(false));
    Ok(())
}

#[laravel::test]
async fn catalog_image_upload_rejects_svg_and_non_admins(app: Application) -> laravel::Result<()> {
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;
    let other = User::factory().create().await?;
    let id = product("photo-shirt", true).await?;
    let endpoint = format!("/admin/products/{id}/image");
    app.post(&endpoint)
        .acting_as(&other)
        .attach("image", Attachment::fake_image("valid.png", 16, 16))
        .await
        .assert_forbidden();
    app.post(&endpoint)
        .acting_as(&admin)
        .attach(
            "image",
            Attachment::from_data("<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>", "renamed.png"),
        )
        .await
        .assert_invalid(&["image"]);
    Ok(())
}
#[laravel::test]
async fn admins_can_create_a_product_with_a_generated_slug_image_and_collection(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;
    let collection = create_collection(&app, &admin, "Summer Drop", "summer-drop").await?;
    let collection_id = collection.to_string();

    app.post("/admin/products")
        .acting_as(&admin)
        .form([
            ("name", "Tokyo Tee!"),
            ("price_cents", "2000"),
            ("is_active", "0"),
            ("collection_ids[0]", &collection_id),
        ])
        .attach("image", Attachment::fake_image("cover.png", 32, 24))
        .await
        .assert_redirect();

    let first = app
        .get("/admin/products?collection=summer-drop&status=inactive")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia();
    first
        .has_count("products", 1)
        .equals("products.0.slug", "tokyo-tee")
        .equals("products.0.collection_ids.0", collection);

    let id = db::query!("SELECT id FROM products WHERE slug = 'tokyo-tee'")
        .scalar::<i64>()
        .await?
        .expect("product created with a generated slug");
    let preview = format!("/admin/products/{id}/image");
    app.get(&preview).await.assert_redirect();
    app.get(&preview)
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_header("content-type", "image/png");
    app.get("/products/tokyo-tee/image").await.assert_not_found();

    app.post("/admin/products")
        .acting_as(&admin)
        .form([("name", "Tokyo Tee!"), ("price_cents", "2500")])
        .await
        .assert_redirect();
    let duplicate = db::query!("SELECT slug FROM products WHERE name = 'Tokyo Tee!' AND slug <> 'tokyo-tee'")
        .scalar::<String>()
        .await?;
    assert!(duplicate.is_some_and(|slug| slug.starts_with("tokyo-tee-")));

    app.patch(format!("/admin/products/{id}"))
        .acting_as(&admin)
        .json(serde_json::json!({ "name": "Renamed Tee", "is_active": true }))
        .await
        .assert_redirect();
    app.get("/products/tokyo-tee")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("product.name", "Renamed Tee");
    app.get("/products?collection=summer-drop")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("products", 1)
        .equals("products.0.slug", "tokyo-tee")
        .equals("filters.collection", "summer-drop");

    app.patch(format!("/admin/products/{id}"))
        .acting_as(&admin)
        .json(serde_json::json!({ "collection_ids": [] }))
        .await
        .assert_redirect();
    app.get("/products?collection=summer-drop")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("products", 0);

    Ok(())
}

#[laravel::test]
async fn product_edits_return_to_the_filtered_admin_list_not_an_external_referer(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;
    let product = product("edited-tee", true).await?;
    let endpoint = format!("/admin/products/{product}");
    let filtered = "/admin/products?search=tee&page=2";
    app.patch(&endpoint)
        .acting_as(&admin)
        .from(filtered)
        .form([("name", "Updated Tee")])
        .await
        .assert_redirect_to(filtered);
    app.patch(&endpoint)
        .acting_as(&admin)
        .from("https://outside.example/admin/products?search=tee")
        .form([("name", "Updated Tee")])
        .await
        .assert_redirect_to("/admin/products");
    Ok(())
}

#[laravel::test]
async fn product_pagination_keeps_newest_order_and_applies_filters_before_counting(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;
    db::query!(
        "INSERT INTO products (name, slug, price_cents, is_active, created_at)
         SELECT 'Tokyo Tee ' || number, 'tokyo-tee-' || number, 1000, number <= 16, '2026-12-01'::timestamptz
         FROM generate_series(1, 17) AS number
         ORDER BY number"
    )
    .insert()
    .await?;
    product("unrelated", true).await?;

    app.get("/admin/products?search=Tokyo%20Tee&page=2&sort=recent")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filters.search", "Tokyo Tee")
        .equals("pagination.total", 17)
        .equals("pagination.page", 2)
        .equals("pagination.last_page", 2)
        .has_count("products", 2)
        .equals("products.0.slug", "tokyo-tee-2");
    app.get("/products?search=Tokyo%20Tee&sort=recent&page=2")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filters.sort", "recent")
        .equals("pagination.total", 16)
        .equals("pagination.page", 2)
        .has_count("products", 4)
        .equals("products.0.slug", "tokyo-tee-4");
    Ok(())
}

#[laravel::test]
async fn offer_lists_visible_ordered_slides_collections_and_recent_products(app: Application) -> laravel::Result<()> {
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;
    let member = User::factory().create().await?;
    let collection = create_collection(&app, &admin, "Summer Drop", "summer-drop").await?;
    let old = product("old-tee", true).await?;
    let latest = product("latest-tee", true).await?;
    let hidden = product("hidden-tee", false).await?;

    app.get("/admin/offer").acting_as(&member).await.assert_forbidden();
    app.get("/admin/collections")
        .acting_as(&member)
        .await
        .assert_forbidden();
    app.post("/admin/offer/slides")
        .acting_as(&member)
        .json(serde_json::json!({ "title": "Not an admin", "product_id": old }))
        .await
        .assert_forbidden();
    app.post("/admin/offer/slides")
        .acting_as(&admin)
        .form([("title", "Missing target")])
        .await
        .assert_invalid(&["product_id"]);

    for (title, product_id, collection_id, sort_order, is_active) in [
        ("The latest tee", Some(latest), None, 20, true),
        ("Summer release", None, Some(collection), 10, true),
        ("Hidden product", Some(hidden), None, 0, true),
        ("Hidden slide", Some(old), None, 1, false),
    ] {
        app.post("/admin/offer/slides")
            .acting_as(&admin)
            .json(
                serde_json::json!({ "title": title, "product_id": product_id, "collection_id": collection_id,
                "sort_order": sort_order, "is_active": is_active }),
            )
            .await
            .assert_redirect_to("/admin/offer");
    }

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Offer/Index")
        .has_count("slides", 2)
        .equals("slides.0.title", "Summer release")
        .equals("slides.0.href", "/products?sort=recent&collection=summer-drop")
        .equals("slides.1.href", "/products/latest-tee")
        .has_count("products", 2)
        .equals("products.0.slug", "latest-tee")
        .has_count("collections", 1)
        .equals("collections.0.slug", "summer-drop");

    app.delete(format!("/admin/collections/{collection}"))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/collections");
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("slides", 1)
        .has_count("collections", 0);

    Ok(())
}

async fn create_collection(app: &Application, admin: &User, name: &str, slug: &str) -> laravel::Result<i64> {
    app.post("/admin/collections")
        .acting_as(admin)
        .form([("name", name)])
        .await
        .assert_redirect_to("/admin/collections");
    Ok(db::query!("SELECT id FROM collections WHERE slug = {slug}")
        .scalar()
        .await?
        .expect("collection created"))
}
#[laravel::test]
async fn collection_highlights_can_be_uploaded_replaced_and_removed_with_product_photo_fallback(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;
    let member = User::factory().create().await?;
    app.post("/admin/collections")
        .acting_as(&admin)
        .form([("name", "Streetwear")])
        .attach("image", Attachment::fake_image("collection.png", 48, 24))
        .await
        .assert_redirect_to("/admin/collections");
    let collection = db::query!("SELECT id FROM collections WHERE slug = 'streetwear'")
        .scalar::<i64>()
        .await?
        .expect("collection created");
    let preview = format!("/admin/collections/{collection}/image");
    let public_image = "/collections/streetwear/image";
    let first_image = db::query!("SELECT highlight_image_path FROM collections WHERE id = {collection}")
        .scalar::<String>()
        .await?
        .expect("highlight image saved");
    assert!(disk.exists(&first_image).await?);

    let oldest = product("first-tee", true).await?;
    let old = product("old-tee", true).await?;
    let new = product("new-tee", true).await?;
    let latest = product("latest-tee", true).await?;
    let hidden = product("hidden-tee", false).await?;
    for product in [oldest, old, new, latest, hidden] {
        db::query!("INSERT INTO collection_products (collection_id, product_id) VALUES ({collection}, {product})")
            .insert()
            .await?;
        app.post(format!("/admin/products/{product}/image"))
            .acting_as(&admin)
            .attach("image", Attachment::fake_image("product.png", 24, 24))
            .await
            .assert_redirect();
    }

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("collections.0.image_path", public_image)
        .has_count("collections.0.background_images", 3)
        .equals("collections.0.background_images.0", "/products/latest-tee/image")
        .equals("collections.0.image_path", public_image);
    app.get(public_image)
        .await
        .assert_ok()
        .assert_header("content-type", "image/png");
    app.get("/collections")
        .await
        .assert_inertia()
        .component("Collections/Index")
        .has_count("collections.0.background_images", 3)
        .equals("collections.0.background_images.0", "/products/latest-tee/image")
        .equals("collections.0.image_path", public_image);
    app.get(&preview).acting_as(&member).await.assert_forbidden();
    app.post(&preview)
        .acting_as(&member)
        .attach("image", Attachment::fake_image("unauthorized.png", 24, 24))
        .await
        .assert_forbidden();
    app.post(&preview)
        .acting_as(&admin)
        .attach("image", Attachment::from_data("<svg></svg>", "invalid.png"))
        .await
        .assert_invalid(&["image"]);
    app.post(&preview)
        .acting_as(&admin)
        .attach("image", Attachment::fake_image("replacement.png", 24, 24))
        .await
        .assert_redirect_to("/admin/collections");
    assert!(!disk.exists(&first_image).await?);
    let replacement = db::query!("SELECT highlight_image_path FROM collections WHERE id = {collection}")
        .scalar::<String>()
        .await?
        .expect("replacement saved");
    assert!(disk.exists(&replacement).await?);

    app.patch(format!("/admin/collections/{collection}"))
        .acting_as(&admin)
        .form([("is_active", "0")])
        .await
        .assert_redirect();
    app.get(public_image).await.assert_not_found();
    app.get(&preview)
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_header("cache-control", "private, no-store");
    app.delete(&preview)
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/collections");
    assert!(!disk.exists(&replacement).await?);
    app.get(&preview).acting_as(&admin).await.assert_not_found();
    app.patch(format!("/admin/collections/{collection}"))
        .acting_as(&admin)
        .form([("is_active", "1")])
        .await
        .assert_redirect();

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("collections.0.background_images", 3)
        .equals("collections.0.background_images.0", "/products/latest-tee/image")
        .equals("collections.0.background_images.1", "/products/new-tee/image")
        .equals("collections.0.background_images.2", "/products/old-tee/image")
        .equals("collections.0.image_path", "/products/latest-tee/image");
    app.get("/collections")
        .await
        .assert_inertia()
        .has_count("collections.0.background_images", 3)
        .equals("collections.0.background_images.0", "/products/latest-tee/image");
    Ok(())
}

#[laravel::test]
async fn homepage_limits_cards_without_limiting_the_catalog_or_configured_slides(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;
    let oldest = create_collection(&app, &admin, "First Drop", "first-drop").await?;
    for (name, slug) in [
        ("Second Drop", "second-drop"),
        ("Third Drop", "third-drop"),
        ("Fourth Drop", "fourth-drop"),
    ] {
        create_collection(&app, &admin, name, slug).await?;
    }
    for slug in ["one", "two", "three", "four", "five", "six"] {
        product(slug, true).await?;
    }
    let hidden = create_collection(&app, &admin, "Hidden Drop", "hidden-drop").await?;
    app.delete(format!("/admin/collections/{hidden}"))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/collections");
    app.post("/admin/offer/slides")
        .acting_as(&admin)
        .json(serde_json::json!({ "title": "First Drop", "collection_id": oldest }))
        .await
        .assert_redirect_to("/admin/offer");
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("products", 5)
        .equals("products.0.slug", "six")
        .has_count("collections", 3)
        .equals("collections.0.slug", "fourth-drop")
        .has_count("collections.0.background_images", 0)
        .equals("slides.0.href", "/products?sort=recent&collection=first-drop");
    app.get("/products?sort=recent")
        .await
        .assert_ok()
        .assert_inertia()
        .has_count("products", 6)
        .has_count("collections", 4);
    app.get("/collections")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Collections/Index")
        .has_count("collections", 4)
        .equals("collections.0.slug", "first-drop")
        .equals("collections.3.slug", "third-drop");
    Ok(())
}

#[laravel::test]
async fn the_shop_filters_by_category(app: Application) -> laravel::Result<()> {
    product("plain-shirt", true).await?;
    let mug = product("tea-mug", true).await?;
    db::query!("UPDATE products SET category = 'mug' WHERE id = {mug}")
        .update()
        .await?;

    app.get("/products?category=mug")
        .await
        .assert_inertia()
        .equals("filters.category", "mug")
        .has_count("products", 1)
        .equals("products.0.slug", "tea-mug");
    for path in ["/products?category=hat", "/products?category="] {
        app.get(path).await.assert_inertia().has_count("products", 2);
    }
    Ok(())
}

#[laravel::test]
async fn the_home_page_reports_stocked_categories(app: Application) -> laravel::Result<()> {
    product("plain-shirt", true).await?;
    let mug = product("hidden-mug", false).await?;
    db::query!("UPDATE products SET category = 'mug' WHERE id = {mug}")
        .update()
        .await?;

    app.get("/")
        .await
        .assert_inertia()
        .has_count("stockedCategories", 1)
        .equals("stockedCategories.0", "shirt");
    Ok(())
}

#[laravel::test]
async fn admins_store_only_known_categories(app: Application) -> laravel::Result<()> {
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;
    app.post("/admin/products")
        .acting_as(&admin)
        .form([("name", "Night mug"), ("price_cents", "1000"), ("category", "mug")])
        .await
        .assert_redirect();
    let id: i64 = db::query!("SELECT id FROM products WHERE category = 'mug'")
        .scalar()
        .await?
        .expect("created mug");
    let path = format!("/admin/products/{id}");
    app.patch(&path)
        .acting_as(&admin)
        .form([("category", "hat")])
        .await
        .assert_invalid(&["category"]);
    app.patch(&path)
        .acting_as(&admin)
        .form([("is_active", "false")])
        .await
        .assert_redirect();
    app.get("/admin/products")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("products.0.category", "mug");
    Ok(())
}

#[laravel::test]
async fn product_pages_suggest_the_collection_then_the_category(app: Application) -> laravel::Result<()> {
    let viewed = product("viewed-tee", true).await?;
    let drop_mate = product("drop-tee", true).await?;
    product("plain-tee", true).await?;
    product("hidden-tee", false).await?;
    let mug = product("lone-mug", true).await?;
    db::query!("UPDATE products SET category = 'mug' WHERE id = {mug}")
        .update()
        .await?;
    db::query!("INSERT INTO collections (name, slug) VALUES ('Drop', 'drop')")
        .insert()
        .await?;
    db::query!(
        "INSERT INTO collection_products (product_id, collection_id)
         SELECT p.id, c.id FROM products p, collections c WHERE p.id IN ({viewed}, {drop_mate})"
    )
    .insert()
    .await?;

    app.get("/products/viewed-tee")
        .await
        .assert_inertia()
        .has_count("suggestions", 2)
        .equals("suggestions.0.title", "More from Drop")
        .equals("suggestions.0.href", "/products?sort=recent&collection=drop")
        .has_count("suggestions.0.products", 1)
        .equals("suggestions.0.products.0.slug", "drop-tee")
        .equals("suggestions.1.title", "More shirts")
        .has_count("suggestions.1.products", 1)
        .equals("suggestions.1.products.0.slug", "plain-tee");
    app.get("/products/lone-mug")
        .await
        .assert_inertia()
        .has_count("suggestions", 1)
        .equals("suggestions.0.title", "Latest products")
        .has_count("suggestions.0.products", 3);
    Ok(())
}

#[laravel::test]
async fn shirts_always_require_a_size_and_other_products_do_not(app: Application) -> laravel::Result<()> {
    let admin = User::factory().state(|user, _| user.is_admin(true)).create().await?;
    for (name, category) in [("Night tee", "shirt"), ("Night mug", "mug")] {
        app.post("/admin/products")
            .acting_as(&admin)
            .form([("name", name), ("price_cents", "1000"), ("category", category)])
            .await
            .assert_redirect();
    }
    app.get("/products/night-tee")
        .await
        .assert_inertia()
        .equals("product.requires_variant", true)
        .has_count("product.variants", 4)
        .equals("product.variants.0.name", "S")
        .equals("product.variants.3.name", "XL");
    app.get("/products/night-mug")
        .await
        .assert_inertia()
        .equals("product.requires_variant", false)
        .has_count("product.variants", 0);

    let id = |slug: &'static str| async move {
        db::query!("SELECT id FROM products WHERE slug = {slug}")
            .scalar::<i64>()
            .await
    };
    let tee = id("night-tee").await?.expect("shirt");
    let mug = id("night-mug").await?.expect("mug");

    app.patch(format!("/admin/products/{tee}"))
        .acting_as(&admin)
        .form([("requires_variant", "false")])
        .await
        .assert_redirect();
    app.get("/products/night-tee")
        .await
        .assert_inertia()
        .equals("product.requires_variant", true);

    for (product, category) in [(mug, "shirt"), (tee, "mug")] {
        app.patch(format!("/admin/products/{product}"))
            .acting_as(&admin)
            .form([("category", category)])
            .await
            .assert_redirect();
    }
    app.get("/products/night-mug")
        .await
        .assert_inertia()
        .equals("product.requires_variant", true)
        .has_count("product.variants", 4);
    app.get("/products/night-tee")
        .await
        .assert_inertia()
        .equals("product.requires_variant", false)
        .has_count("product.variants", 0);
    Ok(())
}
