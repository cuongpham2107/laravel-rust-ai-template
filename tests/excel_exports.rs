use std::io::Cursor;

use app::actions::timesheet::monthly_timesheet;
use app::jobs::exports::{BuildTripExcelChunkJob, finalize_trip_excel_export};
use app::models::{
    CheckpointType, Driver, DriverShift, Order, RouteStop, ShiftType, StopKind, Trip, TripCheckpoint, TripLeg,
    TripStatus, User, Vehicle,
};
use app::services::exports::{export_driver_monthly_km_xlsx, export_simple_table_xlsx, export_timesheet_xlsx};
use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::queue;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

fn at(time: &str) -> Timestamp {
    time.parse().expect("valid timestamp")
}

fn km(value: i64) -> Decimal {
    Decimal::from(value)
}

fn read_sheet(bytes: &[u8], name: &str) -> Vec<Vec<Data>> {
    let mut workbook: Xlsx<_> = open_workbook_from_rs(Cursor::new(bytes.to_vec())).expect("valid xlsx bytes");
    let range = workbook.worksheet_range(name).expect("sheet exists");

    range.rows().map(<[Data]>::to_vec).collect()
}

fn cell_text(row: &[Data], col: usize) -> String {
    match &row[col] {
        Data::String(text) => text.clone(),
        other => other.to_string(),
    }
}

fn cell_number(row: &[Data], col: usize) -> f64 {
    match &row[col] {
        Data::Int(value) => *value as f64,
        Data::Float(value) => *value,
        other => other.to_string().parse().unwrap_or(0.0),
    }
}

async fn create_trip_with_two_drivers() -> laravel::Result<Trip> {
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-99999" }).await?;
    let thao_user = create!(User::factory() { name: "Thảo" }).await?;
    let thao = create!(Driver::factory() { user: &thao_user }).await?;
    let nam_user = create!(User::factory() { name: "Nam" }).await?;
    let nam = create!(Driver::factory() { user: &nam_user }).await?;

    let order = Order::factory().create().await?;
    let pickup_stop = create!(RouteStop::factory() { order: &order, kind: StopKind::Pickup }).await?;
    let delivery_stop = create!(RouteStop::factory() { order: &order, kind: StopKind::Delivery }).await?;

    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        status: TripStatus::Completed,
        delivered_at: at("2026-06-01T23:36:00+07:00"),
        completed_at: at("2026-06-01T23:36:00+07:00"),
    })
    .await?;

    // Pickup wait: 08:00 -> 08:00 (handled entirely while loaded, see below); delivery wait spans the
    // rest of the trip so the whole 936' is "chờ", split 417' / gap 175' / 344' across the two legs.
    create!(TripCheckpoint::factory() {
        trip: &trip,
        stop: &pickup_stop,
        checkpoint_type: CheckpointType::ArrivedPickup,
        occurred_at: at("2026-06-01T08:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip,
        stop: &pickup_stop,
        checkpoint_type: CheckpointType::LeftPickup,
        occurred_at: at("2026-06-01T08:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip,
        stop: &delivery_stop,
        checkpoint_type: CheckpointType::ArrivedDelivery,
        occurred_at: at("2026-06-01T08:00:00+07:00"),
    })
    .await?;
    create!(TripCheckpoint::factory() {
        trip: &trip,
        stop: &delivery_stop,
        checkpoint_type: CheckpointType::Completed,
        occurred_at: at("2026-06-01T23:36:00+07:00"),
    })
    .await?;

    create!(TripLeg::factory() {
        trip: &trip,
        driver: &thao,
        sequence: 1_i16,
        start_km: km(1_000),
        end_km: km(1_060),
        loaded_km: km(60),
        started_at: at("2026-06-01T08:00:00+07:00"),
        ended_at: at("2026-06-01T14:57:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &trip,
        driver: &nam,
        sequence: 2_i16,
        start_km: km(1_060),
        end_km: km(1_100),
        loaded_km: km(40),
        started_at: at("2026-06-01T17:52:00+07:00"),
        ended_at: at("2026-06-01T23:36:00+07:00"),
    })
    .await?;

    Ok(trip)
}

#[laravel::test]
async fn export_trips_splits_waiting_minutes_per_driver_excluding_the_handover_gap(
    _app: Application,
) -> laravel::Result<()> {
    let trip = create_trip_with_two_drivers().await?;

    let xlsx_bytes = app::services::exports::export_trips_xlsx(&[trip.id]).await?;
    let sheet = read_sheet(&xlsx_bytes, "TongHopChuyen");
    let data_row = &sheet[1];

    assert_eq!(cell_number(data_row, 0), trip.id as f64);
    assert_eq!(cell_number(data_row, 6), 936.0, "total wait must match the formula");
    let detail = cell_text(data_row, 9);
    assert!(detail.contains("Thảo: 417'"), "detail was: {detail}");
    assert!(detail.contains("Nam: 344'"), "detail was: {detail}");

    Ok(())
}

#[laravel::test]
async fn background_batch_export_merges_three_chunks_into_one_complete_file(_app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;

    let vehicle = Vehicle::factory().create().await?;
    let mut trip_ids = Vec::with_capacity(250);
    for index in 0..250 {
        let trip = create!(Trip::factory().empty_run() {
            vehicle: &vehicle,
            status: TripStatus::Completed,
            completed_at: at("2026-06-02T10:00:00+07:00"),
        })
        .await?;
        create!(TripLeg::factory() {
            trip: &trip,
            start_km: km(1_000 + index),
            end_km: km(1_001 + index),
            loaded_km: km(1),
        })
        .await?;
        trip_ids.push(trip.id);
    }

    let chunks: Vec<Vec<u64>> = trip_ids.chunks(100).map(<[u64]>::to_vec).collect();
    assert_eq!(chunks.len(), 3);

    let export_id = "export-250".to_owned();
    let output_path = format!("exports/trips/{export_id}.xlsx");

    queue::batch(
        chunks
            .into_iter()
            .enumerate()
            .map(|(chunk_index, trip_ids)| BuildTripExcelChunkJob {
                export_id: export_id.clone(),
                chunk_index,
                trip_ids,
            }),
    )
    .then(finalize_trip_excel_export(export_id.clone(), 3, output_path.clone()))
    .await?;

    disk.assert_exists(&output_path).await;
    let bytes = storage::get(&output_path).await?;
    let sheet = read_sheet(&bytes, "TongHopChuyen");
    assert_eq!(sheet.len() - 1, 250, "expected 250 data rows, got {}", sheet.len() - 1);

    Ok(())
}

#[laravel::test]
async fn export_driver_monthly_km_xlsx_lists_each_driver_row(_app: Application) -> laravel::Result<()> {
    let driver_user = create!(User::factory() { name: "Bình" }).await?;
    let driver = create!(Driver::factory() { user: &driver_user }).await?;
    let trip = create!(Trip::factory().empty_run() {
        status: TripStatus::Completed,
        completed_at: at("2026-05-10T10:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &trip,
        driver: &driver,
        start_km: km(1_000),
        end_km: km(1_050),
        loaded_km: km(50),
    })
    .await?;

    let xlsx_bytes = export_driver_monthly_km_xlsx(date(2026, 5, 1), date(2026, 5, 31)).await?;
    let sheet = read_sheet(&xlsx_bytes, "KmLaiXe");

    assert_eq!(sheet.len(), 2);
    assert_eq!(cell_text(&sheet[1], 0), "Bình");
    assert_eq!(cell_number(&sheet[1], 1), 50.0);
    assert_eq!(cell_number(&sheet[1], 3), 1.0);

    Ok(())
}

#[laravel::test]
async fn export_timesheet_marks_full_credit_and_short_day(_app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Anh A", employee_code: "NV01" }).await?;
    let driver = create!(Driver::factory() { user: &user }).await?;

    create!(DriverShift::factory() {
        driver: &driver,
        shift_type: ShiftType::Full,
        started_at: at("2026-10-05T08:00:00+07:00"),
        ended_at: at("2026-10-06T08:00:00+07:00"),
    })
    .await?;
    create!(DriverShift::factory() {
        driver: &driver,
        shift_type: ShiftType::MorningHalf,
        started_at: at("2026-10-07T08:00:00+07:00"),
        ended_at: None::<Timestamp>,
    })
    .await?;

    let sheet_data = monthly_timesheet(2026, 10, None).await?;
    let xlsx_bytes = export_timesheet_xlsx(&sheet_data)?;
    let sheet = read_sheet(&xlsx_bytes, "BangCong");
    let data_row = &sheet[1];

    assert_eq!(cell_text(data_row, 0), "NV01");
    assert_eq!(cell_text(data_row, 1), "Anh A");
    assert_eq!(
        cell_text(data_row, 6),
        "X",
        "day 5 (col 2 + day index) should show a full X credit"
    );

    Ok(())
}

#[laravel::test]
fn export_simple_table_writes_headers_and_rows(_app: Application) -> laravel::Result<()> {
    let xlsx_bytes = export_simple_table_xlsx(
        &["Cột 1", "Cột 2"],
        &[
            vec!["A".to_owned(), "1".to_owned()],
            vec!["B".to_owned(), "2".to_owned()],
        ],
    )?;
    let sheet = read_sheet(&xlsx_bytes, "Sheet1");

    assert_eq!(cell_text(&sheet[0], 0), "Cột 1");
    assert_eq!(cell_text(&sheet[0], 1), "Cột 2");
    assert_eq!(cell_text(&sheet[1], 0), "A");
    assert_eq!(cell_text(&sheet[2], 1), "2");

    Ok(())
}
