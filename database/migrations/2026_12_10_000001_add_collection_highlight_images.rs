use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("ALTER TABLE collections ADD COLUMN highlight_image_path text")
        .unprepared()
        .await?;
    Ok(())
}
