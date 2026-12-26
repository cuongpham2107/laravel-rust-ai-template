use app::actions::{auth, roles};
use app::models::{
    AdminPolicy, Area, AreaPolicy, Customer, CustomerPolicy, Document, DocumentPolicy, Driver, DriverPolicy,
    DriverShift, DriverShiftPolicy, FeeRate, FeeRatePolicy, FeeType, FeeTypePolicy, FreightRate, FreightRatePolicy,
    Location, LocationPolicy, Order, OrderPolicy, OvertimeRegistration, OvertimeRegistrationPolicy, Permission,
    PersonalAccessToken, Role, RolePolicy, RouteTravelTime, RouteTravelTimePolicy, Trip, TripCharge, TripChargePolicy,
    TripKmReport, TripKmReportPolicy, TripPolicy, TripSettlement, TripSettlementPolicy, User, UserPolicy, Vehicle,
    VehicleMaintenanceJob, VehicleMaintenanceJobPolicy, VehiclePolicy, WaitingFeeRate, WaitingFeeRatePolicy, Zone,
    ZonePolicy,
};
use app::seeders;
use app::testing::{on_own_database, overlap};
use halogen::testing::prelude::*;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn assign_role_by_name(user: &User, role_name: &str) -> laravel::Result<()> {
    let role = Role::query().filter(Role::name.eq(role_name)).first_or_fail().await?;
    roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(())
}

#[laravel::test]
async fn seeder_creates_super_admin_driver_and_five_business_roles_matrix(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    app.seed(seeders::roles).await;

    for expected in [
        "super_admin",
        "driver",
        "Phó TP Vận Tải",
        "Trưởng nhóm thanh toán",
        "Nhân viên thanh toán",
        "Quản lý điều phối",
        "Nhân viên điều phối",
    ] {
        let exists = Role::query().filter(Role::name.eq(expected)).exists().await?;
        assert!(exists, "thiếu vai trò chuẩn `{expected}`");
    }

    let role_count = Role::query().count().await?;
    assert_eq!(role_count, 7);

    let super_admin = create!(User::factory() { is_active: true }).await?;
    assign_role_by_name(&super_admin, "super_admin").await?;
    assert!(super_admin.has_permission("ViewAny:Order").await?);
    assert!(super_admin.has_permission("Delete:Role").await?);
    assert!(super_admin.has_permission("AnyFuturePermission").await?);

    for table in [
        "roles",
        "permissions",
        "role_has_permissions",
        "model_has_roles",
        "model_has_permissions",
    ] {
        let exists: Option<bool> = db::query!(
            "SELECT EXISTS (
                SELECT 1 FROM information_schema.tables
                WHERE table_schema = 'public' AND table_name = {table}
            )"
        )
        .scalar()
        .await?;
        assert_eq!(exists, Some(true), "thiếu bảng Spatie `{table}`");
    }
    for name in [
        "ViewAny:Order",
        "OrderPolicy::view_any",
        "ResetStaffPassword::authorize",
    ] {
        assert!(
            Permission::query().filter(Permission::name.eq(name)).exists().await?,
            "thiếu quyền `{name}`"
        );
    }

    app.get("/admin/roles")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_halogen();

    Ok(())
}

#[laravel::test]
async fn halogen_permissions_protects_super_admin_and_last_holder(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;

    let super_admin = create!(User::factory() { is_active: true }).await?;
    assign_role_by_name(&super_admin, "super_admin").await?;
    let attacker = create!(User::factory() { is_active: true }).await?;
    assign_role_by_name(&attacker, "Phó TP Vận Tải").await?;
    let target = create!(User::factory() { is_active: true }).await?;

    let super_role = Role::query()
        .filter(Role::name.eq("super_admin"))
        .first_or_fail()
        .await?;

    app.get(format!("/admin/roles/{}/edit", super_role.id))
        .acting_as(&attacker)
        .await
        .assert_forbidden();
    let renamed = app
        .patch(format!("/admin/roles/{}", super_role.id))
        .json(json!({ "name": "Đổi tên", "abilities": [] }))
        .acting_as(&attacker)
        .await;
    assert!(renamed.status().is_client_error() || renamed.status().is_redirection());
    assert_eq!(Role::find_or_fail(super_role.id).await?.name, "super_admin");
    app.post(format!("/admin/roles/{}/actions/delete", super_role.id))
        .json(json!({}))
        .acting_as(&attacker)
        .await
        .assert_forbidden();

    let assignment = app
        .post(format!("/admin/nhan-vien/{}/actions/assign-roles", target.id))
        .json(json!({ "give": [i64::try_from(super_role.id)?], "take": [] }))
        .acting_as(&attacker)
        .await;
    assert_eq!(assignment.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(!target.has_role("super_admin").await?);

    let last_holder = roles::sync_user_roles(super_admin.id, &[]).await;
    assert_eq!(last_holder.unwrap_err().status(), StatusCode::FORBIDDEN);
    assert!(super_admin.has_role("super_admin").await?);

    let second = create!(User::factory() { is_active: true }).await?;
    roles::sync_user_roles(second.id, &[super_role.id]).await?;
    roles::sync_user_roles(super_admin.id, &[]).await?;
    assert!(!super_admin.has_role("super_admin").await?);
    assert!(second.has_role("super_admin").await?);
    let last_again = roles::sync_user_roles(second.id, &[]).await;
    assert_eq!(last_again.unwrap_err().status(), StatusCode::FORBIDDEN);
    assert!(second.has_role("super_admin").await?);

    Ok(())
}

#[laravel::test]
async fn billing_staff_accesses_only_three_menu_groups(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;

    let billing_staff = create!(User::factory() { is_active: true }).await?;
    assign_role_by_name(&billing_staff, "Nhân viên thanh toán").await?;

    let order = Order::factory().create().await?;
    let settlement = TripSettlement::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let role = Role::query()
        .filter(Role::name.eq("Nhân viên điều phối"))
        .first_or_fail()
        .await?;

    assert!(billing_staff.can(OrderPolicy::view_any, ()).await?);
    assert!(billing_staff.can(OrderPolicy::create, ()).await?);
    assert!(billing_staff.can(OrderPolicy::update, &order).await?);
    assert!(!billing_staff.can(OrderPolicy::delete, &order).await?);

    assert!(billing_staff.can(TripSettlementPolicy::view_any, ()).await?);
    assert!(billing_staff.can(TripSettlementPolicy::create, ()).await?);
    assert!(billing_staff.has_permission("Settle:TripSettlement").await?);
    assert!(!billing_staff.can(TripSettlementPolicy::delete, &settlement).await?);

    assert!(billing_staff.can(CustomerPolicy::view_any, ()).await?);
    assert!(billing_staff.can(CustomerPolicy::view, &customer).await?);
    assert!(!billing_staff.can(CustomerPolicy::create, ()).await?);

    assert!(!billing_staff.has_permission("View:ActivityLog").await?);
    assert!(!billing_staff.can(VehicleMaintenanceJobPolicy::view_any, ()).await?);
    assert!(!billing_staff.can(RolePolicy::view_any, ()).await?);
    assert!(!billing_staff.can(RolePolicy::update, &role).await?);
    assert!(!billing_staff.can(UserPolicy::view_staff_accounts, ()).await?);

    Ok(())
}

#[laravel::test]
async fn dispatch_manager_cannot_elevate_own_role_permissions(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;

    let manager = create!(User::factory() { is_active: true }).await?;
    assign_role_by_name(&manager, "Quản lý điều phối").await?;

    let own_role = Role::query()
        .filter(Role::name.eq("Quản lý điều phối"))
        .first_or_fail()
        .await?;
    let order = Order::factory().create().await?;

    assert!(manager.can(OrderPolicy::delete, &order).await?);
    assert!(manager.can(TripSettlementPolicy::view_any, ()).await?);
    assert!(!manager.can(TripSettlementPolicy::create, ()).await?);
    assert!(!manager.has_permission("Settle:TripSettlement").await?);
    assert!(manager.can(RolePolicy::view_any, ()).await?);
    assert!(manager.can(RolePolicy::view, &own_role).await?);
    assert!(!manager.can(RolePolicy::update, &own_role).await?);

    let all_perms: Vec<u64> = Permission::query().get().await?.into_iter().map(|p| p.id).collect();
    let own_role_id = i64::try_from(own_role.id)?;
    let before_count: i64 =
        db::query!("SELECT count(*)::bigint FROM role_has_permissions WHERE role_id = {own_role_id}")
            .scalar()
            .await?
            .unwrap_or(0);

    let attempt = roles::sync_permissions_for_actor(&manager, own_role.id, &all_perms).await;
    assert!(attempt.is_err(), "Quản lý điều phối không được tự nâng quyền");
    assert_eq!(attempt.unwrap_err().status(), StatusCode::FORBIDDEN);

    let after_count: i64 =
        db::query!("SELECT count(*)::bigint FROM role_has_permissions WHERE role_id = {own_role_id}")
            .scalar()
            .await?
            .unwrap_or(0);
    assert_eq!(before_count, after_count);

    let deputy = create!(User::factory() { is_active: true }).await?;
    assign_role_by_name(&deputy, "Phó TP Vận Tải").await?;
    let deputy_role = Role::query()
        .filter(Role::name.eq("Phó TP Vận Tải"))
        .first_or_fail()
        .await?;
    let dispatcher_role = Role::query()
        .filter(Role::name.eq("Nhân viên điều phối"))
        .first_or_fail()
        .await?;

    assert!(!deputy.can(RolePolicy::update, &deputy_role).await?);
    assert!(deputy.can(RolePolicy::update, &dispatcher_role).await?);
    let self_edit = roles::sync_permissions_for_actor(&deputy, deputy_role.id, &all_perms).await;
    assert_eq!(self_edit.unwrap_err().status(), StatusCode::FORBIDDEN);

    Ok(())
}

#[laravel::test]
async fn dispatcher_and_billing_lead_follow_matrix(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;

    let dispatcher = create!(User::factory() { is_active: true }).await?;
    assign_role_by_name(&dispatcher, "Nhân viên điều phối").await?;

    let order = Order::factory().create().await?;
    assert!(dispatcher.can(OrderPolicy::create, ()).await?);
    assert!(!dispatcher.can(OrderPolicy::delete, &order).await?);
    assert!(!dispatcher.can(TripChargePolicy::view_any, ()).await?);
    assert!(!dispatcher.can(TripSettlementPolicy::view_any, ()).await?);
    assert!(dispatcher.can(CustomerPolicy::view_any, ()).await?);
    assert!(dispatcher.has_permission("View:GoogleMapTracking").await?);
    assert!(dispatcher.can(VehicleMaintenanceJobPolicy::create, ()).await?);
    assert!(!dispatcher.can(RolePolicy::view_any, ()).await?);

    let billing_lead = create!(User::factory() { is_active: true }).await?;
    assign_role_by_name(&billing_lead, "Trưởng nhóm thanh toán").await?;
    let settlement = TripSettlement::factory().create().await?;
    assert!(billing_lead.can(TripSettlementPolicy::delete, &settlement).await?);
    assert!(!billing_lead.can(RolePolicy::view_any, ()).await?);
    assert!(!billing_lead.can(VehicleMaintenanceJobPolicy::view_any, ()).await?);

    Ok(())
}

#[laravel::test]
async fn all_22_policies_enforce_permissions(_app: Application) -> laravel::Result<()> {
    let super_admin = create!(User::factory() { is_active: true }).await?;
    let super_role = create!(Role { name: "super_admin" }).await?;
    roles::sync_user_roles(super_admin.id, &[super_role.id]).await?;

    let plain_user = create!(User::factory() { is_active: true }).await?;

    let area = Area::factory().create().await?;
    let zone = Zone::factory().create().await?;
    let location = Location::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let vehicle = Vehicle::factory().create().await?;
    let document = Document::factory().create().await?;
    let driver = Driver::factory().create().await?;
    let freight_rate = FreightRate::factory().create().await?;
    let waiting_fee_rate = WaitingFeeRate::factory().create().await?;
    let fee_type = FeeType::factory().create().await?;
    let fee_rate = FeeRate::factory().create().await?;
    let travel_time = RouteTravelTime::factory().create().await?;
    let trip_charge = TripCharge::factory().create().await?;
    let settlement = TripSettlement::factory().create().await?;
    let order = Order::factory().create().await?;
    let trip = Trip::factory().create().await?;
    let shift = DriverShift::factory().create().await?;
    let overtime = OvertimeRegistration::factory().create().await?;
    let km_report = TripKmReport::factory().create().await?;
    let maintenance = VehicleMaintenanceJob::factory().create().await?;
    let role = Role::factory().create().await?;
    let target_user = User::factory().create().await?;

    assert!(super_admin.can(AreaPolicy::view, &area).await?);
    assert!(super_admin.can(ZonePolicy::view, &zone).await?);
    assert!(super_admin.can(LocationPolicy::view, &location).await?);
    assert!(super_admin.can(CustomerPolicy::view, &customer).await?);
    assert!(super_admin.can(VehiclePolicy::view, &vehicle).await?);
    assert!(super_admin.can(DocumentPolicy::view, &document).await?);
    assert!(super_admin.can(DriverPolicy::view, &driver).await?);
    assert!(super_admin.can(FreightRatePolicy::view, &freight_rate).await?);
    assert!(super_admin.can(WaitingFeeRatePolicy::view, &waiting_fee_rate).await?);
    assert!(super_admin.can(FeeTypePolicy::view, &fee_type).await?);
    assert!(super_admin.can(FeeRatePolicy::view, &fee_rate).await?);
    assert!(super_admin.can(RouteTravelTimePolicy::view, &travel_time).await?);
    assert!(super_admin.can(TripChargePolicy::view, &trip_charge).await?);
    assert!(super_admin.can(TripSettlementPolicy::view, &settlement).await?);
    assert!(super_admin.can(OrderPolicy::view, &order).await?);
    assert!(super_admin.can(TripPolicy::view, &trip).await?);
    assert!(super_admin.can(DriverShiftPolicy::view, &shift).await?);
    assert!(super_admin.can(OvertimeRegistrationPolicy::view, &overtime).await?);
    assert!(super_admin.can(TripKmReportPolicy::view, &km_report).await?);
    assert!(super_admin.can(VehicleMaintenanceJobPolicy::view, &maintenance).await?);
    assert!(super_admin.can(RolePolicy::view, &role).await?);
    assert!(super_admin.can(UserPolicy::view, &target_user).await?);

    assert!(!plain_user.can(AreaPolicy::view, &area).await?);
    assert!(!plain_user.can(ZonePolicy::view, &zone).await?);
    assert!(!plain_user.can(LocationPolicy::view, &location).await?);
    assert!(!plain_user.can(CustomerPolicy::view, &customer).await?);
    assert!(!plain_user.can(VehiclePolicy::view, &vehicle).await?);
    assert!(!plain_user.can(DocumentPolicy::view, &document).await?);
    assert!(!plain_user.can(DriverPolicy::view, &driver).await?);
    assert!(!plain_user.can(FreightRatePolicy::view, &freight_rate).await?);
    assert!(!plain_user.can(WaitingFeeRatePolicy::view, &waiting_fee_rate).await?);
    assert!(!plain_user.can(FeeTypePolicy::view, &fee_type).await?);
    assert!(!plain_user.can(FeeRatePolicy::view, &fee_rate).await?);
    assert!(!plain_user.can(RouteTravelTimePolicy::view, &travel_time).await?);
    assert!(!plain_user.can(TripChargePolicy::view, &trip_charge).await?);
    assert!(!plain_user.can(TripSettlementPolicy::view, &settlement).await?);
    assert!(!plain_user.can(OrderPolicy::view, &order).await?);
    assert!(!plain_user.can(TripPolicy::view, &trip).await?);
    assert!(!plain_user.can(DriverShiftPolicy::view, &shift).await?);
    assert!(!plain_user.can(OvertimeRegistrationPolicy::view, &overtime).await?);
    assert!(!plain_user.can(TripKmReportPolicy::view, &km_report).await?);
    assert!(!plain_user.can(VehicleMaintenanceJobPolicy::view, &maintenance).await?);
    assert!(!plain_user.can(RolePolicy::view, &role).await?);
    assert!(!plain_user.can(UserPolicy::view, &target_user).await?);

    Ok(())
}

#[laravel::test]
async fn inactive_and_driver_accounts_are_denied_panel_access(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;

    let inactive_admin = create!(User::factory() { is_active: false }).await?;
    assign_role_by_name(&inactive_admin, "super_admin").await?;
    assert!(!inactive_admin.can_access_admin_panel().await?);

    let driver_user = create!(User::factory() { is_active: true }).await?;
    assign_role_by_name(&driver_user, "driver").await?;
    assert!(!driver_user.can_access_admin_panel().await?);

    let active_staff = create!(User::factory() { is_active: true }).await?;
    assign_role_by_name(&active_staff, "Nhân viên điều phối").await?;
    assert!(active_staff.can_access_admin_panel().await?);

    assert!(!inactive_admin.can(AdminPolicy::view_panel, ()).await?);
    assert!(!driver_user.can(AdminPolicy::view_panel, ()).await?);
    assert!(active_staff.can(AdminPolicy::view_panel, ()).await?);

    Ok(())
}

#[laravel::test]
async fn api_token_stores_sha256_hash_and_revokes_on_logout(app: Application) -> laravel::Result<()> {
    let driver_user = create!(User::factory() { is_active: true }).await?;
    let other_user = create!(User::factory() { is_active: true }).await?;

    let raw_token = auth::issue_api_token(&driver_user, "mobile").await?;
    assert!(!raw_token.is_empty());

    let stored = PersonalAccessToken::query()
        .filter(PersonalAccessToken::user_id.eq(driver_user.id))
        .first_or_fail()
        .await?;
    assert_ne!(stored.token_hash, raw_token);
    assert_eq!(stored.token_hash, PersonalAccessToken::hash_token(&raw_token));

    app.get("/api/auth/me")
        .token(&raw_token)
        .await
        .assert_ok()
        .assert_json_path("id", driver_user.id);

    let foreign_revoke = auth::revoke_api_token(&raw_token, &other_user).await;
    assert!(foreign_revoke.is_err());

    app.get("/api/auth/me").token(&raw_token).await.assert_ok();

    app.post("/api/auth/logout").token(&raw_token).await.assert_ok();

    app.get("/api/auth/me").token(&raw_token).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn concurrent_role_permission_updates_serialize_without_mixing(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        seeders::roles().await?;

        let role = Role::query()
            .filter(Role::name.eq("Nhân viên điều phối"))
            .first_or_fail()
            .await?;
        let p_order = Permission::query()
            .filter(Permission::name.eq("ViewAny:Order"))
            .first_or_fail()
            .await?;
        let p_trip = Permission::query()
            .filter(Permission::name.eq("ViewAny:Trip"))
            .first_or_fail()
            .await?;
        let p_customer = Permission::query()
            .filter(Permission::name.eq("ViewAny:Customer"))
            .first_or_fail()
            .await?;
        let p_customer_ability = Permission::query()
            .filter(Permission::name.eq("CustomerPolicy::view_any"))
            .first_or_fail()
            .await?;

        let set_a = [p_order.id, p_trip.id];
        let set_b = [p_customer.id];

        let outcome = overlap(
            async || roles::sync_permissions(role.id, &set_a).await,
            async || roles::sync_permissions(role.id, &set_b).await,
        )
        .await?;
        outcome?;

        let role_id = i64::try_from(role.id)?;
        let saved: Vec<(i64,)> = db::query!(
            "SELECT permission_id FROM role_has_permissions WHERE role_id = {role_id} ORDER BY permission_id"
        )
        .select_as()
        .await?;
        let saved_ids: Vec<u64> = saved.into_iter().map(|(id,)| u64::try_from(id).unwrap()).collect();

        let mut expected = vec![p_customer.id, p_customer_ability.id];
        expected.sort_unstable();
        assert_eq!(saved_ids, expected);

        Ok(())
    })
    .await
}
