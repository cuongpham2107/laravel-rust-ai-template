use app::actions::pricing_admin::{FreightRateTierRow, SaveFreightRate, save_freight_rate};
use app::actions::roles;
use app::admin::resources::{
    FeeRateInput, FeeRatePlaceRow, FeeRateResource, FeeTypeResource, FreightRateResource, ImportFreightRatesAction,
    ImportFreightRatesInput, ImportRouteTravelTimesAction, ImportRouteTravelTimesInput, RouteTravelTimeResource,
    WaitingFeeRateInput, WaitingFeeRateResource, WaitingFeeTierRow,
};
use app::jobs::charges::{RecalculateCustomerCharges, RecalculateScope, RecalculateWaitingAfterBenchmarkChange};
use app::models::{
    CargoType, Customer, FeeCalcMethod, FeeRate, FeeType, FreightRate, FreightRateTier, Location, LocationMatchMode,
    PricingMethod, Role, RouteTravelTime, User, VehicleType, WaitingFeeRate, WaitingMode, WaitingStops, Zone,
};
use app::seeders;
use app::testing::{on_own_database, overlap};
use halogen::Status;
use halogen::action::DeleteAction;
use halogen::testing::prelude::*;
use laravel::http::StatusCode;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::queue;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::json;

async fn assign_role(user: &User, role_name: &str) -> laravel::Result<()> {
    let role = Role::query().filter(Role::name.eq(role_name)).first_or_fail().await?;
    roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(())
}

#[laravel::test]
async fn freight_rate_saves_parent_and_splits_vehicle_types_and_normalizes_chuan_and_queues_recalc(
    app: Application,
) -> laravel::Result<()> {
    seeders::roles().await?;
    let queue = queue::fake();

    let accountant = create!(User::factory() { is_active: true }).await?;
    assign_role(&accountant, "Nhân viên thanh toán").await?;

    let customer = create!(Customer::factory() { code: "ASG", name: "Công ty ASG" }).await?;
    let origin = create!(Zone::factory() { code: "NB", name: "NỘI BÀI" }).await?;
    let destination = create!(Zone::factory() { code: "NP", name: "Núi Pháo" }).await?;

    app.halogen()
        .store_raw::<FreightRateResource>(json!({
            "customer_id": customer.id.to_string(),
            "origin_zone_id": origin.id.to_string(),
            "destination_zone_id": destination.id.to_string(),
            "cargo_type": "GCR",
            "rate_type": "Chuẩn",
            "pricing_method": "by_vehicle",
            "effective_from": "2026-07-01",
            "effective_to": "2026-12-31",
            "tiers": [
                {
                    "vehicle_types": ["bat_wing", "cold"],
                    "tonnage": "10",
                    "price": "2645000",
                    "label": "10 tấn"
                }
            ]
        }))
        .acting_as(&accountant)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo bảng giá cước");

    let rate = FreightRate::query()
        .with(FreightRate::tiers)
        .filter(FreightRate::customer_id.eq(customer.id))
        .first_or_fail()
        .await?;

    assert_eq!(rate.rate_type, "");
    assert_eq!(rate.tiers.len(), 2);
    assert!(
        rate.tiers
            .iter()
            .any(|t| t.vehicle_type == Some(VehicleType::BatWing) && t.price == Decimal::from(2_645_000))
    );
    assert!(
        rate.tiers
            .iter()
            .any(|t| t.vehicle_type == Some(VehicleType::Cold) && t.price == Decimal::from(2_645_000))
    );

    queue.assert_pushed_where::<RecalculateCustomerCharges>(|job| {
        job.customer_id == customer.id && job.scope == RecalculateScope::Freight
    });

    app.halogen()
        .store_raw::<FreightRateResource>(json!({
            "customer_id": customer.id.to_string(),
            "origin_zone_id": origin.id.to_string(),
            "destination_zone_id": destination.id.to_string(),
            "cargo_type": "GCR",
            "rate_type": "",
            "pricing_method": "by_vehicle",
            "effective_from": "2026-08-01",
            "effective_to": "2026-10-01",
            "tiers": [
                {
                    "vehicle_types": [],
                    "tonnage": "10",
                    "price": "2125000"
                }
            ]
        }))
        .acting_as(&accountant)
        .await
        .assert_invalid(&["effective_from"]);

    app.halogen()
        .store_raw::<FreightRateResource>(json!({
            "customer_id": customer.id.to_string(),
            "origin_zone_id": origin.id.to_string(),
            "destination_zone_id": destination.id.to_string(),
            "cargo_type": "GCR",
            "rate_type": "Khác",
            "pricing_method": "by_weight_range",
            "effective_from": "2026-07-01",
            "effective_to": "2026-12-31",
            "tiers": [
                { "vehicle_types": [], "from_ton": "2", "to_ton": "5", "price": "1000000" },
                { "vehicle_types": [], "from_ton": "4", "to_ton": "7", "price": "1500000" }
            ]
        }))
        .acting_as(&accountant)
        .await
        .assert_invalid(&["tiers"]);

    Ok(())
}

#[laravel::test]
async fn concurrent_overlapping_freight_rate_saves_return_422_instead_of_500(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let customer = Customer::factory().create().await?;
        let origin = Zone::factory().create().await?;
        let destination = Zone::factory().create().await?;

        let make_input = || SaveFreightRate {
            id: None,
            customer_id: customer.id,
            origin_zone_id: origin.id,
            destination_zone_id: destination.id,
            cargo_type: CargoType::Gcr,
            rate_type: "Chuẩn".to_owned(),
            pricing_method: PricingMethod::ByVehicle,
            effective_from: Some(date(2026, 7, 1)),
            effective_to: Some(date(2026, 12, 31)),
            notes: None,
            tiers: vec![FreightRateTierRow {
                vehicle_types: vec![VehicleType::Normal],
                tonnage: Some(Decimal::from(10)),
                from_ton: None,
                to_ton: None,
                price: Decimal::from(2_125_000),
                label: None,
            }],
        };

        let second_outcome = overlap(
            async || save_freight_rate(make_input()).await,
            async || save_freight_rate(make_input()).await,
        )
        .await?;

        let err = second_outcome.expect_err("overlapping concurrent save must fail");
        assert_eq!(err.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert!(err.to_string().contains("trùng"), "unexpected error: {err}");

        assert_eq!(FreightRate::query().count().await?, 1);
        assert_eq!(FreightRateTier::query().count().await?, 1);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn dispatch_manager_can_view_pricing_but_gets_403_on_create_and_update(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

    let manager = create!(User::factory() { is_active: true }).await?;
    assign_role(&manager, "Quản lý điều phối").await?;

    let rate = FreightRate::factory().create().await?;

    app.halogen()
        .index::<FreightRateResource>()
        .acting_as(&manager)
        .await
        .assert_ok();
    app.halogen()
        .index::<WaitingFeeRateResource>()
        .acting_as(&manager)
        .await
        .assert_ok();
    app.halogen()
        .index::<FeeTypeResource>()
        .acting_as(&manager)
        .await
        .assert_ok();
    app.halogen()
        .index::<FeeRateResource>()
        .acting_as(&manager)
        .await
        .assert_ok();
    app.halogen()
        .index::<RouteTravelTimeResource>()
        .acting_as(&manager)
        .await
        .assert_ok();

    app.halogen()
        .create::<FreightRateResource>()
        .acting_as(&manager)
        .await
        .assert_forbidden();

    app.halogen()
        .edit::<FreightRateResource>(rate.id)
        .acting_as(&manager)
        .await
        .assert_forbidden();

    app.halogen()
        .create::<FeeTypeResource>()
        .acting_as(&manager)
        .await
        .assert_forbidden();

    app.halogen()
        .store::<FreightRateResource>(FormData::new())
        .from("/admin/freight-rates")
        .acting_as(&manager)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "This action is unauthorized.");

    app.halogen()
        .update::<FreightRateResource>(rate.id, FormData::new())
        .from("/admin/freight-rates")
        .acting_as(&manager)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "This action is unauthorized.");

    app.halogen()
        .store::<FeeTypeResource>(FormData::new().set(FeeType::code, "BX").set(FeeType::name, "Bốc xếp"))
        .from("/admin/fee-types")
        .acting_as(&manager)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "This action is unauthorized.");

    assert_eq!(FreightRate::query().count().await?, 1);
    assert_eq!(FeeType::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn waiting_fee_rate_saves_tiers_and_queues_waiting_recalc(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let queue = queue::fake();

    let accountant = create!(User::factory() { is_active: true }).await?;
    assign_role(&accountant, "Nhân viên thanh toán").await?;

    let customer = Customer::factory().create().await?;
    let zone = create!(Zone::factory() { code: "NB", name: "NỘI BÀI" }).await?;

    app.halogen()
        .store::<WaitingFeeRateResource>(
            FormData::new()
                .set(WaitingFeeRate::customer_id, Some(customer.id))
                .set(WaitingFeeRate::zone_id, Some(zone.id))
                .set(WaitingFeeRate::stop_kind, WaitingStops::Both)
                .set(WaitingFeeRate::waiting_mode, WaitingMode::EngineOn)
                .set(WaitingFeeRate::block_minutes, 60)
                .set(WaitingFeeRate::grace_minutes, 0)
                .set(WaitingFeeRate::effective_from, Some(date(2026, 7, 1)))
                .set(
                    WaitingFeeRateInput::tiers,
                    vec![WaitingFeeTierRow {
                        tonnage: Some(Decimal::from(10)),
                        from_ton: None,
                        to_ton: None,
                        fee: Decimal::from(100_000),
                        free_minutes: 60,
                    }],
                ),
        )
        .acting_as(&accountant)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo bảng phí chờ");

    let saved = WaitingFeeRate::query()
        .with(WaitingFeeRate::tiers)
        .filter(WaitingFeeRate::customer_id.eq(customer.id))
        .first_or_fail()
        .await?;
    assert_eq!(saved.tiers.len(), 1);
    assert_eq!(saved.tiers[0].fee, Decimal::from(100_000));

    queue.assert_pushed_where::<RecalculateCustomerCharges>(|job| {
        job.customer_id == customer.id && job.scope == RecalculateScope::Waiting
    });

    app.halogen()
        .store::<WaitingFeeRateResource>(
            FormData::new()
                .set(WaitingFeeRate::customer_id, None::<u64>)
                .set(WaitingFeeRate::location_id, None::<u64>)
                .set(WaitingFeeRate::zone_id, None::<u64>)
                .set(WaitingFeeRate::stop_kind, WaitingStops::Both)
                .set(WaitingFeeRate::waiting_mode, WaitingMode::Normal)
                .set(WaitingFeeRate::block_minutes, 60)
                .set(WaitingFeeRate::grace_minutes, 0),
        )
        .acting_as(&accountant)
        .await
        .assert_invalid(&["zone_id"]);

    Ok(())
}

#[laravel::test]
async fn fee_type_and_zero_vnd_fee_rate_scoped_to_nba_zone_save_atomically(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

    let lead = create!(User::factory() { is_active: true }).await?;
    assign_role(&lead, "Trưởng nhóm thanh toán").await?;

    let nba_zone = create!(Zone::factory() { code: "NBA", name: "NBA" }).await?;

    app.halogen()
        .store::<FeeTypeResource>(
            FormData::new()
                .set(FeeType::code, "BOC_XEP")
                .set(FeeType::name, "Phí bốc xếp")
                .set(FeeType::sort_order, 1)
                .set(FeeType::is_active, true),
        )
        .acting_as(&lead)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo loại phí");

    let fee_type = FeeType::query()
        .filter(FeeType::code.eq("BOC_XEP"))
        .first_or_fail()
        .await?;

    app.halogen()
        .store::<FeeRateResource>(
            FormData::new()
                .set(FeeRate::fee_type_id, fee_type.id)
                .set(FeeRate::calc_method, FeeCalcMethod::Fixed)
                .set(FeeRate::amount, Some(Decimal::from(0)))
                .set(FeeRate::auto_apply, true)
                .set(FeeRate::location_match_mode, LocationMatchMode::Any)
                .set(FeeRate::is_active, true)
                .set(
                    FeeRateInput::places,
                    vec![FeeRatePlaceRow {
                        location_id: None,
                        zone_id: Some(nba_zone.id),
                    }],
                ),
        )
        .acting_as(&lead)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo đơn giá phí khác");

    let fee_rate = FeeRate::query()
        .with(FeeRate::places)
        .filter(FeeRate::fee_type_id.eq(fee_type.id))
        .first_or_fail()
        .await?;
    assert_eq!(fee_rate.amount, Some(Decimal::from(0)));
    assert!(fee_rate.auto_apply);
    assert_eq!(fee_rate.places.len(), 1);
    assert_eq!(fee_rate.places[0].zone_id, Some(nba_zone.id));

    app.halogen()
        .call_action::<FeeTypeResource, DeleteAction>(fee_type.id, ())
        .from("/admin/fee-types")
        .acting_as(&lead)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Không thể xóa loại phí vì đang có đơn giá sử dụng.");

    Ok(())
}

#[laravel::test]
async fn route_travel_time_saves_and_queues_benchmark_recalc_and_enforces_import_auth(
    app: Application,
) -> laravel::Result<()> {
    seeders::roles().await?;
    let queue = queue::fake();

    let accountant = create!(User::factory() { is_active: true }).await?;
    assign_role(&accountant, "Nhân viên thanh toán").await?;

    let manager = create!(User::factory() { is_active: true }).await?;
    assign_role(&manager, "Quản lý điều phối").await?;

    let from_loc = create!(Location::factory() { code: "DBG", name: "Kho DBG" }).await?;
    let to_loc = create!(Location::factory() { code: "NP1", name: "Núi Pháo" }).await?;

    app.halogen()
        .store::<RouteTravelTimeResource>(
            FormData::new()
                .set(RouteTravelTime::from_location_id, from_loc.id)
                .set(RouteTravelTime::to_location_id, to_loc.id)
                .set(RouteTravelTime::standard_minutes, 90)
                .set(RouteTravelTime::is_active, true),
        )
        .acting_as(&accountant)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo định mức tuyến");

    queue.assert_pushed::<RecalculateWaitingAfterBenchmarkChange>();

    app.halogen()
        .store::<RouteTravelTimeResource>(
            FormData::new()
                .set(RouteTravelTime::from_location_id, from_loc.id)
                .set(RouteTravelTime::to_location_id, to_loc.id)
                .set(RouteTravelTime::standard_minutes, 75)
                .set(RouteTravelTime::is_active, true),
        )
        .acting_as(&accountant)
        .await
        .assert_invalid(&["to_location_id"]);

    app.halogen()
        .call_resource_action::<FreightRateResource, ImportFreightRatesAction>(ImportFreightRatesInput { file: None })
        .acting_as(&manager)
        .await
        .assert_forbidden();

    app.halogen()
        .call_resource_action::<RouteTravelTimeResource, ImportRouteTravelTimesAction>(ImportRouteTravelTimesInput {
            file: None,
        })
        .acting_as(&manager)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn pricing_import_excel_actions_import_valid_rows(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let queue = queue::fake();

    let accountant = create!(User::factory() { is_active: true }).await?;
    assign_role(&accountant, "Nhân viên thanh toán").await?;

    let customer = create!(Customer::factory() { code: "ASG", name: "Công ty ASG" }).await?;
    let origin = create!(Zone::factory() { code: "NB", name: "NỘI BÀI" }).await?;
    let destination = create!(Zone::factory() { code: "NP", name: "Núi Pháo" }).await?;
    let from_location = create!(Location::factory() { code: "DBG", name: "Kho DBG" }).await?;
    let to_location = create!(Location::factory() { code: "NP1", name: "Núi Pháo" }).await?;

    let freight_bytes = app::testing::xlsx(
        "3.1 Đơn giá 1 điểm trả",
        &[
            &[
                "Khách hàng",
                "Vùng đi",
                "Vùng đến",
                "Loại hình",
                "Từ ngày",
                "Đến ngày",
                "Loại xe",
                "Trọng tải",
                "Đơn giá",
            ],
            &[
                "ASG",
                "NB",
                "NP",
                "Chuẩn",
                "01/07/2026",
                "31/12/2026",
                "Cánh dơi",
                "10",
                "2645000",
            ],
        ],
    );

    let upload = app
        .post(format!(
            "/admin/uploads?resource=freight-rates&action={}&field=file",
            <ImportFreightRatesAction as halogen::action::ActionName>::NAME
        ))
        .acting_as(&accountant)
        .attach(
            "file",
            laravel::http::client::Attachment::from_data(freight_bytes, "freight.xlsx"),
        )
        .await;
    let token = upload.assert_upload_token();

    app.halogen()
        .call_resource_action::<FreightRateResource, ImportFreightRatesAction>(ImportFreightRatesInput {
            file: Some(token),
        })
        .acting_as(&accountant)
        .with_cookies_from(&upload)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Nhập bảng giá cước: 1 dòng thành công");

    let rate = FreightRate::query()
        .with(FreightRate::tiers)
        .filter(FreightRate::customer_id.eq(customer.id))
        .first_or_fail()
        .await?;
    assert_eq!(rate.origin_zone_id, origin.id);
    assert_eq!(rate.destination_zone_id, destination.id);
    assert_eq!(rate.rate_type, "");
    assert_eq!(rate.tiers.len(), 1);
    assert_eq!(rate.tiers[0].vehicle_type, Some(VehicleType::BatWing));
    assert_eq!(rate.tiers[0].price, Decimal::from(2_645_000));
    queue.assert_pushed_where::<RecalculateCustomerCharges>(|job| {
        job.customer_id == customer.id && job.scope == RecalculateScope::Freight
    });

    let route_bytes = app::testing::xlsx(
        "Thời gian di chuyển TB",
        &[&["Điểm đi", "Điểm đến", "Số phút"], &["DBG", "NP1", "90"]],
    );
    let upload = app
        .post(format!(
            "/admin/uploads?resource=route-travel-times&action={}&field=file",
            <ImportRouteTravelTimesAction as halogen::action::ActionName>::NAME
        ))
        .acting_as(&accountant)
        .attach(
            "file",
            laravel::http::client::Attachment::from_data(route_bytes, "routes.xlsx"),
        )
        .await;
    let token = upload.assert_upload_token();

    app.halogen()
        .call_resource_action::<RouteTravelTimeResource, ImportRouteTravelTimesAction>(ImportRouteTravelTimesInput {
            file: Some(token),
        })
        .acting_as(&accountant)
        .with_cookies_from(&upload)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Nhập định mức tuyến: 1 dòng thành công");

    let route = RouteTravelTime::query()
        .filter(
            RouteTravelTime::from_location_id.eq(from_location.id) & RouteTravelTime::to_location_id.eq(to_location.id),
        )
        .first_or_fail()
        .await?;
    assert_eq!(route.standard_minutes, 90);
    queue.assert_pushed::<RecalculateWaitingAfterBenchmarkChange>();

    Ok(())
}
