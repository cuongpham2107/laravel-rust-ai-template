use app::models::{Driver, Trip, TripLeg, TripStatus, Vehicle};
use app::services::reports::km_audit::KmAuditKind;
use app::services::reports::{audit_trip_km, driver_monthly_km, vehicle_km_summary};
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
async fn vehicle_km_report_counts_cancelled_trips_that_ran(_app: Application) -> laravel::Result<()> {
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;

    let completed = create!(Trip::factory().empty_run() {
        vehicle: &vehicle,
        status: TripStatus::Completed,
        completed_at: at("2026-08-10T10:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &completed,
        start_km: km(1_000),
        end_km: km(1_150),
        loaded_km: km(100),
    })
    .await?;

    let cancelled = create!(Trip::factory().empty_run() {
        vehicle: &vehicle,
        status: TripStatus::Cancelled,
        cancelled_at: at("2026-08-11T10:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &cancelled,
        start_km: km(2_000),
        end_km: km(2_040),
        loaded_km: km(30),
    })
    .await?;

    let rows = vehicle_km_summary(&[vehicle.id], date(2026, 8, 1), date(2026, 8, 31)).await?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].vehicle_id, vehicle.id);
    assert_eq!(rows[0].loaded_km, km(130));
    assert_eq!(rows[0].empty_km, km(60));
    assert_eq!(rows[0].trip_count, 2);

    Ok(())
}

#[laravel::test]
async fn km_audit_detects_gap_between_trips_and_sudden_km_jump(_app: Application) -> laravel::Result<()> {
    use app::models::{CheckpointType, RouteStop, StopKind, TripCheckpoint};

    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;

    let trip1 = create!(Trip::factory().empty_run() {
        vehicle: &vehicle,
        status: TripStatus::Completed,
        completed_at: at("2026-07-10T08:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip1,
        checkpoint_type: CheckpointType::End,
        occurred_at: at("2026-07-10T08:00:00+07:00"),
        km_reading: km(10_000),
    })
    .await?;

    let trip2 = create!(Trip::factory().empty_run() {
        vehicle: &vehicle,
        status: TripStatus::Completed,
        completed_at: at("2026-07-10T09:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip2,
        checkpoint_type: CheckpointType::Started,
        occurred_at: at("2026-07-10T08:10:00+07:00"),
        km_reading: km(10_150),
    })
    .await?;
    let pickup_stop = create!(RouteStop::factory() { trip: &trip2, kind: StopKind::Start, order_id: None }).await?;
    create!(TripCheckpoint::factory() {
        trip: &trip2,
        stop: &pickup_stop,
        checkpoint_type: CheckpointType::ArrivedPickup,
        occurred_at: at("2026-07-10T08:14:00+07:00"),
        km_reading: km(10_190),
    })
    .await?;

    let findings = audit_trip_km(date(2026, 7, 1), date(2026, 7, 31), None).await?;

    assert!(
        findings.iter().any(|finding| finding.trip_id == trip2.id
            && matches!(&finding.kind, KmAuditKind::GapBetweenTrips { km, .. } if *km == Decimal::from(150))),
        "expected a >100km gap finding, got: {:?}",
        findings.iter().map(|f| &f.kind).collect::<Vec<_>>()
    );
    assert!(
        findings
            .iter()
            .any(|finding| finding.trip_id == trip2.id
                && matches!(&finding.kind, KmAuditKind::SuddenJump { km, minutes } if *km == Decimal::from(40) && *minutes <= 5)),
        "expected a sudden km jump finding within 5 minutes, got: {:?}",
        findings.iter().map(|f| &f.kind).collect::<Vec<_>>()
    );

    Ok(())
}
