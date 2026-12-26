use app::models::{Role, Trip, TripCheckpoint, TripPhoto, User};
use app::seeders;
use app::support::tracking_url::{sign_export_url, sign_tracking_url};
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

fn public_api_app() -> Application {
    app::testing::configure()
        .with_env("APP_KEY", "base64:12Jl/NEsq+hiMD0UhRc2XMAgMb5Cqw2UwEugbuv8HDM=")
        .with_env("TMS_PUBLIC_API_KEY", "test-public-api-key")
        .create()
}

async fn assign_role(app: &Application, user: &User, role_name: &str) -> laravel::Result<()> {
    app.seed(seeders::roles).await;

    let role = Role::query().filter(Role::name.eq(role_name)).first_or_fail().await?;
    app::actions::roles::sync_user_roles(user.id, &[role.id]).await
}

#[laravel::test(app = public_api_app)]
async fn public_vehicle_search_requires_the_configured_api_key(app: Application) {
    app.get("/api/public/vehicles/search?q=29H").await.assert_unauthorized();

    app.get("/api/public/vehicles/search?q=29H")
        .header("x-api-key", "wrong-key")
        .await
        .assert_unauthorized();

    app.get("/api/public/vehicles/search?q=29H")
        .header("x-api-key", "test-public-api-key")
        .await
        .assert_ok();
}

#[laravel::test(app = public_api_app)]
async fn public_vehicle_search_is_limited_to_sixty_requests_per_minute(app: Application) {
    app.travel_to(laravel::now());
    for _ in 0..60 {
        app.get("/api/public/vehicles/search?q=29H")
            .header("x-api-key", "test-public-api-key")
            .await
            .assert_ok();
    }

    app.get("/api/public/vehicles/search?q=29H")
        .header("x-api-key", "test-public-api-key")
        .await
        .assert_status(429);
}

#[laravel::test(app = public_api_app)]
async fn signed_tracking_link_ignores_social_tracking_parameters(app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().create().await?;
    let expires_at = laravel::now().plus(1.hours());
    let signed_url = sign_tracking_url(&format!("/theo-doi/{}/vi-tri", trip.id), expires_at);

    app.get(format!("{signed_url}&zarsrc=30&utm_medium=zalo&fbclid=abc"))
        .await
        .assert_ok()
        .assert_json_path("trip_id", trip.id);

    Ok(())
}

#[laravel::test(app = public_api_app)]
async fn signed_tracking_links_are_limited_to_120_requests_per_minute(app: Application) -> laravel::Result<()> {
    app.travel_to(laravel::now());
    let trip = Trip::factory().create().await?;
    let signed_url = sign_tracking_url(&format!("/theo-doi/{}/vi-tri", trip.id), laravel::now().plus(1.hours()));
    for _ in 0..120 {
        app.get(&signed_url).await.assert_ok();
    }

    app.get(&signed_url).await.assert_status(429);

    Ok(())
}

#[laravel::test(app = public_api_app)]
async fn signed_vehicle_tracking_link_returns_the_vehicle_position(app: Application) -> laravel::Result<()> {
    let vehicle = app::models::Vehicle::factory().create().await?;
    let signed_url = sign_tracking_url(
        &format!("/vi-tri-xe/{}/vi-tri", vehicle.id),
        laravel::now().plus(1.hours()),
    );

    app.get(format!("{signed_url}&zarsrc=30&utm_medium=zalo&fbclid=abc"))
        .await
        .assert_ok()
        .assert_json_path("vehicle_id", vehicle.id);

    Ok(())
}

#[laravel::test(app = public_api_app)]
async fn expired_tracking_link_is_forbidden(app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().create().await?;
    let expires_at = laravel::now().minus(1.minutes());
    let signed_url = sign_tracking_url(&format!("/theo-doi/{}/vi-tri", trip.id), expires_at);

    app.get(signed_url).await.assert_forbidden();

    Ok(())
}

#[laravel::test(app = public_api_app)]
async fn trip_photo_download_requires_permission_and_returns_a_zip(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let trip = Trip::factory().create().await?;
    let checkpoint = create!(TripCheckpoint::factory() { trip: &trip }).await?;
    let photo = create!(TripPhoto::factory() {
        trip_checkpoint: &checkpoint,
        photo_path: "trips/test-photo.jpg",
    })
    .await?;
    storage::put(&photo.photo_path, b"photo bytes").await?;

    let unauthorized = User::factory().create().await?;
    app.get(format!("/trips/{}/photos/download", trip.id))
        .acting_as(&unauthorized)
        .await
        .assert_forbidden();

    let authorized = User::factory().create().await?;
    assign_role(&app, &authorized, "super_admin").await?;
    let response = app
        .get(format!("/trips/{}/photos/download", trip.id))
        .acting_as(&authorized)
        .await;
    response
        .assert_ok()
        .assert_header_contains("content-type", "application/zip");

    assert!(response.bytes().starts_with(b"PK"));
    disk.assert_exists(&photo.photo_path).await;

    Ok(())
}

#[laravel::test(app = public_api_app)]
async fn signed_trip_excel_download_is_private_to_the_requesting_user(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let owner = User::factory().create().await?;
    let other_user = User::factory().create().await?;
    let export_id = "trip-export-123";
    let export_path = format!("exports/trip-excel/{export_id}.xlsx");
    storage::put(&export_path, b"xlsx bytes").await?;
    let signed_url = sign_export_url(export_id, owner.id, laravel::now().plus(24.hours()));

    let download_name = format!("{export_id}.xlsx");
    app.get(&signed_url)
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_download(&download_name);

    app.get(&signed_url).acting_as(&other_user).await.assert_forbidden();

    disk.assert_exists(&export_path).await;

    Ok(())
}

#[laravel::test(app = public_api_app)]
async fn privacy_policy_is_public(app: Application) {
    app.get("/privacy-policy").await.assert_ok();
}
