use laravel::db::{Transaction, col};

const LOCATION_TYPES: [&str; 5] = ["pickup", "delivery", "warehouse", "other", "bdsc"];

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("areas", |table| {
            table.id();
            table.string("code").unique();
            table.string("name");
            table.enumeration("type", ["HHHK", "external"]).nullable();
            table.string("color").nullable();
            table.small_integer("sort_order").default(0);
            table.boolean("is_active").default(true);
            table.boolean("excess_travel_as_loading").default(false);
            table.timestamps_tz();
        })
        .await?;

    tx.schema()
        .create("zones", |table| {
            table.id();
            table.foreign_id("area_id").index().constrained();
            table.string("code").unique();
            table.string("name").unique();
            table.text("notes").nullable();
            table.boolean("is_active").default(true);
            table.timestamps_tz();
        })
        .await?;

    tx.schema()
        .create("locations", |table| {
            table.id();
            table.foreign_id("zone_id").nullable().index().constrained();
            table.string("code").nullable().unique();
            table.string("name");
            table.text("address").nullable();
            table.text("statement_address").nullable();
            table.text("old_address").nullable();
            table.enumeration("loc_type", LOCATION_TYPES).default("warehouse");
            table.decimal("lat", 10, 7).nullable();
            table.decimal("lng", 10, 7).nullable();
            table
                .enumeration("geofence_type", ["circle", "square", "rectangle"])
                .default("circle");
            table.integer("geofence_radius_m").nullable();
            table.decimal("geofence_south", 10, 7).nullable();
            table.decimal("geofence_west", 10, 7).nullable();
            table.decimal("geofence_north", 10, 7).nullable();
            table.decimal("geofence_east", 10, 7).nullable();
            table.boolean("is_active").default(true);
            table.timestamps_tz();

            table.check(
                "locations_zone_id_check",
                col("loc_type").eq("bdsc") | col("zone_id").is_not_null(),
            );
        })
        .await?;

    tx.schema()
        .create("customers", |table| {
            table.id();
            table.string("code").unique();
            table.string("name");
            table.string("phone").nullable();
            table.string("email").nullable();
            table.text("address").nullable();
            table.string("contact_person").nullable();
            table.string("tax_code").nullable();
            table.decimal("fuel_adjustment_percent", 5, 2).default(0);
            table.decimal("cancel_trip_percent", 5, 2).default(0);
            table.boolean("is_active").default(true);
            table.timestamps_tz();
            table.soft_deletes_tz();
        })
        .await?;

    tx.schema()
        .create("customer_location", |table| {
            table.id();
            table.foreign_id("customer_id").constrained();
            table.foreign_id("location_id").index().constrained();
            table.enumeration("loc_type", LOCATION_TYPES).nullable();
            table.boolean("is_default").default(false);
            table.timestamps_tz();

            table.unique(["customer_id", "location_id"]);
        })
        .await?;
    tx.query(
        "CREATE UNIQUE INDEX customer_location_one_default_unique ON customer_location (customer_id) WHERE is_default",
    )
    .statement()
    .await?;

    tx.schema()
        .create("route_travel_times", |table| {
            table.id();
            table.foreign_id("from_location_id").references("locations");
            table.foreign_id("to_location_id").index().references("locations");
            table.small_integer("standard_minutes");
            table.boolean("is_active").default(true);
            table.string("note").nullable();
            table.timestamps_tz();

            table.unique(["from_location_id", "to_location_id"]);
            table.check(
                "route_travel_times_standard_minutes_check",
                col("standard_minutes").gt(0),
            );
        })
        .await
}
