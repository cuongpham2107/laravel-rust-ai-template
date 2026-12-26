use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("roles", |table| {
            table.id();
            table.string("name").unique();
            table.timestamps_tz();

            table.check("roles_name_not_blank_check", db::raw!("btrim(name) <> ''"));
        })
        .await?;

    tx.schema()
        .create("permissions", |table| {
            table.id();
            table.string("name").unique();
            table.string("group_name");
            table.string("label_vi");
            table.timestamp_tz("created_at");

            table.check("permissions_name_not_blank_check", db::raw!("btrim(name) <> ''"));
        })
        .await?;

    tx.schema()
        .create("role_permissions", |table| {
            table.foreign_id("role_id").constrained().cascade_on_delete();
            table.foreign_id("permission_id").constrained().cascade_on_delete();
            table.primary(["role_id", "permission_id"]);
        })
        .await?;

    tx.schema()
        .create("user_roles", |table| {
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("role_id").constrained().cascade_on_delete();
            table.primary(["user_id", "role_id"]);
        })
        .await?;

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
