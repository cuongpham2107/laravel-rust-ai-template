use laravel::db::{self, Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("vehicle_positions", |table| {
            table.id();
            table.foreign_id("vehicle_id").unique().constrained().cascade_on_delete();
            table.decimal("lat", 10, 7);
            table.decimal("lng", 10, 7);
            table.decimal("speed", 6, 1).nullable();
            table.small_integer("direction").nullable();
            table.text("address").nullable();
            table.small_integer("car_status").nullable();
            table.timestamp_tz("idle_engine_since").nullable();
            table.timestamp_tz("recorded_at");
            table.enumeration("source", ["eup", "phone"]);
            table.timestamps_tz();
        })
        .await?;

    tx.schema()
        .create("vehicle_gps_logs", |table| {
            table.id();
            table.foreign_id("vehicle_id").constrained();
            table.decimal("lat", 10, 7);
            table.decimal("lng", 10, 7);
            table.decimal("speed", 6, 1).nullable();
            table.small_integer("direction").nullable();
            table.small_integer("car_status").nullable();
            table.text("address").nullable();
            table.timestamp_tz("recorded_at");
            table.timestamp_tz("created_at");

            table.index(["vehicle_id", "recorded_at"]);
        })
        .await?;

    tx.schema()
        .create("vehicle_maintenance_jobs", |table| {
            table.id();
            table.foreign_id("vehicle_id").index().constrained();
            table.enumeration(
                "job_type",
                [
                    "periodic_maintenance",
                    "repair",
                    "inspection",
                    "registration",
                    "insurance",
                ],
            );
            table
                .enumeration("priority", ["urgent", "high", "medium", "low"])
                .default("medium");
            table.string("title");
            table.text("description").nullable();
            table.date("planned_date");
            table.small_integer("remind_before_days").default(3);
            table.decimal("estimated_cost", 14, 2).nullable();
            table.decimal("actual_cost", 14, 2).nullable();
            table.string("garage").nullable();
            table.string("technician").nullable();
            table.decimal("km_at_service", 12, 1).nullable();
            table.date("next_service_date").nullable();
            table.text("notes").nullable();
            table
                .enumeration("status", ["pending", "in_progress", "completed", "cancelled"])
                .default("pending");
            table.timestamp_tz("completed_at").nullable();
            table.foreign_id("created_by").references("users");
            table.timestamps_tz();
            table.soft_deletes_tz();
        })
        .await?;

    tx.schema()
        .create("vehicle_km_cycles", |table| {
            table.id();
            table.foreign_id("vehicle_id").constrained();
            table.timestamp_tz("cycle_start");
            table.timestamp_tz("cycle_end").nullable();
            table.decimal("start_km", 12, 1);
            table.decimal("end_km", 12, 1).nullable();
            table.decimal("km_run", 12, 1).nullable();
            table.boolean("tracks_km_over");
            table.integer("km_limit");
            table.decimal("over_km", 12, 1).default(0);
            table.decimal("over_fee_per_km", 14, 2).default(0);
            table.decimal("over_fee", 14, 2).default(0);
            table.string("vehicle_owner").nullable();
            table.timestamp_tz("start_km_confirmed_at").nullable();
            table.timestamps_tz();

            table.unique(["vehicle_id", "cycle_start"]);
            table.check("vehicle_km_cycles_start_km_check", col("start_km").ge(0));
            table.check("vehicle_km_cycles_end_km_check", db::raw!("end_km >= start_km"));
            table.check("vehicle_km_cycles_cycle_end_check", db::raw!("cycle_end >= cycle_start"));
            table.check("vehicle_km_cycles_km_limit_check", col("km_limit").ge(0));
        })
        .await?;
    tx.query("CREATE UNIQUE INDEX vehicle_km_cycles_one_open_unique ON vehicle_km_cycles (vehicle_id) WHERE end_km IS NULL")
        .statement()
        .await
        .map(drop)
}
