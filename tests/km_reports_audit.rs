use app::models::{CheckpointType, Driver, RouteStop, StopKind, Trip, TripCheckpoint, TripLeg, TripStatus, Vehicle};
use app::services::reports::KmEntrySource;
use app::services::reports::km_audit::KmAuditKind;
use app::services::reports::{
    audit_trip_km, driver_monthly_km, driver_monthly_km_filtered, driver_monthly_trips_page, vehicle_km_summary,
};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

fn at(time: &str) -> Timestamp {
    time.parse().expect("valid timestamp")
}

fn km(value: i64) -> Decimal {
    Decimal::from(value)
}

#[laravel::test]
async fn driver_monthly_km_filters_by_vietnam_month_boundary(_app: Application) -> laravel::Result<()> {
    let driver = Driver::factory().create().await?;
    let trip = create!(Trip::factory().empty_run() {
        status: TripStatus::Completed,
        started_at: at("2026-11-30T20:00:00+07:00"),
        completed_at: at("2026-12-01T01:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &trip,
        driver: &driver,
        start_km: km(1_000),
        end_km: km(1_080),
        loaded_km: km(80),
    })
    .await?;

    let december = driver_monthly_km(date(2026, 12, 1), date(2026, 12, 31)).await?;
    assert_eq!(december.len(), 1);
    assert_eq!(december[0].driver_id, driver.id);
    assert_eq!(december[0].loaded_km, km(80));
    assert_eq!(december[0].empty_km, km(0));
    assert_eq!(december[0].trip_count, 1);

    let november = driver_monthly_km(date(2026, 11, 1), date(2026, 11, 30)).await?;
    assert!(
        november.is_empty(),
        "trip completed at 01:00 VN on Dec 1st must not count in November"
    );

    Ok(())
}

#[laravel::test]
async fn driver_monthly_km_filters_by_normalized_plate_and_paginates_statement(
    _app: Application,
) -> laravel::Result<()> {
    let driver = Driver::factory().create().await?;
    let first_vehicle = create!(Vehicle::factory() { plate_number: "29H-12345" }).await?;
    let second_vehicle = create!(Vehicle::factory() { plate_number: "29H-99999" }).await?;

    for (index, (vehicle, loaded)) in [
        (&first_vehicle, 10_i64),
        (&first_vehicle, 20_i64),
        (&second_vehicle, 30_i64),
    ]
    .into_iter()
    .enumerate()
    {
        let trip = create!(Trip::factory().empty_run() {
            trip_code: format!("CD-PAGE-{index}"),
            vehicle: vehicle,
            driver: &driver,
            status: TripStatus::Completed,
            started_at: at("2026-10-10T08:00:00+07:00"),
            completed_at: at("2026-10-10T11:00:00+07:00"),
        })
        .await?;
        create!(TripLeg::factory() {
            trip: &trip,
            driver: &driver,
            start_km: km(1_000),
            end_km: km(1_000 + loaded),
            loaded_km: km(loaded),
        })
        .await?;
    }

    let filtered = driver_monthly_km_filtered(date(2026, 10, 1), date(2026, 10, 31), Some("29h-123.45")).await?;
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].loaded_km, km(30));
    assert_eq!(filtered[0].trip_count, 2);

    let page_one = driver_monthly_trips_page(date(2026, 10, 1), date(2026, 10, 31), Some("29H12345"), 1, 25).await?;
    assert_eq!(page_one.total, 2);
    assert_eq!(page_one.rows.len(), 2);
    assert!(page_one.rows.iter().all(|trip| trip.plate_number == "29H-12345"));

    let paginated = driver_monthly_trips_page(date(2026, 10, 1), date(2026, 10, 31), None, 2, 2).await?;
    assert_eq!(paginated.total, 3);
    assert_eq!(paginated.page, 2);
    assert_eq!(paginated.last_page, 2);
    assert_eq!(paginated.rows.len(), 1);

    Ok(())
}

#[laravel::test]
async fn a_handover_trip_splits_km_between_each_driver_matching_trip_total(_app: Application) -> laravel::Result<()> {
    let driver_a = Driver::factory().create().await?;
    let driver_b = Driver::factory().create().await?;
    let trip = create!(Trip::factory().empty_run() {
        status: TripStatus::Completed,
        completed_at: at("2026-10-15T12:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &trip,
        driver: &driver_a,
        sequence: 1_i16,
        start_km: km(1_000),
        end_km: km(1_040),
        loaded_km: km(20),
        started_at: at("2026-10-15T08:00:00+07:00"),
        ended_at: at("2026-10-15T09:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &trip,
        driver: &driver_b,
        sequence: 2_i16,
        start_km: km(1_040),
        end_km: km(1_100),
        loaded_km: km(50),
        started_at: at("2026-10-15T09:00:00+07:00"),
        ended_at: at("2026-10-15T12:00:00+07:00"),
    })
    .await?;

    let rows = driver_monthly_km(date(2026, 10, 1), date(2026, 10, 31)).await?;
    assert_eq!(rows.len(), 2);

    let row_a = rows
        .iter()
        .find(|row| row.driver_id == driver_a.id)
        .expect("row for driver A");
    assert_eq!(row_a.loaded_km, km(20));
    assert_eq!(row_a.empty_km, km(20));

    let row_b = rows
        .iter()
        .find(|row| row.driver_id == driver_b.id)
        .expect("row for driver B");
    assert_eq!(row_b.loaded_km, km(50));
    assert_eq!(row_b.empty_km, km(10));

    let total: Decimal = rows.iter().map(|row| &row.loaded_km + &row.empty_km).sum();
    assert_eq!(total, km(100));

    Ok(())
}

#[laravel::test]
async fn driver_monthly_km_flags_trips_with_abnormal_completion_time(_app: Application) -> laravel::Result<()> {
    let driver = Driver::factory().create().await?;

    let too_fast = create!(Trip::factory().empty_run() {
        status: TripStatus::Completed,
        started_at: at("2026-09-10T08:00:00+07:00"),
        completed_at: at("2026-09-10T08:02:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() { trip: &too_fast, driver: &driver }).await?;

    let too_slow = create!(Trip::factory().empty_run() {
        status: TripStatus::Completed,
        started_at: at("2026-09-11T08:00:00+07:00"),
        completed_at: at("2026-09-11T21:20:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() { trip: &too_slow, driver: &driver }).await?;

    let normal = create!(Trip::factory().empty_run() {
        status: TripStatus::Completed,
        started_at: at("2026-09-12T08:00:00+07:00"),
        completed_at: at("2026-09-12T09:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() { trip: &normal, driver: &driver }).await?;

    let rows = driver_monthly_km(date(2026, 9, 1), date(2026, 9, 30)).await?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].trip_count, 3);
    assert_eq!(rows[0].anomalous_trip_count, 2);

    Ok(())
}

#[laravel::test]
async fn vehicle_and_driver_km_reports_count_cancelled_trips_that_ran_with_matching_totals(
    _app: Application,
) -> laravel::Result<()> {
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
    let driver = Driver::factory().create().await?;

    let completed = create!(Trip::factory().empty_run() {
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Completed,
        started_at: at("2026-08-10T08:00:00+07:00"),
        completed_at: at("2026-08-10T10:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &completed,
        driver: &driver,
        start_km: km(1_000),
        end_km: km(1_150),
        loaded_km: km(100),
    })
    .await?;

    let cancelled = create!(Trip::factory().empty_run() {
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Cancelled,
        started_at: at("2026-08-11T09:00:00+07:00"),
        cancelled_at: at("2026-08-11T10:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &cancelled,
        driver: &driver,
        start_km: km(2_000),
        end_km: km(2_040),
        loaded_km: km(30),
    })
    .await?;

    let vehicle_rows = vehicle_km_summary(&[vehicle.id], date(2026, 8, 1), date(2026, 8, 31)).await?;
    assert_eq!(vehicle_rows.len(), 1);
    assert_eq!(vehicle_rows[0].vehicle_id, vehicle.id);
    assert_eq!(vehicle_rows[0].loaded_km, km(130));
    assert_eq!(vehicle_rows[0].empty_km, km(60));
    assert_eq!(vehicle_rows[0].trip_count, 2);

    let driver_rows = driver_monthly_km(date(2026, 8, 1), date(2026, 8, 31)).await?;
    assert_eq!(driver_rows.len(), 1);
    assert_eq!(driver_rows[0].driver_id, driver.id);
    assert_eq!(driver_rows[0].loaded_km, km(130));
    assert_eq!(driver_rows[0].empty_km, km(60));
    assert_eq!(driver_rows[0].trip_count, 2);
    assert_eq!(driver_rows[0].anomalous_trip_count, 0);

    Ok(())
}

#[laravel::test]
async fn km_audit_detects_distance_thresholds_gaps_jumps_speed_sources_and_search(
    _app: Application,
) -> laravel::Result<()> {
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
    let other_vehicle = create!(Vehicle::factory() { plate_number: "30A-99999" }).await?;
    let driver = Driver::factory().create().await?;

    // Trip 1 (driver): ends at 10_000 km; distance = 250 km (> 200 warning).
    let trip1 = create!(Trip::factory().empty_run() {
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Completed,
        completed_at: at("2026-07-10T08:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &trip1,
        driver: &driver,
        start_km: km(9_750),
        end_km: km(10_000),
        loaded_km: km(250),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip1,
        driver: &driver,
        checkpoint_type: CheckpointType::End,
        occurred_at: at("2026-07-10T08:00:00+07:00"),
        km_reading: km(10_000),
    })
    .await?;

    // Trip 2 (staff): starts at 10_150 (150 km gap > 100, speed > 110 km/h),
    // then jumps +40 km in 30 seconds (< 60s), and has 650 km leg (> 600 dangerous).
    let trip2 = create!(Trip::factory().empty_run() {
        vehicle: &vehicle,
        status: TripStatus::Completed,
        completed_at: at("2026-07-10T10:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &trip2,
        driver_id: None,
        start_km: km(10_150),
        end_km: km(10_800),
        loaded_km: km(650),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip2,
        driver_id: None,
        checkpoint_type: CheckpointType::Started,
        occurred_at: at("2026-07-10T08:10:00+07:00"),
        km_reading: km(10_150),
    })
    .await?;
    let pickup_stop = create!(RouteStop::factory() { trip: &trip2, kind: StopKind::Start, order_id: None }).await?;
    create!(TripCheckpoint::factory() {
        trip: &trip2,
        driver_id: None,
        stop: &pickup_stop,
        checkpoint_type: CheckpointType::ArrivedPickup,
        occurred_at: at("2026-07-10T08:10:30+07:00"),
        km_reading: km(10_190),
    })
    .await?;

    // Other vehicle with warning trip to verify plate search filtering.
    let other_trip = create!(Trip::factory().empty_run() {
        vehicle: &other_vehicle,
        status: TripStatus::Completed,
        completed_at: at("2026-07-12T10:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &other_trip,
        driver_id: None,
        start_km: km(5_000),
        end_km: km(5_250),
        loaded_km: km(250),
    })
    .await?;

    let filtered = audit_trip_km(date(2026, 7, 1), date(2026, 7, 31), Some("29c")).await?;
    assert!(filtered.iter().all(|finding| finding.vehicle_id == vehicle.id));

    assert!(filtered.iter().any(|finding| {
        finding.trip_id == trip1.id
            && finding.source == KmEntrySource::Driver
            && matches!(&finding.kind, KmAuditKind::TripDistanceWarning { km } if *km == Decimal::from(250))
    }));
    assert!(filtered.iter().any(|finding| {
        finding.trip_id == trip2.id
            && finding.source == KmEntrySource::Staff
            && matches!(&finding.kind, KmAuditKind::TripDistanceDangerous { km } if *km == Decimal::from(650))
    }));
    assert!(filtered.iter().any(|finding| {
        finding.trip_id == trip2.id
            && finding.source == KmEntrySource::Staff
            && matches!(&finding.kind, KmAuditKind::GapBetweenTrips { km, .. } if *km == Decimal::from(150))
    }));
    assert!(filtered.iter().any(|finding| {
        finding.trip_id == trip2.id
            && finding.source == KmEntrySource::Staff
            && matches!(&finding.kind, KmAuditKind::ExcessiveSpeed { km_per_hour } if *km_per_hour > Decimal::from(110))
    }));
    assert!(filtered.iter().any(|finding| {
        finding.trip_id == trip2.id
            && finding.source == KmEntrySource::Staff
            && matches!(&finding.kind, KmAuditKind::SuddenJump { km, minutes } if *km == Decimal::from(40) && *minutes == 0)
    }));

    Ok(())
}
