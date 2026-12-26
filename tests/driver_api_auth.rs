use app::actions::{auth, roles};
use app::models::{Driver, DriverShift, Role, User};
use app::seeders;
use laravel::hash;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn assign_role(app: &Application, user: &User, role_name: &str) -> laravel::Result<()> {
    app.seed(seeders::roles).await;

    let role = Role::query().filter(Role::name.eq(role_name)).first_or_fail().await?;
    roles::sync_user_roles(user.id, &[role.id]).await
}

async fn driver_with_token(app: &Application) -> laravel::Result<(User, String)> {
    let user = create!(User::factory() {
        is_active: true,
        phone: "0965455995",
    })
    .await?;
    assign_role(app, &user, "driver").await?;

    let token = auth::issue_api_token(&user, "driver-app").await?;
    Ok((user, token))
}

#[laravel::test]
async fn driver_login_returns_app_version_and_revokes_previous_tokens(app: Application) -> laravel::Result<()> {
    let (user, old_token) = driver_with_token(&app).await?;

    app.post("/api/driver/login")
        .json(json!({
            "login": user.email,
            "password": "password",
        }))
        .await
        .assert_ok()
        .assert_json_path_where("app_version.latest_version", |value: String| !value.is_empty())
        .assert_json_path_where("token", |value: String| !value.is_empty());

    app.post("/api/driver/fcm-token")
        .token(&old_token)
        .json(json!({ "fcm_token": "device-token" }))
        .await
        .assert_unauthorized();

    app.get("/api/driver/shifts/active")
        .token(&old_token)
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn driver_version_is_public(app: Application) {
    app.get("/api/driver/version")
        .await
        .assert_ok()
        .assert_json_path_where("latest_version", |value: String| !value.is_empty())
        .assert_json_path_where("min_version", |value: String| !value.is_empty())
        .assert_json_path_where("release_notes", |value: String| !value.is_empty())
        .assert_json_path_where("store_urls", |value: serde_json::Value| value.is_object());
}

#[laravel::test]
async fn driver_can_log_in_with_a_phone_starting_with_84(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        is_active: true,
        phone: "0965455995",
    })
    .await?;
    assign_role(&app, &user, "driver").await?;
    let driver = create!(Driver::factory() { user: &user }).await?;
    let shift = create!(DriverShift::factory() { driver: &driver }).await?;

    app.post("/api/driver/login")
        .json(json!({
            "login": "84965455995",
            "password": "password",
            "fcm_token": "phone-device-token",
        }))
        .await
        .assert_ok()
        .assert_json_structure(json!({
            "user": ["id", "name", "phone"],
            "token": null,
            "shift": ["id"],
        }))
        .assert_json_path("user.id", user.id)
        .assert_json_path("shift.id", shift.id);

    Ok(())
}

#[laravel::test]
async fn locked_drivers_and_office_staff_cannot_log_in(app: Application) -> laravel::Result<()> {
    let locked_driver = create!(User::factory() {
        is_active: false,
        phone: "0912345678",
    })
    .await?;
    assign_role(&app, &locked_driver, "driver").await?;
    let office_staff = create!(User::factory() { is_active: true }).await?;

    app.post("/api/driver/login")
        .json(json!({ "login": "0912345678", "password": "password" }))
        .await
        .assert_forbidden();
    app.post("/api/driver/login")
        .json(json!({ "login": office_staff.email, "password": "password" }))
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn driver_login_is_limited_to_five_attempts_per_minute(app: Application) {
    for _ in 0..5 {
        app.post("/api/driver/login")
            .json(json!({ "login": "missing-user", "password": "wrong" }))
            .await
            .assert_unauthorized();
    }

    app.post("/api/driver/login")
        .json(json!({ "login": "missing-user", "password": "wrong" }))
        .await
        .assert_status(429);
}

#[laravel::test]
async fn driver_endpoints_require_a_bearer_token(app: Application) {
    app.post("/api/driver/fcm-token")
        .json(json!({ "fcm_token": "device-token" }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn driver_can_update_the_fcm_token(app: Application) -> laravel::Result<()> {
    let (user, token) = driver_with_token(&app).await?;

    app.post("/api/driver/fcm-token")
        .token(&token)
        .json(json!({ "fcm_token": "updated-device-token" }))
        .await
        .assert_ok();

    let updated = User::find_or_fail(user.id).await?;
    assert_eq!(updated.fcm_token.as_deref(), Some("updated-device-token"));
    assert!(updated.fcm_token_updated_at.is_some());

    Ok(())
}

#[laravel::test]
async fn driver_must_supply_the_current_password_to_change_it(app: Application) -> laravel::Result<()> {
    let (user, token) = driver_with_token(&app).await?;

    app.post("/api/driver/change-password")
        .token(&token)
        .json(json!({
            "current_password": "wrong-password",
            "new_password": "new-password",
        }))
        .await
        .assert_status(422);
    assert!(hash::check("password", &user.password).await);

    app.post("/api/driver/change-password")
        .token(&token)
        .json(json!({
            "current_password": "password",
            "new_password": "new-password",
        }))
        .await
        .assert_ok();

    let updated = User::find_or_fail(user.id).await?;
    assert!(hash::check("new-password", &updated.password).await);

    Ok(())
}

#[laravel::test]
async fn driver_logout_revokes_the_current_token(app: Application) -> laravel::Result<()> {
    let (_, token) = driver_with_token(&app).await?;

    app.post("/api/driver/logout").token(&token).await.assert_ok();
    app.post("/api/driver/fcm-token")
        .token(&token)
        .json(json!({ "fcm_token": "device-token" }))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn driver_can_request_account_deletion(app: Application) -> laravel::Result<()> {
    let (_, token) = driver_with_token(&app).await?;

    app.post("/api/driver/account/delete-request")
        .token(&token)
        .await
        .assert_status(202)
        .assert_json(json!({ "ok": true }));

    Ok(())
}
