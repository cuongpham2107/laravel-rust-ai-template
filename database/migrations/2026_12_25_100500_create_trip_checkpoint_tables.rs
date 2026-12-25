use laravel::db::{self, Transaction, col};

const GEO_STATUSES: [&str; 4] = ["valid", "out_of_range", "unverified", "skipped"];

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("trip_checkpoints", |table| {
            table.id();
            table.foreign_id("trip_id").constrained();
            table.foreign_id("stop_id").nullable().index().references("route_stops");
            table.enumeration(
                "checkpoint_type",
                [
                    "started",
                    "arrived_pickup",
                    "left_pickup",
                    "arrived_delivery",
                    "completed",
                    "driver_swap",
                    "end",
                    "cancelled",
                ],
            );
            table.timestamp_tz("occurred_at");
            table.timestamp_tz("adjusted_at").nullable();
            table.decimal("km_reading", 12, 1).nullable();
            table.decimal("gps_lat", 10, 7).nullable();
            table.decimal("gps_lng", 10, 7).nullable();
            table.integer("gps_accuracy").nullable();
            table.decimal("eup_lat", 10, 7).nullable();
            table.decimal("eup_lng", 10, 7).nullable();
            table.timestamp_tz("eup_recorded_at").nullable();
            table.decimal("eup_speed", 6, 1).nullable();
            table.integer("vehicle_distance_m").nullable();
            table.enumeration("vehicle_geo_status", GEO_STATUSES).nullable();
            table.integer("location_distance_m").nullable();
            table.enumeration("location_geo_status", GEO_STATUSES).nullable();
            table.text("voice_note").nullable();
            table.foreign_id("driver_id").nullable().constrained();
            table.foreign_id("shift_id").nullable().index().references("driver_shifts");
            table.foreign_id("vehicle_id").nullable().constrained();
            table.timestamps_tz();

            table.check(
                "trip_checkpoints_stop_id_check",
                db::raw!(
                    "(checkpoint_type IN ('arrived_pickup', 'left_pickup', 'arrived_delivery', 'completed')) \
                     = (stop_id IS NOT NULL)"
                ),
            );
            table.check("trip_checkpoints_km_reading_check", col("km_reading").ge(0));
        })
        .await?;
    tx.query(
        "CREATE UNIQUE INDEX trip_checkpoints_once_per_stop_unique
        ON trip_checkpoints (trip_id, checkpoint_type, stop_id) NULLS NOT DISTINCT
        WHERE checkpoint_type <> 'driver_swap'",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE INDEX trip_checkpoints_vehicle_id_time_index
        ON trip_checkpoints (vehicle_id, (COALESCE(adjusted_at, occurred_at)))",
    )
    .statement()
    .await?;

    tx.schema()
        .create("trip_photos", |table| {
            table.id();
            table
                .foreign_id("trip_checkpoint_id")
                .index()
                .constrained()
                .cascade_on_delete();
            table.text("photo_path");
            table.timestamp_tz("created_at");
        })
        .await?;

    tx.schema()
        .create("trip_km_reports", |table| {
            table.id();
            table.foreign_id("trip_id").index().constrained();
            table
                .foreign_id("checkpoint_id")
                .nullable()
                .references("trip_checkpoints");
            table.foreign_id("driver_id").index().constrained();
            table.foreign_id("vehicle_id").nullable().constrained();
            table.decimal("reported_km", 12, 1);
            table.decimal("system_km", 12, 1).nullable();
            table.text("photo_path").nullable();
            table.text("note").nullable();
            table
                .enumeration("status", ["pending", "resolved", "rejected"])
                .default("pending");
            table.text("admin_note").nullable();
            table.foreign_id("resolved_by").nullable().references("users");
            table.timestamp_tz("resolved_at").nullable();
            table.timestamps_tz();

            table.check("trip_km_reports_reported_km_check", col("reported_km").ge(0));
        })
        .await?;
    tx.query(
        "CREATE UNIQUE INDEX trip_km_reports_one_pending_unique ON trip_km_reports (trip_id) WHERE status = 'pending'",
    )
    .statement()
    .await?;

    Ok(())
}
