use app::actions::trips::{TripStatusError, change_status};
use app::models::{Driver, Order, OrderStatus, Trip, TripKind, TripStatus, Vehicle};
use app::testing::{on_own_database, overlap};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn at(time: &str) -> Timestamp {
    time.parse().expect("valid timestamp")
}

fn assert_status_error(error: &laravel::Error, expected: &TripStatusError) {
    let actual = error
        .downcast_ref::<TripStatusError>()
        .unwrap_or_else(|| panic!("expected TripStatusError, got: {error:?}"));
    assert_eq!(actual, expected);
}

#[laravel::test]
async fn cargo_trip_follows_the_full_status_sequence(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().create().await?;

    let trip = change_status(trip.id, TripStatus::Started, at("2026-12-25T08:00:00+07:00")).await?;
    assert_eq!(trip.status, TripStatus::Started);

    let trip = change_status(trip.id, TripStatus::Delivering, at("2026-12-25T08:30:00+07:00")).await?;
    assert_eq!(trip.status, TripStatus::Delivering);

    let trip = change_status(trip.id, TripStatus::Delivered, at("2026-12-25T10:00:00+07:00")).await?;
    assert_eq!(trip.status, TripStatus::Delivered);

    let trip = change_status(trip.id, TripStatus::Completed, at("2026-12-25T11:30:00+07:00")).await?;
    assert_eq!(trip.status, TripStatus::Completed);

    Ok(())
}

#[laravel::test]
async fn cargo_trip_cannot_skip_from_started_to_delivered(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().started().create().await?;

    let error = change_status(trip.id, TripStatus::Delivered, at("2026-12-25T09:00:00+07:00"))
        .await
        .expect_err("skipping delivering must fail");

    assert_status_error(
        &error,
        &TripStatusError::NotAllowed {
            from: TripStatus::Started,
            to: TripStatus::Delivered,
        },
    );
    let saved = Trip::find_or_fail(trip.id).await?;
    assert_eq!(saved.status, TripStatus::Started);
    assert!(saved.delivered_at.is_none());

    Ok(())
}

#[laravel::test]
async fn trip_cannot_be_started_twice(_app: Application) -> laravel::Result<()> {
    let first_start = at("2026-12-25T08:00:00+07:00");
    let trip = create!(Trip::factory() {
        status: TripStatus::Started,
        started_at: first_start,
    })
    .await?;

    let error = change_status(trip.id, TripStatus::Started, at("2026-12-25T08:05:00+07:00"))
        .await
        .expect_err("starting twice must fail");

    assert_status_error(
        &error,
        &TripStatusError::NotAllowed {
            from: TripStatus::Started,
            to: TripStatus::Started,
        },
    );
    let saved = Trip::find_or_fail(trip.id).await?;
    assert_eq!(saved.status, TripStatus::Started);
    assert_eq!(saved.started_at, Some(first_start));

    Ok(())
}

#[laravel::test]
async fn empty_trip_completes_directly_without_delivered_at(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().empty_run().started().create().await?;
    let completed_at = at("2026-12-25T10:00:00+07:00");

    let trip = change_status(trip.id, TripStatus::Completed, completed_at).await?;

    assert_eq!(trip.status, TripStatus::Completed);
    assert!(trip.delivered_at.is_none());
    assert_eq!(trip.completed_at, Some(completed_at));

    Ok(())
}

#[laravel::test]
async fn maintenance_trip_rejects_delivering_and_completes_from_started(_app: Application) -> laravel::Result<()> {
    let trip = create!(Trip::factory() {
        kind: TripKind::Maintenance,
        order_id: None,
        status: TripStatus::Started,
        started_at: at("2026-12-25T08:00:00+07:00"),
    })
    .await?;

    let error = change_status(trip.id, TripStatus::Delivering, at("2026-12-25T08:30:00+07:00"))
        .await
        .expect_err("maintenance trip cannot enter delivering");

    assert_status_error(
        &error,
        &TripStatusError::NotAllowed {
            from: TripStatus::Started,
            to: TripStatus::Delivering,
        },
    );
    let saved = Trip::find_or_fail(trip.id).await?;
    assert_eq!(saved.status, TripStatus::Started);

    let completed = change_status(trip.id, TripStatus::Completed, at("2026-12-25T10:00:00+07:00")).await?;
    assert_eq!(completed.status, TripStatus::Completed);
    assert!(completed.delivered_at.is_none());

    Ok(())
}

#[laravel::test]
async fn cargo_trip_cannot_skip_delivery_straight_to_completed(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().started().create().await?;

    let error = change_status(trip.id, TripStatus::Completed, at("2026-12-25T10:00:00+07:00"))
        .await
        .expect_err("cargo trip cannot skip delivery");

    assert_status_error(
        &error,
        &TripStatusError::NotAllowed {
            from: TripStatus::Started,
            to: TripStatus::Completed,
        },
    );
    let saved = Trip::find_or_fail(trip.id).await?;
    assert_eq!(saved.status, TripStatus::Started);
    assert!(saved.completed_at.is_none());

    Ok(())
}

#[laravel::test]
async fn step_records_the_occurred_timestamp_rather_than_current_time(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-25T08:20:00+07:00"));
    let trip = Trip::factory().create().await?;
    let occurred_at = at("2026-12-25T08:00:00+07:00");

    let trip = change_status(trip.id, TripStatus::Started, occurred_at).await?;

    assert_eq!(trip.started_at, Some(occurred_at));

    Ok(())
}

#[laravel::test]
async fn delivered_and_completed_keep_their_own_timestamps(_app: Application) -> laravel::Result<()> {
    let trip = create!(Trip::factory() {
        status: TripStatus::Delivering,
        started_at: at("2026-12-25T08:00:00+07:00"),
    })
    .await?;
    let delivered_at = at("2026-12-25T10:00:00+07:00");
    let completed_at = at("2026-12-25T11:30:00+07:00");

    let trip = change_status(trip.id, TripStatus::Delivered, delivered_at).await?;
    let trip = change_status(trip.id, TripStatus::Completed, completed_at).await?;

    assert_eq!(trip.delivered_at, Some(delivered_at));
    assert_eq!(trip.completed_at, Some(completed_at));

    Ok(())
}

#[laravel::test]
async fn starting_an_unsent_trip_sets_sent_at_to_started_at(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().create().await?;
    let started_at = at("2026-12-25T08:00:00+07:00");

    let trip = change_status(trip.id, TripStatus::Started, started_at).await?;
    let order = Order::query()
        .with(Order::trip)
        .find_or_fail(trip.order_id.expect("cargo trip"))
        .await?;

    assert_eq!(trip.sent_at, Some(started_at));
    assert_eq!(trip.started_at, Some(started_at));
    assert_eq!(order.status(), OrderStatus::Sent);

    Ok(())
}

#[laravel::test]
async fn starting_a_sent_trip_preserves_existing_sent_at(_app: Application) -> laravel::Result<()> {
    let sent_at = at("2026-12-25T07:15:00+07:00");
    let started_at = at("2026-12-25T08:00:00+07:00");
    let trip = create!(Trip::factory() { sent_at: sent_at }).await?;

    let trip = change_status(trip.id, TripStatus::Started, started_at).await?;

    assert_eq!(trip.sent_at, Some(sent_at));
    assert_eq!(trip.started_at, Some(started_at));

    Ok(())
}

#[laravel::test]
async fn adding_a_delivery_stop_reopens_delivered_trip_and_clears_delivered_at(
    _app: Application,
) -> laravel::Result<()> {
    let trip = Trip::factory().delivered().create().await?;

    let trip = change_status(trip.id, TripStatus::Delivering, at("2026-12-25T10:15:00+07:00")).await?;
    let order = Order::query()
        .with(Order::trip)
        .find_or_fail(trip.order_id.expect("cargo trip"))
        .await?;

    assert_eq!(trip.status, TripStatus::Delivering);
    assert!(trip.delivered_at.is_none());
    assert_eq!(order.status(), OrderStatus::InTransit);

    Ok(())
}

#[laravel::test]
async fn completed_trip_cannot_reopen_to_delivering(_app: Application) -> laravel::Result<()> {
    let delivered_at = at("2026-12-25T10:00:00+07:00");
    let completed_at = at("2026-12-25T11:30:00+07:00");
    let trip = create!(Trip::factory() {
        status: TripStatus::Completed,
        started_at: at("2026-12-25T08:00:00+07:00"),
        delivered_at: delivered_at,
        completed_at: completed_at,
    })
    .await?;

    let error = change_status(trip.id, TripStatus::Delivering, at("2026-12-25T12:00:00+07:00"))
        .await
        .expect_err("completed trip cannot reopen");

    assert_status_error(
        &error,
        &TripStatusError::NotAllowed {
            from: TripStatus::Completed,
            to: TripStatus::Delivering,
        },
    );
    let saved = Trip::find_or_fail(trip.id).await?;
    assert_eq!(saved.status, TripStatus::Completed);
    assert_eq!(saved.delivered_at, Some(delivered_at));
    assert_eq!(saved.completed_at, Some(completed_at));

    Ok(())
}

#[laravel::test]
async fn trip_can_handover_mid_route_and_resume_keeping_started_at(_app: Application) -> laravel::Result<()> {
    let started_at = at("2026-12-25T08:00:00+07:00");
    let trip = create!(Trip::factory() {
        status: TripStatus::Delivering,
        started_at: started_at,
    })
    .await?;

    let trip = change_status(trip.id, TripStatus::Handover, at("2026-12-25T09:00:00+07:00")).await?;
    assert_eq!(trip.status, TripStatus::Handover);

    let trip = change_status(trip.id, TripStatus::Delivering, at("2026-12-25T09:10:00+07:00")).await?;
    assert_eq!(trip.status, TripStatus::Delivering);
    assert_eq!(trip.started_at, Some(started_at));

    Ok(())
}

#[laravel::test]
async fn delivered_trip_cannot_transition_to_handover(_app: Application) -> laravel::Result<()> {
    let trip = Trip::factory().delivered().create().await?;

    let error = change_status(trip.id, TripStatus::Handover, at("2026-12-25T10:15:00+07:00"))
        .await
        .expect_err("delivered trip cannot handover");

    assert_status_error(
        &error,
        &TripStatusError::NotAllowed {
            from: TripStatus::Delivered,
            to: TripStatus::Handover,
        },
    );
    let saved = Trip::find_or_fail(trip.id).await?;
    assert_eq!(saved.status, TripStatus::Delivered);

    Ok(())
}

#[laravel::test]
async fn empty_trip_in_handover_cannot_resume_to_delivering_but_can_resume_to_started(
    _app: Application,
) -> laravel::Result<()> {
    let started_at = at("2026-12-25T08:00:00+07:00");
    let trip = create!(Trip::factory() {
        kind: TripKind::Empty,
        order_id: None,
        status: TripStatus::Handover,
        started_at: started_at,
    })
    .await?;

    let error = change_status(trip.id, TripStatus::Delivering, at("2026-12-25T09:00:00+07:00"))
        .await
        .expect_err("empty trip cannot resume to delivering");

    assert_status_error(
        &error,
        &TripStatusError::NotAllowed {
            from: TripStatus::Handover,
            to: TripStatus::Delivering,
        },
    );

    let resumed = change_status(trip.id, TripStatus::Started, at("2026-12-25T09:05:00+07:00")).await?;
    assert_eq!(resumed.status, TripStatus::Started);
    assert_eq!(resumed.started_at, Some(started_at));

    Ok(())
}

#[laravel::test]
async fn dispatcher_can_roll_back_delivering_to_started(_app: Application) -> laravel::Result<()> {
    let started_at = at("2026-12-25T08:00:00+07:00");
    let trip = create!(Trip::factory() {
        status: TripStatus::Delivering,
        started_at: started_at,
    })
    .await?;

    let trip = change_status(trip.id, TripStatus::Started, at("2026-12-25T08:30:00+07:00")).await?;
    let order = Order::query()
        .with(Order::trip)
        .find_or_fail(trip.order_id.expect("cargo trip"))
        .await?;

    assert_eq!(trip.status, TripStatus::Started);
    assert_eq!(trip.started_at, Some(started_at));
    assert_eq!(order.status(), OrderStatus::Sent);

    Ok(())
}

#[laravel::test]
async fn rolling_back_started_to_pending_clears_started_at_but_keeps_sent_at(_app: Application) -> laravel::Result<()> {
    let sent_at = at("2026-12-25T07:15:00+07:00");
    let trip = create!(Trip::factory() {
        status: TripStatus::Started,
        sent_at: sent_at,
        started_at: at("2026-12-25T08:00:00+07:00"),
    })
    .await?;

    let trip = change_status(trip.id, TripStatus::Pending, at("2026-12-25T08:10:00+07:00")).await?;
    let order = Order::query()
        .with(Order::trip)
        .find_or_fail(trip.order_id.expect("cargo trip"))
        .await?;

    assert_eq!(trip.status, TripStatus::Pending);
    assert!(trip.started_at.is_none());
    assert_eq!(trip.sent_at, Some(sent_at));
    assert_eq!(order.status(), OrderStatus::Sent);

    Ok(())
}

#[laravel::test]
async fn cancelling_after_delivery_keeps_delivered_at(_app: Application) -> laravel::Result<()> {
    let delivered_at = at("2026-12-25T10:00:00+07:00");
    let cancelled_at = at("2026-12-25T10:30:00+07:00");
    let trip = create!(Trip::factory() {
        status: TripStatus::Delivered,
        started_at: at("2026-12-25T08:00:00+07:00"),
        delivered_at: delivered_at,
    })
    .await?;

    let trip = change_status(trip.id, TripStatus::Cancelled, cancelled_at).await?;
    let order = Order::query()
        .with(Order::trip)
        .find_or_fail(trip.order_id.expect("cargo trip"))
        .await?;

    assert_eq!(trip.status, TripStatus::Cancelled);
    assert_eq!(trip.cancelled_at, Some(cancelled_at));
    assert_eq!(trip.delivered_at, Some(delivered_at));
    assert_eq!(order.status(), OrderStatus::Completed);

    Ok(())
}

#[laravel::test]
async fn cancelled_trip_cannot_reopen(_app: Application) -> laravel::Result<()> {
    let cancelled_at = at("2026-12-25T09:00:00+07:00");
    let trip = create!(Trip::factory() {
        status: TripStatus::Cancelled,
        cancelled_at: cancelled_at,
    })
    .await?;

    let error = change_status(trip.id, TripStatus::Started, at("2026-12-25T09:30:00+07:00"))
        .await
        .expect_err("cancelled trip cannot reopen");

    assert_status_error(
        &error,
        &TripStatusError::NotAllowed {
            from: TripStatus::Cancelled,
            to: TripStatus::Started,
        },
    );
    let saved = Trip::find_or_fail(trip.id).await?;
    assert_eq!(saved.status, TripStatus::Cancelled);
    assert_eq!(saved.cancelled_at, Some(cancelled_at));

    Ok(())
}

#[laravel::test]
async fn completed_trip_cannot_be_cancelled(_app: Application) -> laravel::Result<()> {
    let trip = create!(Trip::factory() {
        status: TripStatus::Completed,
        started_at: at("2026-12-25T08:00:00+07:00"),
        delivered_at: at("2026-12-25T10:00:00+07:00"),
        completed_at: at("2026-12-25T11:30:00+07:00"),
    })
    .await?;

    let error = change_status(trip.id, TripStatus::Cancelled, at("2026-12-25T12:00:00+07:00"))
        .await
        .expect_err("completed trip cannot be cancelled");

    assert_status_error(
        &error,
        &TripStatusError::NotAllowed {
            from: TripStatus::Completed,
            to: TripStatus::Cancelled,
        },
    );
    let saved = Trip::find_or_fail(trip.id).await?;
    assert_eq!(saved.status, TripStatus::Completed);
    assert!(saved.cancelled_at.is_none());

    Ok(())
}

#[laravel::test]
async fn cannot_start_trip_when_vehicle_has_not_completed_previous_trip(_app: Application) -> laravel::Result<()> {
    let vehicle = Vehicle::factory().create().await?;
    create!(Trip::factory().delivered() { vehicle: &vehicle }).await?;
    let next_trip = create!(Trip::factory() { vehicle: &vehicle }).await?;

    let error = change_status(next_trip.id, TripStatus::Started, at("2026-12-25T10:30:00+07:00"))
        .await
        .expect_err("vehicle with delivered trip cannot start another");

    assert_status_error(&error, &TripStatusError::AlreadyRunning);
    let saved = Trip::find_or_fail(next_trip.id).await?;
    assert_eq!(saved.status, TripStatus::Pending);
    assert!(saved.started_at.is_none());

    Ok(())
}

#[laravel::test]
async fn cannot_start_or_resume_trip_when_driver_is_running_another_trip(_app: Application) -> laravel::Result<()> {
    let driver = Driver::factory().create().await?;
    create!(Trip::factory().empty_run().started() { driver: &driver }).await?;
    let pending_trip = create!(Trip::factory() { driver: &driver }).await?;
    let handover_trip = create!(Trip::factory() {
        driver: &driver,
        status: TripStatus::Handover,
        started_at: at("2026-12-25T07:00:00+07:00"),
    })
    .await?;

    let start_error = change_status(pending_trip.id, TripStatus::Started, at("2026-12-25T08:00:00+07:00"))
        .await
        .expect_err("busy driver cannot start another trip");
    let resume_error = change_status(handover_trip.id, TripStatus::Started, at("2026-12-25T08:05:00+07:00"))
        .await
        .expect_err("busy driver cannot resume handover trip");

    assert_status_error(&start_error, &TripStatusError::AlreadyRunning);
    assert_status_error(&resume_error, &TripStatusError::AlreadyRunning);
    assert_eq!(Trip::find_or_fail(pending_trip.id).await?.status, TripStatus::Pending);
    assert_eq!(Trip::find_or_fail(handover_trip.id).await?.status, TripStatus::Handover);

    Ok(())
}

#[laravel::test]
fn transition_table_matches_all_7_by_7_pairs_for_every_trip_kind() {
    use TripKind::{Cargo, Empty, Maintenance};
    use TripStatus::{Cancelled, Completed, Delivered, Delivering, Handover, Pending, Started};

    let all_statuses = [Pending, Started, Delivering, Delivered, Handover, Completed, Cancelled];

    let expected_cargo = [
        (Pending, vec![Started, Cancelled]),
        (Started, vec![Delivering, Handover, Cancelled, Pending]),
        (Delivering, vec![Delivered, Handover, Cancelled, Started]),
        (Delivered, vec![Completed, Cancelled, Delivering]),
        (Handover, vec![Started, Delivering, Cancelled]),
        (Completed, vec![]),
        (Cancelled, vec![]),
    ];

    let expected_non_cargo = [
        (Pending, vec![Started, Cancelled]),
        (Started, vec![Completed, Handover, Cancelled, Pending]),
        (Delivering, vec![]),
        (Delivered, vec![]),
        (Handover, vec![Started, Cancelled]),
        (Completed, vec![]),
        (Cancelled, vec![]),
    ];

    for kind in [Cargo, Empty, Maintenance] {
        let table = match kind {
            Cargo => &expected_cargo,
            Empty | Maintenance => &expected_non_cargo,
        };

        for from in all_statuses {
            let allowed = &table
                .iter()
                .find(|(status, _)| *status == from)
                .expect("every status listed")
                .1;

            for to in all_statuses {
                let actual = from.can_become(to, kind);
                let expected = allowed.contains(&to);
                assert_eq!(actual, expected, "{kind:?}: {from:?} -> {to:?}");
            }
        }
    }
}

#[laravel::test]
async fn starting_two_trips_for_one_driver_at_once_starts_only_one(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let driver = Driver::factory().create().await?;
        let first_trip = create!(Trip::factory() { driver: &driver }).await?;
        let second_trip = create!(Trip::factory() { driver: &driver }).await?;

        let outcome = overlap(
            async || change_status(first_trip.id, TripStatus::Started, at("2026-12-25T08:00:00+07:00")).await,
            async || change_status(second_trip.id, TripStatus::Started, at("2026-12-25T08:00:05+07:00")).await,
        )
        .await?;

        let error = outcome.expect_err("second start for busy driver must fail");
        assert_status_error(&error, &TripStatusError::AlreadyRunning);
        assert_eq!(Trip::find_or_fail(first_trip.id).await?.status, TripStatus::Started);
        assert_eq!(Trip::find_or_fail(second_trip.id).await?.status, TripStatus::Pending);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn starting_same_trip_twice_at_once_allows_only_first(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let trip = Trip::factory().create().await?;
        let first_at = at("2026-12-25T08:00:00+07:00");
        let second_at = at("2026-12-25T08:05:00+07:00");

        let outcome = overlap(
            async || change_status(trip.id, TripStatus::Started, first_at).await,
            async || change_status(trip.id, TripStatus::Started, second_at).await,
        )
        .await?;

        let error = outcome.expect_err("concurrent duplicate start must fail");
        assert_status_error(
            &error,
            &TripStatusError::NotAllowed {
                from: TripStatus::Started,
                to: TripStatus::Started,
            },
        );
        let saved = Trip::find_or_fail(trip.id).await?;
        assert_eq!(saved.status, TripStatus::Started);
        assert_eq!(saved.started_at, Some(first_at));

        Ok(())
    })
    .await
}

#[laravel::test]
async fn leaving_pickup_and_cancelling_at_once_rejects_second_after_cancel(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let trip = Trip::factory().started().create().await?;

        let outcome = overlap(
            async || change_status(trip.id, TripStatus::Cancelled, at("2026-12-25T08:10:00+07:00")).await,
            async || change_status(trip.id, TripStatus::Delivering, at("2026-12-25T08:15:00+07:00")).await,
        )
        .await?;

        let error = outcome.expect_err("leaving pickup after cancel must fail");
        assert_status_error(
            &error,
            &TripStatusError::NotAllowed {
                from: TripStatus::Cancelled,
                to: TripStatus::Delivering,
            },
        );
        assert_eq!(Trip::find_or_fail(trip.id).await?.status, TripStatus::Cancelled);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn delivering_and_handover_at_once_saves_only_one(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let trip = create!(Trip::factory() {
            status: TripStatus::Delivering,
            started_at: at("2026-12-25T08:00:00+07:00"),
        })
        .await?;

        let outcome = overlap(
            async || change_status(trip.id, TripStatus::Delivered, at("2026-12-25T10:00:00+07:00")).await,
            async || change_status(trip.id, TripStatus::Handover, at("2026-12-25T10:01:00+07:00")).await,
        )
        .await?;

        let error = outcome.expect_err("handover after delivered must fail");
        assert_status_error(
            &error,
            &TripStatusError::NotAllowed {
                from: TripStatus::Delivered,
                to: TripStatus::Handover,
            },
        );
        assert_eq!(Trip::find_or_fail(trip.id).await?.status, TripStatus::Delivered);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn completing_and_reopening_delivered_trip_at_once_saves_only_one(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let trip = Trip::factory().delivered().create().await?;

        let outcome = overlap(
            async || change_status(trip.id, TripStatus::Completed, at("2026-12-25T11:00:00+07:00")).await,
            async || change_status(trip.id, TripStatus::Delivering, at("2026-12-25T11:01:00+07:00")).await,
        )
        .await?;

        let error = outcome.expect_err("reopening after completion must fail");
        assert_status_error(
            &error,
            &TripStatusError::NotAllowed {
                from: TripStatus::Completed,
                to: TripStatus::Delivering,
            },
        );
        let saved = Trip::find_or_fail(trip.id).await?;
        assert_eq!(saved.status, TripStatus::Completed);
        assert!(saved.delivered_at.is_some());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn two_drivers_resuming_handover_trip_at_once_allows_only_one(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let trip = create!(Trip::factory() {
            status: TripStatus::Handover,
            started_at: at("2026-12-25T08:00:00+07:00"),
        })
        .await?;

        let outcome = overlap(
            async || change_status(trip.id, TripStatus::Delivering, at("2026-12-25T09:00:00+07:00")).await,
            async || change_status(trip.id, TripStatus::Delivering, at("2026-12-25T09:01:00+07:00")).await,
        )
        .await?;

        let error = outcome.expect_err("second driver resuming must fail");
        assert_status_error(
            &error,
            &TripStatusError::NotAllowed {
                from: TripStatus::Delivering,
                to: TripStatus::Delivering,
            },
        );
        assert_eq!(Trip::find_or_fail(trip.id).await?.status, TripStatus::Delivering);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn rolling_back_to_started_and_delivering_at_once_saves_only_one(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let trip = create!(Trip::factory() {
            status: TripStatus::Delivering,
            started_at: at("2026-12-25T08:00:00+07:00"),
        })
        .await?;

        let outcome = overlap(
            async || change_status(trip.id, TripStatus::Started, at("2026-12-25T08:30:00+07:00")).await,
            async || change_status(trip.id, TripStatus::Delivered, at("2026-12-25T08:31:00+07:00")).await,
        )
        .await?;

        let error = outcome.expect_err("delivering after rollback to started must fail");
        assert_status_error(
            &error,
            &TripStatusError::NotAllowed {
                from: TripStatus::Started,
                to: TripStatus::Delivered,
            },
        );
        assert_eq!(Trip::find_or_fail(trip.id).await?.status, TripStatus::Started);

        Ok(())
    })
    .await
}

#[laravel::test]
async fn changing_status_of_trip_with_id_above_i64_max_is_not_found(_app: Application) -> laravel::Result<()> {
    let error = change_status(u64::MAX, TripStatus::Started, at("2026-12-25T08:00:00+07:00"))
        .await
        .expect_err("trip id above i64::MAX must fail");

    assert_eq!(error.status(), StatusCode::NOT_FOUND);

    Ok(())
}

#[laravel::test]
async fn rolling_back_to_pending_and_leaving_pickup_at_once_saves_only_one(_app: Application) -> laravel::Result<()> {
    on_own_database(async || {
        let trip = Trip::factory().started().create().await?;

        let outcome = overlap(
            async || change_status(trip.id, TripStatus::Pending, at("2026-12-25T08:10:00+07:00")).await,
            async || change_status(trip.id, TripStatus::Delivering, at("2026-12-25T08:11:00+07:00")).await,
        )
        .await?;

        let error = outcome.expect_err("delivering after rollback to pending must fail");
        assert_status_error(
            &error,
            &TripStatusError::NotAllowed {
                from: TripStatus::Pending,
                to: TripStatus::Delivering,
            },
        );
        let saved = Trip::find_or_fail(trip.id).await?;
        assert_eq!(saved.status, TripStatus::Pending);
        assert!(saved.started_at.is_none());

        Ok(())
    })
    .await
}
