use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE products ADD COLUMN category varchar(20) NOT NULL DEFAULT 'shirt'
             CONSTRAINT products_known_category CHECK (category IN ('shirt', 'mug', 'sweater', 'cap'));",
    )
    .unprepared()
    .await?;
    Ok(())
}
