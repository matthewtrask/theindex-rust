use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("submissions", |table| {
            table.id();
            table.string("name");
            table.string("url");
            table.text("description");
            table.string("category").nullable();
            table.string("submitted_by_email").nullable();
            table.string("status").default("pending");
            table.timestamps();
        })
        .await
}
