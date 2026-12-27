use std::io::Cursor;

use app::actions::timesheet::monthly_timesheet;
use app::jobs::exports::{BuildTripExcelChunkJob, ExportDriverMonthlyKmExcelJob, finalize_trip_excel_export};
use app::models::{
    Area, CheckpointType, Customer, Driver, DriverShift, Location, Order, OrderType, RouteStop, RouteTravelTime,
    ShiftType, StopKind, Trip, TripCheckpoint, TripLeg, TripStatus, User, Vehicle, Zone,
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

fn find_col(row: &[Data], label: &str) -> usize {
    row.iter()
        .enumerate()
        .find(|(_, cell)| matches!(cell, Data::String(text) if text == label))
        .map(|(index, _)| index)
        .unwrap_or_else(|| panic!("missing header {label}"))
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
    let sheet = read_sheet(&xlsx_bytes, "1. Tổng hợp km");

    assert_eq!(sheet.len(), 3, "header + driver row + total row");
    assert_eq!(cell_text(&sheet[1], 0), "Bình");
    assert_eq!(cell_number(&sheet[1], 1), 50.0);
    assert_eq!(cell_number(&sheet[1], 3), 1.0);

    let statement = read_sheet(&xlsx_bytes, "2. Bảng kê chuyến");
    assert_eq!(cell_text(&statement[0], 1), "Mã chuyến");
    assert_eq!(cell_text(&statement[1], 2), "Bình");
    let evaluation = read_sheet(&xlsx_bytes, "3. Đánh giá lái xe");
    assert_eq!(cell_text(&evaluation[1], 0), "Bình");

    let workbook: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx_bytes)).expect("valid xlsx bytes");
    assert_eq!(
        workbook.sheet_names(),
        vec![
            "1. Tổng hợp km".to_owned(),
            "2. Bảng kê chuyến".to_owned(),
            "3. Đánh giá lái xe".to_owned(),
        ]
    );

    Ok(())
}

#[laravel::test]
async fn export_driver_monthly_km_filters_by_plate_and_keeps_three_sheets(_app: Application) -> laravel::Result<()> {
    let first_vehicle = create!(Vehicle::factory() { plate_number: "29H-12345" }).await?;
    let second_vehicle = create!(Vehicle::factory() { plate_number: "29H-99999" }).await?;
    let first_user = create!(User::factory() { name: "Minh" }).await?;
    let first_driver = create!(Driver::factory() { user: &first_user }).await?;
    let second_user = create!(User::factory() { name: "Tuấn" }).await?;
    let second_driver = create!(Driver::factory() { user: &second_user }).await?;

    for (vehicle, driver, code, loaded) in [
        (&first_vehicle, &first_driver, "CD-101", 50),
        (&first_vehicle, &first_driver, "CD-102", 20),
        (&second_vehicle, &second_driver, "CD-103", 70),
    ] {
        let trip = create!(Trip::factory().empty_run() {
            trip_code: code.to_owned(),
            vehicle: vehicle,
            driver: driver,
            status: TripStatus::Completed,
            started_at: at("2026-05-10T08:00:00+07:00"),
            completed_at: at("2026-05-10T10:00:00+07:00"),
        })
        .await?;
        create!(TripLeg::factory() {
            trip: &trip,
            driver: driver,
            start_km: km(1_000),
            end_km: km(1_000 + loaded),
            loaded_km: km(loaded),
        })
        .await?;
    }

    let xlsx_bytes = app::services::exports::export_driver_monthly_km_xlsx_filtered(
        date(2026, 5, 1),
        date(2026, 5, 31),
        Some("29h-123.45"),
    )
    .await?;
    let summary = read_sheet(&xlsx_bytes, "1. Tổng hợp km");
    let summary_names: Vec<String> = summary[1..summary.len() - 1]
        .iter()
        .map(|row| cell_text(row, 0))
        .collect();
    assert_eq!(summary_names, vec!["Minh".to_owned()]);
    assert_eq!(cell_number(&summary[1], 1), 70.0);

    let statement = read_sheet(&xlsx_bytes, "2. Bảng kê chuyến");
    assert_eq!(statement.len(), 4, "header + 2 matching trips + total row");
    assert!(statement[1..3].iter().all(|row| cell_text(row, 3) == "29H-12345"));

    let evaluation = read_sheet(&xlsx_bytes, "3. Đánh giá lái xe");
    assert_eq!(cell_text(&evaluation[1], 0), "Minh");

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
        ended_at: at("2026-10-07T10:00:00+07:00"),
    })
    .await?;

    let sheet_data = monthly_timesheet(2026, 10, None).await?;
    let xlsx_bytes = export_timesheet_xlsx(&sheet_data)?;
    let sheet = read_sheet(&xlsx_bytes, "BangCong");
    let data_row = &sheet[1];

    let totals = &sheet[2..7];
    let total_labels: Vec<String> = totals.iter().map(|row| cell_text(row, 0)).collect();
    assert_eq!(
        total_labels,
        vec![
            "Tổng X".to_owned(),
            "Tổng X/2".to_owned(),
            "Tổng Y/2".to_owned(),
            "Tổng làm ca ngày (X + X/2)".to_owned(),
            "Tổng làm ca đêm (X + Y/2)".to_owned(),
        ]
    );
    assert_eq!(cell_number(&totals[0], 6), 1.0, "day 5 has one full X");
    assert_eq!(cell_number(&totals[3], 6), 1.0, "day 5 counts toward day total");

    let logs = read_sheet(&xlsx_bytes, "Dữ liệu chấm vào-ra");
    assert_eq!(cell_text(&logs[0], 0), "Mã NV");
    assert_eq!(cell_text(&logs[0], 8), "Công tính ra");
    assert_eq!(cell_text(&logs[1], 0), "NV01");
    assert_eq!(cell_text(&logs[1], 3), "05/10/2026 08:00");
    assert_eq!(cell_text(&logs[1], 4), "06/10/2026 08:00");
    assert_eq!(cell_text(&logs[1], 8), "X");
    assert_eq!(cell_text(&logs[2], 8), "Thiếu giờ");

    assert_eq!(cell_text(data_row, 0), "NV01");
    assert_eq!(cell_text(data_row, 1), "Anh A");
    assert_eq!(
        cell_text(data_row, 6),
        "X",
        "day 5 (col 2 + day index) should show a full X credit"
    );
    assert_eq!(
        cell_text(data_row, 8),
        "!",
        "day 7 (< 360 minutes closed shift) should show !"
    );
    assert_eq!(
        cell_number(data_row, 33),
        1.0,
        "Tổng công for October (col 33) must be 1.0"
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

#[laravel::test]
async fn export_driver_monthly_km_job_dispatches_and_writes_xlsx_to_storage(_app: Application) -> laravel::Result<()> {
    let driver_user = create!(User::factory() { name: "Cường" }).await?;
    let driver = create!(Driver::factory() { user: &driver_user }).await?;
    let trip = create!(Trip::factory().empty_run() {
        status: TripStatus::Completed,
        completed_at: at("2026-05-15T10:00:00+07:00"),
    })
    .await?;
    create!(TripLeg::factory() {
        trip: &trip,
        driver: &driver,
        start_km: km(2_000),
        end_km: km(2_075),
        loaded_km: km(75),
    })
    .await?;

    let output_path = "exports/driver-km/2026-05.xlsx".to_owned();

    // First verify dispatching with queue::fake().
    {
        let queue = queue::fake();
        ExportDriverMonthlyKmExcelJob {
            from: date(2026, 5, 1),
            to: date(2026, 5, 31),
            output_path: output_path.clone(),
        }
        .dispatch()
        .await?;

        queue.assert_pushed_times::<ExportDriverMonthlyKmExcelJob>(1);
    }

    // Then run synchronously against storage::fake() and inspect the generated .xlsx file.
    let disk = storage::fake("local")?;
    ExportDriverMonthlyKmExcelJob {
        from: date(2026, 5, 1),
        to: date(2026, 5, 31),
        output_path: output_path.clone(),
    }
    .dispatch()
    .await?;

    disk.assert_exists(&output_path).await;
    let bytes = storage::get(&output_path).await?;
    let sheet = read_sheet(&bytes, "1. Tổng hợp km");
    assert_eq!(sheet.len(), 3);
    assert_eq!(cell_text(&sheet[1], 0), "Cường");
    assert_eq!(cell_number(&sheet[1], 1), 75.0);

    Ok(())
}

#[laravel::test]
async fn external_orders_sheet_uses_loading_date_benchmark_warehouse_and_local_time(
    _app: Application,
) -> laravel::Result<()> {
    let customer = create!(Customer::factory() {
        code: "ASGL".to_owned(),
        name: "Công ty ASGL".to_owned(),
    })
    .await?;
    let area = Area::factory().create().await?;
    let pickup_zone = create!(Zone::factory() { area: &area }).await?;
    let dest_zone = create!(Zone::factory() { area: &area }).await?;
    let pickup_loc = create!(Location::factory() {
        zone: &pickup_zone,
        name: "Kho A".to_owned(),
    })
    .await?;
    let delivery_loc = create!(Location::factory() {
        zone: &dest_zone,
        name: "Kho B".to_owned(),
    })
    .await?;
    create!(RouteTravelTime::factory() {
        from_location: &pickup_loc,
        to_location: &delivery_loc,
        standard_minutes: 30_i16,
    })
    .await?;
    let order = create!(Order::factory() {
        order_code: "ORD-HN-01".to_owned(),
        order_type: OrderType::External,
        area: &area,
        customer: &customer,
        planned_loading_at: at("2026-09-11T09:00:00+07:00"),
        total_packages: Some(5),
        chargeable_weight: Some(Decimal::from(5)),
    })
    .await?;
    let pickup_stop = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1_i16,
        location: &pickup_loc,
    })
    .await?;
    let delivery_stop = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 1_i16,
        location: &delivery_loc,
    })
    .await?;
    let vehicle = create!(Vehicle::factory() {
        plate_number: "20C-04357".to_owned(),
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        status: TripStatus::Completed,
        started_at: at("2026-09-11T00:30:00+07:00"),
        delivered_at: at("2026-09-11T02:10:00+07:00"),
        completed_at: at("2026-09-11T02:10:00+07:00"),
    })
    .await?;
    for (stop, checkpoint_type, time) in [
        (&pickup_stop, CheckpointType::ArrivedPickup, "2026-09-10T23:50:00+07:00"),
        (&pickup_stop, CheckpointType::LeftPickup, "2026-09-11T00:30:00+07:00"),
        (
            &delivery_stop,
            CheckpointType::ArrivedDelivery,
            "2026-09-11T02:00:00+07:00",
        ),
        (&delivery_stop, CheckpointType::Completed, "2026-09-11T02:10:00+07:00"),
    ] {
        create!(TripCheckpoint::factory() {
            trip: &trip,
            stop: stop,
            checkpoint_type: checkpoint_type,
            occurred_at: at(time),
        })
        .await?;
    }

    let bytes = app::services::exports::export_trips_xlsx(&[trip.id]).await?;
    let sheet = read_sheet(&bytes, "DonHangNgoai");
    let headers = &sheet[1];
    let data = &sheet[2];

    assert_eq!(cell_text(data, find_col(headers, "Tên khách hàng")), "ASGL");
    assert_eq!(cell_text(data, find_col(headers, "Mã đơn hàng")), "ORD-HN-01");
    assert_eq!(cell_text(data, find_col(headers, "Ngày phát sinh")), "10/09/2026");
    assert_eq!(cell_text(data, find_col(headers, "BSX")), "20C-04357");
    assert_eq!(cell_text(data, find_col(headers, "Điểm đóng hàng")), "Kho A");
    assert_eq!(cell_text(data, find_col(headers, "Điểm trả hàng")), "Kho B");
    assert_eq!(cell_text(data, find_col(headers, "Số Pallet")), "5 Kiện");
    assert_eq!(cell_text(data, find_col(headers, "Loại hàng")), "GCR");
    assert_eq!(cell_number(data, find_col(headers, "Trọng tải tính cước")), 5.0);
    assert_eq!(
        cell_text(data, find_col(headers, "Thời gian yêu cầu")),
        "11/09/2026 09:00"
    );
    assert_eq!(
        cell_text(data, find_col(headers, "Thời gian đóng hàng")),
        "10/09/2026 23:50"
    );
    assert_eq!(
        cell_text(data, find_col(headers, "Thời gian xe chạy")),
        "11/09/2026 00:30"
    );
    assert_eq!(
        cell_text(data, find_col(headers, "Thời gian di chuyển trung bình")),
        "11/09/2026 01:00"
    );
    assert_eq!(cell_text(data, find_col(headers, "Thời gian đến")), "11/09/2026 02:00");
    assert_eq!(
        cell_text(data, find_col(headers, "Thời gian hạ hàng")),
        "11/09/2026 02:10"
    );
    assert_eq!(
        cell_number(data, find_col(headers, "Thời gian xe đóng hàng (phút)")),
        40.0
    );
    assert_eq!(
        cell_number(data, find_col(headers, "Thời gian xe di chuyển (phút)")),
        30.0
    );
    assert_eq!(cell_number(data, find_col(headers, "Thời gian vào kho (phút)")), 60.0);
    assert_eq!(
        cell_number(data, find_col(headers, "Thời gian xe hạ hàng (phút)")),
        10.0
    );

    Ok(())
}

#[laravel::test]
async fn external_orders_sheet_splits_multi_point_order_by_delivery_leg(_app: Application) -> laravel::Result<()> {
    let customer = create!(Customer::factory() { code: "ASGS".to_owned() }).await?;
    let area = Area::factory().create().await?;
    let pickup_zone = create!(Zone::factory() { area: &area }).await?;
    let zone_1 = create!(Zone::factory() { area: &area }).await?;
    let zone_2 = create!(Zone::factory() { area: &area }).await?;
    let pickup_loc = create!(Location::factory() {
        zone: &pickup_zone,
        name: "Kho lấy".to_owned(),
    })
    .await?;
    let drop_1 = create!(Location::factory() {
        zone: &zone_1,
        name: "Điểm 1".to_owned(),
    })
    .await?;
    let drop_2 = create!(Location::factory() {
        zone: &zone_2,
        name: "Điểm 2".to_owned(),
    })
    .await?;
    create!(RouteTravelTime::factory() {
        from_location: &pickup_loc,
        to_location: &drop_1,
        standard_minutes: 30_i16,
    })
    .await?;
    create!(RouteTravelTime::factory() {
        from_location: &drop_1,
        to_location: &drop_2,
        standard_minutes: 20_i16,
    })
    .await?;
    let order = create!(Order::factory() {
        order_code: "ORD-MULTI".to_owned(),
        order_type: OrderType::External,
        area: &area,
        customer: &customer,
        planned_loading_at: at("2026-09-11T06:00:00+07:00"),
        total_packages: Some(10),
        chargeable_weight: Some(Decimal::from(7)),
    })
    .await?;
    let pickup_stop = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1_i16,
        location: &pickup_loc,
    })
    .await?;
    let stop_1 = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 1_i16,
        location: &drop_1,
    })
    .await?;
    let stop_2 = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 2_i16,
        location: &drop_2,
    })
    .await?;
    let vehicle = create!(Vehicle::factory() {
        plate_number: "20C-04357".to_owned(),
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        status: TripStatus::Completed,
        delivered_at: at("2026-09-11T08:10:00+07:00"),
        completed_at: at("2026-09-11T08:10:00+07:00"),
    })
    .await?;
    for (stop, checkpoint_type, time) in [
        (&pickup_stop, CheckpointType::ArrivedPickup, "2026-09-11T05:45:00+07:00"),
        (&pickup_stop, CheckpointType::LeftPickup, "2026-09-11T06:30:00+07:00"),
        (&stop_1, CheckpointType::ArrivedDelivery, "2026-09-11T07:30:00+07:00"),
        (&stop_1, CheckpointType::Completed, "2026-09-11T07:40:00+07:00"),
        (&stop_2, CheckpointType::ArrivedDelivery, "2026-09-11T08:00:00+07:00"),
        (&stop_2, CheckpointType::Completed, "2026-09-11T08:10:00+07:00"),
    ] {
        create!(TripCheckpoint::factory() {
            trip: &trip,
            stop: stop,
            checkpoint_type: checkpoint_type,
            occurred_at: at(time),
        })
        .await?;
    }

    let bytes = app::services::exports::export_trips_xlsx(&[trip.id]).await?;
    let sheet = read_sheet(&bytes, "DonHangNgoai");
    let banner_index = sheet
        .iter()
        .position(|row| matches!(row.first(), Some(Data::String(text)) if text.contains("NHIỀU ĐIỂM")))
        .expect("multi-point banner");
    let headers = &sheet[banner_index + 1];
    let row_1 = &sheet[banner_index + 2];
    let row_2 = &sheet[banner_index + 3];

    assert_eq!(cell_text(row_1, find_col(headers, "Mã đơn hàng")), "ORD-MULTI");
    assert_eq!(cell_text(row_1, find_col(headers, "Ngày phát sinh")), "11/09/2026");
    assert_eq!(cell_text(row_1, find_col(headers, "BSX")), "20C-04357");
    assert_eq!(cell_text(row_1, find_col(headers, "Điểm đóng hàng")), "Kho lấy");
    assert_eq!(cell_text(row_1, find_col(headers, "Điểm trả hàng")), "Điểm 1");
    assert_eq!(cell_text(row_1, find_col(headers, "Số Pallet")), "10 Kiện");
    assert_eq!(cell_number(row_1, find_col(headers, "Trọng tải tính cước")), 7.0);
    assert_eq!(
        cell_text(row_1, find_col(headers, "Thời gian di chuyển trung bình")),
        "11/09/2026 07:00"
    );
    assert_eq!(cell_text(row_1, find_col(headers, "Thời gian đến")), "11/09/2026 07:30");
    assert_eq!(
        cell_text(row_1, find_col(headers, "Thời gian hạ hàng")),
        "11/09/2026 07:40"
    );
    assert_eq!(
        cell_number(row_1, find_col(headers, "Thời gian xe đóng hàng (phút)")),
        45.0
    );
    assert_eq!(
        cell_number(row_1, find_col(headers, "Thời gian xe di chuyển (phút)")),
        30.0
    );
    assert_eq!(cell_number(row_1, find_col(headers, "Thời gian vào kho (phút)")), 30.0);
    assert_eq!(
        cell_number(row_1, find_col(headers, "Thời gian xe hạ hàng (phút)")),
        10.0
    );

    assert_eq!(cell_text(row_2, find_col(headers, "Mã đơn hàng")), "ORD-MULTI");
    assert_eq!(cell_text(row_2, find_col(headers, "Ngày phát sinh")), "11/09/2026");
    assert_eq!(cell_text(row_2, find_col(headers, "BSX")), "");
    assert_eq!(cell_text(row_2, find_col(headers, "Điểm đóng hàng")), "");
    assert_eq!(cell_text(row_2, find_col(headers, "Điểm trả hàng")), "Điểm 2");
    assert_eq!(
        cell_text(row_2, find_col(headers, "Thời gian di chuyển trung bình")),
        "11/09/2026 08:00"
    );
    assert_eq!(
        cell_number(row_2, find_col(headers, "Thời gian xe di chuyển (phút)")),
        20.0
    );
    assert_eq!(cell_number(row_2, find_col(headers, "Thời gian vào kho (phút)")), 0.0);
    assert_eq!(
        cell_number(row_2, find_col(headers, "Thời gian xe hạ hàng (phút)")),
        10.0
    );

    Ok(())
}

#[laravel::test]
async fn driver_wait_breakdown_includes_travel_interval(_app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { name: "Tài".to_owned() }).await?;
    let driver = create!(Driver::factory() { user: &user }).await?;
    let vehicle = create!(Vehicle::factory() {
        plate_number: "29C-55555".to_owned(),
    })
    .await?;
    let order = Order::factory().create().await?;
    let pickup_stop = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1_i16,
    })
    .await?;
    let delivery_stop = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 1_i16,
    })
    .await?;
    let trip = create!(Trip::factory() {
        order: &order,
        vehicle: &vehicle,
        status: TripStatus::Completed,
        delivered_at: at("2026-06-01T10:00:00+07:00"),
        completed_at: at("2026-06-01T10:00:00+07:00"),
    })
    .await?;
    for (stop, checkpoint_type, time) in [
        (&pickup_stop, CheckpointType::ArrivedPickup, "2026-06-01T08:00:00+07:00"),
        (&pickup_stop, CheckpointType::LeftPickup, "2026-06-01T08:30:00+07:00"),
        (
            &delivery_stop,
            CheckpointType::ArrivedDelivery,
            "2026-06-01T09:30:00+07:00",
        ),
        (&delivery_stop, CheckpointType::Completed, "2026-06-01T10:00:00+07:00"),
    ] {
        create!(TripCheckpoint::factory() {
            trip: &trip,
            stop: stop,
            checkpoint_type: checkpoint_type,
            occurred_at: at(time),
        })
        .await?;
    }
    create!(TripLeg::factory() {
        trip: &trip,
        driver: &driver,
        sequence: 1_i16,
        start_km: km(1_000),
        end_km: km(1_050),
        loaded_km: km(50),
        started_at: at("2026-06-01T08:00:00+07:00"),
        ended_at: at("2026-06-01T10:00:00+07:00"),
    })
    .await?;

    let bytes = app::services::exports::export_trips_xlsx(&[trip.id]).await?;
    let sheet = read_sheet(&bytes, "TongHopChuyen");
    let detail = cell_text(&sheet[1], 9);
    assert!(detail.contains("Tài: 120'"), "detail was: {detail}");
    assert!(detail.contains("Di chuyển 08:30–09:30 (60')"), "detail was: {detail}");

    Ok(())
}

#[laravel::test]
async fn export_trips_honors_excess_travel_as_loading_and_stop_sequence(_app: Application) -> laravel::Result<()> {
    let area = create!(Area::factory() {
        code: "ASG",
        excess_travel_as_loading: true,
    })
    .await?;
    let zone = create!(Zone::factory() { area: &area }).await?;
    let loc_a = create!(Location::factory() { zone: &zone }).await?;
    let loc_b = create!(Location::factory() { zone: &zone }).await?;
    create!(RouteTravelTime::factory() {
        from_location: &loc_a,
        to_location: &loc_b,
        standard_minutes: 60_i16,
    })
    .await?;

    let order = create!(Order::factory() {
        area: &area,
        order_type: OrderType::Hhhk,
    })
    .await?;
    // Create delivery stop first and pickup stop second to verify sorting by (sequence, id).
    let delivery_stop = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 1_i16,
        location: &loc_b,
    })
    .await?;
    let pickup_stop = create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Pickup,
        sequence: 1_i16,
        location: &loc_a,
    })
    .await?;

    let trip = create!(Trip::factory() {
        order: &order,
        status: TripStatus::Completed,
        delivered_at: at("2026-06-03T10:30:00+07:00"),
        completed_at: at("2026-06-03T10:30:00+07:00"),
    })
    .await?;
    for (stop, cp_type, time) in [
        (&pickup_stop, CheckpointType::ArrivedPickup, "2026-06-03T08:00:00+07:00"),
        (&pickup_stop, CheckpointType::LeftPickup, "2026-06-03T08:30:00+07:00"),
        (
            &delivery_stop,
            CheckpointType::ArrivedDelivery,
            "2026-06-03T10:00:00+07:00",
        ),
        (&delivery_stop, CheckpointType::Completed, "2026-06-03T10:30:00+07:00"),
    ] {
        create!(TripCheckpoint::factory() {
            trip: &trip,
            stop: stop,
            checkpoint_type: cp_type,
            occurred_at: at(time),
        })
        .await?;
    }

    let xlsx_bytes = app::services::exports::export_trips_xlsx(&[trip.id]).await?;
    let sheet = read_sheet(&xlsx_bytes, "TongHopChuyen");
    let row = &sheet[1];

    // 30' pickup + 30' excess travel moved into loading = 60', 60' moving, 0' warehouse wait, 30' unloading.
    assert_eq!(cell_number(row, 2), 60.0);
    assert_eq!(cell_number(row, 3), 60.0);
    assert_eq!(cell_number(row, 4), 0.0);
    assert_eq!(cell_number(row, 5), 30.0);
    assert_eq!(cell_number(row, 6), 90.0);

    Ok(())
}
