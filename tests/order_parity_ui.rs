use app::actions::orders::{self, Assignment, DispatchError, NewOrder, NewStop};
use app::actions::roles;
use app::admin::resources::{
    AssignTransportAction, AssignTransportInput, BulkSendOrderAction, CancelOrderAction, CancelOrderInput,
    CopyOrderTransportInfoAction, CreateBulkOrdersAction, CreateBulkOrdersInput, CreateOrderHhhkAction,
    CreateOrderHnAction, CreateOrderInput, CreateReturnTripAction, DeleteDraftOrder, ExportOrdersExcelAction,
    ExportOrdersInput, OrderDeliveryStopRow, OrderInput, OrderResource, OrderStatsOverviewWidget, SendOrderAction,
    UnsendOrderAction,
};
use app::models::{
    Area, CargoType, Customer, Driver, Location, Order, OrderType, Permission, Role, RouteStop, Trip, TripStatus, User,
    Vehicle, VehicleOwnership,
};
use app::seeders;
use app::testing::{on_own_database, overlap};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use serde_json::{Value, json};

fn at(text: &str) -> Timestamp {
    text.parse().expect("valid timestamp")
}

fn dec(text: &str) -> Decimal {
    text.parse().expect("valid decimal")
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
        name: "Chỉ xem đơn hàng",
    })
    .await?;
    let permissions = Permission::query()
        .filter(Permission::name.is_in(["ViewAny:Order", "View:Order"]))
        .get()
        .await?;
    let permission_ids = permissions.iter().map(|permission| permission.id).collect::<Vec<_>>();
    roles::sync_permissions(role.id, &permission_ids).await?;
    let user = create!(User::factory() { is_active: true }).await?;
    roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(user)
}

async fn active_driver() -> laravel::Result<Driver> {
    let user = create!(User::factory() {
        name: "Lái xe Test",
        is_active: true,
    })
    .await?;
    create!(Driver::factory() { user: &user }).await
}

async fn active_vehicle(plate: &str) -> laravel::Result<Vehicle> {
    create!(Vehicle::factory() {
        plate_number: plate,
        ownership: VehicleOwnership::Company,
    })
    .await
}

async fn location(name: &str, code: &str) -> laravel::Result<Location> {
    create!(Location::factory() { name: name, code: Some(code) }).await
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

fn create_input(area: &Area, customer: &Customer, pickup: &Location, deliveries: &[&Location]) -> CreateOrderInput {
    CreateOrderInput {
        area_id: area.id,
        customer_id: customer.id,
        pickup_location_id: pickup.id,
        planned_loading_at: at("2026-12-26T09:00:00+07:00"),
        cargo_name: Some("Hàng test".to_owned()),
        cargo_type: "GCR".to_owned(),
        total_packages: Some(10),
        total_weight: Some(dec("1200")),
        chargeable_weight: None,
        is_return_load: false,
        rate_type: Some("Theo chuyến".to_owned()),
        pallet_count: Some(2),
        notes: Some("Ghi chú test".to_owned()),
        delivery_location_ids: deliveries.iter().map(|location| location.id).collect(),
        vehicle_id: None,
        driver_id: None,
    }
}

async fn create_draft(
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
            cargo_name: Some("Hàng nháp".to_owned()),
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

async fn create_order_with_trip(
    creator: &User,
    area: &Area,
    customer: &Customer,
    pickup: &Location,
    delivery: &Location,
    status: TripStatus,
    sent: bool,
) -> laravel::Result<Order> {
    let order = create_draft(creator, area, customer, pickup, delivery).await?;
    let sent_at = sent.then_some(at("2026-12-26T08:00:00+07:00"));
    let delivered_at =
        matches!(status, TripStatus::Delivered | TripStatus::Completed).then_some(at("2026-12-26T10:00:00+07:00"));
    create!(Trip::factory() {
        order: &order,
        status: status,
        sent_at: sent_at,
        delivered_at: delivered_at,
    })
    .await?;
    Ok(order)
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
async fn creating_hhhk_order_with_vehicle_assigns_trip_and_delivery_stops(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = create!(Area::factory() { code: "NBA", name: "Nội Bài" }).await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery_a = location("Kho A", "KHA").await?;
    let delivery_b = location("Kho B", "KHB").await?;
    let vehicle = active_vehicle("29H-10001").await?;
    let driver = active_driver().await?;

    let mut input = create_input(&area, &customer, &pickup, &[&delivery_a, &delivery_b]);
    input.vehicle_id = Some(vehicle.id);
    input.driver_id = Some(driver.id);

    app.halogen()
        .call_resource_action::<OrderResource, CreateOrderHhhkAction>(input)
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen();

    let created = Order::query()
        .with((Order::trip, Order::stops))
        .filter(Order::created_by.eq(admin.id))
        .first_or_fail()
        .await?;
    assert_eq!(created.order_type, OrderType::Hhhk);
    assert_eq!(created.planned_loading_at, Some(at("2026-12-26T09:00:00+07:00")));
    assert_eq!(created.cargo_name, None);
    let pickups = created
        .stops
        .iter()
        .filter(|stop| stop.kind == app::models::StopKind::Pickup)
        .count();
    let deliveries = created
        .stops
        .iter()
        .filter(|stop| stop.kind == app::models::StopKind::Delivery)
        .count();
    assert_eq!(pickups, 1);
    assert_eq!(deliveries, 2);
    let trip = created.trip.as_ref().expect("trip assigned");
    assert_eq!(trip.vehicle_id, vehicle.id);
    assert_eq!(trip.driver_id, Some(driver.id));
    assert_eq!(trip.status, TripStatus::Pending);
    assert!(trip.sent_at.is_none());

    Ok(())
}

#[laravel::test]
async fn creating_external_order_requires_and_stores_chargeable_weight(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = create!(Area::factory() { code: "PROVINCE", name: "Tỉnh" }).await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho HN", "KHO").await?;
    let delivery = location("Kho Tỉnh", "KHT").await?;

    let mut input = create_input(&area, &customer, &pickup, &[&delivery]);
    input.chargeable_weight = Some(dec("10"));
    app.halogen()
        .call_resource_action::<OrderResource, CreateOrderHnAction>(input)
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen();

    let created = Order::query()
        .with(Order::trip)
        .filter(Order::created_by.eq(admin.id))
        .first_or_fail()
        .await?;
    assert_eq!(created.order_type, OrderType::External);
    assert_eq!(created.chargeable_weight, Some(dec("10")));
    assert!(created.trip.is_none());

    Ok(())
}

#[laravel::test]
async fn creating_bulk_orders_creates_three_atomic_orders_with_distinct_codes(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = create!(Area::factory() { code: "NBA", name: "Nội Bài" }).await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;

    let input = CreateBulkOrdersInput {
        count: 3,
        area_id: area.id,
        customer_id: customer.id,
        pickup_location_id: pickup.id,
        planned_loading_at: at("2026-12-26T09:00:00+07:00"),
        cargo_name: Some("Hàng loạt".to_owned()),
        cargo_type: "GCR".to_owned(),
        total_packages: Some(3),
        total_weight: Some(dec("300")),
        chargeable_weight: None,
        notes: None,
        delivery_location_ids: vec![delivery.id],
    };
    app.halogen()
        .call_resource_action::<OrderResource, CreateBulkOrdersAction>(input)
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen();

    let created = Order::query()
        .filter(Order::created_by.eq(admin.id))
        .order_by(Order::id.asc())
        .get()
        .await?;
    assert_eq!(created.len(), 3);
    let codes = created.iter().map(|order| order.order_code.clone()).collect::<Vec<_>>();
    let unique = codes.iter().collect::<std::collections::HashSet<_>>();
    assert_eq!(unique.len(), 3);
    assert!(created.windows(2).all(|pair| pair[0].id < pair[1].id));
    let mut sorted_codes = codes.clone();
    sorted_codes.sort();
    assert_eq!(codes, sorted_codes);

    let invalid = CreateBulkOrdersInput {
        count: 0,
        area_id: area.id,
        customer_id: customer.id,
        pickup_location_id: pickup.id,
        planned_loading_at: at("2026-12-26T09:00:00+07:00"),
        cargo_name: None,
        cargo_type: "GCR".to_owned(),
        total_packages: None,
        total_weight: None,
        chargeable_weight: None,
        notes: None,
        delivery_location_ids: vec![delivery.id],
    };
    app.halogen()
        .call_resource_action::<OrderResource, CreateBulkOrdersAction>(invalid)
        .acting_as(&admin)
        .await
        .assert_unprocessable();
    assert_eq!(Order::query().filter(Order::created_by.eq(admin.id)).count().await?, 3);

    Ok(())
}

#[laravel::test]
async fn creating_return_order_reverses_pickup_and_delivery_stops(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let source = create_draft(&admin, &area, &customer, &pickup, &delivery).await?;
    create!(Trip::factory() {
        order: &source,
        status: TripStatus::Completed,
        delivered_at: Some(at("2026-12-26T10:00:00+07:00")),
        completed_at: Some(at("2026-12-26T10:00:00+07:00")),
    })
    .await?;

    app.halogen()
        .call_action::<OrderResource, CreateReturnTripAction>(source.id, ())
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen();

    let created = Order::query()
        .with(Order::stops)
        .filter(Order::is_return_load.eq(true))
        .first_or_fail()
        .await?;
    assert_ne!(created.id, source.id);
    assert!(
        created
            .cargo_name
            .as_deref()
            .unwrap_or_default()
            .starts_with("Quay đầu:")
    );
    assert!(
        created
            .notes
            .as_deref()
            .unwrap_or_default()
            .contains(&source.order_code)
    );
    let pickup_stop = created
        .stops
        .iter()
        .find(|stop| stop.kind == app::models::StopKind::Pickup)
        .expect("pickup stop");
    let delivery_stop = created
        .stops
        .iter()
        .find(|stop| stop.kind == app::models::StopKind::Delivery)
        .expect("delivery stop");
    assert_eq!(pickup_stop.location_id, Some(delivery.id));
    assert_eq!(delivery_stop.location_id, Some(pickup.id));

    Ok(())
}

#[test]
fn order_edit_form_exposes_delivery_stop_table_and_saves_transport_fields() {
    run_large_test(
        "order_edit_form_exposes_delivery_stop_table_and_saves_transport_fields",
        async |app| {
            let admin = admin().await?;
            let area = Area::factory().create().await?;
            let customer = Customer::factory().create().await?;
            let pickup = location("Kho NCTS", "NCTS").await?;
            let delivery_a = location("Kho A", "KHA").await?;
            let delivery_b = location("Kho B", "KHB").await?;
            let order = create_draft(&admin, &area, &customer, &pickup, &delivery_a).await?;
            let vehicle = active_vehicle("29H-20002").await?;
            let driver = active_driver().await?;

            let page = app
                .halogen()
                .index::<OrderResource>()
                .acting_as(&admin)
                .await
                .assert_halogen();
            let resource = page.resource::<OrderResource>();
            let repeater = resource.form_field(OrderInput::DELIVERY_STOPS);
            assert_eq!(repeater["component"], json!("Repeater"));
            assert_eq!(repeater["compact"], json!(true));
            assert_eq!(repeater["addActionLabel"], json!("Thêm điểm giao hàng"));
            assert!(
                repeater["table"]
                    .as_array()
                    .expect("delivery stops table")
                    .iter()
                    .any(|column| column["label"] == json!("Điểm giao hàng"))
            );
            resource
                .assert_form_field_exists(Order::chargeable_weight)
                .assert_form_field_exists(OrderInput::BILL_OF_LADING_NO)
                .assert_form_field_exists(OrderInput::VEHICLE_ID)
                .assert_form_field_exists(OrderInput::DRIVER_ID)
                .assert_form_field_exists(OrderInput::EXTRA_PICKUP_LOCATION_ID);

            app.halogen()
                .update::<OrderResource>(
                    order.id,
                    FormData::new()
                        .set(Order::order_type, OrderType::Hhhk)
                        .set(Order::area_id, area.id)
                        .set(Order::customer_id, customer.id)
                        .set(Order::planned_loading_at, Some(at("2026-12-27T09:00:00+07:00")))
                        .set(Order::cargo_name, Some("Hàng sửa".to_owned()))
                        .set(Order::cargo_type, CargoType::Gcr)
                        .set(Order::total_packages, Some(8))
                        .set(Order::total_weight, Some(dec("800")))
                        .set(Order::chargeable_weight, Some(dec("5")))
                        .set(Order::is_return_load, false)
                        .set(OrderInput::BILL_OF_LADING_NO, Some("BOL-001".to_owned()))
                        .set(Order::pallet_count, Some(2))
                        .set(Order::notes, Some("Ghi chú sửa".to_owned()))
                        .set(
                            OrderInput::DELIVERY_STOPS,
                            vec![
                                OrderDeliveryStopRow {
                                    id: None,
                                    location_id: Some(delivery_a.id),
                                    address: None,
                                },
                                OrderDeliveryStopRow {
                                    id: None,
                                    location_id: Some(delivery_b.id),
                                    address: Some("Cổng 2".to_owned()),
                                },
                            ],
                        )
                        .set(OrderInput::VEHICLE_ID, Some(vehicle.id))
                        .set(OrderInput::DRIVER_ID, Some(driver.id))
                        .set(OrderInput::EXTRA_PICKUP_LOCATION_ID, Some(pickup.id)),
                )
                .acting_as(&admin)
                .follow_redirects()
                .await
                .assert_halogen()
                .assert_notified(Status::Success, "Đã cập nhật đơn hàng");

            let saved = Order::query()
                .with((Order::trip, Order::stops))
                .find_or_fail(order.id)
                .await?;
            assert_eq!(saved.bill_number.as_deref(), Some("BOL-001"));
            assert_eq!(saved.chargeable_weight, Some(dec("5")));
            assert_eq!(saved.notes.as_deref(), Some("Ghi chú sửa"));
            let delivery_stops = saved
                .stops
                .iter()
                .filter(|stop| stop.kind == app::models::StopKind::Delivery)
                .collect::<Vec<_>>();
            assert_eq!(delivery_stops.len(), 2);
            assert!(
                delivery_stops
                    .iter()
                    .any(|stop| stop.location_id == Some(delivery_a.id))
            );
            assert!(
                delivery_stops
                    .iter()
                    .any(|stop| stop.location_id == Some(delivery_b.id) && stop.address.as_deref() == Some("Cổng 2"))
            );
            let trip = saved.trip.as_ref().expect("assigned trip");
            assert_eq!(trip.vehicle_id, vehicle.id);
            assert_eq!(trip.driver_id, Some(driver.id));

            let edit = app
                .halogen()
                .edit::<OrderResource>(order.id)
                .acting_as(&admin)
                .await
                .assert_halogen();
            let submitted = edit.resource::<OrderResource>().submitted();
            let filled_stops = submitted
                .get(OrderInput::DELIVERY_STOPS)
                .map(|json| json.0)
                .expect("delivery stops hydrated");
            assert_eq!(filled_stops.len(), 2);
            assert_eq!(submitted.get(OrderInput::VEHICLE_ID).flatten(), Some(vehicle.id));
            assert_eq!(submitted.get(OrderInput::DRIVER_ID).flatten(), Some(driver.id));
            assert_eq!(
                submitted.get(OrderInput::EXTRA_PICKUP_LOCATION_ID).flatten(),
                Some(pickup.id)
            );
            assert_eq!(
                submitted.get(OrderInput::BILL_OF_LADING_NO).flatten().as_deref(),
                Some("BOL-001")
            );

            let draft = create!(Order::factory() {
                chargeable_weight: Some(dec("7")),
            })
            .await?;
            let modal = app
                .halogen()
                .action_modal::<OrderResource, AssignTransportAction>(draft.id)
                .acting_as(&admin)
                .await
                .assert_action_modal();
            let fill = modal.fill.expect("assign transport fill");
            let fill_number = |value: &Value| {
                value
                    .as_f64()
                    .or_else(|| value.as_str().and_then(|text| text.parse::<f64>().ok()))
                    .unwrap_or_else(|| panic!("expected number, got {value}"))
            };
            assert_eq!(fill_number(&fill["chargeable_weight"]), 7.0);

            Ok(())
        },
    );
}

#[laravel::test]
async fn assigning_transport_with_assign_and_send_marks_trip_sent(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let order = create_draft(&admin, &area, &customer, &pickup, &delivery).await?;
    let vehicle = active_vehicle("29H-20002").await?;
    let driver = active_driver().await?;

    app.halogen()
        .call_action::<OrderResource, AssignTransportAction>(
            order.id,
            AssignTransportInput {
                vehicle_id: Some(vehicle.id),
                driver_id: Some(driver.id),
                chargeable_weight: None,
                pickup_location_id: None,
            },
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã gán xe và gửi lệnh chuyến.");

    let updated = Order::query().with(Order::trip).find_or_fail(order.id).await?;
    let trip = updated.trip.as_ref().expect("trip created");
    assert_eq!(trip.status, TripStatus::Pending);
    assert_eq!(trip.vehicle_id, vehicle.id);
    assert!(trip.sent_at.is_some());
    assert_eq!(updated.status(), app::models::OrderStatus::Sent);

    Ok(())
}

#[laravel::test]
async fn sending_and_unsending_an_order_updates_its_trip(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let order = create_draft(&admin, &area, &customer, &pickup, &delivery).await?;
    let vehicle = active_vehicle("29H-20003").await?;
    let driver = active_driver().await?;
    orders::assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &admin,
    )
    .await?;

    app.halogen()
        .call_action::<OrderResource, SendOrderAction>(order.id, ())
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen();
    let sent = Order::query().with(Order::trip).find_or_fail(order.id).await?;
    assert!(sent.trip.as_ref().and_then(|trip| trip.sent_at).is_some());

    app.halogen()
        .call_action::<OrderResource, UnsendOrderAction>(order.id, ())
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen();
    assert_eq!(Trip::query().filter(Trip::order_id.eq(order.id)).count().await?, 0);
    let recalled = Order::query().with(Order::trip).find_or_fail(order.id).await?;
    assert_eq!(recalled.status(), app::models::OrderStatus::Draft);

    Ok(())
}

#[laravel::test]
async fn bulk_send_action_sends_all_selected_assigned_orders(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let vehicle = active_vehicle("29H-20004").await?;
    let driver = active_driver().await?;
    let mut order_ids = Vec::new();
    for _ in 0..2 {
        let order = create_draft(&admin, &area, &customer, &pickup, &delivery).await?;
        orders::assign(
            order.id,
            Assignment {
                vehicle_id: vehicle.id,
                driver_id: Some(driver.id),
                chargeable_weight: None,
                pickup: None,
            },
            &admin,
        )
        .await?;
        order_ids.push(order.id);
    }

    app.halogen()
        .call_bulk_collection_action::<OrderResource, BulkSendOrderAction>(order_ids.clone(), ())
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã gửi lệnh cho 2 đơn hàng.");

    let sent_count = Trip::query()
        .filter(Trip::order_id.is_in(order_ids) & Trip::sent_at.is_not_null())
        .count()
        .await?;
    assert_eq!(sent_count, 2);
    Ok(())
}

#[laravel::test]
async fn cancelling_order_requires_reason_and_returns_422_when_blank(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let order = create_draft(&admin, &area, &customer, &pickup, &delivery).await?;

    app.halogen()
        .call_action::<OrderResource, CancelOrderAction>(
            order.id,
            CancelOrderInput {
                reason: "   ".to_owned(),
            },
        )
        .acting_as(&admin)
        .await
        .assert_unprocessable();
    let unchanged = Order::query().find_or_fail(order.id).await?;
    assert!(unchanged.cancelled_at.is_none());

    app.halogen()
        .call_action::<OrderResource, CancelOrderAction>(
            order.id,
            CancelOrderInput {
                reason: "Khách hủy đơn".to_owned(),
            },
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen();
    let cancelled = Order::query().find_or_fail(order.id).await?;
    assert!(cancelled.cancelled_at.is_some());
    assert_eq!(cancelled.cancel_reason.as_deref(), Some("Khách hủy đơn"));

    Ok(())
}

#[laravel::test]
async fn copying_transport_info_formats_vehicle_and_driver_details(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let order = create_draft(&admin, &area, &customer, &pickup, &delivery).await?;
    let vehicle = active_vehicle("29H-88888").await?;
    let driver = active_driver().await?;
    orders::assign(
        order.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &admin,
    )
    .await?;

    let info = orders::format_transport_info(order.id).await?;
    assert!(info.contains("29H-88888"));
    assert!(info.contains("Lái xe Test"));

    app.halogen()
        .call_action::<OrderResource, CopyOrderTransportInfoAction>(order.id, ())
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã copy thông tin");

    Ok(())
}

#[laravel::test]
async fn exporting_orders_excel_returns_filtered_workbook(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = create!(Area::factory() { code: "NBA", name: "Nội Bài" }).await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let target = create_draft(&admin, &area, &customer, &pickup, &delivery).await?;
    let _other = Order::factory().create().await?;

    let response = app
        .halogen()
        .call_resource_action::<OrderResource, ExportOrdersExcelAction>(ExportOrdersInput {
            date_from: Some(date(2026, 12, 26)),
            date_to: Some(date(2026, 12, 26)),
            order_type: Some("HHHK".to_owned()),
            status: Some("all".to_owned()),
            place: None,
            customer_id: None,
            search: None,
            show_mine_only: false,
        })
        .acting_as(&admin)
        .follow_redirects()
        .await;
    response.assert_ok().assert_download("don-hang.xlsx");
    assert!(response.bytes().starts_with(b"PK"));
    let _ = target;

    let route_response = app
        .get("/admin/orders/export?date_from=2026-12-26&date_to=2026-12-26&order_type=HHHK")
        .acting_as(&admin)
        .await;
    route_response.assert_ok().assert_download("don-hang.xlsx");
    assert!(route_response.bytes().starts_with(b"PK"));

    Ok(())
}

#[laravel::test]
async fn order_filters_and_widgets_use_vietnam_day_and_mine_filter(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let other = create!(User::factory() { is_active: true }).await?;
    app.travel_to(at("2026-12-26T01:00:00+07:00"));

    let area = create!(Area::factory() { code: "NBA", name: "Nội Bài" }).await?;
    let customer = Customer::factory().create().await?;
    let target = create!(Order::factory() {
        order_type: OrderType::Hhhk,
        area: &area,
        customer: &customer,
        creator: &admin,
        planned_loading_at: Some(at("2026-12-26T00:30:00+07:00")),
    })
    .await?;
    let other_same_day = create!(Order::factory() {
        order_type: OrderType::Hhhk,
        area: &area,
        customer: &customer,
        creator: &other,
        planned_loading_at: Some(at("2026-12-26T09:00:00+07:00")),
    })
    .await?;
    let previous_day = create!(Order::factory() {
        order_type: OrderType::Hhhk,
        area: &area,
        customer: &customer,
        creator: &admin,
        planned_loading_at: Some(at("2026-12-25T23:30:00+07:00")),
    })
    .await?;

    let page = app
        .halogen()
        .filter_named("planned_loading_at", "2026-12-26..2026-12-26")
        .index::<OrderResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    page.assert_widget_visible::<OrderStatsOverviewWidget>();
    let header_widgets = page.page().props["headerWidgets"]
        .as_array()
        .expect("headerWidgets array");
    assert_eq!(header_widgets.len(), 1);
    page.resource::<OrderResource>()
        .assert_can_see_table_records([target.id, other_same_day.id])
        .assert_can_not_see_table_records([previous_day.id]);
    let stats = serde_json::to_value(page.widget_data::<OrderStatsOverviewWidget>().await)?;
    assert_eq!(stat_value(&stats, "Tổng đơn"), json!(2));
    assert_eq!(stat_value(&stats, "Chờ điều phối"), json!(2));
    assert_eq!(stats["stats"].as_array().map(Vec::len), Some(4));

    let filtered = app
        .halogen()
        .filter_named("order_type", "HHHK")
        .filter_named("area_id", area.id)
        .filter_named("mine", true)
        .index::<OrderResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    filtered
        .resource::<OrderResource>()
        .assert_can_see_table_records([target.id, previous_day.id])
        .assert_can_not_see_table_records([other_same_day.id]);
    let filtered_stats = serde_json::to_value(filtered.widget_data::<OrderStatsOverviewWidget>().await)?;
    assert_eq!(stat_value(&filtered_stats, "Tổng đơn"), json!(2));
    assert_eq!(stat_value(&filtered_stats, "Chờ điều phối"), json!(2));

    Ok(())
}

#[laravel::test]
async fn order_table_shows_real_vehicle_driver_route_and_missing_chargeable_weight(
    app: Application,
) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let vehicle = active_vehicle("20C05328").await?;
    let driver_user = create!(User::factory() {
        name: "Nguyễn Mạnh Linh",
        is_active: true,
    })
    .await?;
    let driver = create!(Driver::factory() { user: &driver_user }).await?;

    let assigned = create_draft(&admin, &area, &customer, &pickup, &delivery).await?;
    orders::assign(
        assigned.id,
        Assignment {
            vehicle_id: vehicle.id,
            driver_id: Some(driver.id),
            chargeable_weight: None,
            pickup: None,
        },
        &admin,
    )
    .await?;
    let external = create!(Order::factory() {
        order_type: OrderType::External,
        area: &area,
        customer: &customer,
        creator: &admin,
        cargo_name: Some("Hàng ngoài".to_owned()),
        total_packages: Some(7),
        total_weight: Some(dec("700")),
        chargeable_weight: None,
        is_return_load: true,
        notes: Some("Ghi chú ngoài".to_owned()),
    })
    .await?;
    for (kind, stop_location) in [
        (app::models::StopKind::Pickup, &pickup),
        (app::models::StopKind::Delivery, &delivery),
    ] {
        create!(RouteStop::factory() {
            order: &external,
            kind: kind,
            location: stop_location,
            address: None::<String>,
        })
        .await?;
    }

    let page = app
        .halogen()
        .index::<OrderResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    page.resource::<OrderResource>()
        .assert_table_column_exists(Order::order_code)
        .assert_table_column_exists(Order::planned_loading_at)
        .assert_table_column_exists(Order::notes)
        .assert_table_column_exists(Order::is_return_load)
        .assert_table_column_exists(Order::created_at)
        .assert_computed_column_exists("status")
        .assert_computed_column_exists("vehicle_driver")
        .assert_computed_column_exists("route")
        .assert_computed_column_exists("chargeable_weight");

    let props = page.page().props.clone();
    let serialized = serde_json::to_string(&props)?;
    for expected in [
        "Phương tiện / Lái xe",
        "Hành trình",
        "Trọng tải tính cước",
        "Ghi chú",
        "Người tạo",
        "Số kiện / Trọng lượng",
    ] {
        assert!(serialized.contains(expected), "missing column label {expected}");
    }
    assert!(serialized.contains("20C05328"));
    assert!(serialized.contains("Nguyễn Mạnh Linh"));
    assert!(!serialized.contains("Xe #"));
    assert!(serialized.contains("NCTS - Kho NCTS → KHA - Kho A"));
    assert!(serialized.contains("Chưa nhập"));

    let rows = props["records"]["data"].as_array().expect("records.data array");
    let assigned_row = rows
        .iter()
        .find(|row| row["id"].as_u64() == Some(assigned.id))
        .expect("assigned order row");
    assert_eq!(
        assigned_row["vehicle_driver"].as_str(),
        Some("20C05328 / Nguyễn Mạnh Linh")
    );
    assert_eq!(assigned_row["route"].as_str(), Some("NCTS - Kho NCTS → KHA - Kho A"));
    let external_row = rows
        .iter()
        .find(|row| row["id"].as_u64() == Some(external.id))
        .expect("external order row");
    assert_eq!(external_row["chargeable_weight"].as_str(), Some("Chưa nhập"));

    Ok(())
}

#[laravel::test]
async fn order_stats_widget_counts_each_operational_status(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let _draft = create_draft(&admin, &area, &customer, &pickup, &delivery).await?;

    let assigned = create_draft(&admin, &area, &customer, &pickup, &delivery).await?;
    create!(Trip::factory() { order: &assigned }).await?;

    let sent = create_draft(&admin, &area, &customer, &pickup, &delivery).await?;
    create!(Trip::factory() {
        order: &sent,
        sent_at: Some(laravel::now().timestamp()),
    })
    .await?;

    let completed = create_draft(&admin, &area, &customer, &pickup, &delivery).await?;
    create!(Trip::factory() {
        order: &completed,
        status: TripStatus::Delivered,
        delivered_at: Some(laravel::now().timestamp()),
    })
    .await?;

    let page = app
        .halogen()
        .index::<OrderResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    page.assert_widget_visible::<OrderStatsOverviewWidget>();
    let stats = serde_json::to_value(page.widget_data::<OrderStatsOverviewWidget>().await)?;
    assert_eq!(stat_value(&stats, "Tổng đơn"), json!(4));
    assert_eq!(stat_value(&stats, "Chờ điều phối"), json!(1));
    assert_eq!(stat_value(&stats, "Đang vận chuyển"), json!(1));
    assert_eq!(stat_value(&stats, "Hoàn thành"), json!(1));

    Ok(())
}

#[laravel::test]
async fn viewer_role_gets_403_on_order_operations(app: Application) -> laravel::Result<()> {
    let viewer = viewer().await?;
    let owner = create!(User::factory() { is_active: true }).await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;
    let order = create_draft(&owner, &area, &customer, &pickup, &delivery).await?;
    let vehicle = active_vehicle("29H-99001").await?;
    let driver = active_driver().await?;

    let page = app
        .halogen()
        .index::<OrderResource>()
        .acting_as(&viewer)
        .await
        .assert_halogen();
    page.assert_record_action_hidden::<AssignTransportAction>(order.id)
        .assert_record_action_hidden::<SendOrderAction>(order.id)
        .assert_record_action_hidden::<DeleteDraftOrder>(order.id)
        .assert_record_action_hidden::<CancelOrderAction>(order.id)
        .assert_record_action_hidden::<CopyOrderTransportInfoAction>(order.id)
        .assert_record_action_hidden::<CreateReturnTripAction>(order.id)
        .assert_record_action_hidden::<UnsendOrderAction>(order.id);

    let mut input = create_input(&area, &customer, &pickup, &[&delivery]);
    input.vehicle_id = Some(vehicle.id);
    input.driver_id = Some(driver.id);
    app.halogen()
        .call_resource_action::<OrderResource, CreateOrderHhhkAction>(input.clone())
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .call_resource_action::<OrderResource, CreateOrderHnAction>(input.clone())
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .call_resource_action::<OrderResource, CreateBulkOrdersAction>(CreateBulkOrdersInput {
            count: 1,
            area_id: area.id,
            customer_id: customer.id,
            pickup_location_id: pickup.id,
            planned_loading_at: at("2026-12-26T09:00:00+07:00"),
            cargo_name: None,
            cargo_type: "GCR".to_owned(),
            total_packages: None,
            total_weight: None,
            chargeable_weight: None,
            notes: None,
            delivery_location_ids: vec![delivery.id],
        })
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .call_action::<OrderResource, AssignTransportAction>(
            order.id,
            AssignTransportInput {
                vehicle_id: Some(vehicle.id),
                driver_id: Some(driver.id),
                chargeable_weight: None,
                pickup_location_id: None,
            },
        )
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .call_action::<OrderResource, SendOrderAction>(order.id, ())
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .call_action::<OrderResource, CancelOrderAction>(
            order.id,
            CancelOrderInput {
                reason: "Lý do".to_owned(),
            },
        )
        .acting_as(&viewer)
        .await
        .assert_forbidden();

    let unchanged = Order::query().find_or_fail(order.id).await?;
    assert!(unchanged.cancelled_at.is_none());
    assert_eq!(Trip::query().filter(Trip::order_id.eq(order.id)).count().await?, 0);
    assert_eq!(Order::query().filter(Order::created_by.eq(viewer.id)).count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn two_dispatchers_sending_same_order_simultaneously_only_one_wins(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let creator = User::factory().create().await?;
        let area = Area::factory().create().await?;
        let customer = Customer::factory().create().await?;
        let pickup = location("Kho NCTS", "NCTS").await?;
        let delivery = location("Kho A", "KHA").await?;
        let order = create_draft(&creator, &area, &customer, &pickup, &delivery).await?;
        let vehicle = active_vehicle("29H-77001").await?;
        let driver = active_driver().await?;
        orders::assign(
            order.id,
            Assignment {
                vehicle_id: vehicle.id,
                driver_id: Some(driver.id),
                chargeable_weight: None,
                pickup: None,
            },
            &creator,
        )
        .await?;

        let outcome = overlap(
            async || orders::send(order.id).await,
            async || orders::send(order.id).await,
        )
        .await?;
        let error = outcome.expect_err("the second send must fail");
        let actual = error
            .downcast_ref::<DispatchError>()
            .unwrap_or_else(|| panic!("expected DispatchError, got: {error:?}"));
        assert_eq!(*actual, DispatchError::AlreadySent);
        let trip = Trip::query()
            .filter(Trip::order_id.eq(order.id))
            .first_or_fail()
            .await?;
        assert!(trip.sent_at.is_some());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn order_resource_uses_modal_simple_with_vietnamese_labels(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let page = app
        .halogen()
        .index::<OrderResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let props = page.page().props.clone();
    assert_eq!(props["simple"], json!(true));
    assert_eq!(props["resource"]["modelLabel"], json!("Đơn hàng"));
    assert_eq!(props["resource"]["pluralModelLabel"], json!("Đơn hàng"));
    assert_eq!(props["canCreate"], json!(false));

    let header_actions = props["headerActions"].as_array().expect("headerActions array");
    let action = |label: &str| {
        header_actions
            .iter()
            .find(|item| item["label"] == label)
            .unwrap_or_else(|| panic!("missing header action {label}: {header_actions:?}"))
    };
    let hhhk = serde_json::to_string(&action("Tạo đơn hàng không")["schema"])?;
    for expected in [
        "Khu vực",
        "Khách hàng",
        "Điểm nhận hàng",
        "Thời gian dự kiến đóng hàng",
        "Chuyến quay đầu",
        "Điểm giao hàng",
        "Số kiện",
        "Trọng lượng (tấn)",
        "Ghi chú",
        "Phương tiện",
        "Lái xe",
    ] {
        assert!(hhhk.contains(expected), "HHHK modal missing field {expected}");
    }
    for absent in [
        "Loại hàng",
        "Tên hàng hoá",
        "Tải trọng tính cước",
        "Loại hình tính cước",
        "Số pallet",
    ] {
        assert!(!hhhk.contains(absent), "HHHK modal should not include {absent}");
    }

    let hn = serde_json::to_string(&action("Tạo đơn hàng ngoài")["schema"])?;
    for expected in [
        "Khu vực",
        "Khách hàng",
        "Loại hàng",
        "Điểm nhận hàng",
        "Thời gian dự kiến đóng hàng",
        "Chuyến quay đầu",
        "Điểm giao hàng",
        "Tên hàng hoá",
        "Số kiện",
        "Trọng lượng (tấn)",
        "Tải trọng tính cước",
        "Loại hình tính cước",
        "Số pallet",
        "Ghi chú",
        "Phương tiện",
        "Lái xe",
        "1.25",
        "14",
    ] {
        assert!(hn.contains(expected), "HN modal missing field {expected}");
    }

    Ok(())
}

#[laravel::test]
async fn order_record_actions_follow_status_visibility_matrix(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let area = Area::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let pickup = location("Kho NCTS", "NCTS").await?;
    let delivery = location("Kho A", "KHA").await?;

    let draft = create_draft(&admin, &area, &customer, &pickup, &delivery).await?;
    let assigned =
        create_order_with_trip(&admin, &area, &customer, &pickup, &delivery, TripStatus::Pending, false).await?;
    let sent = create_order_with_trip(&admin, &area, &customer, &pickup, &delivery, TripStatus::Pending, true).await?;
    let sent_started =
        create_order_with_trip(&admin, &area, &customer, &pickup, &delivery, TripStatus::Started, true).await?;
    let in_transit = create_order_with_trip(
        &admin,
        &area,
        &customer,
        &pickup,
        &delivery,
        TripStatus::Delivering,
        true,
    )
    .await?;
    let handover =
        create_order_with_trip(&admin, &area, &customer, &pickup, &delivery, TripStatus::Handover, true).await?;
    let completed = create_order_with_trip(
        &admin,
        &area,
        &customer,
        &pickup,
        &delivery,
        TripStatus::Completed,
        false,
    )
    .await?;
    let cancelled_trip = create_order_with_trip(
        &admin,
        &area,
        &customer,
        &pickup,
        &delivery,
        TripStatus::Cancelled,
        false,
    )
    .await?;
    let cancelled_draft = create!(Order::factory() {
        area: &area,
        customer: &customer,
        creator: &admin,
        order_type: OrderType::Hhhk,
        cancelled_at: Some(at("2026-12-26T09:00:00+07:00")),
    })
    .await?;
    let completed_return = create!(Order::factory() {
        area: &area,
        customer: &customer,
        creator: &admin,
        order_type: OrderType::Hhhk,
        is_return_load: true,
    })
    .await?;
    create!(Trip::factory() {
        order: &completed_return,
        status: TripStatus::Completed,
        delivered_at: Some(at("2026-12-26T10:00:00+07:00")),
    })
    .await?;

    let page = app
        .halogen()
        .index::<OrderResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();

    page.assert_record_action_visible::<AssignTransportAction>(draft.id)
        .assert_record_action_visible::<DeleteDraftOrder>(draft.id)
        .assert_record_action_visible::<CancelOrderAction>(draft.id)
        .assert_record_action_hidden::<SendOrderAction>(draft.id)
        .assert_record_action_hidden::<UnsendOrderAction>(draft.id)
        .assert_record_action_hidden::<CreateReturnTripAction>(draft.id)
        .assert_record_action_hidden::<CopyOrderTransportInfoAction>(draft.id);

    page.assert_record_action_hidden::<AssignTransportAction>(assigned.id)
        .assert_record_action_visible::<SendOrderAction>(assigned.id)
        .assert_record_action_hidden::<UnsendOrderAction>(assigned.id)
        .assert_record_action_visible::<CancelOrderAction>(assigned.id)
        .assert_record_action_visible::<CopyOrderTransportInfoAction>(assigned.id)
        .assert_record_action_hidden::<CreateReturnTripAction>(assigned.id)
        .assert_record_action_hidden::<DeleteDraftOrder>(assigned.id);

    page.assert_record_action_hidden::<AssignTransportAction>(sent.id)
        .assert_record_action_hidden::<SendOrderAction>(sent.id)
        .assert_record_action_visible::<UnsendOrderAction>(sent.id)
        .assert_record_action_visible::<CancelOrderAction>(sent.id)
        .assert_record_action_visible::<CopyOrderTransportInfoAction>(sent.id)
        .assert_record_action_hidden::<CreateReturnTripAction>(sent.id)
        .assert_record_action_hidden::<DeleteDraftOrder>(sent.id);

    page.assert_record_action_hidden::<UnsendOrderAction>(sent_started.id)
        .assert_record_action_visible::<CancelOrderAction>(sent_started.id)
        .assert_record_action_visible::<CopyOrderTransportInfoAction>(sent_started.id);

    for order_id in [in_transit.id, handover.id] {
        page.assert_record_action_hidden::<AssignTransportAction>(order_id)
            .assert_record_action_hidden::<SendOrderAction>(order_id)
            .assert_record_action_hidden::<UnsendOrderAction>(order_id)
            .assert_record_action_hidden::<DeleteDraftOrder>(order_id)
            .assert_record_action_hidden::<CreateReturnTripAction>(order_id)
            .assert_record_action_visible::<CancelOrderAction>(order_id)
            .assert_record_action_visible::<CopyOrderTransportInfoAction>(order_id);
    }

    page.assert_record_action_visible::<CreateReturnTripAction>(completed.id)
        .assert_record_action_visible::<CopyOrderTransportInfoAction>(completed.id)
        .assert_record_action_hidden::<AssignTransportAction>(completed.id)
        .assert_record_action_hidden::<SendOrderAction>(completed.id)
        .assert_record_action_hidden::<UnsendOrderAction>(completed.id)
        .assert_record_action_hidden::<DeleteDraftOrder>(completed.id)
        .assert_record_action_hidden::<CancelOrderAction>(completed.id);

    page.assert_record_action_hidden::<CreateReturnTripAction>(completed_return.id)
        .assert_record_action_visible::<CopyOrderTransportInfoAction>(completed_return.id)
        .assert_record_action_hidden::<CancelOrderAction>(completed_return.id);

    page.assert_record_action_hidden::<AssignTransportAction>(cancelled_trip.id)
        .assert_record_action_hidden::<SendOrderAction>(cancelled_trip.id)
        .assert_record_action_hidden::<UnsendOrderAction>(cancelled_trip.id)
        .assert_record_action_hidden::<DeleteDraftOrder>(cancelled_trip.id)
        .assert_record_action_hidden::<CreateReturnTripAction>(cancelled_trip.id)
        .assert_record_action_hidden::<CancelOrderAction>(cancelled_trip.id)
        .assert_record_action_visible::<CopyOrderTransportInfoAction>(cancelled_trip.id);

    page.assert_record_action_hidden::<AssignTransportAction>(cancelled_draft.id)
        .assert_record_action_hidden::<SendOrderAction>(cancelled_draft.id)
        .assert_record_action_hidden::<UnsendOrderAction>(cancelled_draft.id)
        .assert_record_action_hidden::<DeleteDraftOrder>(cancelled_draft.id)
        .assert_record_action_hidden::<CreateReturnTripAction>(cancelled_draft.id)
        .assert_record_action_hidden::<CancelOrderAction>(cancelled_draft.id)
        .assert_record_action_hidden::<CopyOrderTransportInfoAction>(cancelled_draft.id);

    Ok(())
}
