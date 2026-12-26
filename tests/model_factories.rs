use app::models::{
    ActivityLog, Area, CargoType, CheckpointType, Customer, CustomerLocation, Document, DocumentType, Driver,
    DriverShift, FeeCalcMethod, FeeRate, FeeRatePlace, FeeType, FreightRate, FreightRateTier, GeoCheckStatus,
    GeofenceType, HandoverReason, KmReportStatus, LicenseClass, Location, LocationMatchMode, LocationType,
    MaintenanceJobType, MaintenancePriority, MaintenanceStatus, Notification, Order, OrderType, OvertimeRegistration,
    OvertimeStatus, Permission, PersonalAccessToken, PositionSource, PricingMethod, Role, RouteStop, RouteTravelTime,
    SettlementItemKind, ShiftType, ShiftVehicle, StopKind, Trip, TripCharge, TripChargeFee, TripChargeNote,
    TripChargeWait, TripCheckpoint, TripKind, TripKmReport, TripLeg, TripPhoto, TripSettlement, TripSettlementItem,
    TripStatus, User, Vehicle, VehicleAvailability, VehicleGpsLog, VehicleKmCycle, VehicleMaintenanceJob, VehicleOwner,
    VehicleOwnership, VehiclePosition, VehicleType, WaitingFeeRate, WaitingFeeTier, WaitingMode, WaitingStops,
    WorkShift, Zone,
};
use halogen_permissions::spatie_permission::{PermissionRegistrar, Subject};
use laravel::Application;
use laravel::db;
use laravel::model::create;
use laravel::prelude::*;

/// Tables that the framework owns, so the app has no model for them.
const FRAMEWORK_TABLES: &[&str] = &[
    "cache",
    "cache_locks",
    "failed_jobs",
    "job_batch_jobs",
    "job_batches",
    "jobs",
    "refreshed_database",
    "sessions",
];

macro_rules! make_and_load {
    ($($model:ident { $($relation:ident),* })*) => {
        $(
            let made = $model::factory().create().await?;
            let loaded = $model::query()$(.with($model::$relation))*.find_or_fail(made.id).await?;
            assert_eq!(loaded.id, made.id, "{}", stringify!($model));
        )*
    };
}

macro_rules! save_every_value {
    ($($model:ident.$column:ident: $kind:ident),* $(,)?) => {
        $(
            for &value in $kind::VARIANTS {
                let made = create!($model::factory() { $column: value }).await?;
                let loaded = $model::query().filter($model::$column.eq(value)).find(made.id).await?;
                assert!(loaded.is_some(), "{}.{} = {value:?}", stringify!($model), stringify!($column));
            }
        )*
    };
}

#[laravel::test]
async fn every_table_has_a_factory_and_loads_its_relationships(_app: Application) -> laravel::Result<()> {
    make_and_load! {
        ActivityLog { actor }
        Area { zones }
        Customer { customer_locations }
        CustomerLocation { customer, location }
        Document { driver, vehicle, creator }
        Driver { user, vehicle, documents, shifts, trips }
        DriverShift { driver, vehicles, legs }
        FeeRate { fee_type, customer, pickup_location, destination_zone, places }
        FeeRatePlace { fee_rate, location, zone }
        FeeType { rates }
        FreightRate { customer, origin_zone, destination_zone, tiers }
        FreightRateTier { freight_rate }
        Location { zone }
        Notification { user }
        Order { area, customer, creator, trip, stops }
        OvertimeRegistration { driver, confirmer }
        Permission { }
        PersonalAccessToken { user }
        Role { }
        RouteStop { order, trip, location, checkpoints }
        RouteTravelTime { from_location, to_location }
        ShiftVehicle { shift, vehicle }
        Trip { order, vehicle, driver, maintenance_job, creator, stops, legs, checkpoints, km_reports, charge, settlements }
        TripCharge { trip, customer, freight_rate, notes, waits, fees }
        TripChargeFee { trip_charge, fee_type, fee_rate, stop }
        TripChargeNote { trip_charge }
        TripChargeWait { trip_charge, stop, waiting_fee_rate }
        TripCheckpoint { trip, stop, driver, shift, vehicle, photos }
        TripKmReport { trip, checkpoint, driver, vehicle, resolver }
        TripLeg { trip, driver, shift }
        TripPhoto { trip_checkpoint }
        TripSettlement { trip, customer, settler, voider, items }
        TripSettlementItem { trip_settlement }
        User { driver }
        Vehicle { owner, drivers, documents, position, km_cycles, maintenance_jobs, trips }
        VehicleGpsLog { vehicle }
        VehicleKmCycle { vehicle }
        VehicleMaintenanceJob { vehicle, creator }
        VehicleOwner { vehicles }
        VehiclePosition { vehicle }
        WaitingFeeRate { customer, location, zone, tiers }
        WaitingFeeTier { waiting_fee_rate }
        Zone { area, locations }
    }

    let role = Role::factory().create().await?;
    let permission = Permission::factory().create().await?;
    let user = User::factory().create().await?;
    app::actions::roles::sync_permissions(role.id, &[permission.id]).await?;
    app::actions::roles::sync_user_roles(user.id, &[role.id]).await?;
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    registrar
        .user(Subject::for_model(&user, "admin"))?
        .give_permission_to(permission.name.clone())
        .await?;

    let tables: Vec<(String,)> =
        db::query!("SELECT table_name::text FROM information_schema.tables WHERE table_schema = 'public' ORDER BY 1")
            .select_as()
            .await?;
    let mut empty_tables = Vec::new();
    for (table,) in tables {
        if db::table(table.as_str()).count().await? == 0 {
            empty_tables.push(table);
        }
    }
    assert_eq!(empty_tables, FRAMEWORK_TABLES);

    Ok(())
}

#[laravel::test]
async fn the_database_accepts_every_enum_value(_app: Application) -> laravel::Result<()> {
    save_every_value! {
        Area.order_type: OrderType,
        CustomerLocation.loc_type: LocationType,
        Document.license_class: LicenseClass,
        Driver.work_shift: WorkShift,
        DriverShift.shift_type: ShiftType,
        FeeRate.calc_method: FeeCalcMethod,
        FeeRate.location_match_mode: LocationMatchMode,
        FreightRate.cargo_type: CargoType,
        FreightRate.pricing_method: PricingMethod,
        FreightRateTier.vehicle_type: VehicleType,
        Location.loc_type: LocationType,
        Location.geofence_type: GeofenceType,
        Order.order_type: OrderType,
        Order.cargo_type: CargoType,
        OvertimeRegistration.shift_type: ShiftType,
        OvertimeRegistration.status: OvertimeStatus,
        TripCharge.cargo_type: CargoType,
        TripChargeWait.waiting_mode: WaitingMode,
        TripCheckpoint.vehicle_geo_status: GeoCheckStatus,
        TripCheckpoint.location_geo_status: GeoCheckStatus,
        TripKmReport.status: KmReportStatus,
        TripLeg.handover_reason: HandoverReason,
        TripSettlementItem.kind: SettlementItemKind,
        TripSettlementItem.waiting_mode: WaitingMode,
        Vehicle.vehicle_type: VehicleType,
        Vehicle.ownership: VehicleOwnership,
        Vehicle.availability: VehicleAvailability,
        VehicleMaintenanceJob.job_type: MaintenanceJobType,
        VehicleMaintenanceJob.priority: MaintenancePriority,
        VehicleMaintenanceJob.status: MaintenanceStatus,
        VehiclePosition.source: PositionSource,
        WaitingFeeRate.stop_kind: WaitingStops,
        WaitingFeeRate.waiting_mode: WaitingMode,
    }

    // These columns must agree with others in the same row.
    for &kind in TripKind::VARIANTS {
        let trip = if kind == TripKind::Cargo {
            create!(Trip::factory() { kind: kind }).await?
        } else {
            create!(Trip::factory() { kind: kind, order_id: None }).await?
        };
        assert_eq!(trip.kind, kind);
    }
    for &status in TripStatus::VARIANTS {
        let trip = create!(Trip::factory() { status: status, delivered_at: laravel::now() }).await?;
        assert_eq!(trip.status, status);
    }
    for &kind in StopKind::VARIANTS {
        let stop = match kind {
            StopKind::Pickup | StopKind::Delivery => create!(RouteStop::factory() { kind: kind }).await?,
            StopKind::Start | StopKind::End => {
                create!(RouteStop::factory() { kind: kind, order_id: None, trip: Trip::factory() }).await?
            }
        };
        assert_eq!(stop.kind, kind);
    }
    for &doc_type in DocumentType::VARIANTS {
        let document = match doc_type {
            DocumentType::DrivingLicense
            | DocumentType::NationalId
            | DocumentType::AviationSecurity
            | DocumentType::DangerousGoodsCert => {
                create!(Document::factory() { doc_type: doc_type, vehicle_id: None, driver: Driver::factory() }).await?
            }
            DocumentType::Registration | DocumentType::Inspection | DocumentType::DangerousGoodsPermit => {
                create!(Document::factory() { doc_type: doc_type }).await?
            }
        };
        assert_eq!(document.doc_type, doc_type);
    }
    for &checkpoint_type in CheckpointType::VARIANTS {
        let checkpoint = match checkpoint_type {
            CheckpointType::ArrivedPickup
            | CheckpointType::LeftPickup
            | CheckpointType::ArrivedDelivery
            | CheckpointType::Completed => {
                create!(TripCheckpoint::factory() {
                    checkpoint_type: checkpoint_type,
                    stop: RouteStop::factory(),
                })
                .await?
            }
            CheckpointType::Started | CheckpointType::DriverSwap | CheckpointType::End | CheckpointType::Cancelled => {
                create!(TripCheckpoint::factory() { checkpoint_type: checkpoint_type }).await?
            }
        };
        assert_eq!(checkpoint.checkpoint_type, checkpoint_type);
    }

    Ok(())
}

#[laravel::test]
async fn relationships_with_a_named_key_load_the_right_row(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let id = Some(user.id);

    let order = create!(Order::factory() { created_by: user.id }).await?;
    let order = Order::query().with(Order::creator).find_or_fail(order.id).await?;
    assert_eq!(order.creator.id, user.id);

    let trip = create!(Trip::factory() { created_by: id }).await?;
    let trip = Trip::query().with(Trip::creator).find_or_fail(trip.id).await?;
    assert_eq!(trip.creator.as_ref().map(|user| user.id), id);

    let overtime = create!(OvertimeRegistration::factory() { confirmed_by: id }).await?;
    let overtime = OvertimeRegistration::query()
        .with(OvertimeRegistration::confirmer)
        .find_or_fail(overtime.id)
        .await?;
    assert_eq!(overtime.confirmer.as_ref().map(|user| user.id), id);

    let report = create!(TripKmReport::factory() { resolved_by: id }).await?;
    let report = TripKmReport::query()
        .with(TripKmReport::resolver)
        .find_or_fail(report.id)
        .await?;
    assert_eq!(report.resolver.as_ref().map(|user| user.id), id);

    let voider = User::factory().create().await?;
    let settlement = create!(TripSettlement::factory() { settled_by: id, voided_by: voider.id }).await?;
    let settlement = TripSettlement::query()
        .with((TripSettlement::settler, TripSettlement::voider))
        .find_or_fail(settlement.id)
        .await?;
    assert_eq!(settlement.settler.as_ref().map(|user| user.id), id);
    assert_eq!(settlement.voider.as_ref().map(|user| user.id), Some(voider.id));

    let shift = DriverShift::factory().create().await?;
    let vehicle = create!(ShiftVehicle::factory() { shift_id: shift.id }).await?;
    let leg = create!(TripLeg::factory() { shift_id: shift.id, driver_id: shift.driver_id }).await?;
    let shift = DriverShift::query()
        .with((DriverShift::vehicles, DriverShift::legs))
        .find_or_fail(shift.id)
        .await?;
    assert_eq!((shift.vehicles[0].id, shift.legs[0].id), (vehicle.id, leg.id));

    Ok(())
}
