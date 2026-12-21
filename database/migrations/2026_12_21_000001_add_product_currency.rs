use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Existing prices were USD. An active legacy listing must be reviewed before cutover.
    tx.query(
        "ALTER TABLE products ADD COLUMN currency varchar(3) NOT NULL DEFAULT 'USD';
         ALTER TABLE products ALTER COLUMN currency SET DEFAULT 'NIO',
             ADD CONSTRAINT products_selling_currency CHECK (currency = 'NIO' OR (currency = 'USD' AND NOT is_active));"
    )
    .unprepared()
    .await?;
    Ok(())
}
