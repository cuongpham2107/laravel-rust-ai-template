use std::collections::BTreeSet;

use app::actions::roles;
use app::admin;
use app::admin::resources::{RoleResource, StaffAccountResource};
use app::models::{Permission, Role, User};
use app::seeders;
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Map, Value, json};

async fn assign_role(user: &User, role_name: &str) -> laravel::Result<()> {
    let role = Role::query().filter(Role::name.eq(role_name)).first_or_fail().await?;
    roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(())
}

fn navigation_groups(props: &Map<String, Value>) -> BTreeSet<String> {
    props
        .get("panel")
        .and_then(|panel| panel.get("navigation"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|group| group.get("label").and_then(Value::as_str).map(str::to_owned))
        .collect()
}

fn navigation_items_for_group(props: &Map<String, Value>, group_label: &str) -> BTreeSet<String> {
    props
        .get("panel")
        .and_then(|panel| panel.get("navigation"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|group| group.get("label").and_then(Value::as_str) == Some(group_label))
        .and_then(|group| group.get("items").and_then(Value::as_array))
        .into_iter()
        .flatten()
        .filter_map(|item| item.get("label").and_then(Value::as_str).map(str::to_owned))
        .collect()
}

#[laravel::test]
async fn admin_panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&admin::panel());
}

#[laravel::test]
async fn login_supports_email_phone_and_case_insensitive_employee_code(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

    let password = hash::make("Secret@123").await?;
    let staff = create!(User::factory() {
        email: "staff@tms.local",
        phone: Some("0912345678"),
        employee_code: Some("NV001"),
        password: password,
        is_active: true,
    })
    .await?;
    assign_role(&staff, "Nhân viên điều phối").await?;

    app.get("/admin").await.assert_redirect_to("/admin/login");
    app.get("/admin/login")
        .await
        .assert_ok()
        .assert_halogen()
        .component("Halogen/Auth/Login");

    for identifier in ["staff@tms.local", "84912345678", "nv001"] {
        let login_response = app
            .post("/admin/login")
            .json(json!({
                "identifier": identifier,
                "password": "Secret@123",
                "remember": false,
            }))
            .await;
        login_response.assert_redirect_to("/admin");
        app.get("/admin").with_cookies_from(&login_response).await.assert_ok();
    }

    Ok(())
}

#[laravel::test]
async fn inactive_and_driver_accounts_are_denied_login_and_panel_access(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

    let password = hash::make("Secret@123").await?;
    let inactive_admin = create!(User::factory() {
        email: "locked@tms.local",
        password: password.clone(),
        is_active: false,
    })
    .await?;
    assign_role(&inactive_admin, "super_admin").await?;

    let driver_user = create!(User::factory() {
        email: "driver@tms.local",
        password: password,
        is_active: true,
    })
    .await?;
    assign_role(&driver_user, "driver").await?;

    app.post("/admin/login")
        .json(json!({ "identifier": "locked@tms.local", "password": "Secret@123" }))
        .await
        .assert_unprocessable();

    app.post("/admin/login")
        .json(json!({ "identifier": "driver@tms.local", "password": "Secret@123" }))
        .await
        .assert_unprocessable();

    app.get("/admin").acting_as(&inactive_admin).await.assert_forbidden();
    app.get("/admin").acting_as(&driver_user).await.assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn login_rate_limits_after_five_failures_with_429(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

    let password = hash::make("Secret@123").await?;
    let staff = create!(User::factory() {
        email: "throttle@tms.local",
        password: password,
        is_active: true,
    })
    .await?;
    assign_role(&staff, "Nhân viên điều phối").await?;

    for _ in 0..5 {
        app.post("/admin/login")
            .json(json!({
                "identifier": "throttle@tms.local",
                "password": "WrongPassword",
            }))
            .await
            .assert_unprocessable();
    }

    app.post("/admin/login")
        .json(json!({
            "identifier": "throttle@tms.local",
            "password": "WrongPassword",
        }))
        .await
        .assert_too_many_requests();

    Ok(())
}

#[laravel::test]
async fn menu_groups_are_filtered_by_role_permissions(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

    let super_admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&super_admin, "super_admin").await?;

    let admin_page = app
        .get("/admin")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_halogen();
    let admin_groups = navigation_groups(&admin_page.page().props);
    assert_eq!(
        admin_groups,
        BTreeSet::from([
            "Tổng quan".to_owned(),
            "Vận hành".to_owned(),
            "Cước vận chuyển".to_owned(),
            "Quản lý".to_owned(),
            "Hoạt động".to_owned(),
            "Bảo dưỡng".to_owned(),
            "Cấu hình".to_owned(),
        ])
    );

    let billing_staff = create!(User::factory() { is_active: true }).await?;
    assign_role(&billing_staff, "Nhân viên thanh toán").await?;
    let billing_page = app
        .get("/admin")
        .acting_as(&billing_staff)
        .await
        .assert_ok()
        .assert_halogen();
    assert_eq!(
        navigation_groups(&billing_page.page().props),
        BTreeSet::from([
            "Tổng quan".to_owned(),
            "Vận hành".to_owned(),
            "Cước vận chuyển".to_owned(),
            "Quản lý".to_owned(),
        ])
    );

    let view_orders_role = create!(Role {
        name: "Chỉ xem đơn hàng",
    })
    .await?;
    let view_order_perm = Permission::query()
        .filter(Permission::name.eq("ViewAny:Order"))
        .first_or_fail()
        .await?;
    roles::sync_permissions(view_orders_role.id, &[view_order_perm.id]).await?;

    let order_viewer = create!(User::factory() { is_active: true }).await?;
    roles::sync_user_roles(order_viewer.id, &[view_orders_role.id]).await?;
    let viewer_page = app
        .get("/admin")
        .acting_as(&order_viewer)
        .await
        .assert_ok()
        .assert_halogen();
    let viewer_groups = navigation_groups(&viewer_page.page().props);
    assert_eq!(viewer_groups, BTreeSet::from(["Vận hành".to_owned()]));
    assert_eq!(
        navigation_items_for_group(&viewer_page.page().props, "Vận hành"),
        BTreeSet::from(["Đơn hàng".to_owned()])
    );

    Ok(())
}

#[laravel::test]
async fn role_resource_crud_and_authorization(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

    let super_admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&super_admin, "super_admin").await?;

    let billing_staff = create!(User::factory() { is_active: true }).await?;
    assign_role(&billing_staff, "Nhân viên thanh toán").await?;

    app.halogen()
        .index::<RoleResource>()
        .acting_as(&billing_staff)
        .await
        .assert_forbidden();

    let view_any_order = Permission::query()
        .filter(Permission::name.eq("ViewAny:Order"))
        .first_or_fail()
        .await?;
    let view_any_trip = Permission::query()
        .filter(Permission::name.eq("ViewAny:Trip"))
        .first_or_fail()
        .await?;

    app.halogen()
        .store_raw::<RoleResource>(json!({
            "name": "Kiểm soát viên",
            "permissions": [view_any_order.id.to_string()],
        }))
        .acting_as(&super_admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo vai trò");

    let created = Role::query()
        .filter(Role::name.eq("Kiểm soát viên"))
        .first_or_fail()
        .await?;

    app.halogen()
        .index::<RoleResource>()
        .acting_as(&super_admin)
        .await
        .assert_halogen()
        .resource::<RoleResource>()
        .assert_can_see_table_records([created.id]);

    app.halogen()
        .update_raw::<RoleResource>(
            created.id,
            json!({
                "name": "Kiểm soát viên",
                "permissions": [view_any_trip.id.to_string()],
            }),
        )
        .acting_as(&super_admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã cập nhật vai trò");

    let viewer = create!(User::factory() { is_active: true }).await?;
    roles::sync_user_roles(viewer.id, &[created.id]).await?;
    assert!(!viewer.has_permission("ViewAny:Order").await?);
    assert!(viewer.has_permission("ViewAny:Trip").await?);

    app.halogen()
        .edit::<RoleResource>(created.id)
        .acting_as(&billing_staff)
        .await
        .assert_forbidden();

    app.halogen()
        .update_raw::<RoleResource>(
            created.id,
            json!({
                "name": "Kiểm soát viên",
                "permissions": [view_any_order.id.to_string()],
            }),
        )
        .acting_as(&billing_staff)
        .await
        .assert_redirect();
    assert!(!viewer.has_permission("ViewAny:Order").await?);

    let dispatch_manager = create!(User::factory() { is_active: true }).await?;
    assign_role(&dispatch_manager, "Quản lý điều phối").await?;
    let dispatch_manager_role = Role::query()
        .filter(Role::name.eq("Quản lý điều phối"))
        .first_or_fail()
        .await?;

    app.halogen()
        .edit::<RoleResource>(dispatch_manager_role.id)
        .acting_as(&dispatch_manager)
        .await
        .assert_forbidden();

    app.halogen()
        .update_raw::<RoleResource>(
            dispatch_manager_role.id,
            json!({
                "name": "Quản lý điều phối",
                "permissions": [view_any_order.id.to_string()],
            }),
        )
        .acting_as(&dispatch_manager)
        .await
        .assert_redirect();
    assert!(!dispatch_manager.has_permission("Update:Role").await?);

    Ok(())
}

#[laravel::test]
async fn staff_accounts_page_hides_drivers_and_enforces_permissions(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

    let super_admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&super_admin, "super_admin").await?;

    let billing_staff = create!(User::factory() { is_active: true }).await?;
    assign_role(&billing_staff, "Nhân viên thanh toán").await?;

    let driver_user = create!(User::factory() {
        name: "Tài xế ẩn",
        is_active: true,
    })
    .await?;
    assign_role(&driver_user, "driver").await?;

    app.get("/admin/nhan-vien")
        .acting_as(&billing_staff)
        .await
        .assert_forbidden();

    let dispatcher_role = Role::query()
        .filter(Role::name.eq("Nhân viên điều phối"))
        .first_or_fail()
        .await?;

    app.halogen()
        .index::<StaffAccountResource>()
        .acting_as(&super_admin)
        .await
        .assert_halogen()
        .resource::<StaffAccountResource>()
        .assert_can_see_table_records([billing_staff.id])
        .assert_can_not_see_table_records([driver_user.id]);

    app.halogen()
        .store_raw::<StaffAccountResource>(json!({
            "name": "Nhân viên mới",
            "email": "newstaff@tms.local",
            "employee_code": "NV099",
            "phone": "0988776655",
            "is_active": true,
            "password": "Staff@123456",
            "roles": [dispatcher_role.id.to_string()],
        }))
        .acting_as(&super_admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo tài khoản nhân viên");

    let created_staff = User::query()
        .filter(User::email.eq("newstaff@tms.local"))
        .first_or_fail()
        .await?;
    assert!(created_staff.has_role("Nhân viên điều phối").await?);
    assert!(created_staff.can_access_admin_panel().await?);

    Ok(())
}

#[laravel::test]
async fn role_and_staff_forms_enforce_max_length_255_with_422(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

    let super_admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&super_admin, "super_admin").await?;

    let over_limit = "a".repeat(300);
    let over_email = format!("{}@tms.local", "a".repeat(260));

    app.halogen()
        .store_raw::<RoleResource>(json!({
            "name": over_limit,
            "permissions": [],
        }))
        .acting_as(&super_admin)
        .await
        .assert_invalid(&["name"]);

    app.halogen()
        .store_raw::<StaffAccountResource>(json!({
            "name": over_limit,
            "email": over_email,
            "employee_code": over_limit,
            "phone": over_limit,
            "is_active": true,
            "password": "Staff@123456",
            "roles": [],
        }))
        .acting_as(&super_admin)
        .await
        .assert_invalid(&["name", "email", "employee_code", "phone"]);

    Ok(())
}

#[laravel::test]
async fn out_of_range_record_ids_return_404_instead_of_500(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

    let super_admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&super_admin, "super_admin").await?;

    let overflow_id = u64::MAX.to_string();

    for base in ["/admin/roles", "/admin/nhan-vien"] {
        app.get(format!("{base}/{overflow_id}"))
            .acting_as(&super_admin)
            .await
            .assert_not_found();

        app.get(format!("{base}/{overflow_id}/edit"))
            .acting_as(&super_admin)
            .await
            .assert_not_found();

        app.patch(format!("{base}/{overflow_id}"))
            .json(json!({ "name": "Updated" }))
            .acting_as(&super_admin)
            .await
            .assert_not_found();

        app.post(format!("{base}/{overflow_id}/actions/delete"))
            .json(json!({}))
            .acting_as(&super_admin)
            .await
            .assert_not_found();
    }

    Ok(())
}

#[laravel::test]
async fn staff_phone_normalizes_and_duplicate_or_invalid_relations_return_422(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;

    let super_admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&super_admin, "super_admin").await?;

    let dispatcher_role = Role::query()
        .filter(Role::name.eq("Nhân viên điều phối"))
        .first_or_fail()
        .await?;
    let driver_role = Role::query().filter(Role::name.eq("driver")).first_or_fail().await?;

    app.halogen()
        .store_raw::<StaffAccountResource>(json!({
            "name": "Nhân viên chuẩn hóa",
            "email": "NormStaff@tms.local",
            "employee_code": "NV777",
            "phone": "84911223344",
            "is_active": true,
            "password": "Staff@123456",
            "roles": [dispatcher_role.id.to_string()],
        }))
        .acting_as(&super_admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Đã tạo tài khoản nhân viên");

    let saved = User::query()
        .filter(User::email.eq("NormStaff@tms.local"))
        .first_or_fail()
        .await?;
    assert_eq!(saved.phone.as_deref(), Some("0911223344"));

    app.halogen()
        .store_raw::<StaffAccountResource>(json!({
            "name": "Trùng SĐT",
            "email": "unique1@tms.local",
            "employee_code": "NV778",
            "phone": "0911223344",
            "is_active": true,
            "password": "Staff@123456",
            "roles": [dispatcher_role.id.to_string()],
        }))
        .acting_as(&super_admin)
        .await
        .assert_invalid(&["phone"]);

    app.halogen()
        .store_raw::<StaffAccountResource>(json!({
            "name": "Trùng email & mã NV",
            "email": "normstaff@tms.local",
            "employee_code": "nv777",
            "phone": "0911223399",
            "is_active": true,
            "password": "Staff@123456",
            "roles": [dispatcher_role.id.to_string()],
        }))
        .acting_as(&super_admin)
        .await
        .assert_invalid(&["email", "employee_code"]);

    for bad_role in ["999999", &u64::MAX.to_string(), &driver_role.id.to_string()] {
        app.halogen()
            .store_raw::<StaffAccountResource>(json!({
                "name": "Sai vai trò",
                "email": "badrole@tms.local",
                "is_active": true,
                "password": "Staff@123456",
                "roles": [bad_role],
            }))
            .acting_as(&super_admin)
            .await
            .assert_invalid(&["roles"]);
    }

    for bad_perm in ["999999", &u64::MAX.to_string()] {
        app.halogen()
            .store_raw::<RoleResource>(json!({
                "name": "Vai trò sai quyền",
                "permissions": [bad_perm],
            }))
            .acting_as(&super_admin)
            .await
            .assert_invalid(&["permissions"]);
    }

    Ok(())
}
