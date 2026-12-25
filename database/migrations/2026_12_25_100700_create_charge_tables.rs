use laravel::db::{self, Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("trip_charges", |table| {
            table.id();
            table.foreign_id("trip_id").unique().constrained();
            table.foreign_id("customer_id").constrained();
            table.foreign_id("freight_rate_id").nullable().index().constrained();
            table.string("price_code").nullable();
            table.enumeration("cargo_type", ["GCR", "DGR"]).default("GCR");
            table.string("rate_type").default("");
            table.string("surcharge_type").nullable();
            table.decimal("chargeable_tonnage", 5, 2).nullable();
            table.boolean("is_return_load").default(false);
            table.decimal("return_load_percent", 5, 2).default(50);
            table.boolean("is_cancelled_trip").default(false);
            table.decimal("cancel_trip_percent", 5, 2).default(0);
            table.decimal("base_price", 14, 2).nullable();
            table.decimal("fuel_adjustment_percent", 6, 2).default(0);
            table.decimal("adjusted_price", 14, 2).nullable();
            table.integer("waiting_minutes").default(0);
            table.decimal("waiting_fee", 14, 2).default(0);
            table.decimal("other_fees_total", 14, 2).default(0);
            table.decimal("subtotal", 14, 2).default(0);
            table.decimal("vat_percent", 5, 2).default(0);
            table.decimal("vat_amount", 14, 2).default(0);
            table.decimal("total", 14, 2).default(0);
            table.text("note").nullable();
            table.timestamp_tz("manually_updated_at").nullable();
            table.timestamps_tz();

            table.check("trip_charges_waiting_minutes_check", col("waiting_minutes").ge(0));
            table.check(
                "trip_charges_subtotal_check",
                db::raw!("subtotal = COALESCE(adjusted_price, 0) + waiting_fee + other_fees_total"),
            );
            table.check("trip_charges_total_check", db::raw!("total = subtotal + vat_amount"));
        })
        .await?;

    tx.schema()
        .create("trip_charge_notes", |table| {
            table.id();
            table.foreign_id("trip_charge_id").constrained().cascade_on_delete();
            table.small_integer("sequence");
            table.string("number").nullable();
            table.decimal("actual_kg", 10, 2).nullable();
            table.decimal("chargeable_kg", 10, 2).nullable();
            table.timestamps_tz();

            table.unique(["trip_charge_id", "sequence"]);
        })
        .await?;

    tx.schema()
        .create("trip_charge_waits", |table| {
            table.id();
            table.foreign_id("trip_charge_id").constrained().cascade_on_delete();
            table.foreign_id("stop_id").index().references("route_stops");
            table
                .enumeration("waiting_mode", ["normal", "engine_on", "engine_off"])
                .nullable();
            table.integer("service_minutes").default(0);
            table.integer("queue_minutes").default(0);
            table.integer("free_minutes").default(0);
            table.integer("billable_minutes").default(0);
            table.decimal("unit_price", 14, 2).nullable();
            table.foreign_id("waiting_fee_rate_id").nullable().constrained();
            table.timestamps_tz();

            table.unique(["trip_charge_id", "stop_id"]);
            table.check(
                "trip_charge_waits_minutes_check",
                db::raw!("service_minutes >= 0 AND queue_minutes >= 0 AND free_minutes >= 0 AND billable_minutes >= 0"),
            );
        })
        .await?;

    tx.schema()
        .create("trip_charge_fees", |table| {
            table.id();
            table
                .foreign_id("trip_charge_id")
                .index()
                .constrained()
                .cascade_on_delete();
            table.foreign_id("fee_type_id").constrained();
            table.foreign_id("fee_rate_id").nullable().constrained();
            table.foreign_id("stop_id").nullable().index().references("route_stops");
            table.decimal("quantity", 10, 2).nullable();
            table.decimal("unit_price", 14, 2).nullable();
            table.decimal("amount", 14, 2);
            table.text("note").nullable();
            table.boolean("is_auto").default(false);
            table.timestamps_tz();
        })
        .await?;

    tx.schema()
        .create("trip_settlements", |table| {
            table.id();
            table.foreign_id("trip_id").index().constrained();
            table.foreign_id("customer_id").constrained();
            table.decimal("base_price", 14, 2).nullable();
            table.decimal("adjusted_price", 14, 2).nullable();
            table.decimal("waiting_fee", 14, 2);
            table.decimal("other_fees_total", 14, 2);
            table.decimal("subtotal", 14, 2);
            table.decimal("vat_percent", 5, 2);
            table.decimal("vat_amount", 14, 2);
            table.decimal("total", 14, 2);
            table.string("customer_name");
            table.string("plate_number").nullable();
            table.string("vehicle_type").nullable();
            table.decimal("tonnage", 5, 2).nullable();
            table.string("origin_zone_name").nullable();
            table.string("destination_zone_name").nullable();
            table.text("pickup_address").nullable();
            table.text("delivery_address").nullable();
            table.date("run_on").nullable();
            table.timestamp_tz("settled_at");
            table.foreign_id("settled_by").nullable().references("users");
            table.string("invoice_symbol").nullable();
            table.string("invoice_number").nullable().index();
            table.date("invoice_date").nullable();
            table.timestamp_tz("voided_at").nullable();
            table.foreign_id("voided_by").nullable().references("users");
            table.text("void_reason").nullable();
            table.boolean("is_migrated").default(false);
            table.timestamps_tz();

            table.index(["customer_id", "settled_at"]);
            // Amounts from the old app stay as the customer got them, even when they don't add up.
            table.check(
                "trip_settlements_subtotal_check",
                db::raw!("is_migrated OR subtotal = COALESCE(adjusted_price, 0) + waiting_fee + other_fees_total"),
            );
            table.check(
                "trip_settlements_total_check",
                db::raw!("is_migrated OR total = subtotal + vat_amount"),
            );
            table.check(
                "trip_settlements_void_reason_check",
                db::raw!(
                    r"voided_at IS NULL OR COALESCE(regexp_replace(void_reason, E'[[:space:]\u00A0]+', '', 'g'), '') <> ''"
                ),
            );
        })
        .await?;
    // The transaction that saved the settlement, the only one that may add its lines.
    tx.query("ALTER TABLE trip_settlements ADD COLUMN created_in xid8 NOT NULL")
        .statement()
        .await?;
    tx.query("CREATE UNIQUE INDEX trip_settlements_one_active_unique ON trip_settlements (trip_id) WHERE voided_at IS NULL")
        .statement()
        .await?;

    tx.schema()
        .create("trip_settlement_items", |table| {
            table.id();
            table.foreign_id("trip_settlement_id").index().constrained();
            table.enumeration("kind", ["freight", "waiting", "fee"]);
            table.string("description");
            table
                .enumeration("waiting_mode", ["normal", "engine_on", "engine_off"])
                .nullable();
            table.decimal("quantity", 10, 2).nullable();
            table.decimal("unit_price", 14, 2).nullable();
            table.decimal("amount", 14, 2);
            table.timestamp_tz("created_at");
        })
        .await?;

    protect_settlements(tx).await?;
    lock_settled_charges(tx).await
}

/// A settlement is the final price: only its invoice may be filled in, and it may be voided once.
async fn protect_settlements(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE FUNCTION protect_settlement() RETURNS trigger LANGUAGE plpgsql AS $$
        DECLARE
            editable CONSTANT text[] := ARRAY[
                'invoice_symbol', 'invoice_number', 'invoice_date',
                'voided_at', 'voided_by', 'void_reason', 'updated_at'
            ];
        BEGIN
            IF TG_OP = 'UPDATE' AND OLD.voided_at IS NULL AND to_jsonb(OLD) - editable = to_jsonb(NEW) - editable THEN
                RETURN NEW;
            END IF;
            RAISE EXCEPTION 'a settlement is final'
                USING ERRCODE = 'check_violation', CONSTRAINT = 'trip_settlements_final_check';
        END $$",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TRIGGER trip_settlements_final BEFORE UPDATE OR DELETE ON trip_settlements
        FOR EACH ROW EXECUTE FUNCTION protect_settlement()",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE FUNCTION protect_settlement_item() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            IF TG_OP = 'INSERT' AND EXISTS (
                SELECT 1 FROM trip_settlements
                WHERE id = NEW.trip_settlement_id AND created_in = pg_current_xact_id()
            ) THEN
                RETURN NEW;
            END IF;
            RAISE EXCEPTION 'the lines of a settlement are final'
                USING ERRCODE = 'check_violation', CONSTRAINT = 'trip_settlement_items_final_check';
        END $$",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TRIGGER trip_settlement_items_final BEFORE INSERT OR UPDATE OR DELETE ON trip_settlement_items
        FOR EACH ROW EXECUTE FUNCTION protect_settlement_item()",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TRIGGER trip_settlements_final_truncate BEFORE TRUNCATE ON trip_settlements
        FOR EACH STATEMENT EXECUTE FUNCTION protect_settlement()",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TRIGGER trip_settlement_items_final_truncate BEFORE TRUNCATE ON trip_settlement_items
        FOR EACH STATEMENT EXECUTE FUNCTION protect_settlement_item()",
    )
    .statement()
    .await?;

    Ok(())
}

/// A settled trip's charge and its details can't change. Settling and editing lock the charge's
/// row, so that one waits for the other. A charge that doesn't exist yet has no row to lock, so
/// settling and adding a charge lock the trip first. Deleting one already holds the charge's row, so
/// it must not lock the trip, or it would deadlock with settling. The locks are exclusive because two people who
/// add fees under a shared one would deadlock when they update the totals.
async fn lock_settled_charges(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE FUNCTION lock_charge_to_settle() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            NEW.created_in := pg_current_xact_id();
            PERFORM 1 FROM trips WHERE id = NEW.trip_id FOR NO KEY UPDATE;
            PERFORM 1 FROM trip_charges WHERE trip_id = NEW.trip_id FOR NO KEY UPDATE;
            RETURN NEW;
        END $$",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TRIGGER trip_settlements_lock_charge BEFORE INSERT ON trip_settlements
        FOR EACH ROW EXECUTE FUNCTION lock_charge_to_settle()",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE FUNCTION refuse_settled_charge_change() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            IF TG_OP <> 'DELETE' AND OLD.trip_id IS DISTINCT FROM NEW.trip_id THEN
                PERFORM 1 FROM trips WHERE id IN (OLD.trip_id, NEW.trip_id) ORDER BY id FOR NO KEY UPDATE;
            END IF;
            IF EXISTS (
                SELECT 1 FROM trip_settlements
                WHERE trip_id IN (OLD.trip_id, NEW.trip_id) AND voided_at IS NULL
            ) THEN
                RAISE EXCEPTION 'trip % is settled', COALESCE(OLD.trip_id, NEW.trip_id)
                    USING ERRCODE = 'check_violation', CONSTRAINT = 'trip_charges_settled_check';
            END IF;
            IF TG_OP = 'DELETE' THEN
                RETURN OLD;
            END IF;
            RETURN NEW;
        END $$",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TRIGGER trip_charges_settled BEFORE INSERT OR UPDATE OR DELETE ON trip_charges
        FOR EACH ROW EXECUTE FUNCTION refuse_settled_charge_change()",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE FUNCTION refuse_settled_charge_detail_change() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            PERFORM 1 FROM trip_charges
            WHERE id IN (OLD.trip_charge_id, NEW.trip_charge_id)
            ORDER BY id
            FOR NO KEY UPDATE;
            IF EXISTS (
                SELECT 1 FROM trip_charges
                JOIN trip_settlements USING (trip_id)
                WHERE trip_charges.id IN (OLD.trip_charge_id, NEW.trip_charge_id) AND voided_at IS NULL
            ) THEN
                RAISE EXCEPTION 'the charge of % % is settled', TG_TABLE_NAME, COALESCE(OLD.id, NEW.id)
                    USING ERRCODE = 'check_violation', CONSTRAINT = TG_TABLE_NAME || '_settled_check';
            END IF;
            IF TG_OP = 'DELETE' THEN
                RETURN OLD;
            END IF;
            RETURN NEW;
        END $$",
    )
    .statement()
    .await?;
    for trigger in [
        "CREATE TRIGGER trip_charge_notes_settled BEFORE INSERT OR UPDATE OR DELETE ON trip_charge_notes
        FOR EACH ROW EXECUTE FUNCTION refuse_settled_charge_detail_change()",
        "CREATE TRIGGER trip_charge_waits_settled BEFORE INSERT OR UPDATE OR DELETE ON trip_charge_waits
        FOR EACH ROW EXECUTE FUNCTION refuse_settled_charge_detail_change()",
        "CREATE TRIGGER trip_charge_fees_settled BEFORE INSERT OR UPDATE OR DELETE ON trip_charge_fees
        FOR EACH ROW EXECUTE FUNCTION refuse_settled_charge_detail_change()",
    ] {
        tx.query(trigger).statement().await?;
    }
    tx.query(
        "CREATE FUNCTION refuse_settled_charge_truncate() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            IF EXISTS (SELECT 1 FROM trip_settlements WHERE voided_at IS NULL) THEN
                RAISE EXCEPTION 'settled charges in % cannot be truncated', TG_TABLE_NAME
                    USING ERRCODE = 'check_violation', CONSTRAINT = TG_TABLE_NAME || '_settled_check';
            END IF;
            RETURN NULL;
        END $$",
    )
    .statement()
    .await?;
    for trigger in [
        "CREATE TRIGGER trip_charges_settled_truncate BEFORE TRUNCATE ON trip_charges
        FOR EACH STATEMENT EXECUTE FUNCTION refuse_settled_charge_truncate()",
        "CREATE TRIGGER trip_charge_notes_settled_truncate BEFORE TRUNCATE ON trip_charge_notes
        FOR EACH STATEMENT EXECUTE FUNCTION refuse_settled_charge_truncate()",
        "CREATE TRIGGER trip_charge_waits_settled_truncate BEFORE TRUNCATE ON trip_charge_waits
        FOR EACH STATEMENT EXECUTE FUNCTION refuse_settled_charge_truncate()",
        "CREATE TRIGGER trip_charge_fees_settled_truncate BEFORE TRUNCATE ON trip_charge_fees
        FOR EACH STATEMENT EXECUTE FUNCTION refuse_settled_charge_truncate()",
    ] {
        tx.query(trigger).statement().await?;
    }

    Ok(())
}
