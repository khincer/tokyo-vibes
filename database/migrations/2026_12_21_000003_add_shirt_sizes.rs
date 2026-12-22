use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Shirts with their own options keep them; only shirts with none receive the standard sizes.
    tx.query(
        "INSERT INTO product_variants (product_id, name, sort_order)
             SELECT p.id, s.name, s.sort_order
             FROM products p
             CROSS JOIN (VALUES ('S', 10), ('M', 20), ('L', 30), ('XL', 40)) AS s(name, sort_order)
             WHERE p.category = 'shirt'
               AND NOT EXISTS (SELECT 1 FROM product_variants v WHERE v.product_id = p.id);
         UPDATE products SET requires_variant = true WHERE category = 'shirt';",
    )
    .unprepared()
    .await?;
    Ok(())
}
