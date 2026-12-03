use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("support_clicks", |table| {
            table.id();
            table.string("source").length(20);
            table.timestamp("clicked_at");
        })
        .await
}
