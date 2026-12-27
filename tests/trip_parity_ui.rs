use std::io::Cursor;

use calamine::Reader;

use app::actions::km_reports::{self, NewKmReport};
use app::actions::orders::{self, NewOrder, NewStop};
use app::actions::roles;
use app::actions::trips::{self, DriverSwapInput as ActionDriverSwapInput, ReassignError};
use app::admin::resources::{
    AddTripCheckpoint, AddTripCheckpointInput, CancelRunningTrip, CancelRunningTripInput, CopyTrackingLink,
    CopyTransportInfoAction, CreateBdscTripAction, CreateBdscTripInput, CreateEmptyRunAction, CreateEmptyRunInput,
    DownloadTripPhotos, DriverSwapAction, DriverSwapInput, EditTripAction, EditTripInput, ExportTripsExcelAction,
    ExportTripsInput, HandoverTrip, ReassignDriverAction, ReassignDriverActionInput, ReassignTransportAction,
    ReassignTransportActionInput, RejectKmReportActionInput, RejectTripKmReport, ResolveKmReportActionInput,
    ResolveTripKmReport, TripCheckpointRowInput, TripResource, TripStatsOverviewWidget, ViewTripPhotos,
};
use app::models::{
    Area, CargoType, CheckpointType, Customer, Driver, KmReportStatus, Location, MaintenanceJobType, MaintenanceStatus,
    Order, OrderType, Permission, Role, RouteStop, StopKind, Trip, TripCheckpoint, TripKind, TripKmReport, TripLeg,
    TripPhoto, TripStatus, User, Vehicle, VehicleMaintenanceJob, VehicleOwnership, VehiclePosition,
};
use app::seeders;
use app::testing::{on_own_database, overlap};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

fn at(text: &str) -> Timestamp {
    text.parse().expect("valid timestamp")
}

fn dec(text: &str) -> Decimal {
    text.parse().expect("valid decimal")
}

fn fill_number(value: &Value) -> f64 {
    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|text| text.parse().ok()))
        .unwrap_or_else(|| panic!("expected a number, got {value}"))
}

fn component_named<'a>(value: &'a Value, name: &str) -> Option<&'a Value> {
    match value {
        Value::Object(map) => {
            if map.get("name").and_then(Value::as_str) == Some(name) && map.contains_key("component") {
                return Some(value);
            }
            map.values().find_map(|child| component_named(child, name))
        }
        Value::Array(items) => items.iter().find_map(|child| component_named(child, name)),
        _ => None,
    }
}

async fn admin() -> laravel::Result<User> {
    seeders::roles().await?;
    let user = create!(User::factory() { is_active: true }).await?;
    let role = Role::query()
        .filter(Role::name.eq("Quản lý điều phối"))
        .first_or_fail()
        .await?;
    roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(user)
}

async fn viewer() -> laravel::Result<User> {
    seeders::roles().await?;
    let role = create!(Role {
        name: "Chỉ xem chuyến đi",
    })
    .await?;
    let permissions = Permission::query()
        .filter(Permission::name.is_in(["ViewAny:Trip", "View:Trip"]))
        .get()
        .await?;
    let permission_ids = permissions.iter().map(|permission| permission.id).collect::<Vec<_>>();
    roles::sync_permissions(role.id, &permission_ids).await?;
    let user = create!(User::factory() { is_active: true }).await?;
    roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(user)
}

async fn active_driver(name: &str) -> laravel::Result<Driver> {
    let user = create!(User::factory() {
        name: name,
        is_active: true,
    })
    .await?;
    create!(Driver::factory() { user: &user }).await
}

async fn active_vehicle(plate: &str) -> laravel::Result<Vehicle> {
    create!(Vehicle::factory() {
        plate_number: plate,
        ownership: VehicleOwnership::Company,
        odometer_km: Some(dec("1000")),
    })
    .await
}

async fn location(name: &str, code: &str) -> laravel::Result<Location> {
    create!(Location::factory() { name: name, code: Some(code) }).await
}

async fn create_order(
    creator: &User,
    area: &Area,
    customer: &Customer,
    pickup: &Location,
    delivery: &Location,
) -> laravel::Result<Order> {
    orders::create(
        NewOrder {
            order_type: OrderType::Hhhk,
            area_id: area.id,
            customer_id: customer.id,
            planned_loading_at: at("2026-12-26T09:00:00+07:00"),
            cargo_name: Some("Hàng chuyến".to_owned()),
            cargo_type: CargoType::Gcr,
            total_packages: Some(5),
            total_weight: Some(dec("500")),
            chargeable_weight: None,
            is_return_load: false,
            rate_type: None,
            pallet_count: None,
            notes: None,
            pickups: vec![NewStop {
                location_id: Some(pickup.id),
                address: None,
            }],
            deliveries: vec![NewStop {
                location_id: Some(delivery.id),
                address: None,
            }],
        },
        creator,
    )
    .await
}

async fn started_trip(creator: &User, order: &Order, vehicle: &Vehicle, driver: &Driver) -> laravel::Result<Trip> {
    create!(Trip::factory() {
        order: order,
        vehicle: vehicle,
        driver: driver,
        status: TripStatus::Started,
        started_at: Some(at("2026-12-26T08:00:00+07:00")),
        created_by: Some(creator.id),
    })
    .await
}

async fn trip_with_status(
    creator: &User,
    order: &Order,
    vehicle: &Vehicle,
    driver: &Driver,
    status: TripStatus,
    delivered_at: Option<Timestamp>,
) -> laravel::Result<Trip> {
    create!(Trip::factory() {
        order: order,
        vehicle: vehicle,
        driver: driver,
        status: status,
        delivered_at: delivered_at,
        created_by: Some(creator.id),
    })
    .await
}

fn run_large_test(name: &'static str, test: impl AsyncFnOnce(Application) -> laravel::Result<()> + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(move || {
            laravel::testing::__run(async move {
                let application = app::testing::create();
                laravel::testing::__seed_test(&application, name);
                application
                    .scope(async || test(application.clone()).await)
                    .await
                    .expect("test failed");
            });
        })
        .expect("spawn test thread")
        .join()
        .expect("test thread panicked");
}

fn stat_value(stats: &Value, label: &str) -> Value {
    stats["stats"]
        .as_array()
        .expect("stats array")
        .iter()
        .find(|stat| stat["label"] == label)
        .unwrap_or_else(|| panic!("missing stat {label}"))["value"]
        .clone()
}

#[laravel::test]
async fn creating_empty_run_stores_vehicle_driver_and_stops(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let vehicle = active_vehicle("29H-30001").await?;
    let driver = active_driver("Lái xe rỗng").await?;
    let start = location("Kho NCTS", "NCTS").await?;
    let end = location("Bãi xe ASGT", "ASGT").await?;

    app.halogen()
        .call_resource_action::<TripResource, CreateEmptyRunAction>(CreateEmptyRunInput {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            start_location_id: Some(start.id),
            end_location_id: Some(end.id),
            note: Some("Chạy rỗng buổi sáng".to_owned()),
        })
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen();

    let trip = Trip::query()
        .with(Trip::stops)
        .filter(Trip::created_by.eq(admin.id))
        .first_or_fail()
        .await?;
    assert_eq!(trip.kind, TripKind::Empty);
    assert_eq!(trip.status, TripStatus::Pending);
    assert_eq!(trip.order_id, None);
    assert_eq!(trip.vehicle_id, vehicle.id);
    assert_eq!(trip.driver_id, Some(driver.id));
    assert_eq!(trip.note.as_deref(), Some("Chạy rỗng buổi sáng"));
    assert_eq!(trip.stops.len(), 2);
    assert!(trip.stops.iter().any(|stop| stop.kind == app::models::StopKind::Start));
    assert!(trip.stops.iter().any(|stop| stop.kind == app::models::StopKind::End));

    Ok(())
}

#[laravel::test]
async fn creating_bdsc_trip_supports_plan_and_send_modes(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let vehicle = active_vehicle("29H-30003").await?;
    let driver = active_driver("Lái xe BDSC").await?;
    let workshop = location("Xưởng sửa chữa", "BDSC").await?;

    app.halogen()
        .call_resource_action::<TripResource, CreateBdscTripAction>(CreateBdscTripInput {
            vehicle_id: vehicle.id,
            driver_id: None,
            destination_location_id: Some(workshop.id),
            planned_at: Some(at("2026-12-27T08:00:00+07:00")),
            note: Some("Bảo dưỡng định kỳ".to_owned()),
            maintenance_types: vec!["maintenance".to_owned()],
            mode: "plan".to_owned(),
        })
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen();

    let planned = Trip::query()
        .with(Trip::stops)
        .filter(Trip::kind.eq(TripKind::Maintenance))
        .order_by(Trip::id.asc())
        .first_or_fail()
        .await?;
    assert_eq!(planned.vehicle_id, vehicle.id);
    assert_eq!(planned.driver_id, None);
    assert_eq!(planned.status, TripStatus::Pending);
    assert!(planned.sent_at.is_none());
    assert!(planned.maintenance_types.is_some());
    assert_eq!(planned.stops.len(), 1);
    assert_eq!(planned.stops[0].kind, app::models::StopKind::End);
    let planned_job_id = planned
        .maintenance_job_id
        .expect("BDSC trip must always link a maintenance job");
    let planned_job = VehicleMaintenanceJob::find_or_fail(planned_job_id).await?;
    assert_eq!(planned_job.vehicle_id, vehicle.id);
    assert_eq!(planned_job.status, MaintenanceStatus::Pending);
    assert_eq!(planned_job.job_type, MaintenanceJobType::PeriodicMaintenance);
    assert_eq!(planned_job.planned_date.to_string(), "2026-12-27");
    assert_eq!(planned_job.notes.as_deref(), Some("Bảo dưỡng định kỳ"));

    app.halogen()
        .call_resource_action::<TripResource, CreateBdscTripAction>(CreateBdscTripInput {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            destination_location_id: Some(workshop.id),
            planned_at: Some(at("2026-12-28T08:00:00+07:00")),
            note: None,
            maintenance_types: vec!["repair".to_owned()],
            mode: "send".to_owned(),
        })
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen();

    let sent = Trip::query()
        .filter(Trip::kind.eq(TripKind::Maintenance))
        .order_by(Trip::id.desc())
        .first_or_fail()
        .await?;
    assert_eq!(sent.driver_id, Some(driver.id));
    assert!(sent.sent_at.is_some());
    let sent_job_id = sent
        .maintenance_job_id
        .expect("sent BDSC trip must link a maintenance job");
    let sent_job = VehicleMaintenanceJob::find_or_fail(sent_job_id).await?;
    assert_eq!(sent_job.job_type, MaintenanceJobType::Repair);
    assert_eq!(sent_job.planned_date.to_string(), "2026-12-28");
    assert_eq!(sent_job.notes, None);

    Ok(())
}

#[laravel::test]
async fn adding_checkpoint_via_trip_action_works_and_viewer_is_forbidden(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let vehicle = active_vehicle("29H-30031").await?;
    let bdsc = create!(Trip {
        kind: TripKind::Maintenance,
        status: TripStatus::Pending,
        vehicle_id: vehicle.id,
        planned_at: Some(at("2026-12-27T08:00:00+07:00")),
    })
    .await?;

    app.halogen()
        .call_action::<TripResource, AddTripCheckpoint>(
            bdsc.id,
            AddTripCheckpointInput {
                checkpoint_type: "started".to_owned(),
                occurred_at: Some(at("2026-12-26T08:00:00+07:00")),
                stop_id: None,
            },
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen();
    assert_eq!(Trip::find_or_fail(bdsc.id).await?.status, TripStatus::Started);

    let restricted = app
        .halogen()
        .call_action::<TripResource, AddTripCheckpoint>(
            bdsc.id,
            AddTripCheckpointInput {
                checkpoint_type: "completed".to_owned(),
                occurred_at: Some(at("2026-12-26T08:30:00+07:00")),
                stop_id: None,
            },
        )
        .acting_as(&admin)
        .await;
    restricted.assert_unprocessable();

    let viewer = viewer().await?;
    app.halogen()
        .call_action::<TripResource, AddTripCheckpoint>(
            bdsc.id,
            AddTripCheckpointInput {
                checkpoint_type: "end".to_owned(),
                occurred_at: Some(at("2026-12-26T09:00:00+07:00")),
                stop_id: None,
            },
        )
        .acting_as(&viewer)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn editing_trip_and_historical_checkpoint_updates_both(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
    let vehicle = active_vehicle("29H-30004").await?;
    let driver = active_driver("Lái xe sửa chuyến").await?;
    let trip = started_trip(&admin, &order, &vehicle, &driver).await?;
    let first = create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::Started,
        occurred_at: at("2026-12-26T08:00:00+07:00"),
        km_reading: Some(dec("1000")),
    })
    .await?;
    let second = create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::DriverSwap,
        occurred_at: at("2026-12-26T08:10:00+07:00"),
        km_reading: Some(dec("1010")),
    })
    .await?;

    app.halogen()
        .call_action::<TripResource, EditTripAction>(
            trip.id,
            EditTripInput {
                vehicle_id: None,
                driver_id: None,
                external_driver_name: Some("Lái xe ngoài".to_owned()),
                planned_at: Some(at("2026-12-26T09:30:00+07:00")),
                start_km: None,
                end_km: None,
                started_at: None,
                ended_at: None,
                note: Some("Đã sửa ghi chú".to_owned()),
                checkpoints: Json(vec![
                    TripCheckpointRowInput {
                        id: Some(first.id),
                        checkpoint_type: "started".to_owned(),
                        order_id: Some(order.id),
                        driver_id: None,
                        km_reading: Some(dec("1005")),
                        occurred_at: Some(at("2026-12-26T08:05:00+07:00")),
                        stop_id: None,
                    },
                    TripCheckpointRowInput {
                        id: Some(second.id),
                        checkpoint_type: "driver_swap".to_owned(),
                        order_id: Some(order.id),
                        driver_id: None,
                        km_reading: Some(dec("1010")),
                        occurred_at: Some(at("2026-12-26T08:10:00+07:00")),
                        stop_id: None,
                    },
                ]),
            },
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen();

    let edited = Trip::query().find_or_fail(trip.id).await?;
    assert_eq!(edited.note.as_deref(), Some("Đã sửa ghi chú"));
    assert_eq!(edited.external_driver_name.as_deref(), Some("Lái xe ngoài"));
    assert_eq!(edited.planned_at, Some(at("2026-12-26T09:30:00+07:00")));
    let edited_checkpoint = TripCheckpoint::find_or_fail(first.id).await?;
    assert_eq!(edited_checkpoint.km_reading, Some(dec("1005")));
    assert_eq!(edited_checkpoint.adjusted_at, Some(at("2026-12-26T08:05:00+07:00")));

    app.halogen()
        .call_action::<TripResource, EditTripAction>(
            trip.id,
            EditTripInput {
                vehicle_id: None,
                driver_id: None,
                external_driver_name: None,
                planned_at: None,
                start_km: None,
                end_km: None,
                started_at: None,
                ended_at: None,
                note: None,
                checkpoints: Json(vec![TripCheckpointRowInput {
                    id: Some(first.id),
                    checkpoint_type: "started".to_owned(),
                    order_id: Some(order.id),
                    driver_id: None,
                    km_reading: Some(dec("1005")),
                    occurred_at: Some(at("2026-12-26T08:05:00+07:00")),
                    stop_id: None,
                }]),
            },
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen();
    assert!(TripCheckpoint::find(second.id).await?.is_none());

    Ok(())
}

#[test]
fn edit_trip_modal_prefills_trip_fields_and_current_checkpoints() {
    run_large_test(
        "edit_trip_modal_prefills_trip_fields_and_current_checkpoints",
        async |app| {
            let admin = admin().await?;
            let area = Area::factory().create().await?;
            let customer = Customer::factory().create().await?;
            let pickup = location("Kho NCTS", "NCTS").await?;
            let delivery = location("Kho A", "KHA").await?;
            let order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
            let vehicle = active_vehicle("99H-01464").await?;
            let driver = active_driver("Linh Văn Phương").await?;
            let trip = create!(Trip::factory() {
                order: &order,
                vehicle: &vehicle,
                driver: &driver,
                status: TripStatus::Pending,
                started_at: Some(at("2026-12-26T08:00:00+07:00")),
                completed_at: Some(at("2026-12-26T09:30:00+07:00")),
                note: Some("Ghi chú chuyến hiện tại".to_owned()),
                created_by: Some(admin.id),
            })
            .await?;
            let rows: [(&str, &str, &str, Option<u64>); 5] = [
                ("started", "179759", "2026-12-26T08:00:00+07:00", None),
                ("driver_swap", "179770", "2026-12-26T08:10:00+07:00", None),
                ("driver_swap", "179780", "2026-12-26T08:20:00+07:00", None),
                ("driver_swap", "179790", "2026-12-26T08:40:00+07:00", None),
                ("end", "179800", "2026-12-26T09:30:00+07:00", None),
            ];
            for (kind, km, occurred_at, stop_id) in rows {
                let checkpoint_type = match kind {
                    "started" => CheckpointType::Started,
                    "end" => CheckpointType::End,
                    _ => CheckpointType::DriverSwap,
                };
                create!(TripCheckpoint::factory() {
                    trip: &trip,
                    checkpoint_type: checkpoint_type,
                    occurred_at: at(occurred_at),
                    km_reading: Some(dec(km)),
                    stop_id: stop_id,
                })
                .await?;
            }

            let modal = app
                .halogen()
                .action_modal::<TripResource, EditTripAction>(trip.id)
                .acting_as(&admin)
                .await
                .assert_action_modal();
            let fill = modal.fill.expect("edit trip modal prefilled");
            assert_eq!(fill_number(&fill["vehicle_id"]), vehicle.id as f64);
            assert_eq!(fill_number(&fill["driver_id"]), driver.id as f64);
            assert_eq!(fill_number(&fill["start_km"]), 179759.0);
            assert_eq!(fill_number(&fill["end_km"]), 179800.0);
            assert!(
                fill["started_at"]
                    .as_str()
                    .is_some_and(|value| value.starts_with("2026-12-26T01:00:00")),
                "started_at missing: {}",
                fill["started_at"]
            );
            assert!(
                fill["ended_at"]
                    .as_str()
                    .is_some_and(|value| value.starts_with("2026-12-26T02:30:00")),
                "ended_at missing: {}",
                fill["ended_at"]
            );
            assert_eq!(fill["note"], json!("Ghi chú chuyến hiện tại"));
            let checkpoints = fill["checkpoints"].as_array().expect("checkpoints fill");
            assert_eq!(checkpoints.len(), 5);
            assert_eq!(checkpoints[0]["checkpoint_type"], json!("started"));
            assert_eq!(checkpoints[4]["checkpoint_type"], json!("end"));
            assert_eq!(fill_number(&checkpoints[0]["km_reading"]), 179759.0);
            assert_eq!(fill_number(&checkpoints[4]["km_reading"]), 179800.0);

            let index = app
                .halogen()
                .index::<TripResource>()
                .acting_as(&admin)
                .await
                .assert_halogen();
            let props = serde_json::to_value(index.page().props.clone())?;
            let record_actions = &props["resource"]["table"]["recordActions"];
            let repeater =
                component_named(record_actions, "checkpoints").expect("checkpoints repeater in action schema");
            assert_eq!(repeater["component"], json!("Repeater"));
            assert_eq!(repeater["compact"], json!(true));
            assert_eq!(repeater["addActionLabel"], json!("Thêm mốc hành trình"));
            let labels = repeater["table"]
                .as_array()
                .expect("repeater table")
                .iter()
                .filter_map(|column| column["label"].as_str())
                .collect::<Vec<_>>();
            for expected in ["Loại", "Đơn hàng", "Tài xế", "Km", "Giờ", "Điểm"] {
                assert!(
                    labels.contains(&expected),
                    "missing table column {expected}: {labels:?}"
                );
            }

            let pending = app
                .halogen()
                .action_modal::<TripResource, ReassignTransportAction>(trip.id)
                .acting_as(&admin)
                .await
                .assert_action_modal()
                .fill
                .expect("reassign transport fill");
            assert_eq!(fill_number(&pending["vehicle_id"]), vehicle.id as f64);
            assert_eq!(fill_number(&pending["driver_id"]), driver.id as f64);

            Ok(())
        },
    );
}

#[test]
fn edit_trip_action_saves_added_checkpoints_and_recomputes_trip() {
    run_large_test(
        "edit_trip_action_saves_added_checkpoints_and_recomputes_trip",
        async |app| {
            let admin = admin().await?;
            let area = Area::factory().create().await?;
            let customer = Customer::factory().create().await?;
            let pickup = location("Kho NCTS", "NCTS").await?;
            let delivery = location("Kho A", "KHA").await?;
            let order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
            let vehicle = active_vehicle("29H-30099").await?;
            let driver = active_driver("Lái xe thêm mốc").await?;
            let trip = create!(Trip::factory() {
                order: &order,
                vehicle: &vehicle,
                driver: &driver,
                status: TripStatus::Delivering,
                started_at: Some(at("2026-12-26T08:00:00+07:00")),
                created_by: Some(admin.id),
            })
            .await?;
            create!(TripLeg::factory() {
                trip: &trip,
                driver: &driver,
                sequence: 1_i16,
                start_km: Some(dec("1000")),
                started_at: Some(at("2026-12-26T08:00:00+07:00")),
            })
            .await?;
            let stops = RouteStop::query()
                .filter(RouteStop::order_id.eq(order.id))
                .get()
                .await?;
            let pickup_stop = stops
                .iter()
                .find(|stop| stop.kind == StopKind::Pickup)
                .expect("pickup stop");
            let delivery_stop = stops
                .iter()
                .find(|stop| stop.kind == StopKind::Delivery)
                .expect("delivery stop");
            let started = create!(TripCheckpoint::factory() {
                trip: &trip,
                checkpoint_type: CheckpointType::Started,
                occurred_at: at("2026-12-26T08:00:00+07:00"),
                km_reading: Some(dec("1000")),
            })
            .await?;

            let row = |checkpoint_type: &str,
                       km: &str,
                       occurred_at: &str,
                       stop_id: Option<u64>,
                       id: Option<u64>|
             -> TripCheckpointRowInput {
                TripCheckpointRowInput {
                    id,
                    checkpoint_type: checkpoint_type.to_owned(),
                    order_id: Some(order.id),
                    driver_id: Some(driver.id),
                    km_reading: Some(dec(km)),
                    occurred_at: Some(at(occurred_at)),
                    stop_id,
                }
            };
            app.halogen()
                .call_action::<TripResource, EditTripAction>(
                    trip.id,
                    EditTripInput {
                        vehicle_id: Some(vehicle.id),
                        driver_id: Some(driver.id),
                        external_driver_name: None,
                        planned_at: None,
                        start_km: None,
                        end_km: None,
                        started_at: None,
                        ended_at: None,
                        note: Some("Thêm mốc qua bảng".to_owned()),
                        checkpoints: Json(vec![
                            row("started", "1000", "2026-12-26T08:00:00+07:00", None, Some(started.id)),
                            row(
                                "arrived_pickup",
                                "1010",
                                "2026-12-26T08:10:00+07:00",
                                Some(pickup_stop.id),
                                None,
                            ),
                            row(
                                "left_pickup",
                                "1015",
                                "2026-12-26T08:20:00+07:00",
                                Some(pickup_stop.id),
                                None,
                            ),
                            row(
                                "arrived_delivery",
                                "1025",
                                "2026-12-26T08:30:00+07:00",
                                Some(delivery_stop.id),
                                None,
                            ),
                            row(
                                "completed",
                                "1030",
                                "2026-12-26T08:40:00+07:00",
                                Some(delivery_stop.id),
                                None,
                            ),
                        ]),
                    },
                )
                .acting_as(&admin)
                .follow_redirects()
                .await
                .assert_halogen()
                .assert_notified(Status::Success, "Đã cập nhật chuyến đi.");

            let saved = Trip::query().with(Trip::checkpoints).find_or_fail(trip.id).await?;
            assert_eq!(saved.status, TripStatus::Delivered);
            assert_eq!(saved.checkpoints.len(), 5);
            let leg = TripLeg::query()
                .filter(TripLeg::trip_id.eq(trip.id))
                .first_or_fail()
                .await?;
            assert_eq!(leg.start_km, Some(dec("1000")));
            assert_eq!(leg.end_km, Some(dec("1030")));

            Ok(())
        },
    );
}

#[laravel::test]
async fn driver_swap_changes_driver_and_records_handover_checkpoint(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
    let vehicle = active_vehicle("29H-30005").await?;
    let driver_a = active_driver("Lái xe A").await?;
    let driver_b = active_driver("Lái xe B").await?;
    let trip = started_trip(&admin, &order, &vehicle, &driver_a).await?;

    app.halogen()
        .call_action::<TripResource, DriverSwapAction>(
            trip.id,
            DriverSwapInput {
                from_driver_id: Some(driver_a.id),
                to_driver_id: driver_b.id,
                handover_km: dec("105000"),
                reason: "Đảo lái giữa ca".to_owned(),
                note: Some("Ghi chú đảo lái".to_owned()),
            },
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đảo lái thành công.");

    let updated = Trip::query().find_or_fail(trip.id).await?;
    assert_eq!(updated.driver_id, Some(driver_b.id));
    let checkpoint = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip.id))
        .filter(TripCheckpoint::checkpoint_type.eq(CheckpointType::DriverSwap))
        .first_or_fail()
        .await?;
    assert_eq!(checkpoint.km_reading, Some(dec("105000")));

    Ok(())
}

#[laravel::test]
async fn reassign_driver_can_create_return_empty_trip(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
    let vehicle = active_vehicle("29H-30006").await?;
    let driver_a = active_driver("Lái xe cũ").await?;
    let driver_b = active_driver("Lái xe mới").await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        driver: &driver_a,
        status: TripStatus::Handover,
        started_at: Some(at("2026-12-26T08:00:00+07:00")),
        created_by: Some(admin.id),
    })
    .await?;

    app.halogen()
        .call_action::<TripResource, ReassignDriverAction>(
            trip.id,
            ReassignDriverActionInput {
                new_driver_id: driver_b.id,
                handover_km: Some(dec("105200")),
                reason: "Đổi tài xế quay đầu".to_owned(),
                create_return_trip: true,
                return_vehicle_id: Some(vehicle.id),
                start_location_id: Some(delivery.id),
                end_location_id: Some(pickup.id),
            },
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã gán lại tài xế và tạo chuyến quay đầu.");

    let updated = Trip::query().find_or_fail(trip.id).await?;
    assert_eq!(updated.driver_id, Some(driver_b.id));
    let return_trip = Trip::query()
        .with(Trip::stops)
        .filter(Trip::kind.eq(TripKind::Empty))
        .first_or_fail()
        .await?;
    assert_ne!(return_trip.id, trip.id);
    assert_eq!(return_trip.vehicle_id, vehicle.id);
    assert_eq!(return_trip.driver_id, Some(driver_a.id));
    assert_eq!(return_trip.status, TripStatus::Pending);
    assert_eq!(return_trip.stops.len(), 2);

    Ok(())
}

#[laravel::test]
async fn reassign_transport_changes_vehicle_and_driver(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
    let first_vehicle = active_vehicle("29H-30007").await?;
    let second_vehicle = active_vehicle("29H-30008").await?;
    let driver_a = active_driver("Lái xe 1").await?;
    let driver_b = active_driver("Lái xe 2").await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &first_vehicle,
        driver: &driver_a,
        status: TripStatus::Pending,
    })
    .await?;

    app.halogen()
        .call_action::<TripResource, ReassignTransportAction>(
            trip.id,
            ReassignTransportActionInput {
                vehicle_id: second_vehicle.id,
                driver_id: Some(driver_b.id),
            },
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã gán lại xe và lái xe.");

    let updated = Trip::query().find_or_fail(trip.id).await?;
    assert_eq!(updated.vehicle_id, second_vehicle.id);
    assert_eq!(updated.driver_id, Some(driver_b.id));

    Ok(())
}

#[test]
fn cancelling_running_trip_records_km_and_reason() {
    run_large_test(
        "cancelling_running_trip_records_km_and_reason",
        async |app: Application| {
            let admin = admin().await?;
            let area = Area::factory().create().await?;
            let customer = Customer::factory().create().await?;
            let pickup = location("Kho NCTS", "NCTS").await?;
            let delivery = location("Kho A", "KHA").await?;
            let order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
            let vehicle = active_vehicle("29H-30009").await?;
            let driver = active_driver("Lái xe hủy").await?;
            let trip = started_trip(&admin, &order, &vehicle, &driver).await?;

            app.halogen()
                .call_action::<TripResource, CancelRunningTrip>(
                    trip.id,
                    CancelRunningTripInput {
                        km: dec("1040"),
                        reason: "Khách hủy chuyến".to_owned(),
                    },
                )
                .acting_as(&admin)
                .follow_redirects()
                .await
                .assert_halogen()
                .assert_notified(Status::Success, "Đã hủy chuyến đang chạy.");

            let cancelled = Trip::query().find_or_fail(trip.id).await?;
            assert_eq!(cancelled.status, TripStatus::Cancelled);
            assert_eq!(cancelled.cancel_reason.as_deref(), Some("Khách hủy chuyến"));
            let checkpoint = TripCheckpoint::query()
                .filter(TripCheckpoint::trip_id.eq(trip.id))
                .filter(TripCheckpoint::checkpoint_type.eq(CheckpointType::Cancelled))
                .first_or_fail()
                .await?;
            assert_eq!(checkpoint.km_reading, Some(dec("1040")));

            Ok(())
        },
    );
}

#[test]
fn resolving_and_rejecting_km_reports_update_report_status() {
    run_large_test(
        "resolving_and_rejecting_km_reports_update_report_status",
        async |app: Application| {
            let admin = admin().await?;
            let area = Area::factory().create().await?;
            let customer = Customer::factory().create().await?;
            let pickup = location("Kho NCTS", "NCTS").await?;
            let delivery = location("Kho A", "KHA").await?;
            let order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
            let vehicle = active_vehicle("29H-30010").await?;
            let driver = active_driver("Lái xe báo km").await?;
            let trip = started_trip(&admin, &order, &vehicle, &driver).await?;
            let checkpoint = create!(TripCheckpoint::factory() {
                trip: &trip,
                checkpoint_type: CheckpointType::Started,
                occurred_at: at("2026-12-26T08:00:00+07:00"),
                km_reading: Some(dec("1000")),
            })
            .await?;
            let report = km_reports::report(NewKmReport {
                trip_id: trip.id,
                driver_id: driver.id,
                checkpoint_id: Some(checkpoint.id),
                reported_km: dec("1010"),
                note: None,
                photo_path: None,
            })
            .await?;

            app.halogen()
                .call_action::<TripResource, ResolveTripKmReport>(
                    trip.id,
                    ResolveKmReportActionInput {
                        report_id: Some(report.id),
                        checkpoint_id: Some(checkpoint.id),
                        new_km: Some(dec("1010")),
                        pending_start_km: None,
                        previous_checkpoint_id: None,
                        previous_new_km: None,
                        admin_note: Some("Sửa theo đồng hồ".to_owned()),
                        checkpoints: Json(Vec::new()),
                    },
                )
                .acting_as(&admin)
                .follow_redirects()
                .await
                .assert_halogen()
                .assert_notified(Status::Success, "Đã xử lý báo sai km.");
            let resolved = TripKmReport::find_or_fail(report.id).await?;
            assert_eq!(resolved.status, KmReportStatus::Resolved);
            assert_eq!(
                TripCheckpoint::find_or_fail(checkpoint.id).await?.km_reading,
                Some(dec("1010"))
            );

            let order_b = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
            let vehicle_b = active_vehicle("29H-30011").await?;
            let driver_b = active_driver("Lái xe báo km 2").await?;
            let trip_b = started_trip(&admin, &order_b, &vehicle_b, &driver_b).await?;
            let checkpoint_b = create!(TripCheckpoint::factory() {
                trip: &trip_b,
                checkpoint_type: CheckpointType::Started,
                occurred_at: at("2026-12-26T09:00:00+07:00"),
                km_reading: Some(dec("2000")),
            })
            .await?;
            let report_b = km_reports::report(NewKmReport {
                trip_id: trip_b.id,
                driver_id: driver_b.id,
                checkpoint_id: Some(checkpoint_b.id),
                reported_km: dec("2025"),
                note: None,
                photo_path: None,
            })
            .await?;

            app.halogen()
                .call_action::<TripResource, RejectTripKmReport>(
                    trip_b.id,
                    RejectKmReportActionInput {
                        report_id: Some(report_b.id),
                        admin_note: "Số km báo cáo không hợp lệ".to_owned(),
                    },
                )
                .acting_as(&admin)
                .follow_redirects()
                .await
                .assert_halogen()
                .assert_notified(Status::Success, "Đã từ chối báo sai km.");
            assert_eq!(
                TripKmReport::find_or_fail(report_b.id).await?.status,
                KmReportStatus::Rejected
            );

            Ok(())
        },
    );
}

#[laravel::test]
async fn viewing_trip_photos_lists_gallery_and_downloads_zip(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let _disk = storage::fake("local")?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
    let vehicle = active_vehicle("29H-30012").await?;
    let driver = active_driver("Lái xe ảnh").await?;
    let trip = started_trip(&admin, &order, &vehicle, &driver).await?;
    let checkpoint_a = create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::Started,
        occurred_at: at("2026-12-26T08:00:00+07:00"),
        km_reading: Some(dec("1000")),
    })
    .await?;
    let checkpoint_b = create!(TripCheckpoint::factory() {
        trip: &trip,
        checkpoint_type: CheckpointType::End,
        occurred_at: at("2026-12-26T09:00:00+07:00"),
        km_reading: Some(dec("1010")),
    })
    .await?;
    let photo_a = create!(TripPhoto::factory() {
        trip_checkpoint: &checkpoint_a,
        photo_path: "trips/a-photo.jpg",
    })
    .await?;
    let photo_b = create!(TripPhoto::factory() {
        trip_checkpoint: &checkpoint_b,
        photo_path: "trips/b-photo.jpg",
    })
    .await?;
    storage::put(&photo_a.photo_path, b"photo a").await?;
    storage::put(&photo_b.photo_path, b"photo b").await?;

    let modal = app
        .halogen()
        .action_modal::<TripResource, ViewTripPhotos>(trip.id)
        .acting_as(&admin)
        .await;
    modal.assert_ok();
    let body = modal.text();
    assert!(body.contains("trips/a-photo.jpg"));
    assert!(body.contains("trips/b-photo.jpg"));

    let download = app
        .halogen()
        .call_action::<TripResource, DownloadTripPhotos>(trip.id, ())
        .acting_as(&admin)
        .follow_redirects()
        .await;
    download.assert_ok();
    let bytes = download.bytes();
    assert!(bytes.starts_with(b"PK"));
    let archive =
        zip::ZipArchive::new(Cursor::new(bytes.to_vec())).map_err(|error| laravel::Error::msg(error.to_string()))?;
    assert_eq!(archive.len(), 2);

    Ok(())
}

#[laravel::test]
async fn copying_tracking_link_and_transport_info_succeeds(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
    let vehicle = active_vehicle("29H-30013").await?;
    let driver = active_driver("Lái xe copy").await?;
    let trip = started_trip(&admin, &order, &vehicle, &driver).await?;

    app.halogen()
        .call_action::<TripResource, CopyTrackingLink>(trip.id, ())
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo link theo dõi");

    app.halogen()
        .call_action::<TripResource, CopyTransportInfoAction>(trip.id, ())
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã copy thông tin");

    let info = trips::format_transport_info(trip.id).await?;
    assert!(info.contains("29H-30013"));
    assert!(info.contains("Lái xe copy"));

    Ok(())
}

fn workbook_text(bytes: &[u8]) -> laravel::Result<String> {
    let mut workbook = calamine::open_workbook_from_rs::<calamine::Xlsx<_>, _>(Cursor::new(bytes.to_vec()))
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let sheet = workbook
        .sheet_names()
        .first()
        .cloned()
        .ok_or_else(|| laravel::Error::msg("workbook has no sheet"))?;
    let range = workbook
        .worksheet_range(&sheet)
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let mut text = Vec::new();
    for row in range.rows() {
        for cell in row {
            text.push(cell.to_string());
        }
    }
    Ok(text.join("|"))
}

#[laravel::test]
async fn exporting_trips_excel_uses_selected_filters(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
    let vehicle_a = active_vehicle("29H-40001").await?;
    let vehicle_b = active_vehicle("29H-40002").await?;
    let driver = active_driver("Lái xe xuất").await?;
    let target = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle_a,
        driver: &driver,
        status: TripStatus::Pending,
        created_by: Some(admin.id),
    })
    .await?;
    let _other_vehicle = create!(Trip::factory() {
        order: &create_order(&admin, &area, &customer, &pickup, &delivery).await?,
        vehicle: &vehicle_b,
        driver: &driver,
        status: TripStatus::Pending,
    })
    .await?;

    let response = app
        .halogen()
        .call_resource_action::<TripResource, ExportTripsExcelAction>(ExportTripsInput {
            date_from: None,
            date_to: None,
            status: Some("pending".to_owned()),
            vehicle_id: Some(vehicle_a.id),
            driver_id: None,
            vehicle_owner_id: None,
        })
        .acting_as(&admin)
        .follow_redirects()
        .await;
    response.assert_ok().assert_download("chuyen-di.xlsx");
    let text = workbook_text(response.bytes())?;
    assert!(text.contains(&format!("|{}|29H-40001|", target.id)));
    assert!(!text.contains("29H-40002"));

    let route = app
        .get(format!(
            "/admin/trips/export?status=pending&vehicle_id={}",
            vehicle_a.id
        ))
        .acting_as(&admin)
        .await;
    route.assert_ok().assert_download("chuyen-di.xlsx");
    assert!(route.bytes().starts_with(b"PK"));

    Ok(())
}

#[laravel::test]
async fn trip_timeline_page_shows_trip_orders_checkpoints_and_photos(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
    let vehicle = active_vehicle("29H-30014").await?;
    let driver = active_driver("Lái xe timeline").await?;
    let trip = started_trip(&admin, &order, &vehicle, &driver).await?;
    let pickup_stop = order
        .stops
        .iter()
        .find(|stop| stop.kind == app::models::StopKind::Pickup)
        .expect("pickup stop");
    let delivery_stop = order
        .stops
        .iter()
        .find(|stop| stop.kind == app::models::StopKind::Delivery)
        .expect("delivery stop");
    let checkpoint_types = [
        (CheckpointType::Started, None, 1000, "2026-12-26T08:00:00+07:00"),
        (
            CheckpointType::ArrivedPickup,
            Some(pickup_stop.id),
            1010,
            "2026-12-26T08:15:00+07:00",
        ),
        (
            CheckpointType::LeftPickup,
            Some(pickup_stop.id),
            1020,
            "2026-12-26T08:30:00+07:00",
        ),
        (
            CheckpointType::Completed,
            Some(delivery_stop.id),
            1050,
            "2026-12-26T10:00:00+07:00",
        ),
    ];
    for (index, (checkpoint_type, stop_id, km, occurred_at)) in checkpoint_types.into_iter().enumerate() {
        let checkpoint = create!(TripCheckpoint::factory() {
            trip: &trip,
            stop_id: stop_id,
            checkpoint_type: checkpoint_type,
            occurred_at: at(occurred_at),
            km_reading: Some(dec(&km.to_string())),
        })
        .await?;
        if index == 0 || index == 3 {
            create!(TripPhoto::factory() {
                trip_checkpoint: &checkpoint,
                photo_path: format!("trips/timeline-{index}.jpg"),
            })
            .await?;
        }
    }

    let response = app
        .get(format!("/admin/trips/{}/timeline", trip.id))
        .acting_as(&admin)
        .await;
    response.assert_redirect_to(format!("/admin/trip-timeline?search={}", trip.trip_code));

    let page = app
        .get(format!(
            "/admin/trip-timeline?year=2026&month=12&search={}",
            trip.trip_code
        ))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_halogen();
    page.schema_page::<app::admin::pages::trip_timeline::TripTimeline>();
    let props = page.page().props.clone();
    let checkpoints = props["table"]["records"]["data"].as_array().expect("checkpoint rows");
    assert_eq!(checkpoints.len(), 4);
    assert_eq!(checkpoints[0]["checkpoint"], "Bắt đầu");
    assert_eq!(checkpoints[0]["km_reading"], 1000.0);
    assert_eq!(checkpoints[3]["checkpoint"], "Hoàn thành");
    assert_eq!(checkpoints[0]["trip_code"], trip.trip_code.as_str());
    let photos: i64 = checkpoints
        .iter()
        .map(|row| row["photo_count"].as_i64().unwrap_or(0))
        .sum();
    assert_eq!(photos, 2);

    Ok(())
}

#[laravel::test]
async fn trip_filters_and_widget_use_vietnam_day_at_two_am(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    app.travel_to(at("2026-12-26T02:00:00+07:00"));
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let vehicle = active_vehicle("29H-30015").await?;
    let driver = active_driver("Lái xe lọc").await?;
    let order_a = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
    let order_b = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
    let order_c = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
    let running = create!(Trip::factory() {
        order: &order_a,
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Started,
        started_at: Some(at("2026-12-26T00:30:00+07:00")),
        created_by: Some(admin.id),
    })
    .await?;
    let completed = create!(Trip::factory() {
        order: &order_b,
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Completed,
        started_at: Some(at("2026-12-26T01:00:00+07:00")),
        delivered_at: Some(at("2026-12-26T01:30:00+07:00")),
        completed_at: Some(at("2026-12-26T01:30:00+07:00")),
        created_by: Some(admin.id),
    })
    .await?;
    let previous_day = create!(Trip::factory() {
        order: &order_c,
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Completed,
        started_at: Some(at("2026-12-25T23:30:00+07:00")),
        delivered_at: Some(at("2026-12-26T00:10:00+07:00")),
        completed_at: Some(at("2026-12-26T00:10:00+07:00")),
        created_by: Some(admin.id),
    })
    .await?;

    let page = app
        .halogen()
        .filter_named("started_at", "2026-12-26..2026-12-26")
        .index::<TripResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    page.assert_widget_visible::<TripStatsOverviewWidget>();
    page.resource::<TripResource>()
        .assert_can_see_table_records([running.id, completed.id])
        .assert_can_not_see_table_records([previous_day.id]);
    let data = serde_json::to_value(page.widget_data::<TripStatsOverviewWidget>().await)?;
    assert_eq!(stat_value(&data, "Tổng chuyến"), json!(2));
    assert_eq!(stat_value(&data, "Đang chạy"), json!(1));
    assert_eq!(stat_value(&data, "Hoàn thành"), json!(1));
    assert_eq!(stat_value(&data, "Chờ chạy"), json!(0));

    let pending_order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
    let pending = create!(Trip::factory() {
        order: &pending_order,
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Pending,
        created_by: Some(admin.id),
    })
    .await?;
    let pending_tab = app
        .get("/admin/trips?tab=pending")
        .acting_as(&admin)
        .await
        .assert_halogen();
    pending_tab
        .resource::<TripResource>()
        .assert_can_see_table_records([pending.id])
        .assert_can_not_see_table_records([running.id, completed.id]);

    Ok(())
}

#[laravel::test]
async fn trip_table_shows_operational_columns_and_hides_realtime_gps_when_completed(
    app: Application,
) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let vehicle = create!(Vehicle::factory() {
        plate_number: "29H-30015",
        ownership: VehicleOwnership::Company,
        load_capacity: Some(dec("8")),
        odometer_km: Some(dec("1000")),
    })
    .await?;
    let driver = active_driver("Nguyễn Mạnh Linh").await?;
    create!(VehiclePosition::factory() {
        vehicle: &vehicle,
        speed: Some(dec("35.5")),
        address: Some("Cầu Giấy, Hà Nội".to_owned()),
    })
    .await?;

    let order_a = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
    let running = create!(Trip::factory() {
        order: &order_a,
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Started,
        sent_at: Some(at("2026-12-26T08:00:00+07:00")),
        started_at: Some(at("2026-12-26T08:05:00+07:00")),
        created_by: Some(admin.id),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &running,
        driver: &driver,
        sequence: 1_i16,
        start_km: Some(dec("1000")),
        end_km: Some(dec("1050")),
        loaded_km: dec("50"),
        started_at: Some(at("2026-12-26T08:05:00+07:00")),
        ended_at: Some(at("2026-12-26T09:05:00+07:00")),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &running,
        driver: &driver,
        sequence: 2_i16,
        start_km: Some(dec("1050")),
        end_km: Some(dec("1080")),
        loaded_km: dec("30"),
        started_at: Some(at("2026-12-26T09:05:00+07:00")),
        ended_at: Some(at("2026-12-26T10:05:00+07:00")),
    })
    .await?;
    create!(TripKmReport::factory() {
        trip: &running,
        driver: &driver,
        reported_km: dec("1020"),
        status: KmReportStatus::Pending,
    })
    .await?;

    let order_b = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
    let completed = create!(Trip::factory() {
        order: &order_b,
        vehicle: &vehicle,
        driver: &driver,
        status: TripStatus::Completed,
        sent_at: Some(at("2026-12-26T09:00:00+07:00")),
        delivered_at: Some(at("2026-12-26T09:30:00+07:00")),
        completed_at: Some(at("2026-12-26T09:30:00+07:00")),
        created_by: Some(admin.id),
    })
    .await?;

    let page = app
        .halogen()
        .index::<TripResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    page.resource::<TripResource>()
        .assert_table_column_exists(Trip::sent_at)
        .assert_computed_column_exists("vehicle_plate")
        .assert_computed_column_exists("status")
        .assert_computed_column_exists("departure")
        .assert_computed_column_exists("destination")
        .assert_computed_column_exists("driver_swap")
        .assert_computed_column_exists("total_km")
        .assert_computed_column_exists("km_report")
        .assert_computed_column_exists("speed")
        .assert_computed_column_exists("gps_location");

    let props = page.page().props.clone();
    let serialized = serde_json::to_string(&props)?;
    for expected in [
        "Giờ gửi lệnh",
        "BSX",
        "Trạng thái",
        "Điểm đi",
        "Điểm đến",
        "Đơn hàng",
        "Lái xe",
        "Đảo lái",
        "KM",
        "Báo sai Km",
        "Tốc độ",
        "Vị trí GPS",
    ] {
        assert!(serialized.contains(expected), "missing column label {expected}");
    }
    assert!(serialized.contains(&running.trip_code));
    assert!(serialized.contains("29H-30015"));
    assert!(serialized.contains("Nguyễn Mạnh Linh"));

    let rows = props["records"]["data"].as_array().expect("records.data array");
    let running_row = rows
        .iter()
        .find(|row| row["id"].as_u64() == Some(running.id))
        .expect("running trip row");
    assert_eq!(running_row["vehicle_plate"].as_str(), Some("29H-30015"));
    assert_eq!(running_row["status"].as_str(), Some("Đã bắt đầu"));
    assert_eq!(running_row["departure"].as_str(), Some("NCTS - Kho NCTS"));
    assert_eq!(running_row["destination"].as_str(), Some("KHA - Kho A"));
    assert_eq!(running_row["order_code"].as_str(), Some(order_a.order_code.as_str()));
    assert_eq!(running_row["driver_name"].as_str(), Some("Nguyễn Mạnh Linh"));
    assert_eq!(running_row["driver_swap"].as_str(), Some("Có"));
    assert_eq!(running_row["total_km"].as_str(), Some("80"));
    assert_eq!(running_row["km_report"].as_str(), Some("1020 km"));
    assert_eq!(running_row["speed"].as_str(), Some("35.5 km/h"));
    assert_eq!(running_row["gps_location"].as_str(), Some("Cầu Giấy, Hà Nội"));

    let completed_row = rows
        .iter()
        .find(|row| row["id"].as_u64() == Some(completed.id))
        .expect("completed trip row");
    assert_eq!(completed_row["speed"].as_str(), Some("—"));
    assert_eq!(completed_row["gps_location"].as_str(), Some("—"));

    Ok(())
}

#[laravel::test]
async fn viewer_role_gets_403_on_trip_operations(app: Application) -> laravel::Result<()> {
    let viewer = viewer().await?;
    let owner = create!(User::factory() { is_active: true }).await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let order = create_order(&owner, &area, &customer, &pickup, &delivery).await?;
    let vehicle = active_vehicle("29H-30016").await?;
    let driver = active_driver("Lái xe viewer").await?;
    let trip = started_trip(&owner, &order, &vehicle, &driver).await?;
    let workshop = location("Xưởng", "BDSC").await?;

    let page = app
        .halogen()
        .index::<TripResource>()
        .acting_as(&viewer)
        .await
        .assert_halogen();
    page.assert_record_action_hidden::<DriverSwapAction>(trip.id)
        .assert_record_action_hidden::<EditTripAction>(trip.id)
        .assert_record_action_hidden::<CancelRunningTrip>(trip.id)
        .assert_record_action_hidden::<ReassignDriverAction>(trip.id)
        .assert_record_action_hidden::<ReassignTransportAction>(trip.id)
        .assert_record_action_hidden::<HandoverTrip>(trip.id);

    app.halogen()
        .call_resource_action::<TripResource, CreateEmptyRunAction>(CreateEmptyRunInput {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            start_location_id: None,
            end_location_id: None,
            note: None,
        })
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .call_resource_action::<TripResource, CreateBdscTripAction>(CreateBdscTripInput {
            vehicle_id: vehicle.id,
            driver_id: None,
            destination_location_id: Some(workshop.id),
            planned_at: None,
            note: None,
            maintenance_types: vec!["maintenance".to_owned()],
            mode: "plan".to_owned(),
        })
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .call_action::<TripResource, DriverSwapAction>(
            trip.id,
            DriverSwapInput {
                from_driver_id: Some(driver.id),
                to_driver_id: driver.id,
                handover_km: dec("105000"),
                reason: "Đảo lái".to_owned(),
                note: None,
            },
        )
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .call_action::<TripResource, EditTripAction>(
            trip.id,
            EditTripInput {
                vehicle_id: None,
                driver_id: None,
                external_driver_name: None,
                planned_at: None,
                start_km: None,
                end_km: None,
                started_at: None,
                ended_at: None,
                note: Some("Không được sửa".to_owned()),
                checkpoints: Json(Vec::new()),
            },
        )
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .call_action::<TripResource, CancelRunningTrip>(
            trip.id,
            CancelRunningTripInput {
                km: dec("1040"),
                reason: "Không được hủy".to_owned(),
            },
        )
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .call_action::<TripResource, ReassignDriverAction>(
            trip.id,
            ReassignDriverActionInput {
                new_driver_id: driver.id,
                handover_km: None,
                reason: "Không được gán".to_owned(),
                create_return_trip: false,
                return_vehicle_id: None,
                start_location_id: None,
                end_location_id: None,
            },
        )
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .call_action::<TripResource, ReassignTransportAction>(
            trip.id,
            ReassignTransportActionInput {
                vehicle_id: vehicle.id,
                driver_id: Some(driver.id),
            },
        )
        .acting_as(&viewer)
        .await
        .assert_forbidden();

    let unchanged = Trip::query().find_or_fail(trip.id).await?;
    assert_eq!(unchanged.status, TripStatus::Started);
    assert_eq!(unchanged.note, None);
    assert_eq!(Trip::query().filter(Trip::created_by.eq(viewer.id)).count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn two_dispatchers_swapping_driver_simultaneously_only_one_wins(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let admin = User::factory().create().await?;
        let area = Area::factory().create().await?;
        let customer = Customer::factory().create().await?;
        let pickup = location("Kho NCTS", "NCTS").await?;
        let delivery = location("Kho A", "KHA").await?;
        let order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
        let vehicle = active_vehicle("29H-30017").await?;
        let driver_a = active_driver("Lái xe gốc").await?;
        let driver_b = active_driver("Lái xe B").await?;
        let driver_c = active_driver("Lái xe C").await?;
        let trip = started_trip(&admin, &order, &vehicle, &driver_a).await?;

        let outcome = overlap(
            async || {
                trips::driver_swap(
                    ActionDriverSwapInput {
                        trip_id: trip.id,
                        from_driver_id: Some(driver_a.id),
                        to_driver_id: driver_b.id,
                        handover_km: dec("105000"),
                        reason: "Đảo lái".to_owned(),
                        note: None,
                    },
                    &admin,
                )
                .await
            },
            async || {
                trips::driver_swap(
                    ActionDriverSwapInput {
                        trip_id: trip.id,
                        from_driver_id: Some(driver_a.id),
                        to_driver_id: driver_c.id,
                        handover_km: dec("105100"),
                        reason: "Đảo lái".to_owned(),
                        note: None,
                    },
                    &admin,
                )
                .await
            },
        )
        .await?;
        let error = outcome.expect_err("the second driver swap must fail");
        let actual = error
            .downcast_ref::<ReassignError>()
            .unwrap_or_else(|| panic!("expected ReassignError, got: {error:?}"));
        assert_eq!(*actual, ReassignError::DriverChanged);
        let updated = Trip::query().find_or_fail(trip.id).await?;
        assert_eq!(updated.driver_id, Some(driver_b.id));
        let swaps = TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.eq(trip.id))
            .filter(TripCheckpoint::checkpoint_type.eq(CheckpointType::DriverSwap))
            .count()
            .await?;
        assert_eq!(swaps, 1);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn trip_resource_uses_modal_simple_with_vietnamese_labels(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let page = app
        .halogen()
        .index::<TripResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let props = page.page().props.clone();
    assert_eq!(props["simple"], json!(true));
    assert_eq!(props["resource"]["modelLabel"], json!("Chuyến đi"));
    assert_eq!(props["resource"]["pluralModelLabel"], json!("Chuyến đi"));
    assert_eq!(props["canCreate"], json!(false));
    Ok(())
}

#[laravel::test]
async fn trip_record_actions_follow_status_visibility_matrix(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let mut trips = Vec::new();
    for (index, status) in [
        TripStatus::Pending,
        TripStatus::Started,
        TripStatus::Delivering,
        TripStatus::Delivered,
        TripStatus::Handover,
        TripStatus::Completed,
        TripStatus::Cancelled,
    ]
    .into_iter()
    .enumerate()
    {
        let vehicle = active_vehicle(&format!("29H-31{index:03}")).await?;
        let driver = active_driver(&format!("Lái xe ma trận {index}")).await?;
        let order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
        let delivered_at =
            matches!(status, TripStatus::Delivered | TripStatus::Completed).then_some(at("2026-12-26T10:00:00+07:00"));
        trips.push(trip_with_status(&admin, &order, &vehicle, &driver, status, delivered_at).await?);
    }
    let [pending, started, delivering, delivered, handover, completed, cancelled] =
        <[Trip; 7]>::try_from(trips).expect("seven status trips");

    let report_vehicle = active_vehicle("29H-32001").await?;
    let report_driver = active_driver("Lái xe báo cáo ma trận").await?;
    let report_order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
    let pending_report_trip = trip_with_status(
        &admin,
        &report_order,
        &report_vehicle,
        &report_driver,
        TripStatus::Completed,
        Some(at("2026-12-26T10:00:00+07:00")),
    )
    .await?;
    create!(TripKmReport::factory() {
        trip: &pending_report_trip,
        driver: &report_driver,
        reported_km: dec("1010"),
        status: KmReportStatus::Pending,
    })
    .await?;

    let resolved_vehicle = active_vehicle("29H-32002").await?;
    let resolved_driver = active_driver("Lái xe đã xử lý ma trận").await?;
    let resolved_order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
    let resolved_report_trip = trip_with_status(
        &admin,
        &resolved_order,
        &resolved_vehicle,
        &resolved_driver,
        TripStatus::Started,
        None,
    )
    .await?;
    create!(TripKmReport::factory() {
        trip: &resolved_report_trip,
        driver: &resolved_driver,
        reported_km: dec("1010"),
        status: KmReportStatus::Resolved,
    })
    .await?;

    let photo_vehicle = active_vehicle("29H-32003").await?;
    let photo_driver = active_driver("Lái xe ảnh ma trận").await?;
    let photo_order = create_order(&admin, &area, &customer, &pickup, &delivery).await?;
    let photo_trip = trip_with_status(
        &admin,
        &photo_order,
        &photo_vehicle,
        &photo_driver,
        TripStatus::Started,
        None,
    )
    .await?;
    let checkpoint = create!(TripCheckpoint::factory() {
        trip: &photo_trip,
        checkpoint_type: CheckpointType::Started,
        occurred_at: at("2026-12-26T08:00:00+07:00"),
        km_reading: Some(dec("1000")),
    })
    .await?;
    create!(TripPhoto::factory() {
        trip_checkpoint: &checkpoint,
        photo_path: "trips/matrix-photo.jpg".to_owned(),
    })
    .await?;

    let page = app
        .halogen()
        .index::<TripResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();

    page.assert_record_action_visible::<ReassignTransportAction>(pending.id)
        .assert_record_action_visible::<CancelRunningTrip>(pending.id)
        .assert_record_action_visible::<CopyTransportInfoAction>(pending.id)
        .assert_record_action_hidden::<DriverSwapAction>(pending.id)
        .assert_record_action_hidden::<ReassignDriverAction>(pending.id)
        .assert_record_action_hidden::<HandoverTrip>(pending.id)
        .assert_record_action_hidden::<ResolveTripKmReport>(pending.id)
        .assert_record_action_hidden::<DownloadTripPhotos>(pending.id);

    for trip_id in [started.id, delivering.id] {
        page.assert_record_action_visible::<DriverSwapAction>(trip_id)
            .assert_record_action_visible::<HandoverTrip>(trip_id)
            .assert_record_action_visible::<CancelRunningTrip>(trip_id)
            .assert_record_action_visible::<CopyTransportInfoAction>(trip_id)
            .assert_record_action_hidden::<ReassignTransportAction>(trip_id)
            .assert_record_action_hidden::<ReassignDriverAction>(trip_id)
            .assert_record_action_hidden::<ResolveTripKmReport>(trip_id)
            .assert_record_action_hidden::<DownloadTripPhotos>(trip_id);
    }

    page.assert_record_action_visible::<CancelRunningTrip>(delivered.id)
        .assert_record_action_visible::<CopyTransportInfoAction>(delivered.id)
        .assert_record_action_hidden::<DriverSwapAction>(delivered.id)
        .assert_record_action_hidden::<HandoverTrip>(delivered.id)
        .assert_record_action_hidden::<ReassignTransportAction>(delivered.id)
        .assert_record_action_hidden::<ReassignDriverAction>(delivered.id)
        .assert_record_action_hidden::<ResolveTripKmReport>(delivered.id)
        .assert_record_action_hidden::<DownloadTripPhotos>(delivered.id);

    page.assert_record_action_visible::<ReassignDriverAction>(handover.id)
        .assert_record_action_visible::<CancelRunningTrip>(handover.id)
        .assert_record_action_visible::<CopyTransportInfoAction>(handover.id)
        .assert_record_action_hidden::<DriverSwapAction>(handover.id)
        .assert_record_action_hidden::<HandoverTrip>(handover.id)
        .assert_record_action_hidden::<ReassignTransportAction>(handover.id)
        .assert_record_action_hidden::<ResolveTripKmReport>(handover.id)
        .assert_record_action_hidden::<DownloadTripPhotos>(handover.id);

    for trip_id in [completed.id, cancelled.id] {
        page.assert_record_action_hidden::<CancelRunningTrip>(trip_id)
            .assert_record_action_hidden::<DriverSwapAction>(trip_id)
            .assert_record_action_hidden::<HandoverTrip>(trip_id)
            .assert_record_action_hidden::<ReassignTransportAction>(trip_id)
            .assert_record_action_hidden::<ReassignDriverAction>(trip_id)
            .assert_record_action_hidden::<ResolveTripKmReport>(trip_id)
            .assert_record_action_hidden::<DownloadTripPhotos>(trip_id)
            .assert_record_action_visible::<CopyTransportInfoAction>(trip_id);
    }

    page.assert_record_action_visible::<ResolveTripKmReport>(pending_report_trip.id)
        .assert_record_action_hidden::<DownloadTripPhotos>(pending_report_trip.id);
    page.assert_record_action_hidden::<ResolveTripKmReport>(resolved_report_trip.id);
    page.assert_record_action_visible::<DownloadTripPhotos>(photo_trip.id);

    Ok(())
}
