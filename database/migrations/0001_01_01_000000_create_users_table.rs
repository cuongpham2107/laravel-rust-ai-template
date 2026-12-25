use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email");
            table.timestamp_tz("email_verified_at").nullable();
            table.string("password");
            table.string("phone").nullable().unique();
            table.string("employee_code").nullable();
            table.boolean("is_active").default(false);
            table.text("fcm_token").nullable();
            table.timestamp_tz("fcm_token_updated_at").nullable();
            table.remember_token();
            table.timestamps_tz();
        })
        .await?;
    tx.query("CREATE UNIQUE INDEX users_email_unique ON users (lower(email))")
        .statement()
        .await?;
    tx.query(
        "CREATE UNIQUE INDEX users_employee_code_unique
        ON users (lower(employee_code)) WHERE employee_code IS NOT NULL",
    )
    .statement()
    .await
    .map(drop)
}
