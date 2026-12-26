use laravel::db::{self, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("notifications", |table| {
            table.id();
            table.foreign_id("user_id").index().constrained().cascade_on_delete();
            table.string("kind");
            table.string("title");
            table.text("body");
            table.jsonb("data").default("{}");
            table.string("dedupe_key").unique();
            table.timestamp_tz("fcm_sent_at").nullable();
            table.timestamp_tz("read_at").nullable();
            table.timestamp_tz("created_at").use_current();

            table.index(["user_id", "read_at"]);
            table.check("notifications_dedupe_key_not_blank_check", db::raw!("btrim(dedupe_key) <> ''"));
        })
        .await?;

    tx.schema()
        .create("activity_logs", |table| {
            table.id();
            table.foreign_id("actor_id").nullable().index().references("users");
            table.string("subject_type");
            table.big_integer("subject_id");
            table.string("event");
            table.text("description");
            table.jsonb("properties").default("{}");
            table.string("ip_address").nullable();
            table.text("user_agent").nullable();
            table.timestamp_tz("created_at").use_current();

            table.index(["subject_type", "subject_id"]);
            table.index("created_at");
        })
        .await
}
