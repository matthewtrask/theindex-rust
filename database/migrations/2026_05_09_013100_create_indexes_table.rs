use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("indexes", |table| {
            table.id();
            table.string("name");
            table.string("slug").unique();
            table.string("url");
            table.string("description");
            table.string("category");
            table.boolean("accepts_submissions").default(true);
            table.string("language").nullable();
            table.string("status").default("active");
            table.boolean("status_locked").default(false);
            table.timestamp("last_checked_at").nullable();
            table.string("submitted_by").nullable();
            table.timestamps();
        })
        .await
}
