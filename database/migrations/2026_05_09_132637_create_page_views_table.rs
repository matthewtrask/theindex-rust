use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("page_views", |table| {
            table.id();
            table.string("path").index();
            table.string("referrer").nullable().index();
            table.timestamp("visited_at").index();
        })
        .await
}
