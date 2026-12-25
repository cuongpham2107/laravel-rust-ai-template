use laravel::db::{self, Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("vehicle_owners", |table| {
            table.id();
            table.string("name").unique();
            table.boolean("tracks_km_over").default(false);
            table.timestamps_tz();
        })
        .await?;

    tx.schema()
        .create("vehicles", |table| {
            table.id();
            table.string("plate_number").unique();
            table.string("registration_number").nullable();
            table
                .enumeration(
                    "vehicle_type",
                    [
                        "normal",
                        "cold",
                        "anti_vibration",
                        "container",
                        "flatbed",
                        "bat_wing",
                        "aviation_security",
                        "other",
                    ],
                )
                .default("normal");
            table.foreign_id("owner_id").index().references("vehicle_owners");
            table.enumeration("ownership", ["company", "rent"]).default("company");
            table
                .enumeration("availability", ["available", "off", "maintenance"])
                .default("available");
            table.string("make").nullable();
            table.small_integer("model_year").nullable();
            table.decimal("load_capacity", 8, 2).nullable();
            table.small_integer("door_count").nullable();
            table.decimal("cargo_volume", 10, 2).nullable();
            table.decimal("odometer_km", 12, 1).nullable();
            table.integer("km_limit").default(3000);
            table.string("external_driver_name").nullable();
            table.text("notes").nullable();
            table.boolean("is_active").default(true);
            table.timestamps_tz();
            table.soft_deletes_tz();

            table.check("vehicles_odometer_km_check", col("odometer_km").ge(0));
            table.check("vehicles_km_limit_check", col("km_limit").ge(0));
            table.check("vehicles_load_capacity_check", col("load_capacity").gt(0));
            table.check("vehicles_cargo_volume_check", col("cargo_volume").gt(0));
        })
        .await?;

    tx.schema()
        .create("drivers", |table| {
            table.id();
            table.foreign_id("user_id").unique().constrained();
            table.date("date_of_birth").nullable();
            table.text("address").nullable();
            table.string("avatar").nullable();
            table.string("station").nullable();
            table.foreign_id("vehicle_id").nullable().constrained();
            table.enumeration("work_shift", ["even", "odd"]).nullable();
            table.timestamps_tz();

            table.unique(["vehicle_id", "work_shift"]);
        })
        .await?;

    tx.schema()
        .create("documents", |table| {
            table.id();
            table.foreign_id("driver_id").nullable().index().constrained();
            table.foreign_id("vehicle_id").nullable().index().constrained();
            table.enumeration(
                "doc_type",
                [
                    "driving_license",
                    "national_id",
                    "aviation_security",
                    "dangerous_goods_cert",
                    "registration",
                    "inspection",
                    "dangerous_goods_permit",
                ],
            );
            table.string("number").nullable();
            table.string("issued_by").nullable();
            table.date("issued_on").nullable();
            table.date("expires_on").nullable().index();
            table
                .enumeration("license_class", ["B", "B1", "C1", "C", "FC", "D", "E"])
                .nullable();
            table.decimal("renewal_cost", 14, 2).nullable();
            table.date("last_renewed_on").nullable();
            table.jsonb("images").nullable();
            table.text("notes").nullable();
            table.foreign_id("created_by").nullable().references("users");
            table.timestamps_tz();
            table.soft_deletes_tz();

            table.check(
                "documents_owner_check",
                db::raw!("num_nonnulls(driver_id, vehicle_id) = 1"),
            );
            table.check(
                "documents_doc_type_owner_check",
                db::raw!(
                    "(driver_id IS NOT NULL) = (doc_type IN \
                     ('driving_license', 'national_id', 'aviation_security', 'dangerous_goods_cert'))"
                ),
            );
        })
        .await
}
