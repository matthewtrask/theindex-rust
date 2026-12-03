use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("clicks", |table| {
            table.id();
            table.foreign_id("index_id").references("indexes").cascade_on_delete();
            table.timestamp("clicked_at");
        })
        .await
}
