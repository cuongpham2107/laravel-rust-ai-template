// Mốc sửa/xóa lịch sử (`checkpoint_edits`) phụ thuộc `trips::change_status`/`sync_legs` đang hoàn
// thiện ở `tms-ca-moc-dao-lai`; các scenario đó được thêm ngay sau khi rebase qua nhánh đó.

use app::actions::orders::NewStop;
use app::actions::special_trips::{NewSpecialTrip, SpecialTripError, SpecialTripKind, create_special_trip};
use app::models::{Driver, Location, RouteStop, StopKind, TripKind, TripStatus, User, Vehicle, VehicleAvailability};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn active_driver() -> laravel::Result<Driver> {
    let user = create!(User::factory() { is_active: true }).await?;

    create!(Driver::factory() { user: &user }).await
}

#[laravel::test]
async fn creating_an_empty_trip_with_start_and_end_stops(_app: Application) -> laravel::Result<()> {
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-12345" }).await?;
    let driver = active_driver().await?;
    let creator = User::factory().create().await?;
    let start_location = create!(Location::factory() { name: "Kho NCTS" }).await?;
    let end_location = create!(Location::factory() { name: "Bãi xe ASGT" }).await?;

    let trip = create_special_trip(
        NewSpecialTrip {
            kind: SpecialTripKind::Empty,
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            note: None,
            start: Some(NewStop {
                location_id: Some(start_location.id),
                address: None,
            }),
            end: Some(NewStop {
                location_id: Some(end_location.id),
                address: None,
            }),
        },
        &creator,
    )
    .await?;

    assert_eq!(trip.kind, TripKind::Empty);
    assert_eq!(trip.status, TripStatus::Pending);
    assert!(trip.order_id.is_none());
    assert_eq!(trip.vehicle_id, vehicle.id);
    assert_eq!(trip.driver_id, Some(driver.id));

    let stops = RouteStop::query().filter(RouteStop::trip_id.eq(trip.id)).get().await?;
    assert_eq!(stops.len(), 2);
    assert!(stops.iter().any(|stop| stop.kind == StopKind::Start));
    assert!(stops.iter().any(|stop| stop.kind == StopKind::End));

    Ok(())
}

#[laravel::test]
async fn creating_a_maintenance_trip_without_stops(_app: Application) -> laravel::Result<()> {
    let vehicle = Vehicle::factory().create().await?;
    let driver = active_driver().await?;
    let creator = User::factory().create().await?;

    let trip = create_special_trip(
        NewSpecialTrip {
            kind: SpecialTripKind::Maintenance,
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            note: Some("Bảo dưỡng định kỳ".to_owned()),
            start: None,
            end: None,
        },
        &creator,
    )
    .await?;

    assert_eq!(trip.kind, TripKind::Maintenance);
    assert!(trip.order_id.is_none());

    Ok(())
}

#[laravel::test]
async fn an_unavailable_vehicle_cannot_get_a_special_trip(_app: Application) -> laravel::Result<()> {
    let vehicle = create!(Vehicle::factory() { availability: VehicleAvailability::Maintenance }).await?;
    let driver = Driver::factory().create().await?;
    let creator = User::factory().create().await?;

    let error = create_special_trip(
        NewSpecialTrip {
            kind: SpecialTripKind::Empty,
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            note: None,
            start: None,
            end: None,
        },
        &creator,
    )
    .await
    .expect_err("an unavailable vehicle must be refused");

    assert_eq!(
        error.downcast_ref::<SpecialTripError>(),
        Some(&SpecialTripError::VehicleUnavailable)
    );

    Ok(())
}
