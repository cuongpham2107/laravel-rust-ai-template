use laravel::db::{self, Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("CREATE SEQUENCE order_code_seq").statement().await?;
    tx.query("CREATE SEQUENCE trip_code_seq").statement().await?;

    tx.schema()
        .create("orders", |table| {
            table.id();
            table
                .string("order_code")
                .unique()
                .default(db::raw!("'ASG-' || nextval('order_code_seq')"));
            table.enumeration("type", ["HHHK", "external"]).default("HHHK");
            table.foreign_id("area_id").index().constrained();
            table.foreign_id("customer_id").constrained();
            table.string("cargo_name").nullable();
            table.enumeration("cargo_type", ["GCR", "DGR"]).default("GCR");
            table.integer("total_packages").nullable();
            table.decimal("total_weight", 10, 2).nullable();
            table.decimal("chargeable_weight", 10, 2).nullable();
            table.timestamp_tz("planned_loading_at").nullable();
            table.boolean("is_return_load").default(false);
            table.string("rate_type").nullable();
            table.string("bill_number").nullable();
            table.integer("pallet_count").nullable();
            table.text("notes").nullable();
            table.foreign_id("created_by").references("users");
            table.timestamp_tz("cancelled_at").nullable();
            table.text("cancel_reason").nullable();
            table.timestamps_tz();

            table.index(["customer_id", "planned_loading_at"]);
            table.check("orders_order_code_not_blank_check", db::raw!("btrim(order_code) <> ''"));
        })
        .await?;

    tx.schema()
        .create("trips", |table| {
            table.id();
            table.string("trip_code").unique();
            table.enumeration("kind", ["cargo", "empty", "maintenance"]);
            table.enumeration(
                "status",
                [
                    "pending",
                    "started",
                    "delivering",
                    "delivered",
                    "handover",
                    "completed",
                    "cancelled",
                ],
            );
            table.foreign_id("order_id").nullable().unique().constrained();
            table.foreign_id("vehicle_id").constrained();
            table.foreign_id("driver_id").nullable().index().constrained();
            table.string("external_driver_name").nullable();
            table.timestamp_tz("planned_at").nullable();
            table.timestamp_tz("sent_at").nullable();
            table.timestamp_tz("started_at").nullable();
            table.timestamp_tz("delivered_at").nullable();
            table.timestamp_tz("completed_at").nullable();
            table.timestamp_tz("cancelled_at").nullable();
            table.text("cancel_reason").nullable();
            table.text("note").nullable();
            table.jsonb("maintenance_types").nullable();
            table
                .foreign_id("maintenance_job_id")
                .nullable()
                .index()
                .references("vehicle_maintenance_jobs");
            table.foreign_id("created_by").nullable().references("users");
            table.timestamps_tz();

            table.index(["status", "sent_at"]);
            table.index(["vehicle_id", "started_at"]);
            table.check(
                "trips_kind_order_check",
                db::raw!("(kind = 'cargo') = (order_id IS NOT NULL)"),
            );
            table.check(
                "trips_kind_status_check",
                col("kind").eq("cargo") | col("status").is_not_in(["delivering", "delivered"]),
            );
            table.check(
                "trips_delivered_at_check",
                col("kind").ne("cargo")
                    | col("status").is_not_in(["delivered", "completed"])
                    | col("delivered_at").is_not_null(),
            );
            table.check("trips_trip_code_not_blank_check", db::raw!("btrim(trip_code) <> ''"));
        })
        .await?;
    tx.query(
        "CREATE UNIQUE INDEX trips_one_running_driver_unique ON trips (driver_id)
        WHERE status IN ('started', 'delivering', 'delivered')",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE UNIQUE INDEX trips_one_running_vehicle_unique ON trips (vehicle_id)
        WHERE status IN ('started', 'delivering', 'delivered')",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE FUNCTION assign_trip_code() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            NEW.trip_code := 'CD-'
                || to_char(COALESCE(NEW.created_at, now()) AT TIME ZONE 'Asia/Ho_Chi_Minh', 'YYYY-MM-DD')
                || '-' || nextval('trip_code_seq');
            RETURN NEW;
        END $$",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TRIGGER trips_assign_code BEFORE INSERT ON trips
        FOR EACH ROW WHEN (NEW.trip_code IS NULL) EXECUTE FUNCTION assign_trip_code()",
    )
    .statement()
    .await?;

    tx.schema()
        .create("route_stops", |table| {
            table.id();
            table.foreign_id("order_id").nullable().constrained().cascade_on_delete();
            table.foreign_id("trip_id").nullable().constrained().cascade_on_delete();
            table.enumeration("kind", ["pickup", "delivery", "start", "end"]);
            table.small_integer("sequence").default(1);
            table.foreign_id("location_id").nullable().index().constrained();
            table.text("address").nullable();
            table.boolean("is_driver_added").default(false);
            table.timestamps_tz();

            table.unique(["trip_id", "kind"]);
            table.check(
                "route_stops_owner_check",
                db::raw!("num_nonnulls(order_id, trip_id) = 1"),
            );
            table.check(
                "route_stops_kind_owner_check",
                db::raw!("(order_id IS NOT NULL) = (kind IN ('pickup', 'delivery'))"),
            );
        })
        .await?;
    // Checked at the end of each statement, so that one update can swap two stops.
    tx.query(
        "ALTER TABLE route_stops ADD CONSTRAINT route_stops_order_id_kind_sequence_unique
        UNIQUE (order_id, kind, sequence) DEFERRABLE INITIALLY IMMEDIATE",
    )
    .statement()
    .await?;

    Ok(())
}
