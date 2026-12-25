use laravel::db::{self, Transaction, col};

const VEHICLE_TYPES: [&str; 8] = [
    "normal",
    "cold",
    "anti_vibration",
    "container",
    "flatbed",
    "bat_wing",
    "aviation_security",
    "other",
];

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("CREATE EXTENSION IF NOT EXISTS btree_gist")
        .statement()
        .await?;

    create_freight_rates(tx).await?;
    create_waiting_fee_rates(tx).await?;
    create_fee_rates(tx).await
}

async fn create_freight_rates(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("freight_rates", |table| {
            table.id();
            table.foreign_id("customer_id").constrained();
            table.foreign_id("origin_zone_id").references("zones");
            table.foreign_id("destination_zone_id").references("zones");
            table.enumeration("cargo_type", ["GCR", "DGR"]).default("GCR");
            table.string("rate_type").default("");
            table
                .enumeration("pricing_method", ["by_vehicle", "by_weight_range"])
                .default("by_vehicle");
            table.date("effective_from").nullable();
            table.date("effective_to").nullable();
            table.text("notes").nullable();
            table.timestamps_tz();

            table.check(
                "freight_rates_effective_to_check",
                db::raw!("effective_to >= effective_from"),
            );
        })
        .await?;
    tx.query(
        "ALTER TABLE freight_rates ADD CONSTRAINT freight_rates_dates_exclude EXCLUDE USING gist (
            customer_id WITH =,
            origin_zone_id WITH =,
            destination_zone_id WITH =,
            cargo_type WITH =,
            rate_type WITH =,
            daterange(effective_from, effective_to, '[]') WITH &&
        )",
    )
    .statement()
    .await?;

    tx.schema()
        .create("freight_rate_tiers", |table| {
            table.id();
            table
                .foreign_id("freight_rate_id")
                .index()
                .constrained()
                .cascade_on_delete();
            table.enumeration("vehicle_type", VEHICLE_TYPES).nullable();
            table.decimal("tonnage", 5, 2).nullable();
            table.decimal("from_ton", 6, 2).nullable();
            table.decimal("to_ton", 6, 2).nullable();
            table.decimal("price", 14, 2);
            table.string("label").nullable();
            table.timestamps_tz();

            table.check(
                "freight_rate_tiers_size_check",
                db::raw!("num_nonnulls(tonnage, from_ton) = 1 AND (to_ton IS NULL OR from_ton IS NOT NULL)"),
            );
            table.check("freight_rate_tiers_tonnage_check", col("tonnage").gt(0));
            table.check("freight_rate_tiers_from_ton_check", col("from_ton").ge(0));
            table.check("freight_rate_tiers_range_check", db::raw!("to_ton > from_ton"));
            table.check("freight_rate_tiers_price_check", col("price").ge(0));
        })
        .await?;
    tx.query(
        "CREATE UNIQUE INDEX freight_rate_tiers_tonnage_unique
        ON freight_rate_tiers (freight_rate_id, tonnage, vehicle_type) NULLS NOT DISTINCT
        WHERE tonnage IS NOT NULL",
    )
    .statement()
    .await?;
    tx.query(
        "ALTER TABLE freight_rate_tiers ADD CONSTRAINT freight_rate_tiers_range_exclude EXCLUDE USING gist (
            freight_rate_id WITH =,
            (COALESCE(vehicle_type, '')) WITH =,
            numrange(from_ton, to_ton) WITH &&
        ) WHERE (from_ton IS NOT NULL)",
    )
    .statement()
    .await?;

    Ok(())
}

async fn create_waiting_fee_rates(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("waiting_fee_rates", |table| {
            table.id();
            table.foreign_id("customer_id").nullable().index().constrained();
            table.string("surcharge_type").nullable();
            table
                .enumeration("stop_kind", ["pickup", "delivery", "both"])
                .default("both");
            table
                .enumeration("waiting_mode", ["normal", "engine_on", "engine_off"])
                .default("normal");
            table.foreign_id("location_id").nullable().constrained();
            table.foreign_id("zone_id").nullable().constrained();
            table.integer("block_minutes").default(60);
            table.integer("grace_minutes").default(0);
            table.date("effective_from").nullable();
            table.date("effective_to").nullable();
            table.timestamps_tz();

            table.check(
                "waiting_fee_rates_place_check",
                db::raw!("num_nonnulls(location_id, zone_id) <= 1"),
            );
            table.check(
                "waiting_fee_rates_customer_or_place_check",
                db::raw!("num_nonnulls(customer_id, location_id, zone_id) > 0"),
            );
            table.check("waiting_fee_rates_block_minutes_check", col("block_minutes").gt(0));
            table.check("waiting_fee_rates_grace_minutes_check", col("grace_minutes").ge(0));
            table.check(
                "waiting_fee_rates_effective_to_check",
                db::raw!("effective_to >= effective_from"),
            );
        })
        .await?;
    tx.query(
        "ALTER TABLE waiting_fee_rates ADD CONSTRAINT waiting_fee_rates_dates_exclude EXCLUDE USING gist (
            (COALESCE(customer_id, 0)) WITH =,
            (COALESCE(surcharge_type, '')) WITH =,
            stop_kind WITH =,
            waiting_mode WITH =,
            (COALESCE(location_id, 0)) WITH =,
            (COALESCE(zone_id, 0)) WITH =,
            daterange(effective_from, effective_to, '[]') WITH &&
        )",
    )
    .statement()
    .await?;

    tx.schema()
        .create("waiting_fee_tiers", |table| {
            table.id();
            table
                .foreign_id("waiting_fee_rate_id")
                .index()
                .constrained()
                .cascade_on_delete();
            table.decimal("tonnage", 5, 2).nullable();
            table.decimal("from_ton", 6, 2).nullable();
            table.decimal("to_ton", 6, 2).nullable();
            table.decimal("fee", 14, 2);
            table.integer("free_minutes").default(0);
            table.timestamps_tz();

            table.check(
                "waiting_fee_tiers_size_check",
                db::raw!("num_nonnulls(tonnage, from_ton) <= 1 AND (to_ton IS NULL OR from_ton IS NOT NULL)"),
            );
            table.check("waiting_fee_tiers_tonnage_check", col("tonnage").gt(0));
            table.check("waiting_fee_tiers_from_ton_check", col("from_ton").ge(0));
            table.check("waiting_fee_tiers_range_check", db::raw!("to_ton > from_ton"));
            table.check("waiting_fee_tiers_fee_check", col("fee").ge(0));
            table.check("waiting_fee_tiers_free_minutes_check", col("free_minutes").ge(0));
        })
        .await?;
    tx.query(
        "CREATE UNIQUE INDEX waiting_fee_tiers_tonnage_unique
        ON waiting_fee_tiers (waiting_fee_rate_id, tonnage) WHERE tonnage IS NOT NULL",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE UNIQUE INDEX waiting_fee_tiers_any_weight_unique
        ON waiting_fee_tiers (waiting_fee_rate_id) WHERE tonnage IS NULL AND from_ton IS NULL",
    )
    .statement()
    .await?;
    tx.query(
        "ALTER TABLE waiting_fee_tiers ADD CONSTRAINT waiting_fee_tiers_range_exclude EXCLUDE USING gist (
            waiting_fee_rate_id WITH =,
            numrange(from_ton, to_ton) WITH &&
        ) WHERE (from_ton IS NOT NULL)",
    )
    .statement()
    .await?;

    Ok(())
}

async fn create_fee_rates(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("fee_types", |table| {
            table.id();
            table.string("code").unique();
            table.string("name");
            table.small_integer("sort_order").default(0);
            table.boolean("is_active").default(true);
            table.text("description").nullable();
            table.timestamps_tz();
        })
        .await?;

    tx.schema()
        .create("fee_rates", |table| {
            table.id();
            table.foreign_id("fee_type_id").index().constrained();
            table.foreign_id("customer_id").nullable().index().constrained();
            table.string("label").nullable();
            table
                .enumeration(
                    "calc_method",
                    [
                        "manual",
                        "fixed",
                        "per_pallet",
                        "per_package",
                        "per_extra_drop",
                        "percent_of_base",
                    ],
                )
                .default("manual");
            table.decimal("amount", 14, 2).nullable();
            table.boolean("auto_apply").default(false);
            table
                .foreign_id("pickup_location_id")
                .nullable()
                .references("locations");
            table.foreign_id("destination_zone_id").nullable().references("zones");
            table
                .enumeration("location_match_mode", ["any", "pickup", "delivery"])
                .default("any");
            table.small_integer("sort_order").default(0);
            table.boolean("is_active").default(true);
            table.text("description").nullable();
            table.timestamps_tz();

            table.check("fee_rates_amount_check", col("amount").ge(0));
        })
        .await?;

    tx.schema()
        .create("fee_rate_places", |table| {
            table.id();
            table
                .foreign_id("fee_rate_id")
                .index()
                .constrained()
                .cascade_on_delete();
            table.foreign_id("location_id").nullable().constrained();
            table.foreign_id("zone_id").nullable().constrained();
            table.timestamp_tz("created_at");

            table.check(
                "fee_rate_places_place_check",
                db::raw!("num_nonnulls(location_id, zone_id) = 1"),
            );
        })
        .await
}
