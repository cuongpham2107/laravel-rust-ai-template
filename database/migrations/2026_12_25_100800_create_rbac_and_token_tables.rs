use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("personal_access_tokens", |table| {
            table.id();
            table.foreign_id("user_id").index().constrained().cascade_on_delete();
            table.string("name");
            table.string("token_hash").unique();
            table.timestamp_tz("last_used_at").nullable();
            table.timestamp_tz("expires_at").nullable();
            table.timestamp_tz("created_at");
        })
        .await
}
