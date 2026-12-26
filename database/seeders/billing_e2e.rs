use laravel::db::seeder;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::time::{Dates, ToSpan};

use crate::actions::charges::{calculate, set_waiting_mode};
use crate::models::{
    Area, CargoType, CheckpointType, Customer, FeeType, FreightRate, FreightRateTier, Location, Order, RouteStop,
    StopKind, Trip, TripChargeWait, TripCheckpoint, TripStatus, User, Vehicle, VehicleType, WaitingFeeRate,
    WaitingFeeTier, WaitingMode, Zone,
};

fn vnd(amount: i64) -> Decimal {
    Decimal::from(amount)
}

fn tons(value: &str) -> Decimal {
    value.parse().expect("valid decimal")
}

/// Tạo dữ liệu mẫu cho bài kiểm thử trình duyệt màn hình Tổng hợp cước & Chốt cước.
#[seeder(without_events)]
pub async fn billing_e2e() -> laravel::Result<()> {
    crate::seeders::database().await?;

    if Order::query()
        .filter(Order::order_code.eq("ASG-E2E-01"))
        .exists()
        .await?
    {
        return Ok(());
    }

    let admin = User::query()
        .filter(User::email.eq("admin@tms.local"))
        .first_or_fail()
        .await?;

    let customer = create!(Customer::factory() {
        code: "ASG",
        name: "Công ty ASG",
    })
    .await?;
    let area = create!(Area::factory() {
        code: "NBA",
        name: "Nội Bài",
    })
    .await?;
    let origin_zone = create!(Zone::factory() {
        area: &area,
        name: "Nội Bài",
    })
    .await?;
    let dest_zone = create!(Zone::factory() {
        area: &area,
        name: "Thái Nguyên",
    })
    .await?;
    let pickup_loc = create!(Location::factory() {
        zone: &origin_zone,
        name: "Kho Nội Bài",
        statement_address: "KCN Nội Bài, Sóc Sơn",
    })
    .await?;
    let delivery_loc = create!(Location::factory() {
        zone: &dest_zone,
        name: "Kho Thái Nguyên",
        statement_address: "KCN Yên Bình, Phổ Yên",
    })
    .await?;

    let vehicle = create!(Vehicle::factory() {
        plate_number: "29C-88888",
        vehicle_type: VehicleType::Cold,
        load_capacity: tons("1.25"),
    })
    .await?;

    let toll_type = match FeeType::query().filter(FeeType::code.eq("toll")).first().await? {
        Some(existing) => existing,
        None => {
            create!(FeeType::factory() {
                code: "toll",
                name: "Vé cao tốc",
            })
            .await?
        }
    };
    let _ = toll_type;

    let rate = create!(FreightRate::factory() {
        customer: &customer,
        origin_zone: &origin_zone,
        destination_zone: &dest_zone,
        cargo_type: CargoType::Gcr,
    })
    .await?;
    create!(FreightRateTier::factory() {
        freight_rate: &rate,
        tonnage: tons("1.25"),
        price: vnd(1_250_000),
    })
    .await?;

    let engine_on = create!(WaitingFeeRate::factory() {
        customer: &customer,
        waiting_mode: WaitingMode::EngineOn,
        block_minutes: 60,
        grace_minutes: 0,
    })
    .await?;
    create!(WaitingFeeTier::factory() {
        waiting_fee_rate: &engine_on,
        tonnage: tons("1.25"),
        fee: vnd(100_000),
        free_minutes: 30,
    })
    .await?;

    let engine_off = create!(WaitingFeeRate::factory() {
        customer: &customer,
        waiting_mode: WaitingMode::EngineOff,
        block_minutes: 60,
        grace_minutes: 0,
    })
    .await?;
    create!(WaitingFeeTier::factory() {
        waiting_fee_rate: &engine_off,
        tonnage: tons("1.25"),
        fee: vnd(50_000),
        free_minutes: 60,
    })
    .await?;

    let now = laravel::now();

    let order1 = create!(Order::factory() {
        order_code: "ASG-E2E-01",
        area: &area,
        customer: &customer,
        cargo_type: CargoType::Gcr,
        planned_loading_at: now.timestamp(),
        creator: &admin,
    })
    .await?;
    create!(RouteStop::factory() {
        order: &order1,
        kind: StopKind::Pickup,
        sequence: 1,
        location: &pickup_loc,
    })
    .await?;
    let delivery_stop1 = create!(RouteStop::factory() {
        order: &order1,
        kind: StopKind::Delivery,
        sequence: 1,
        location: &delivery_loc,
    })
    .await?;
    let trip1 = create!(Trip::factory() {
        trip_code: "TR-E2E-01",
        order: &order1,
        vehicle: &vehicle,
        status: TripStatus::Completed,
        started_at: now.minus(3.hours()).timestamp(),
        delivered_at: now.timestamp(),
        completed_at: now.timestamp(),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip1,
        stop: &delivery_stop1,
        checkpoint_type: CheckpointType::ArrivedDelivery,
        occurred_at: now.minus(90.minutes()).timestamp(),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip1,
        stop: &delivery_stop1,
        checkpoint_type: CheckpointType::Completed,
        occurred_at: now.timestamp(),
    })
    .await?;
    calculate(trip1.id).await?;

    let order2 = create!(Order::factory() {
        order_code: "ASG-E2E-02",
        area: &area,
        customer: &customer,
        cargo_type: CargoType::Gcr,
        planned_loading_at: now.timestamp(),
        creator: &admin,
    })
    .await?;
    create!(RouteStop::factory() {
        order: &order2,
        kind: StopKind::Pickup,
        sequence: 1,
        location: &pickup_loc,
    })
    .await?;
    create!(RouteStop::factory() {
        order: &order2,
        kind: StopKind::Delivery,
        sequence: 1,
        location: &delivery_loc,
    })
    .await?;
    let trip2 = create!(Trip::factory() {
        trip_code: "TR-E2E-02",
        order: &order2,
        vehicle: &vehicle,
        status: TripStatus::Completed,
        started_at: now.minus(2.hours()).timestamp(),
        delivered_at: now.timestamp(),
        completed_at: now.timestamp(),
    })
    .await?;
    let charge2 = calculate(trip2.id).await?;
    let waits2 = TripChargeWait::query()
        .filter(TripChargeWait::trip_charge_id.eq(charge2.id))
        .get()
        .await?;
    for wait in waits2 {
        set_waiting_mode(wait.id, WaitingMode::EngineOff).await?;
    }

    Ok(())
}
