use app::actions::km_cycles::record_cycle_end;
use app::jobs::charges::{RecalculateCustomerCharges, RecalculateScope, RecalculateWaitingAfterBenchmarkChange};
use app::models::{
    Area, CargoType, CheckpointType, Customer, Document, DocumentType, Driver, FreightRate, Location, Order, OrderType,
    RouteStop, RouteTravelTime, StopKind, Trip, TripStatus, User, Vehicle, VehicleKmCycle, VehicleOwner,
    VehicleOwnership, Zone,
};
use app::services::imports::{
    import_completed_trips, import_cycle_start_km, import_freight_rates, import_order_packages,
    import_route_travel_times, import_vehicle_documents,
};
use app::testing::{on_own_database, overlap};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::queue;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;
use rust_xlsxwriter::Workbook;

enum CellValue {
    Text(String),
    Number(f64),
    Empty,
}

impl From<&str> for CellValue {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<String> for CellValue {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<i64> for CellValue {
    fn from(value: i64) -> Self {
        Self::Number(value as f64)
    }
}

impl From<f64> for CellValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

fn at(time: &str) -> Timestamp {
    time.parse().expect("valid timestamp")
}

fn km(value: i64) -> Decimal {
    Decimal::from(value)
}

fn vnd(value: i64) -> Decimal {
    Decimal::from(value)
}

fn build_xlsx(sheet_name: &str, title_rows: usize, rows: Vec<Vec<CellValue>>) -> Vec<u8> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet.set_name(sheet_name).expect("valid sheet name");

    for (row_offset, row) in rows.into_iter().enumerate() {
        let row_index = u32::try_from(title_rows + row_offset).expect("row fits u32");
        for (col_index, cell) in row.into_iter().enumerate() {
            let col = u16::try_from(col_index).expect("col fits u16");
            match cell {
                CellValue::Text(text) => {
                    worksheet.write_string(row_index, col, &text).expect("write string");
                }
                CellValue::Number(number) => {
                    worksheet.write_number(row_index, col, number).expect("write number");
                }
                CellValue::Empty => {}
            }
        }
    }

    workbook.save_to_buffer().expect("valid xlsx buffer")
}

#[laravel::test]
async fn import_vehicle_documents_reads_headers_adds_history_and_reports_invalid_rows(
    _app: Application,
) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let vehicle = create!(Vehicle::factory() { plate_number: "29C-123.45" }).await?;
    create!(Document::factory() {
        vehicle: &vehicle,
        doc_type: DocumentType::Inspection,
        number: "KD-OLD",
        expires_on: date(2026, 6, 30),
    })
    .await?;

    let xlsx = build_xlsx(
        "Giấy tờ xe",
        0,
        vec![
            vec![
                "Loại giấy tờ".into(),
                "Số chứng nhận".into(),
                "Biển số xe (*)".into(),
                "Nơi cấp (*)".into(),
                "Ngày cấp (*)".into(),
                "Ngày hết hạn (*)".into(),
                "Phí gia hạn (VNĐ)".into(),
                "Ghi chú".into(),
            ],
            vec![
                "Đăng kiểm".into(),
                "KD-OLD".into(),
                "29c12345".into(),
                "TT 29-01V".into(),
                "01/07/2026".into(),
                "31/12/2026".into(),
                560_000_i64.into(),
                "Gia hạn mới".into(),
            ],
            vec![
                "Đăng kiểm".into(),
                "KD-MISSING".into(),
                "99X-99999".into(),
                "TT".into(),
                "01/01/2026".into(),
                "01/01/2027".into(),
                CellValue::Empty,
                CellValue::Empty,
            ],
            vec![
                "Đăng kiểm".into(),
                "KD-BAD-NUM".into(),
                "29C-123.45".into(),
                "TT".into(),
                "01/01/2026".into(),
                "01/01/2027".into(),
                "abc".into(),
                CellValue::Empty,
            ],
        ],
    );

    let report = import_vehicle_documents(&xlsx, &actor).await?;

    assert_eq!(report.succeeded, 1);
    assert_eq!(report.errors.len(), 2);
    assert_eq!(report.errors[0].row_number, 3);
    assert_eq!(report.errors[1].row_number, 4);

    let documents = Document::query()
        .filter(Document::vehicle_id.eq(vehicle.id))
        .order_by(Document::id.asc())
        .get()
        .await?;
    assert_eq!(
        documents.len(),
        2,
        "must add history record without overwriting old one"
    );
    assert_eq!(documents[0].expires_on, Some(date(2026, 6, 30)));
    assert_eq!(documents[1].expires_on, Some(date(2026, 12, 31)));
    assert_eq!(documents[1].renewal_cost, Some(vnd(560_000)));
    assert_eq!(documents[1].created_by, Some(actor.id));

    Ok(())
}

#[laravel::test]
async fn import_order_packages_updates_valid_order_and_reports_row_3_error(_app: Application) -> laravel::Result<()> {
    let order = create!(Order::factory() { order_code: "ASG-100" }).await?;

    let xlsx = build_xlsx(
        "1.1 Mẫu Upload dữ liệu cân kiện",
        0,
        vec![
            vec!["PCS".into(), "Mã đơn hàng".into(), "GW".into()],
            vec![12_i64.into(), "ASG-100".into(), 450_i64.into()],
            vec![5_i64.into(), "ASG-KHONG-TON-TAI".into(), 100_i64.into()],
        ],
    );

    let report = import_order_packages(&xlsx).await?;

    assert_eq!(report.succeeded, 1);
    assert_eq!(report.errors.len(), 1);
    assert_eq!(report.errors[0].row_number, 3);

    let refreshed = Order::find_or_fail(order.id).await?;
    assert_eq!(refreshed.total_packages, Some(12));
    assert_eq!(refreshed.total_weight, Some(Decimal::from(450)));

    Ok(())
}

#[laravel::test]
async fn import_completed_trips_creates_order_completed_trip_checkpoints_and_legs(
    app: Application,
) -> laravel::Result<()> {
    app.travel_to(at("2026-12-23T09:00:00+07:00"));

    let actor = User::factory().create().await?;
    let driver_user = create!(User::factory() {
        name: "Tài xế A",
        employee_code: "LX01",
    })
    .await?;
    let driver = create!(Driver::factory() { user: &driver_user }).await?;

    let nba = create!(Area::factory() { code: "NBA", name: "Nội Bài" }).await?;
    let bn = create!(Area::factory() { code: "BN", name: "Bắc Ninh" }).await?;
    let nba_zone = create!(Zone::factory() { area: &nba }).await?;
    let bn_zone = create!(Zone::factory() { area: &bn }).await?;
    let ncts = create!(Location::factory() { zone: &nba_zone, code: "NCTS" }).await?;
    let sdv = create!(Location::factory() { zone: &bn_zone, code: "SDV" }).await?;
    let customer = create!(Customer::factory() { code: "ALSB" }).await?;

    let company_vehicle = create!(Vehicle::factory() {
        plate_number: "29E-36355",
        ownership: VehicleOwnership::Company,
    })
    .await?;
    let hired_vehicle = create!(Vehicle::factory() {
        plate_number: "98H-00786",
        ownership: VehicleOwnership::Rent,
    })
    .await?;

    let xlsx = build_xlsx(
        "ChuyenBoSung",
        0,
        vec![
            vec![
                "Loại hình phục vụ".into(),
                "Ngày".into(),
                "BSX".into(),
                "Hành trình".into(),
                "Thời gian đóng hàng".into(),
                "Thời gian xe chạy".into(),
                "Thời gian vào kho".into(),
                "Thời gian hạ hàng".into(),
                "Khách hàng".into(),
                "Loại hàng".into(),
                "Trọng tải tính cước".into(),
                "Khu vực".into(),
                "Lái xe".into(),
                "Km đầu".into(),
                "Km cuối".into(),
            ],
            vec![
                "HHHK".into(),
                "22/12/2026".into(),
                "29E-36355".into(),
                "NCTS -> SDV".into(),
                "22/12/2026 14:30".into(),
                "22/12/2026 15:20".into(),
                "22/12/2026 16:00".into(),
                "22/12/2026 16:50".into(),
                "ALSB".into(),
                "GCR".into(),
                CellValue::Empty,
                "BN".into(),
                "LX01".into(),
                10_000_i64.into(),
                10_085_i64.into(),
            ],
            vec![
                "Hàng ngoài".into(),
                "21/12/2026".into(),
                "98H00786".into(),
                "NCTS -> SDV".into(),
                "21/12/2026 08:00".into(),
                "21/12/2026 08:30".into(),
                "21/12/2026 09:30".into(),
                "21/12/2026 10:15".into(),
                "ALSB".into(),
                "DGR".into(),
                10_i64.into(),
                "BN".into(),
                CellValue::Empty,
                CellValue::Empty,
                CellValue::Empty,
            ],
            vec![
                "HHHK".into(),
                "22/12/2026".into(),
                "99X-00000".into(),
                "NCTS -> SDV".into(),
                "22/12/2026 10:00".into(),
                "22/12/2026 10:20".into(),
                "22/12/2026 11:00".into(),
                "22/12/2026 11:30".into(),
                "ALSB".into(),
                "GCR".into(),
                CellValue::Empty,
                "BN".into(),
                CellValue::Empty,
                CellValue::Empty,
                CellValue::Empty,
            ],
        ],
    );

    let report = import_completed_trips(&xlsx, &actor).await?;

    assert_eq!(report.succeeded, 2);
    assert_eq!(report.errors.len(), 1);
    assert_eq!(report.errors[0].row_number, 4);

    let company_trip = Trip::query()
        .filter(Trip::vehicle_id.eq(company_vehicle.id))
        .with((Trip::order, Trip::checkpoints, Trip::legs))
        .first_or_fail()
        .await?;
    assert_eq!(company_trip.status, TripStatus::Completed);
    assert_eq!(company_trip.driver_id, Some(driver.id));
    assert_eq!(company_trip.started_at, Some(at("2026-12-22T14:30:00+07:00")));
    assert_eq!(company_trip.delivered_at, Some(at("2026-12-22T16:50:00+07:00")));
    assert_eq!(company_trip.completed_at, Some(at("2026-12-22T16:50:00+07:00")));
    assert_eq!(company_trip.checkpoints.len(), 6);
    assert!(
        company_trip
            .checkpoints
            .iter()
            .any(|cp| cp.checkpoint_type == CheckpointType::ArrivedPickup
                && cp.occurred_at == at("2026-12-22T14:30:00+07:00"))
    );
    assert!(company_trip.checkpoints.iter().any(
        |cp| cp.checkpoint_type == CheckpointType::LeftPickup && cp.occurred_at == at("2026-12-22T15:20:00+07:00")
    ));
    assert!(
        company_trip
            .checkpoints
            .iter()
            .any(|cp| cp.checkpoint_type == CheckpointType::ArrivedDelivery
                && cp.occurred_at == at("2026-12-22T16:00:00+07:00"))
    );
    assert!(
        company_trip
            .checkpoints
            .iter()
            .any(|cp| cp.checkpoint_type == CheckpointType::Completed
                && cp.occurred_at == at("2026-12-22T16:50:00+07:00"))
    );

    assert_eq!(company_trip.legs.len(), 1);
    assert_eq!(company_trip.legs[0].driver_id, Some(driver.id));
    assert_eq!(company_trip.legs[0].start_km, Some(km(10_000)));
    assert_eq!(company_trip.legs[0].end_km, Some(km(10_085)));
    assert_eq!(company_trip.legs[0].loaded_km, km(85));
    assert_eq!(company_trip.legs[0].total_km, km(85));

    let order = company_trip.order.as_ref().expect("cargo trip has order");
    assert_eq!(order.customer_id, customer.id);
    assert_eq!(order.area_id, bn.id);
    assert_eq!(order.order_type, OrderType::Hhhk);
    let stops = RouteStop::query()
        .filter(RouteStop::order_id.eq(order.id))
        .get()
        .await?;
    assert_eq!(stops.len(), 2);
    assert!(
        stops
            .iter()
            .any(|stop| stop.kind == StopKind::Pickup && stop.location_id == Some(ncts.id))
    );
    assert!(
        stops
            .iter()
            .any(|stop| stop.kind == StopKind::Delivery && stop.location_id == Some(sdv.id))
    );

    let hired_trip = Trip::query()
        .filter(Trip::vehicle_id.eq(hired_vehicle.id))
        .with((Trip::order, Trip::legs))
        .first_or_fail()
        .await?;
    assert_eq!(hired_trip.status, TripStatus::Completed);
    assert_eq!(hired_trip.legs.len(), 1);
    assert_eq!(hired_trip.legs[0].driver_id, None);
    let hired_order = hired_trip.order.as_ref().expect("hired trip has order");
    assert_eq!(hired_order.order_type, OrderType::External);
    assert_eq!(hired_order.cargo_type, CargoType::Dgr);
    assert_eq!(hired_order.chargeable_weight, Some(km(10)));

    Ok(())
}

#[laravel::test]
async fn import_cycle_start_km_for_month_12_recalculates_month_11_over_fee(_app: Application) -> laravel::Result<()> {
    let owner = create!(VehicleOwner::factory() { tracks_km_over: true }).await?;
    let vehicle = create!(Vehicle::factory() {
        plate_number: "29C-12345",
        owner: &owner,
        km_limit: 3_000_i32,
    })
    .await?;

    let nov_start = at("2026-10-23T12:00:00+07:00");
    let dec_start = at("2026-11-23T12:00:00+07:00");
    create!(VehicleKmCycle::factory() {
        vehicle: &vehicle,
        cycle_start: nov_start,
        start_km: km(100_000),
        tracks_km_over: true,
        km_limit: 3_000_i32,
        over_fee_per_km: vnd(10_000),
    })
    .await?;

    let xlsx = build_xlsx(
        "KmDauKy",
        0,
        vec![
            vec!["Biển số xe".into(), "Km đầu kỳ".into()],
            vec!["29C-12345".into(), "103.400".into()],
        ],
    );

    let report = import_cycle_start_km(&xlsx, 2026, 12).await?;

    assert_eq!(report.succeeded, 1);
    assert!(report.errors.is_empty());

    let nov_cycle = VehicleKmCycle::query()
        .filter(VehicleKmCycle::vehicle_id.eq(vehicle.id) & VehicleKmCycle::cycle_start.eq(nov_start))
        .first_or_fail()
        .await?;
    assert_eq!(nov_cycle.end_km, Some(km(103_400)));
    assert_eq!(nov_cycle.km_run, Some(km(3_400)));
    assert_eq!(nov_cycle.over_km, km(400));
    assert_eq!(nov_cycle.over_fee, vnd(4_000_000));

    let dec_cycle = VehicleKmCycle::query()
        .filter(VehicleKmCycle::vehicle_id.eq(vehicle.id) & VehicleKmCycle::cycle_start.eq(dec_start))
        .first_or_fail()
        .await?;
    assert_eq!(dec_cycle.start_km, km(103_400));
    assert!(dec_cycle.start_km_confirmed_at.is_some());

    Ok(())
}

#[laravel::test]
async fn import_cycle_start_km_and_record_cycle_end_concurrently_preserve_confirmed_km(
    _app: Application,
) -> laravel::Result<()> {
    on_own_database(async || {
        let owner = create!(VehicleOwner::factory() { tracks_km_over: true }).await?;
        let vehicle = create!(Vehicle::factory() {
            plate_number: "29C-12345",
            owner: &owner,
            km_limit: 3_000_i32,
        })
        .await?;

        let nov_start = at("2026-10-23T12:00:00+07:00");
        let dec_start = at("2026-11-23T12:00:00+07:00");
        create!(VehicleKmCycle::factory() {
            vehicle: &vehicle,
            cycle_start: nov_start,
            start_km: km(100_000),
            tracks_km_over: true,
            km_limit: 3_000_i32,
            over_fee_per_km: vnd(10_000),
        })
        .await?;

        let xlsx = build_xlsx(
            "KmDauKy",
            0,
            vec![
                vec!["Biển số xe".into(), "Km đầu kỳ".into()],
                vec!["29C-12345".into(), 103_400_i64.into()],
            ],
        );

        let second_outcome = overlap(
            async || import_cycle_start_km(&xlsx, 2026, 12).await,
            async || record_cycle_end(vehicle.id, km(103_900), nov_start, dec_start).await,
        )
        .await?;
        assert!(second_outcome.is_ok(), "concurrent record_cycle_end must succeed");

        let nov_cycle = VehicleKmCycle::query()
            .filter(VehicleKmCycle::vehicle_id.eq(vehicle.id) & VehicleKmCycle::cycle_start.eq(nov_start))
            .first_or_fail()
            .await?;
        assert_eq!(nov_cycle.end_km, Some(km(103_400)));
        assert_eq!(nov_cycle.over_fee, vnd(4_000_000));

        let dec_cycle = VehicleKmCycle::query()
            .filter(VehicleKmCycle::vehicle_id.eq(vehicle.id) & VehicleKmCycle::cycle_start.eq(dec_start))
            .first_or_fail()
            .await?;
        assert_eq!(dec_cycle.start_km, km(103_400));
        assert!(dec_cycle.start_km_confirmed_at.is_some());

        // Reverse order: auto-close runs first, accountant import runs concurrently and overrides with confirmed km.
        let other_vehicle = create!(Vehicle::factory() {
            plate_number: "29C-54321",
            owner: &owner,
            km_limit: 3_000_i32,
        })
        .await?;
        create!(VehicleKmCycle::factory() {
            vehicle: &other_vehicle,
            cycle_start: nov_start,
            start_km: km(200_000),
            tracks_km_over: true,
            km_limit: 3_000_i32,
            over_fee_per_km: vnd(10_000),
        })
        .await?;

        let reverse_xlsx = build_xlsx(
            "KmDauKy",
            0,
            vec![
                vec!["Biển số xe".into(), "Km đầu kỳ".into()],
                vec!["29C-54321".into(), 203_400_i64.into()],
            ],
        );

        let import_outcome = overlap(
            async || record_cycle_end(other_vehicle.id, km(203_900), nov_start, dec_start).await,
            async || import_cycle_start_km(&reverse_xlsx, 2026, 12).await,
        )
        .await?;
        assert_eq!(import_outcome?.succeeded, 1);

        let other_nov = VehicleKmCycle::query()
            .filter(VehicleKmCycle::vehicle_id.eq(other_vehicle.id) & VehicleKmCycle::cycle_start.eq(nov_start))
            .first_or_fail()
            .await?;
        assert_eq!(other_nov.end_km, Some(km(203_400)));
        assert_eq!(other_nov.over_fee, vnd(4_000_000));

        let other_dec = VehicleKmCycle::query()
            .filter(VehicleKmCycle::vehicle_id.eq(other_vehicle.id) & VehicleKmCycle::cycle_start.eq(dec_start))
            .first_or_fail()
            .await?;
        assert_eq!(other_dec.start_km, km(203_400));
        assert!(other_dec.start_km_confirmed_at.is_some());

        Ok(())
    })
    .await
}

#[laravel::test]
async fn import_freight_rates_normalizes_standard_rate_type_and_dispatches_recalculate_job(
    _app: Application,
) -> laravel::Result<()> {
    let queue = queue::fake();

    let area = Area::factory().create().await?;
    let origin = create!(Zone::factory() { area: &area, code: "NBA", name: "Nội Bài" }).await?;
    let destination = create!(Zone::factory() { area: &area, code: "BN", name: "Bắc Ninh" }).await?;
    let customer = create!(Customer::factory() { code: "ALSB" }).await?;

    let xlsx = build_xlsx(
        "BangGia",
        0,
        vec![
            vec![
                "Khách hàng".into(),
                "Vùng đi".into(),
                "Vùng đến".into(),
                "Loại hàng".into(),
                "Loại hình".into(),
                "Từ ngày".into(),
                "Đến ngày".into(),
                "5".into(),
                "10".into(),
            ],
            vec![
                "ALSB".into(),
                "NBA".into(),
                "BN".into(),
                "GCR".into(),
                "Chuẩn".into(),
                "01/01/2026".into(),
                "31/12/2026".into(),
                1_200_000_i64.into(),
                2_125_000_i64.into(),
            ],
            vec![
                "ALSB".into(),
                "NBA".into(),
                "BN".into(),
                "GCR".into(),
                "".into(),
                "01/06/2026".into(),
                "31/12/2026".into(),
                1_300_000_i64.into(),
                2_200_000_i64.into(),
            ],
        ],
    );

    let report = import_freight_rates(&xlsx).await?;

    assert_eq!(report.succeeded, 1);
    assert_eq!(report.errors.len(), 1);
    assert_eq!(report.errors[0].row_number, 3);

    let rate = FreightRate::query()
        .filter(
            FreightRate::customer_id.eq(customer.id)
                & FreightRate::origin_zone_id.eq(origin.id)
                & FreightRate::destination_zone_id.eq(destination.id),
        )
        .with(FreightRate::tiers)
        .first_or_fail()
        .await?;
    assert_eq!(rate.rate_type, "");
    assert_eq!(rate.cargo_type, CargoType::Gcr);
    assert_eq!(rate.tiers.len(), 2);

    queue.assert_pushed_times::<RecalculateCustomerCharges>(1);
    queue.assert_pushed_where::<RecalculateCustomerCharges>(|pushed| {
        pushed.job().customer_id == customer.id && pushed.job().scope == RecalculateScope::Freight
    });

    Ok(())
}

#[laravel::test]
async fn import_route_travel_times_saves_20_routes_and_dispatches_single_benchmark_job(
    _app: Application,
) -> laravel::Result<()> {
    let queue = queue::fake();

    let zone = Zone::factory().create().await?;
    let mut codes = Vec::with_capacity(21);
    for index in 0..21 {
        let code = format!("LOC{index:02}");
        create!(Location::factory() {
            zone: &zone,
            code: &code,
            name: &code,
        })
        .await?;
        codes.push(code);
    }

    let mut rows = Vec::with_capacity(20);
    for index in 0..20 {
        rows.push(vec![
            CellValue::Empty,
            CellValue::Empty,
            format!("{} -> {}", codes[index], codes[index + 1]).into(),
            i64::try_from(30 + index).expect("fits i64").into(),
        ]);
    }
    let xlsx = build_xlsx("Thời gian di chuyển TB", 1, rows);

    let report = import_route_travel_times(&xlsx).await?;

    assert_eq!(report.succeeded, 20);
    assert!(report.errors.is_empty());
    assert_eq!(RouteTravelTime::query().count().await?, 20);

    queue.assert_pushed_times::<RecalculateWaitingAfterBenchmarkChange>(1);

    Ok(())
}
