use app::actions::km_cycles::{cycle_bounds_for, record_cycle_end};
use app::actions::roles;
use app::models::{Role, User, Vehicle, VehicleKmCycle, VehicleOwner};
use app::seeders;
use app::testing::{on_own_database, race};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

fn at(time: &str) -> Timestamp {
    time.parse().expect("valid timestamp")
}

fn km(value: i64) -> Decimal {
    Decimal::from(value)
}

#[laravel::test]
fn a_moment_just_after_midnight_on_the_23rd_belongs_to_the_cycle_that_started_last_month() {
    let (start, end) = cycle_bounds_for(at("2026-12-23T01:00:00+07:00"));

    assert_eq!(start, at("2026-11-23T12:00:00+07:00"));
    assert_eq!(end, at("2026-12-23T12:00:00+07:00"));
}

#[laravel::test]
fn exactly_noon_on_the_23rd_starts_the_new_cycle() {
    let (start, end) = cycle_bounds_for(at("2026-12-23T12:00:00+07:00"));

    assert_eq!(start, at("2026-12-23T12:00:00+07:00"));
    assert_eq!(end, at("2027-01-23T12:00:00+07:00"));
}

#[laravel::test]
async fn closing_a_cycle_over_the_limit_charges_the_over_fee(_app: Application) -> laravel::Result<()> {
    let owner = create!(VehicleOwner::factory() { tracks_km_over: true }).await?;
    let vehicle = create!(Vehicle::factory() { owner: &owner, km_limit: 3_000_i32 }).await?;
    let cycle_start = at("2026-11-23T12:00:00+07:00");
    let cycle_end = at("2026-12-23T12:00:00+07:00");
    create!(VehicleKmCycle::factory() {
        vehicle: &vehicle,
        cycle_start: cycle_start,
        start_km: km(100_000),
        tracks_km_over: true,
        km_limit: 3_000_i32,
        over_fee_per_km: km(10_000),
    })
    .await?;

    let closed = record_cycle_end(vehicle.id, km(103_250), cycle_start, cycle_end).await?;

    assert_eq!(closed.km_run, Some(km(3_250)));
    assert_eq!(closed.over_km, km(250));
    assert_eq!(closed.over_fee, km(2_500_000));
    assert_eq!(closed.cycle_end, Some(cycle_end));

    let next = VehicleKmCycle::query()
        .filter(VehicleKmCycle::vehicle_id.eq(vehicle.id))
        .filter(VehicleKmCycle::cycle_start.eq(cycle_end))
        .first_or_fail()
        .await?;
    assert_eq!(next.start_km, km(103_250));
    assert!(next.end_km.is_none());

    Ok(())
}

#[laravel::test]
async fn an_owner_that_does_not_track_over_km_is_never_charged(_app: Application) -> laravel::Result<()> {
    let owner = create!(VehicleOwner::factory() { tracks_km_over: false }).await?;
    let vehicle = create!(Vehicle::factory() { owner: &owner, km_limit: 3_000_i32 }).await?;
    let cycle_start = at("2026-11-23T12:00:00+07:00");
    let cycle_end = at("2026-12-23T12:00:00+07:00");
    create!(VehicleKmCycle::factory() {
        vehicle: &vehicle,
        cycle_start: cycle_start,
        start_km: km(100_000),
        tracks_km_over: false,
        km_limit: 3_000_i32,
        over_fee_per_km: km(10_000),
    })
    .await?;

    let closed = record_cycle_end(vehicle.id, km(104_000), cycle_start, cycle_end).await?;

    assert_eq!(closed.km_run, Some(km(4_000)));
    assert_eq!(closed.over_km, km(0));
    assert_eq!(closed.over_fee, km(0));

    Ok(())
}

#[laravel::test]
async fn an_accountant_confirmed_start_km_is_never_overwritten(_app: Application) -> laravel::Result<()> {
    let vehicle = Vehicle::factory().create().await?;
    let cycle_start = at("2026-11-23T12:00:00+07:00");
    let cycle_end = at("2026-12-23T12:00:00+07:00");
    create!(VehicleKmCycle::factory() {
        vehicle: &vehicle,
        cycle_start: cycle_start,
        cycle_end: cycle_end,
        start_km: km(100_000),
        end_km: km(103_250),
        km_run: km(3_250),
        tracks_km_over: false,
        km_limit: 3_000_i32,
    })
    .await?;
    create!(VehicleKmCycle::factory() {
        vehicle: &vehicle,
        cycle_start: cycle_end,
        start_km: km(103_200),
        start_km_confirmed_at: laravel::now().timestamp(),
        tracks_km_over: false,
        km_limit: 3_000_i32,
    })
    .await?;

    record_cycle_end(vehicle.id, km(103_250), cycle_start, cycle_end).await?;

    let confirmed = VehicleKmCycle::query()
        .filter(VehicleKmCycle::vehicle_id.eq(vehicle.id))
        .filter(VehicleKmCycle::cycle_start.eq(cycle_end))
        .first_or_fail()
        .await?;
    assert_eq!(confirmed.start_km, km(103_200));

    Ok(())
}

#[laravel::test]
async fn opening_a_second_cycle_for_the_same_vehicle_at_once_makes_one_cycle(_app: Application) -> laravel::Result<()> {
    let constraint = on_own_database(async || {
        let vehicle = Vehicle::factory().create().await?;

        race(
            async || create!(VehicleKmCycle::factory() { vehicle: &vehicle }).await,
            async || create!(VehicleKmCycle::factory() { vehicle: &vehicle }).await,
        )
        .await
    })
    .await?;

    assert_eq!(constraint, "vehicle_km_cycles_one_open_unique");

    Ok(())
}

#[laravel::test]
async fn vehicle_km_cycle_report_filters_rows_by_selected_year_and_month(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let admin = create!(User::factory() { is_active: true }).await?;
    let role = Role::query()
        .filter(Role::name.eq("super_admin"))
        .first_or_fail()
        .await?;
    roles::sync_user_roles(admin.id, &[role.id]).await?;
    let owner = create!(VehicleOwner::factory() { tracks_km_over: true }).await?;
    let november_vehicle = create!(Vehicle::factory() {
        plate_number: "29C-11011",
        owner: &owner,
        km_limit: 3_000_i32,
    })
    .await?;
    let december_vehicle = create!(Vehicle::factory() {
        plate_number: "29C-12012",
        owner: &owner,
        km_limit: 3_000_i32,
    })
    .await?;
    create!(VehicleKmCycle::factory() {
        vehicle: &november_vehicle,
        cycle_start: at("2026-11-23T12:00:00+07:00"),
        cycle_end: Some(at("2026-12-23T12:00:00+07:00")),
        tracks_km_over: true,
        km_limit: 3_000_i32,
    })
    .await?;
    create!(VehicleKmCycle::factory() {
        vehicle: &december_vehicle,
        cycle_start: at("2026-12-23T12:00:00+07:00"),
        cycle_end: Some(at("2027-01-23T12:00:00+07:00")),
        tracks_km_over: true,
        km_limit: 3_000_i32,
    })
    .await?;

    let november = app
        .get("/admin/vehicle-km-cycle-report?year=2026&month=11")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_halogen();
    november.schema_page::<app::admin::pages::vehicle_km_cycle::VehicleKmCycleReport>();
    let rows = november.page().props["table"]["records"]["data"]
        .as_array()
        .cloned()
        .expect("rows array");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["plate_number"], json!("29C-11011"));

    let december = app
        .get("/admin/vehicle-km-cycle-report?year=2026&month=12")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_halogen();
    let rows = december.page().props["table"]["records"]["data"]
        .as_array()
        .cloned()
        .expect("rows array");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["plate_number"], json!("29C-12012"));

    Ok(())
}
