use app::actions::{orders, trips};
use app::jobs::notifications::SendFcmNotification;
use app::models::{Driver, Notification, Order, Trip, TripStatus, User};
use app::services::notifications::{NewNotification, NotificationError, mark_read, notify};
use laravel::http::Method;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{db, queue};

fn assert_notification_error(result: laravel::Result<()>, expected: NotificationError) {
    let error = result.expect_err("expected NotificationError");
    let actual = error
        .downcast_ref::<NotificationError>()
        .unwrap_or_else(|| panic!("expected NotificationError, got: {error:?}"));
    assert_eq!(*actual, expected);
}

#[laravel::test]
async fn notify_saves_db_row_and_pushes_single_fcm_message(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with(
        "fcm.googleapis.com/*",
        client::response()
            .status(200)
            .json(json!({ "name": "projects/tms/messages/1" })),
    );
    let user_a = create!(User::factory() {
        fcm_token: "fcm_token_anh_a",
    })
    .await?;

    notify(NewNotification {
        user_id: user_a.id,
        kind: "trip_sent".to_owned(),
        title: "Lệnh chuyến mới".to_owned(),
        body: "Bạn được giao đơn ASG-100".to_owned(),
        data: json!({ "order_code": "ASG-100" }),
        dedupe_key: format!("trip_sent:ASG-100:{}", user_a.id),
    })
    .await?;

    let saved = Notification::query()
        .filter(Notification::user_id.eq(user_a.id))
        .get()
        .await?;
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].kind, "trip_sent");
    assert!(saved[0].fcm_sent_at.is_some());
    assert!(saved[0].read_at.is_none());

    let expected_id = saved[0].id.to_string();
    http.assert_sent_count(1);
    http.assert_sent(|request| {
        let body = request.data();
        let raw = String::from_utf8_lossy(request.body());
        request.method() == Method::POST
            && body["message"]["token"] == "fcm_token_anh_a"
            && body["message"]["android"]["collapse_key"] == expected_id
            && body["message"]["android"]["notification"]["tag"] == expected_id
            && raw.contains("ASG-100")
    });

    Ok(())
}

#[laravel::test]
async fn duplicate_dedupe_key_creates_only_one_notification_and_sends_once(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with(
        "fcm.googleapis.com/*",
        client::response()
            .status(200)
            .json(json!({ "name": "projects/tms/messages/1" })),
    );
    let user_a = create!(User::factory() {
        fcm_token: "fcm_token_anh_a",
    })
    .await?;

    let payload = || NewNotification {
        user_id: user_a.id,
        kind: "trip_sent".to_owned(),
        title: "Lệnh chuyến mới".to_owned(),
        body: "Bạn được giao đơn ASG-100".to_owned(),
        data: json!({ "order_code": "ASG-100" }),
        dedupe_key: format!("trip_sent:ASG-100:{}", user_a.id),
    };

    notify(payload()).await?;
    notify(payload()).await?;

    assert_eq!(
        Notification::query()
            .filter(Notification::user_id.eq(user_a.id))
            .count()
            .await?,
        1
    );
    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn unregistered_fcm_response_clears_user_token_without_retrying(app: Application) -> laravel::Result<()> {
    let http = client::fake().with(
        "fcm.googleapis.com/*",
        client::response().status(404).json(json!({
            "error": {
                "code": 404,
                "message": "Requested entity was not found.",
                "status": "NOT_FOUND",
                "details": [{ "errorCode": "UNREGISTERED" }]
            }
        })),
    );
    let user_a = create!(User::factory() {
        fcm_token: "stale_device_token",
    })
    .await?;
    let notif = create!(Notification::factory() {
        user: &user_a,
        kind: "trip_sent",
    })
    .await?;

    app.job(SendFcmNotification {
        notification_id: notif.id,
    })
    .await
    .assert_succeeded();

    http.assert_sent_count(1);
    let reloaded_user = User::find_or_fail(user_a.id).await?;
    assert!(reloaded_user.fcm_token.is_none());

    Ok(())
}

#[laravel::test]
async fn replaying_job_when_fcm_sent_at_is_already_set_does_not_resend(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let user_a = create!(User::factory() {
        fcm_token: "fcm_token_anh_a",
    })
    .await?;
    let notif = create!(Notification::factory() {
        user: &user_a,
        fcm_sent_at: laravel::now(),
    })
    .await?;

    app.job(SendFcmNotification {
        notification_id: notif.id,
    })
    .await
    .assert_succeeded();

    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn only_owner_can_mark_notification_as_read(_app: Application) -> laravel::Result<()> {
    let user_a = User::factory().create().await?;
    let user_b = User::factory().create().await?;
    let notif = create!(Notification::factory() { user: &user_a }).await?;

    let forbidden = mark_read(notif.id, &user_b).await;
    assert_notification_error(forbidden, NotificationError::Forbidden);
    assert!(Notification::find_or_fail(notif.id).await?.read_at.is_none());

    mark_read(notif.id, &user_a).await?;
    assert!(Notification::find_or_fail(notif.id).await?.read_at.is_some());

    Ok(())
}

#[laravel::test]
async fn notify_inside_rolled_back_transaction_does_not_persist_or_queue(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user_a = create!(User::factory() {
        fcm_token: "fcm_token_anh_a",
    })
    .await?;

    let _ = db::transaction(async |_| -> laravel::Result<()> {
        notify(NewNotification {
            user_id: user_a.id,
            kind: "trip_cancelled".to_owned(),
            title: "Hủy chuyến".to_owned(),
            body: "Đơn ASG-101 đã hủy".to_owned(),
            data: json!({ "order_code": "ASG-101" }),
            dedupe_key: "trip_cancelled:101".to_owned(),
        })
        .await?;

        Err(laravel::Error::msg("simulated rollback"))
    })
    .await;

    assert_eq!(Notification::query().count().await?, 0);
    queue.assert_nothing_pushed();

    Ok(())
}

#[laravel::test]
async fn sending_order_creates_driver_notification_and_pushes_order_code(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with(
        "fcm.googleapis.com/*",
        client::response()
            .status(200)
            .json(json!({ "name": "projects/tms/messages/2" })),
    );
    let driver_user = create!(User::factory() {
        fcm_token: "driver_a_token",
    })
    .await?;
    let driver = create!(Driver::factory() { user: &driver_user }).await?;
    let order = create!(Order::factory() { order_code: "ASG-100" }).await?;
    create!(Trip::factory() {
        order: &order,
        driver: &driver,
    })
    .await?;

    orders::send(order.id).await?;

    let saved = Notification::query()
        .filter(Notification::user_id.eq(driver_user.id))
        .first_or_fail()
        .await?;
    assert_eq!(saved.kind, "trip_sent");
    assert!(saved.fcm_sent_at.is_some());

    http.assert_sent_count(1);
    http.assert_sent(|request| String::from_utf8_lossy(request.body()).contains("ASG-100"));

    Ok(())
}

#[laravel::test]
async fn missing_fcm_token_skips_http_and_transient_error_fails_for_retry(app: Application) -> laravel::Result<()> {
    let http = client::fake().with(
        "fcm.googleapis.com/*",
        client::response().status(503).body("unavailable"),
    );

    let without_token = create!(User::factory() { fcm_token: None }).await?;
    notify(NewNotification {
        user_id: without_token.id,
        kind: "trip_sent".to_owned(),
        title: "Chuyến mới".to_owned(),
        body: "ASG-102".to_owned(),
        data: json!({}),
        dedupe_key: "no_token:102".to_owned(),
    })
    .await?;
    http.assert_nothing_sent();

    let with_token = create!(User::factory() {
        fcm_token: "valid_token_kept_on_503",
    })
    .await?;
    let notif = create!(Notification::factory() { user: &with_token }).await?;

    app.job(SendFcmNotification {
        notification_id: notif.id,
    })
    .await
    .assert_failed();

    assert_eq!(
        User::find_or_fail(with_token.id).await?.fcm_token.as_deref(),
        Some("valid_token_kept_on_503")
    );
    assert!(Notification::find_or_fail(notif.id).await?.fcm_sent_at.is_none());

    Ok(())
}

#[laravel::test]
async fn delivering_and_handover_trip_statuses_notify_driver_and_dispatcher(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with(
        "fcm.googleapis.com/*",
        client::response()
            .status(200)
            .json(json!({ "name": "projects/tms/messages/3" })),
    );
    let dispatcher = create!(User::factory() {
        fcm_token: "dispatcher_token",
    })
    .await?;
    let driver_user = create!(User::factory() {
        fcm_token: "driver_token",
    })
    .await?;
    let driver = create!(Driver::factory() { user: &driver_user }).await?;
    let order = create!(Order::factory() { order_code: "ASG-100" }).await?;
    let trip = create!(Trip::factory() {
        order: &order,
        driver: &driver,
        created_by: dispatcher.id,
        status: TripStatus::Delivering,
        started_at: "2026-12-26T08:00:00+07:00".parse::<laravel::time::Timestamp>()?,
    })
    .await?;

    trips::change_status(trip.id, TripStatus::Handover, "2026-12-26T09:00:00+07:00".parse()?).await?;
    trips::change_status(trip.id, TripStatus::Delivering, "2026-12-26T09:10:00+07:00".parse()?).await?;
    trips::change_status(trip.id, TripStatus::Delivered, "2026-12-26T10:00:00+07:00".parse()?).await?;

    let driver_kinds: Vec<String> = Notification::query()
        .filter(Notification::user_id.eq(driver_user.id))
        .order_by(Notification::id.asc())
        .pluck(Notification::kind)
        .await?;
    let dispatcher_kinds: Vec<String> = Notification::query()
        .filter(Notification::user_id.eq(dispatcher.id))
        .order_by(Notification::id.asc())
        .pluck(Notification::kind)
        .await?;

    assert_eq!(driver_kinds, vec!["trip_handover", "trip_delivered"]);
    assert_eq!(dispatcher_kinds, vec!["trip_handover", "trip_delivered"]);
    http.assert_sent_count(4);

    Ok(())
}

#[laravel::test]
async fn post_http_db_failure_allows_safe_retry_with_collapse_key_and_persists_fcm_sent_at(
    app: Application,
) -> laravel::Result<()> {
    let http = client::fake().with(
        "fcm.googleapis.com/*",
        client::response()
            .status(200)
            .json(json!({ "name": "projects/tms/messages/4" })),
    );
    let user_a = create!(User::factory() {
        fcm_token: "fcm_token_anh_a",
    })
    .await?;
    let notif = create!(Notification::factory() {
        user: &user_a,
        kind: "trip_sent",
    })
    .await?;

    db::query!(
        "CREATE FUNCTION fail_fcm_sent_at_update() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
             IF NEW.fcm_sent_at IS NOT NULL THEN
                 RAISE EXCEPTION 'simulated db failure after fcm push';
             END IF;
             RETURN NEW;
         END $$"
    )
    .statement()
    .await?;
    db::query!(
        "CREATE TRIGGER test_fail_fcm_sent_at BEFORE UPDATE ON notifications
         FOR EACH ROW EXECUTE FUNCTION fail_fcm_sent_at_update()"
    )
    .statement()
    .await?;

    app.job(SendFcmNotification {
        notification_id: notif.id,
    })
    .await
    .assert_failed();

    http.assert_sent_count(1);
    assert!(Notification::find_or_fail(notif.id).await?.fcm_sent_at.is_none());

    db::query!("DROP TRIGGER test_fail_fcm_sent_at ON notifications")
        .statement()
        .await?;
    db::query!("DROP FUNCTION fail_fcm_sent_at_update()")
        .statement()
        .await?;

    app.job(SendFcmNotification {
        notification_id: notif.id,
    })
    .attempt(2)
    .await
    .assert_succeeded();

    http.assert_sent_count(2);
    assert!(Notification::find_or_fail(notif.id).await?.fcm_sent_at.is_some());

    let expected_collapse = notif.id.to_string();
    for request in http.sent() {
        let body = request.data();
        assert_eq!(body["message"]["android"]["collapse_key"], expected_collapse);
        assert_eq!(body["message"]["android"]["notification"]["tag"], expected_collapse);
    }

    // Subsequent replay once fcm_sent_at is saved sends nothing.
    app.job(SendFcmNotification {
        notification_id: notif.id,
    })
    .attempt(3)
    .await
    .assert_succeeded();
    http.assert_sent_count(2);

    Ok(())
}
