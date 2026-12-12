use laravel::config::app::Environment;
use laravel::db::{self, seeder};

/// Populate the local storefront with sample products.
#[seeder]
pub async fn demo_catalog() -> laravel::Result<()> {
    if !matches!(laravel::config().app.env, Environment::Local | Environment::Testing) {
        return Err(laravel::Error::msg(
            "Demo catalog seeding is only available in local and test environments.",
        ));
    }

    db::query!(
        "WITH new_products AS (
            INSERT INTO products (name, slug, description, price_cents, requires_variant)
            VALUES
                ('White Tee', 'white-tee', 'A plain white tee in four sizes.', 2600, true),
                ('Black Tee', 'black-tee', 'A plain black tee in four sizes.', 2800, true)
            ON CONFLICT (slug) DO NOTHING
            RETURNING id
         )
         INSERT INTO product_variants (product_id, name, sort_order)
         SELECT product.id, size.name, size.position
         FROM new_products AS product
         CROSS JOIN (VALUES ('S', 1), ('M', 2), ('L', 3), ('XL', 4)) AS size(name, position)"
    )
    .insert()
    .await?;

    Ok(())
}
