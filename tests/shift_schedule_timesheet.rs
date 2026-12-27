use app::actions::overtime::{OvertimeError, register, review};
use app::actions::timesheet::{monthly_timesheet, work_shift_for};
use app::models::{Driver, DriverShift, OvertimeRegistration, OvertimeStatus, ShiftType, User, WorkShift};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

fn at(time: &str) -> Timestamp {
    time.parse().expect("valid timestamp")
}

#[laravel::test]
fn the_reference_date_and_the_small_hours_after_are_the_odd_shift() {
    assert_eq!(work_shift_for(at("2026-10-01T09:00:00+07:00")), WorkShift::Odd);
    assert_eq!(work_shift_for(at("2026-10-02T01:30:00+07:00")), WorkShift::Odd);
    assert_eq!(work_shift_for(at("2026-10-02T08:00:00+07:00")), WorkShift::Even);
}

#[laravel::test]
async fn registering_and_approving_overtime_moves_it_to_confirmed(_app: Application) -> laravel::Result<()> {
    let driver = Driver::factory().create().await?;
    let reviewer = User::factory().create().await?;

    let registration = register(driver.id, ShiftType::Full, date(2026, 12, 5), None).await?;
    assert_eq!(registration.status, OvertimeStatus::Pending);

    let reviewed = review(registration.id, true, &reviewer).await?;

    assert_eq!(reviewed.status, OvertimeStatus::Confirmed);
    assert_eq!(reviewed.confirmed_by, Some(reviewer.id));
    assert!(reviewed.confirmed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn a_driver_cannot_approve_their_own_overtime(_app: Application) -> laravel::Result<()> {
    let driver = Driver::factory().create().await?;
    let driver_user = User::find_or_fail(driver.user_id).await?;
    let registration = register(driver.id, ShiftType::Full, date(2026, 12, 5), None).await?;

    let error = review(registration.id, true, &driver_user)
        .await
        .expect_err("self-approval must fail");
    assert_eq!(error.downcast_ref::<OvertimeError>(), Some(&OvertimeError::Forbidden));

    let saved = OvertimeRegistration::find_or_fail(registration.id).await?;
    assert_eq!(saved.status, OvertimeStatus::Pending);

    Ok(())
}

#[laravel::test]
async fn only_one_of_two_reviews_for_the_same_registration_succeeds(_app: Application) -> laravel::Result<()> {
    let driver = Driver::factory().create().await?;
    let operator_a = User::factory().create().await?;
    let operator_b = User::factory().create().await?;
    let registration = register(driver.id, ShiftType::Full, date(2026, 12, 5), None).await?;

    let approved = review(registration.id, true, &operator_a).await?;
    assert_eq!(approved.status, OvertimeStatus::Confirmed);

    let error = review(registration.id, false, &operator_b)
        .await
        .expect_err("the already-reviewed registration must refuse a second review");
    assert_eq!(
        error.downcast_ref::<OvertimeError>(),
        Some(&OvertimeError::AlreadyReviewed)
    );

    let saved = OvertimeRegistration::find_or_fail(registration.id).await?;
    assert_eq!(saved.status, OvertimeStatus::Confirmed);

    Ok(())
}

#[laravel::test]
async fn a_morning_half_and_a_night_half_the_same_day_merge_into_a_full_credit(
    _app: Application,
) -> laravel::Result<()> {
    let driver = Driver::factory().create().await?;
    create!(DriverShift::factory() {
        driver: &driver,
        started_at: at("2026-10-21T08:00:00+07:00"),
        ended_at: at("2026-10-21T16:00:00+07:00"),
    })
    .await?;
    create!(DriverShift::factory() {
        driver: &driver,
        started_at: at("2026-10-21T20:00:00+07:00"),
        ended_at: at("2026-10-22T05:00:00+07:00"),
    })
    .await?;

    let timesheet = monthly_timesheet(2026, 10, None).await?;
    let row = timesheet
        .rows
        .iter()
        .find(|row| row.driver_id == driver.id)
        .expect("the driver has a row in the timesheet");
    let day = row.days.get(&21).expect("day 21 has an entry");

    assert_eq!(day.credit, Some(ShiftType::Full));
    assert_eq!(day.credit_value, Decimal::from(1));
    assert_eq!(row.total_credit, Decimal::from(1));

    Ok(())
}

#[laravel::test]
async fn daily_totals_and_raw_shifts_flag_the_shift_picked_in_the_app(_app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        name: "Tài xế lệch ca",
        employee_code: "ASGT-0042",
    })
    .await?;
    let driver = create!(Driver::factory() { user: &user }).await?;
    create!(DriverShift::factory() {
        driver: &driver,
        shift_type: ShiftType::Full,
        started_at: at("2026-10-05T08:00:00+07:00"),
        ended_at: at("2026-10-05T20:00:00+07:00"),
    })
    .await?;
    create!(DriverShift::factory() {
        driver: &driver,
        shift_type: ShiftType::NightHalf,
        started_at: at("2026-10-07T20:00:00+07:00"),
        ended_at: at("2026-10-08T02:00:00+07:00"),
    })
    .await?;

    let timesheet = monthly_timesheet(2026, 10, None).await?;
    let row = timesheet
        .rows
        .iter()
        .find(|row| row.driver_id == driver.id)
        .expect("driver row");
    let day_five = row.days.get(&5).expect("day 5");
    assert_eq!(day_five.credit, Some(ShiftType::MorningHalf));
    assert!(day_five.is_mismatch);

    let totals_day_five = timesheet
        .daily_totals
        .iter()
        .find(|total| total.day == 5)
        .expect("day 5 totals");
    assert_eq!(totals_day_five.full, 0);
    assert_eq!(totals_day_five.morning_half, 1);
    assert_eq!(totals_day_five.day_total, 1);
    assert_eq!(totals_day_five.night_total, 0);

    let totals_day_seven = timesheet
        .daily_totals
        .iter()
        .find(|total| total.day == 7)
        .expect("day 7 totals");
    assert_eq!(totals_day_seven.night_half, 1);
    assert_eq!(totals_day_seven.night_total, 1);

    assert_eq!(timesheet.raw_shifts.len(), 2);
    let shift = timesheet
        .raw_shifts
        .iter()
        .find(|log| log.date == "2026-10-05")
        .expect("day 5 raw shift");
    assert_eq!(shift.driver_id, driver.id);
    assert_eq!(shift.employee_code.as_deref(), Some("ASGT-0042"));
    assert_eq!(shift.driver_name, "Tài xế lệch ca");
    assert_eq!(shift.day, 5);
    assert_eq!(shift.picked, ShiftType::Full);
    assert_eq!(shift.computed, Some(ShiftType::MorningHalf));
    assert_eq!(shift.day_hours, 12.0);
    assert_eq!(shift.night_hours, 0.0);
    assert!(shift.is_mismatch);
    assert_eq!(shift.mismatch_note.as_deref(), Some("Lệch ca chọn trên app"));
    assert!(shift.check_in.contains("08:00"));

    Ok(())
}

#[laravel::test]
async fn drivers_are_sorted_by_the_number_in_their_employee_code(_app: Application) -> laravel::Result<()> {
    for employee_code in ["ASGT-60006", "ASGT 00916", "asgt0025"] {
        let user = create!(User::factory() { employee_code: employee_code }).await?;
        let driver = create!(Driver::factory() { user: &user }).await?;
        create!(DriverShift::factory() {
            driver: &driver,
            started_at: at("2026-10-05T08:00:00+07:00"),
            ended_at: at("2026-10-05T20:00:00+07:00"),
        })
        .await?;
    }

    let timesheet = monthly_timesheet(2026, 10, None).await?;
    let codes: Vec<Option<String>> = timesheet.rows.iter().map(|row| row.employee_code.clone()).collect();

    assert_eq!(
        codes,
        vec![
            Some("asgt0025".to_owned()),
            Some("ASGT 00916".to_owned()),
            Some("ASGT-60006".to_owned()),
        ]
    );

    Ok(())
}
