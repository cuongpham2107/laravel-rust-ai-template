use laravel::db::seeder;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::time::{Dates, ToSpan};

use crate::actions::charges::calculate;
use crate::models::{
    Area, CargoType, CheckpointType, Customer, Location, Order, RouteStop, StopKind, Trip, TripCheckpoint, TripStatus,
    User, Vehicle, VehiclePosition, Zone,
};

/// Dữ liệu E2E cho bảng Kiểm soát và Bảng kê cước: bổ sung GPS xe và một chuyến thiếu bảng giá.
#[seeder(without_events)]
pub async fn dispatch_billing_e2e() -> laravel::Result<()> {
    crate::seeders::billing_e2e().await?;

    let admin = User::query()
        .filter(User::email.eq("admin@tms.local"))
        .first_or_fail()
        .await?;
    let vehicle = Vehicle::query()
        .filter(Vehicle::plate_number.eq("29C-88888"))
        .first_or_fail()
        .await?;

    let has_position = VehiclePosition::query()
        .filter(VehiclePosition::vehicle_id.eq(vehicle.id))
        .exists()
        .await?;
    if !has_position {
        let now = laravel::now().timestamp();
        create!(VehiclePosition {
            vehicle_id: vehicle.id,
            lat: Decimal::from(21),
            lng: Decimal::from(105),
            speed: Some(Decimal::from(45)),
            recorded_at: now,
            source: crate::models::PositionSource::Eup,
        })
        .await?;
    }

    if Order::query()
        .filter(Order::order_code.eq("ASG-E2E-03"))
        .exists()
        .await?
    {
        return Ok(());
    }

    let customer = Customer::query()
        .filter(Customer::code.eq("ASG"))
        .first_or_fail()
        .await?;
    let area = Area::query().filter(Area::code.eq("NBA")).first_or_fail().await?;
    let origin_zone = create!(Zone::factory() {
        area: &area,
        code: "NR-O",
        name: "Vùng không giá đi",
    })
    .await?;
    let dest_zone = create!(Zone::factory() {
        area: &area,
        code: "NR-D",
        name: "Vùng không giá đến",
    })
    .await?;
    let pickup = create!(Location::factory() {
        zone: &origin_zone,
        name: "Kho chưa có giá đi",
    })
    .await?;
    let delivery = create!(Location::factory() {
        zone: &dest_zone,
        name: "Kho chưa có giá đến",
    })
    .await?;

    let order = create!(Order::factory() {
        order_code: "ASG-E2E-03",
        area: &area,
        customer: &customer,
        cargo_type: CargoType::Gcr,
        planned_loading_at: laravel::now().timestamp(),
        creator: &admin,
    })
    .await?;
    create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1_i16,
        location: &pickup,
    })
    .await?;
    let delivery_stop = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 1_i16,
        location: &delivery,
    })
    .await?;
    let now = laravel::now();
    let trip = create!(Trip::factory() {
        trip_code: "TR-E2E-03",
        order: &order,
        vehicle: &vehicle,
        status: TripStatus::Completed,
        planned_at: now.minus(3.hours()).timestamp(),
        started_at: now.minus(3.hours()).timestamp(),
        delivered_at: now.timestamp(),
        completed_at: now.timestamp(),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip,
        stop: &delivery_stop,
        checkpoint_type: CheckpointType::ArrivedDelivery,
        occurred_at: now.minus(90.minutes()).timestamp(),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip,
        stop: &delivery_stop,
        checkpoint_type: CheckpointType::Completed,
        occurred_at: now.timestamp(),
    })
    .await?;
    calculate(trip.id).await?;

    Ok(())
}
