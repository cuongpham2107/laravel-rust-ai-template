use app::models::{Document, DocumentType, Driver, Trip, User, Vehicle, VehicleKmCycle, WorkShift};
use app::testing::rejected_by;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn at(time: &str) -> Timestamp {
    time.parse().expect("a valid timestamp")
}

#[laravel::test]
async fn a_user_has_one_driver_profile(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Driver::factory() { user: &user }).await?;

    let constraint = rejected_by(create!(Driver::factory() { user: &user })).await;

    assert_eq!(constraint, "drivers_user_id_unique");
    assert_eq!(Driver::query().filter(Driver::user_id.eq(user.id)).count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn office_staff_have_no_driver_profile(_app: Application) -> laravel::Result<()> {
    let accountant = User::factory().create().await?;

    let accountant = User::query().with(User::driver).find_or_fail(accountant.id).await?;

    assert!(accountant.driver.is_none());

    Ok(())
}

#[laravel::test]
async fn phone_numbers_are_unique(_app: Application) -> laravel::Result<()> {
    create!(User::factory() { phone: "0912345678" }).await?;

    let constraint = rejected_by(create!(User::factory() { phone: "0912345678" })).await;

    assert_eq!(constraint, "users_phone_unique");

    Ok(())
}

#[laravel::test]
async fn employee_codes_are_unique(_app: Application) -> laravel::Result<()> {
    create!(User::factory() { employee_code: "NV001" }).await?;

    let exact = rejected_by(create!(User::factory() { employee_code: "NV001" })).await;
    let lower = rejected_by(create!(User::factory() { employee_code: "nv001" })).await;

    assert_eq!(exact, "users_employee_code_unique");
    assert_eq!(lower, "users_employee_code_unique");

    Ok(())
}

#[laravel::test]
async fn emails_ignore_letter_case(_app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "U1@X.vn" }).await?;

    let constraint = rejected_by(create!(User::factory() { email: "u1@x.vn" })).await;

    assert_eq!(constraint, "users_email_unique");

    Ok(())
}

#[laravel::test]
async fn several_users_may_leave_phone_and_employee_code_empty(_app: Application) -> laravel::Result<()> {
    let users = User::factory().count(2).create().await?;

    assert!(
        users
            .iter()
            .all(|user| user.phone.is_none() && user.employee_code.is_none())
    );

    Ok(())
}

#[laravel::test]
async fn a_vehicle_has_one_driver_per_work_shift(_app: Application) -> laravel::Result<()> {
    let vehicle = Vehicle::factory().create().await?;
    create!(Driver::factory() { vehicle: &vehicle, work_shift: WorkShift::Even }).await?;

    let constraint = rejected_by(create!(Driver::factory() {
        vehicle: &vehicle,
        work_shift: WorkShift::Even,
    }))
    .await;

    assert_eq!(constraint, "drivers_vehicle_id_work_shift_unique");

    Ok(())
}

#[laravel::test]
async fn a_vehicle_has_an_even_and_an_odd_driver(_app: Application) -> laravel::Result<()> {
    let vehicle = Vehicle::factory().create().await?;
    create!(Driver::factory() { vehicle: &vehicle, work_shift: WorkShift::Even }).await?;
    create!(Driver::factory() { vehicle: &vehicle, work_shift: WorkShift::Odd }).await?;

    let vehicle = Vehicle::query().with(Vehicle::drivers).find_or_fail(vehicle.id).await?;

    assert_eq!(vehicle.drivers.len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_document_needs_an_owner(_app: Application) {
    let constraint = rejected_by(create!(Document::factory() {
        doc_type: DocumentType::Inspection,
        vehicle_id: None,
    }))
    .await;

    assert_eq!(constraint, "documents_owner_check");
}

#[laravel::test]
async fn a_document_has_only_one_owner(_app: Application) -> laravel::Result<()> {
    let driver = Driver::factory().create().await?;

    // The vehicle comes from the factory. A driver's own document type breaks the owner rule alone,
    // and a vehicle's type breaks the type rule as well, which PostgreSQL reports first.
    let driver_document = rejected_by(create!(Document::factory() {
        doc_type: DocumentType::DrivingLicense,
        driver: &driver,
    }))
    .await;
    let vehicle_document = rejected_by(create!(Document::factory() {
        doc_type: DocumentType::Inspection,
        driver: &driver,
    }))
    .await;

    assert_eq!(driver_document, "documents_owner_check");
    assert_eq!(vehicle_document, "documents_doc_type_owner_check");

    Ok(())
}

#[laravel::test]
async fn a_document_type_matches_its_owner(_app: Application) -> laravel::Result<()> {
    let driver = Driver::factory().create().await?;

    let license_on_vehicle = rejected_by(create!(Document::factory() {
        doc_type: DocumentType::DrivingLicense,
    }))
    .await;
    let inspection_on_driver = rejected_by(create!(Document::factory() {
        doc_type: DocumentType::Inspection,
        driver: &driver,
        vehicle_id: None,
    }))
    .await;
    create!(Document::factory() {
        doc_type: DocumentType::DrivingLicense,
        driver: &driver,
        vehicle_id: None,
    })
    .await?;

    assert_eq!(license_on_vehicle, "documents_doc_type_owner_check");
    assert_eq!(inspection_on_driver, "documents_doc_type_owner_check");

    Ok(())
}

#[laravel::test]
async fn renewed_documents_keep_their_history(_app: Application) -> laravel::Result<()> {
    let vehicle = Vehicle::factory().create().await?;
    for expires_on in ["2026-12-31", "2027-06-30"] {
        create!(Document::factory() {
            vehicle: &vehicle,
            doc_type: DocumentType::Inspection,
            expires_on: expires_on.parse::<laravel::time::civil::Date>()?,
        })
        .await?;
    }

    let vehicle = Vehicle::query()
        .with(Vehicle::documents)
        .find_or_fail(vehicle.id)
        .await?;

    assert_eq!(vehicle.documents.len(), 2);

    Ok(())
}

#[laravel::test]
async fn a_vehicle_has_one_km_cycle_per_start(_app: Application) -> laravel::Result<()> {
    let vehicle = Vehicle::factory().create().await?;
    let start = at("2026-11-23T12:00:00+07:00");
    create!(VehicleKmCycle::factory().closed() { vehicle: &vehicle, cycle_start: start }).await?;

    let constraint = rejected_by(create!(VehicleKmCycle::factory() { vehicle: &vehicle, cycle_start: start })).await;

    assert_eq!(constraint, "vehicle_km_cycles_vehicle_id_cycle_start_unique");

    Ok(())
}

#[laravel::test]
async fn a_vehicle_has_one_open_km_cycle(_app: Application) -> laravel::Result<()> {
    let vehicle = Vehicle::factory().create().await?;
    create!(VehicleKmCycle::factory() {
        vehicle: &vehicle,
        cycle_start: at("2026-11-23T12:00:00+07:00"),
    })
    .await?;

    let constraint = rejected_by(create!(VehicleKmCycle::factory() {
        vehicle: &vehicle,
        cycle_start: at("2026-12-23T12:00:00+07:00"),
    }))
    .await;

    assert_eq!(constraint, "vehicle_km_cycles_one_open_unique");

    Ok(())
}

#[laravel::test]
async fn a_driver_and_a_vehicle_with_a_trip_stay(_app: Application) -> laravel::Result<()> {
    let driver = Driver::factory().create().await?;
    let vehicle = Vehicle::factory().create().await?;
    let trip = create!(Trip::factory() { driver: &driver, vehicle: &vehicle }).await?;

    assert_eq!(rejected_by(driver.delete()).await, "trips_driver_id_foreign");
    assert_eq!(rejected_by(vehicle.delete()).await, "trips_vehicle_id_foreign");
    assert_eq!(Trip::find_or_fail(trip.id).await?.driver_id, trip.driver_id);

    Ok(())
}

#[laravel::test]
async fn vehicle_readings_limits_and_km_cycles_stay_valid(_app: Application) {
    let odometer = rejected_by(create!(Vehicle::factory() { odometer_km: Decimal::from(-1) })).await;
    let km_limit = rejected_by(create!(Vehicle::factory() { km_limit: -100 })).await;
    let capacity = rejected_by(create!(Vehicle::factory() { load_capacity: Decimal::from(0) })).await;
    let volume = rejected_by(create!(Vehicle::factory() { cargo_volume: Decimal::from(-5) })).await;
    let cycle_km = rejected_by(create!(VehicleKmCycle::factory() {
        start_km: Decimal::from(2_000),
        end_km: Decimal::from(1_500),
    }))
    .await;
    let cycle_end = rejected_by(create!(VehicleKmCycle::factory() {
        cycle_start: at("2026-12-23T12:00:00+07:00"),
        cycle_end: at("2026-11-23T12:00:00+07:00"),
    }))
    .await;
    let cycle_limit = rejected_by(create!(VehicleKmCycle::factory() { km_limit: -1 })).await;

    assert_eq!(odometer, "vehicles_odometer_km_check");
    assert_eq!(km_limit, "vehicles_km_limit_check");
    assert_eq!(capacity, "vehicles_load_capacity_check");
    assert_eq!(volume, "vehicles_cargo_volume_check");
    assert_eq!(cycle_km, "vehicle_km_cycles_end_km_check");
    assert_eq!(cycle_end, "vehicle_km_cycles_cycle_end_check");
    assert_eq!(cycle_limit, "vehicle_km_cycles_km_limit_check");
}
