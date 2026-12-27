use app::actions::roles;
use app::models::{Order, OvertimeRegistration, Permission, Role, TripKmReport, User};
use app::seeders;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Map, Value};

async fn assign_role(user: &User, role_name: &str) -> laravel::Result<()> {
    let role = Role::query().filter(Role::name.eq(role_name)).first_or_fail().await?;
    roles::sync_user_roles(user.id, &[role.id]).await?;
    Ok(())
}

fn navigation_groups(props: &Map<String, Value>) -> Vec<Value> {
    props
        .get("panel")
        .and_then(|panel| panel.get("navigation"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn group_labels(props: &Map<String, Value>) -> Vec<String> {
    navigation_groups(props)
        .iter()
        .filter_map(|group| group.get("label").and_then(Value::as_str).map(str::to_owned))
        .collect()
}

fn navigation_items(props: &Map<String, Value>) -> Vec<Value> {
    navigation_groups(props)
        .iter()
        .filter_map(|group| group.get("items").and_then(Value::as_array))
        .flatten()
        .cloned()
        .collect()
}

fn item_url_by_label(props: &Map<String, Value>, label: &str) -> String {
    navigation_items(props)
        .into_iter()
        .find(|item| item.get("label").and_then(Value::as_str) == Some(label))
        .and_then(|item| item.get("url").and_then(Value::as_str).map(str::to_owned))
        .unwrap_or_else(|| panic!("missing navigation item {label}"))
}

#[laravel::test]
async fn super_admin_sidebar_has_seven_ordered_groups_and_no_dead_links(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let super_admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&super_admin, "super_admin").await?;

    let page = app
        .get("/admin")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_halogen();
    let props = page.page().props.clone();

    assert_eq!(
        group_labels(&props),
        vec![
            "Tổng quan".to_owned(),
            "Vận hành".to_owned(),
            "Cước vận chuyển".to_owned(),
            "Quản lý".to_owned(),
            "Bảo dưỡng".to_owned(),
            "Hoạt động".to_owned(),
            "Cấu hình".to_owned(),
        ]
    );

    let urls: Vec<String> = navigation_items(&props)
        .into_iter()
        .filter_map(|item| item.get("url").and_then(Value::as_str).map(str::to_owned))
        .collect();
    assert!(!urls.is_empty());

    for dead in [
        "/admin/trip-km-reports",
        "/admin/trip-charges",
        "/admin/trip-settlements",
    ] {
        assert!(!urls.iter().any(|url| url == dead), "dead link still listed: {dead}");
    }

    for url in urls {
        let response = app.get(&url).acting_as(&super_admin).await;
        let status = response.status();
        assert!(
            status.is_success() || status.is_redirection(),
            "sidebar link {url} returned {status}"
        );
    }

    Ok(())
}

#[laravel::test]
async fn activity_log_navigation_item_lives_in_configuration_group(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let super_admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&super_admin, "super_admin").await?;

    let page = app
        .get("/admin")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_halogen();
    let props = page.page().props.clone();
    let group_label = navigation_groups(&props)
        .into_iter()
        .find(|group| {
            group.get("items").and_then(Value::as_array).is_some_and(|items| {
                items
                    .iter()
                    .any(|item| item.get("label").and_then(Value::as_str) == Some("Nhật ký hoạt động"))
            })
        })
        .and_then(|group| group.get("label").and_then(Value::as_str).map(str::to_owned));
    assert_eq!(group_label.as_deref(), Some("Cấu hình"));

    Ok(())
}

#[laravel::test]
async fn sidebar_lists_single_dashboard_item_under_overview(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let super_admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&super_admin, "super_admin").await?;

    let page = app
        .get("/admin")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_halogen();
    let props = page.page().props.clone();
    let items = navigation_items(&props);
    let dashboard_items: Vec<&Value> = items
        .iter()
        .filter(|item| item.get("label").and_then(Value::as_str) == Some("Bảng điều hành Vận tải"))
        .collect();
    assert_eq!(dashboard_items.len(), 1, "dashboard item must appear once");
    assert_eq!(dashboard_items[0].get("url").and_then(Value::as_str), Some("/admin"));
    assert!(
        items
            .iter()
            .all(|item| item.get("label").and_then(Value::as_str) != Some("Tổng quan")),
        "an ungrouped 'Tổng quan' duplicate must not render"
    );
    let overview = navigation_groups(&props)
        .into_iter()
        .find(|group| group.get("label").and_then(Value::as_str) == Some("Tổng quan"))
        .expect("Tổng quan group");
    let overview_labels: Vec<&str> = overview
        .get("items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| item.get("label").and_then(Value::as_str))
        .collect();
    assert_eq!(
        overview_labels
            .iter()
            .filter(|label| **label == "Bảng điều hành Vận tải")
            .count(),
        1
    );

    Ok(())
}

#[laravel::test]
async fn sidebar_badges_count_draft_orders_pending_km_reports_and_overtime(app: Application) -> laravel::Result<()> {
    seeders::roles().await?;
    let super_admin = create!(User::factory() { is_active: true }).await?;
    assign_role(&super_admin, "super_admin").await?;

    for _ in 0..3 {
        Order::factory().create().await?;
    }
    for _ in 0..2 {
        TripKmReport::factory().create().await?;
    }
    OvertimeRegistration::factory().create().await?;

    let page = app
        .get("/admin")
        .acting_as(&super_admin)
        .await
        .assert_ok()
        .assert_halogen();
    let props = page.page().props.clone();
    let orders_url = item_url_by_label(&props, "Đơn hàng");
    let trips_url = item_url_by_label(&props, "Chuyến đi");
    let overtime_url = item_url_by_label(&props, "Đăng ký tăng cường");

    let loaded = page.reload_only(&["navigationBadges"]).await;
    let badges = loaded.page().props["navigationBadges"]
        .as_object()
        .expect("navigationBadges object");
    assert_eq!(
        badges.get(&orders_url).and_then(|badge| badge["label"].as_str()),
        Some("3")
    );
    assert_eq!(
        badges.get(&trips_url).and_then(|badge| badge["label"].as_str()),
        Some("2")
    );
    assert_eq!(
        badges.get(&overtime_url).and_then(|badge| badge["label"].as_str()),
        Some("1")
    );

    Ok(())
}

#[laravel::test]
async fn billing_staff_role_sees_freight_group_and_hides_configuration_and_activity_log(
    app: Application,
) -> laravel::Result<()> {
    seeders::roles().await?;
    let role = create!(Role {
        name: "Nhân viên cước"
    })
    .await?;
    let mut names = Vec::new();
    for model in [
        "FreightRate",
        "WaitingFeeRate",
        "FeeType",
        "FeeRate",
        "RouteTravelTime",
        "TripCharge",
        "TripSettlement",
    ] {
        for (action, method) in [
            ("ViewAny", "view_any"),
            ("View", "view"),
            ("Create", "create"),
            ("Update", "update"),
            ("Delete", "delete"),
        ] {
            names.push(format!("{action}:{model}"));
            names.push(format!("{model}Policy::{method}"));
        }
    }
    names.push("View:TripStatisticsReport".to_owned());
    names.push("Settle:TripSettlement".to_owned());
    let permissions = Permission::query().filter(Permission::name.is_in(names)).get().await?;
    let permission_ids: Vec<u64> = permissions.iter().map(|permission| permission.id).collect();
    roles::sync_permissions(role.id, &permission_ids).await?;

    let billing_staff = create!(User::factory() { is_active: true }).await?;
    roles::sync_user_roles(billing_staff.id, &[role.id]).await?;

    let page = app
        .get("/admin")
        .acting_as(&billing_staff)
        .await
        .assert_ok()
        .assert_halogen();
    let props = page.page().props.clone();
    let groups = group_labels(&props);
    assert!(groups.contains(&"Cước vận chuyển".to_owned()));
    assert!(!groups.contains(&"Cấu hình".to_owned()));
    assert!(!groups.contains(&"Hoạt động".to_owned()));

    let labels: Vec<String> = navigation_items(&props)
        .into_iter()
        .filter_map(|item| item.get("label").and_then(Value::as_str).map(str::to_owned))
        .collect();
    for hidden in ["Vai trò", "Tài khoản nhân viên", "Nhật ký hoạt động"] {
        assert!(!labels.iter().any(|label| label == hidden), "leaked menu item {hidden}");
    }
    assert!(labels.iter().any(|label| label == "Đơn giá vận chuyển"));
    assert!(labels.iter().any(|label| label == "Bảng kê"));

    Ok(())
}
