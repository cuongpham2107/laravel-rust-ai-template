use laravel::db::{self, Transaction, col};

const SHIFT_TYPES: [&str; 3] = ["full", "morning_half", "night_half"];

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("driver_shifts", |table| {
            table.id();
            table.foreign_id("driver_id").constrained();
            table.enumeration("shift_type", SHIFT_TYPES);
            table.timestamp_tz("started_at");
            table.timestamp_tz("ended_at").nullable();
            // A working day runs from 06:00 to 06:00 in Vietnam.
            table.date("work_date").stored_as(db::raw!(
                "((started_at AT TIME ZONE 'Asia/Ho_Chi_Minh') - interval '6 hours')::date"
            ));
            table.decimal("start_lat", 10, 7).nullable();
            table.decimal("start_lng", 10, 7).nullable();
            table.decimal("end_lat", 10, 7).nullable();
            table.decimal("end_lng", 10, 7).nullable();
            table.timestamps_tz();

            table.index(["driver_id", "work_date"]);
            // The target of the foreign key that ties a leg to its own driver's shift.
            table.unique(["id", "driver_id"]);
            table.check("driver_shifts_ended_at_check", db::raw!("ended_at >= started_at"));
        })
        .await?;
    tx.query("CREATE UNIQUE INDEX driver_shifts_one_open_unique ON driver_shifts (driver_id) WHERE ended_at IS NULL")
        .statement()
        .await?;

    tx.schema()
        .create("shift_vehicles", |table| {
            table.id();
            table.foreign_id("shift_id").index().references("driver_shifts");
            table.foreign_id("vehicle_id").constrained();
            table.decimal("start_km", 12, 1).nullable();
            table.decimal("end_km", 12, 1).nullable();
            table.timestamp_tz("started_at");
            table.timestamp_tz("ended_at").nullable();
            table.timestamps_tz();

            table.index(["vehicle_id", "started_at"]);
            table.check("shift_vehicles_ended_at_check", db::raw!("ended_at >= started_at"));
            table.check("shift_vehicles_start_km_check", col("start_km").ge(0));
            table.check("shift_vehicles_end_km_check", db::raw!("end_km >= start_km"));
        })
        .await?;
    tx.query("CREATE UNIQUE INDEX shift_vehicles_one_open_unique ON shift_vehicles (shift_id) WHERE ended_at IS NULL")
        .statement()
        .await?;

    tx.schema()
        .create("trip_legs", |table| {
            table.id();
            table.foreign_id("trip_id").constrained();
            table.small_integer("sequence");
            table.foreign_id("driver_id").nullable().constrained();
            table.foreign_id("shift_id").nullable().index();
            table.decimal("start_km", 12, 1).nullable();
            table.decimal("end_km", 12, 1).nullable();
            table.decimal("loaded_km", 12, 1).default(0);
            table
                .decimal("total_km", 12, 1)
                .stored_as(db::raw!("COALESCE(end_km - start_km, 0)"));
            table
                .decimal("empty_km", 12, 1)
                .stored_as(db::raw!("COALESCE(end_km - start_km, 0) - loaded_km"));
            table.timestamp_tz("started_at").nullable();
            table.timestamp_tz("ended_at").nullable();
            table
                .enumeration("handover_reason", ["shift_handover", "cargo_not_unloaded", "other"])
                .nullable();
            table.text("note").nullable();
            table.timestamps_tz();

            table.unique(["trip_id", "sequence"]);
            table.index(["driver_id", "started_at"]);
            table
                .foreign(["shift_id", "driver_id"])
                .references("driver_shifts", ["id", "driver_id"]);
            // The composite foreign key skips a row whose driver is NULL.
            table.check(
                "trip_legs_shift_driver_check",
                col("shift_id").is_null() | col("driver_id").is_not_null(),
            );
            table.check("trip_legs_ended_at_check", db::raw!("ended_at >= started_at"));
            table.check("trip_legs_start_km_non_negative_check", col("start_km").ge(0));
            table.check("trip_legs_end_km_check", db::raw!("end_km >= start_km"));
            table.check(
                "trip_legs_start_km_check",
                col("end_km").is_null() | col("start_km").is_not_null(),
            );
            // A hired vehicle's leg has no driver of ours and may have no readings.
            table.check(
                "trip_legs_ended_km_check",
                col("ended_at").is_null() | col("end_km").is_not_null() | col("driver_id").is_null(),
            );
            table.check(
                "trip_legs_loaded_km_check",
                db::raw!("loaded_km BETWEEN 0 AND GREATEST(COALESCE(end_km - start_km, 0), 0)"),
            );
        })
        .await?;
    tx.query("CREATE UNIQUE INDEX trip_legs_one_open_unique ON trip_legs (trip_id) WHERE ended_at IS NULL")
        .statement()
        .await?;

    lock_shifts_with_running_legs(tx).await?;

    tx.schema()
        .create("overtime_registrations", |table| {
            table.id();
            table.foreign_id("driver_id").constrained();
            table.enumeration("shift_type", SHIFT_TYPES);
            table.date("overtime_date");
            table
                .enumeration("status", ["pending", "confirmed", "rejected"])
                .default("pending");
            table.timestamp_tz("confirmed_at").nullable();
            table.foreign_id("confirmed_by").nullable().references("users");
            table.text("notes").nullable();
            table.timestamps_tz();

            table
                .unique(["driver_id", "overtime_date", "shift_type"])
                .name("overtime_registrations_once_unique");
        })
        .await
}

/// A shift can't end during a leg, and an ended shift takes no running leg. Both triggers lock the
/// shift's row, so that one of two simultaneous writes waits and then sees the other.
async fn lock_shifts_with_running_legs(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE FUNCTION refuse_ending_shift_with_open_leg() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN
            IF EXISTS (SELECT 1 FROM trip_legs WHERE shift_id = NEW.id AND ended_at IS NULL) THEN
                RAISE EXCEPTION 'shift % still has a running leg', NEW.id
                    USING ERRCODE = 'check_violation', CONSTRAINT = 'driver_shifts_open_leg_check';
            END IF;
            RETURN NEW;
        END $$",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TRIGGER driver_shifts_open_leg BEFORE UPDATE OF ended_at ON driver_shifts
        FOR EACH ROW WHEN (NEW.ended_at IS NOT NULL) EXECUTE FUNCTION refuse_ending_shift_with_open_leg()",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE FUNCTION refuse_open_leg_in_ended_shift() RETURNS trigger LANGUAGE plpgsql AS $$
        DECLARE
            shift_ended_at timestamptz;
        BEGIN
            SELECT ended_at INTO shift_ended_at FROM driver_shifts WHERE id = NEW.shift_id FOR SHARE;
            IF shift_ended_at IS NOT NULL THEN
                RAISE EXCEPTION 'shift % has ended', NEW.shift_id
                    USING ERRCODE = 'check_violation', CONSTRAINT = 'trip_legs_shift_open_check';
            END IF;
            RETURN NEW;
        END $$",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TRIGGER trip_legs_shift_open BEFORE INSERT OR UPDATE ON trip_legs
        FOR EACH ROW WHEN (NEW.shift_id IS NOT NULL AND NEW.ended_at IS NULL)
        EXECUTE FUNCTION refuse_open_leg_in_ended_shift()",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE FUNCTION refuse_open_vehicle_in_ended_shift() RETURNS trigger LANGUAGE plpgsql AS $$
        DECLARE
            shift_ended_at timestamptz;
        BEGIN
            SELECT ended_at INTO shift_ended_at FROM driver_shifts WHERE id = NEW.shift_id FOR SHARE;
            IF shift_ended_at IS NOT NULL THEN
                RAISE EXCEPTION 'shift % has ended', NEW.shift_id
                    USING ERRCODE = 'check_violation', CONSTRAINT = 'shift_vehicles_shift_open_check';
            END IF;
            RETURN NEW;
        END $$",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE TRIGGER shift_vehicles_shift_open BEFORE INSERT OR UPDATE ON shift_vehicles
        FOR EACH ROW WHEN (NEW.ended_at IS NULL)
        EXECUTE FUNCTION refuse_open_vehicle_in_ended_shift()",
    )
    .statement()
    .await?;

    Ok(())
}
