use std::collections::HashMap;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use app::actions::settlements::{InvoiceDetails, SettlementError, settle, void};
use app::models::{
    Area, Customer, FeeRate, FeeType, Location, Order, RouteStop, StopKind, Trip, TripCharge, TripChargeFee, User, Zone,
};
use app::services::billing_statement::{ExportOptions, build_xlsx, build_xlsx_for_trips};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

static TEMP_SEQ: AtomicU64 = AtomicU64::new(1);

struct TempXlsx(std::path::PathBuf);

impl TempXlsx {
    fn write(bytes: &[u8]) -> Self {
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("tms_statement_{}_{}.xlsx", std::process::id(), seq));
        std::fs::write(&path, bytes).expect("write temp xlsx");
        Self(path)
    }

    fn read_entry(&self, entry: &str) -> String {
        let output = Command::new("unzip")
            .args(["-p", self.0.to_str().expect("utf8 path"), entry])
            .output()
            .expect("run unzip");
        assert!(
            output.status.success(),
            "unzip failed for {entry}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).expect("utf8 xml")
    }
}

impl Drop for TempXlsx {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

struct ParsedSheet {
    cells: HashMap<String, String>,
    merges: Vec<String>,
}

impl ParsedSheet {
    fn from_xlsx(bytes: &[u8]) -> Self {
        let temp = TempXlsx::write(bytes);
        let shared_xml = temp.read_entry("xl/sharedStrings.xml");
        let sheet_xml = temp.read_entry("xl/worksheets/sheet1.xml");
        let shared_strings = parse_shared_strings(&shared_xml);
        let cells = parse_cells(&sheet_xml, &shared_strings);
        let merges = parse_merges(&sheet_xml);
        Self { cells, merges }
    }

    fn text_values(&self) -> Vec<&str> {
        self.cells.values().map(String::as_str).collect()
    }

    fn cell_in_col_row(&self, col_prefix: &str, row: usize) -> Option<&str> {
        let key = format!("{col_prefix}{row}");
        self.cells.get(&key).map(String::as_str)
    }

    fn find_col_for_header(&self, header_label: &str) -> Option<(String, usize)> {
        for (cell_ref, value) in &self.cells {
            if value == header_label {
                let split_at = cell_ref.find(|ch: char| ch.is_ascii_digit()).expect("cell ref has row");
                let col = cell_ref[..split_at].to_owned();
                let row = cell_ref[split_at..].parse::<usize>().expect("valid row");
                return Some((col, row));
            }
        }
        None
    }
}

fn parse_shared_strings(xml: &str) -> Vec<String> {
    let mut strings = Vec::new();
    let mut cursor = xml;
    while let Some(si_start) = cursor.find("<si>") {
        let rest = &cursor[si_start + 4..];
        let Some(si_end) = rest.find("</si>") else {
            break;
        };
        let si_body = &rest[..si_end];
        let mut combined = String::new();
        let mut inner = si_body;
        while let Some(t_open) = inner.find("<t") {
            let after_t = &inner[t_open + 2..];
            let Some(gt) = after_t.find('>') else {
                break;
            };
            let content = &after_t[gt + 1..];
            let Some(t_close) = content.find("</t>") else {
                break;
            };
            combined.push_str(&unescape_xml(&content[..t_close]));
            inner = &content[t_close + 4..];
        }
        strings.push(combined);
        cursor = &rest[si_end + 5..];
    }
    strings
}

fn parse_cells(xml: &str, shared_strings: &[String]) -> HashMap<String, String> {
    let mut cells = HashMap::new();
    let mut cursor = xml;
    while let Some(c_start) = cursor.find("<c ") {
        let rest = &cursor[c_start..];
        let Some(tag_end) = rest.find('>') else {
            break;
        };
        let open_tag = &rest[..tag_end];
        if open_tag.ends_with('/') {
            cursor = &rest[tag_end + 1..];
            continue;
        }
        let body_start = &rest[tag_end + 1..];
        let Some(c_close) = body_start.find("</c>") else {
            break;
        };
        let body = &body_start[..c_close];

        if let Some(cell_ref) = extract_attr(open_tag, "r") {
            let cell_type = extract_attr(open_tag, "t");
            let value = if cell_type.as_deref() == Some("s") {
                extract_tag_text(body, "v")
                    .and_then(|idx| idx.parse::<usize>().ok())
                    .and_then(|idx| shared_strings.get(idx).cloned())
            } else if cell_type.as_deref() == Some("inlineStr") {
                extract_tag_text(body, "t").map(|text| unescape_xml(&text))
            } else if cell_type.as_deref() == Some("str") {
                extract_tag_text(body, "v").map(|text| unescape_xml(&text))
            } else {
                extract_tag_text(body, "v").map(|text| unescape_xml(&text))
            };
            if let Some(val) = value {
                cells.insert(cell_ref, val);
            }
        }

        cursor = &body_start[c_close + 4..];
    }
    cells
}

fn parse_merges(xml: &str) -> Vec<String> {
    let mut merges = Vec::new();
    let mut cursor = xml;
    while let Some(idx) = cursor.find("<mergeCell ") {
        let rest = &cursor[idx..];
        let Some(end) = rest.find('>') else {
            break;
        };
        if let Some(r) = extract_attr(&rest[..end], "ref") {
            merges.push(r);
        }
        cursor = &rest[end + 1..];
    }
    merges
}

fn extract_attr(tag: &str, name: &str) -> Option<String> {
    let pattern = format!("{name}=\"");
    let start = tag.find(&pattern)? + pattern.len();
    let end = tag[start..].find('"')? + start;
    Some(tag[start..end].to_owned())
}

fn extract_tag_text(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}");
    let start = xml.find(&open)?;
    let after_open = &xml[start + open.len()..];
    let gt = after_open.find('>')?;
    let content = &after_open[gt + 1..];
    let close = format!("</{tag}>");
    let end = content.find(&close)?;
    Some(content[..end].to_owned())
}

fn unescape_xml(text: &str) -> String {
    text.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

fn vnd(amount: i64) -> Decimal {
    Decimal::from(amount)
}

#[laravel::test]
async fn reloading_statement_after_customer_and_rate_changes_keeps_settled_data(
    _app: Application,
) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let mut customer = create!(Customer::factory() { name: "Công ty A" }).await?;
    let area = Area::factory().create().await?;
    let zone = create!(Zone::factory() { area: &area }).await?;
    let fee_type = create!(FeeType::factory() { code: "dgr_permit", name: "Phí VCHNH" }).await?;
    let mut fee_rate = create!(FeeRate::factory() {
        fee_type: &fee_type,
        customer: &customer,
        amount: vnd(300_000),
    })
    .await?;

    let order1 = create!(Order::factory() { area: &area, customer: &customer, creator: &actor }).await?;
    let trip1 = create!(Trip::factory() { order: &order1, started_at: "2026-12-20T09:00:00+07:00".parse::<Timestamp>().expect("ts") }).await?;
    create!(TripCharge::factory() {
        trip: &trip1,
        customer: &customer,
        adjusted_price: vnd(1_500_000),
        subtotal: vnd(1_500_000),
        total: vnd(1_500_000),
    })
    .await?;

    let order2 = create!(Order::factory() { area: &area, customer: &customer, creator: &actor }).await?;
    let trip2 = create!(Trip::factory() { order: &order2, started_at: "2026-12-21T09:00:00+07:00".parse::<Timestamp>().expect("ts") }).await?;
    create!(TripCharge::factory() {
        trip: &trip2,
        customer: &customer,
        adjusted_price: vnd(2_000_000),
        subtotal: vnd(2_000_000),
        total: vnd(2_000_000),
    })
    .await?;
    let _stop = create!(RouteStop::factory() { order: &order1, kind: StopKind::Pickup }).await?;
    let _ = zone;

    let s1 = settle(trip1.id, &actor).await?;
    let s2 = settle(trip2.id, &actor).await?;

    update!(customer { name: "Công ty B" }).await?;
    update!(fee_rate { amount: vnd(500_000) }).await?;

    let built = build_xlsx(
        customer.id,
        "ASGL",
        &[s1.id, s2.id],
        &ExportOptions {
            title: None,
            sign_date: Some("2026-12-25".parse().expect("valid date")),
            invoice: Some(InvoiceDetails {
                symbol: Some("1C26TAA".to_owned()),
                number: "00000123".to_owned(),
                date: "2026-12-25".parse().expect("valid date"),
            }),
        },
    )
    .await?;

    assert_eq!(built.settlement_ids, vec![s1.id, s2.id]);
    assert!(!built.xlsx_bytes.is_empty());

    let sheet = ParsedSheet::from_xlsx(&built.xlsx_bytes);
    let values = sheet.text_values();

    assert!(
        values.iter().any(|text| text.contains("Công ty A")),
        "expected customer Công ty A in sheet, got: {values:?}"
    );
    assert!(
        !values.iter().any(|text| text.contains("Công ty B")),
        "must not leak updated customer Công ty B: {values:?}"
    );
    assert!(
        values
            .iter()
            .any(|text| text.contains("Ba triệu, năm trăm nghìn đồng chẵn")),
        "expected Vietnamese money words in sheet, got: {values:?}"
    );

    let (total_col, header_row) = sheet.find_col_for_header("Tổng cộng").expect("Tổng cộng column header");
    let total_row_val = sheet
        .cell_in_col_row(&total_col, header_row + 3)
        .expect("grand total cell");
    assert_eq!(total_row_val, "3500000");

    Ok(())
}

#[laravel::test]
async fn exports_specific_fee_column_and_groups_unmapped_fees_into_fee_rest(_app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let order = create!(Order::factory() { customer: &customer, creator: &actor }).await?;
    let trip = create!(Trip::factory() { order: &order }).await?;

    let dgr_permit = create!(FeeType::factory() { code: "dgr_permit", name: "Phí VCHNH" }).await?;
    let road_toll = create!(FeeType::factory() { code: "road_toll", name: "Phí cầu đường" }).await?;

    let charge = create!(TripCharge::factory() {
        trip: &trip,
        customer: &customer,
        adjusted_price: vnd(1_000_000),
        other_fees_total: vnd(390_000),
        subtotal: vnd(1_390_000),
        total: vnd(1_390_000),
    })
    .await?;
    create!(TripChargeFee::factory() {
        trip_charge: &charge,
        fee_type: &dgr_permit,
        amount: vnd(300_000),
    })
    .await?;
    create!(TripChargeFee::factory() {
        trip_charge: &charge,
        fee_type: &road_toll,
        amount: vnd(90_000),
    })
    .await?;

    let settlement = settle(trip.id, &actor).await?;
    let built = build_xlsx(customer.id, "ASGL", &[settlement.id], &ExportOptions::default()).await?;

    assert!(
        built.unmapped_fees.iter().any(|fee| fee.contains("Phí cầu đường")),
        "expected Phí cầu đường in unmapped_fees, got: {:?}",
        built.unmapped_fees
    );

    let sheet = ParsedSheet::from_xlsx(&built.xlsx_bytes);
    assert!(!sheet.merges.is_empty(), "expected 2-tier header merges in sheet");

    let (dgr_col, dgr_header_row) = sheet.find_col_for_header("Phí VCHNH").expect("Phí VCHNH column");
    let (rest_col, rest_header_row) = sheet.find_col_for_header("Phí khác").expect("Phí khác column");
    let (total_col, total_header_row) = sheet.find_col_for_header("Tổng cộng").expect("Tổng cộng column");
    assert_eq!(dgr_header_row, rest_header_row);
    assert_eq!(dgr_header_row, total_header_row);

    let data_row = dgr_header_row + 1;
    assert_eq!(sheet.cell_in_col_row(&dgr_col, data_row), Some("300000"));
    assert_eq!(sheet.cell_in_col_row(&rest_col, data_row), Some("90000"));
    assert_eq!(sheet.cell_in_col_row(&total_col, data_row), Some("1390000"));

    let total_row = data_row + 1;
    assert_eq!(sheet.cell_in_col_row(&total_col, total_row), Some("1390000"));

    Ok(())
}

#[laravel::test]
async fn refuses_export_when_any_trip_has_no_active_settlement(_app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let customer = Customer::factory().create().await?;

    let settled_order = create!(Order::factory() { customer: &customer, creator: &actor }).await?;
    let settled_trip = create!(Trip::factory() { order: &settled_order }).await?;
    create!(TripCharge::factory() {
        trip: &settled_trip,
        customer: &customer,
        adjusted_price: vnd(1_000_000),
        subtotal: vnd(1_000_000),
        total: vnd(1_000_000),
    })
    .await?;
    let active_settlement = settle(settled_trip.id, &actor).await?;

    let unsettled_order = create!(Order::factory() { customer: &customer, creator: &actor }).await?;
    let unsettled_trip = create!(Trip::factory() { order: &unsettled_order }).await?;

    let err_trips = build_xlsx_for_trips(
        customer.id,
        "ASGL",
        &[settled_trip.id, unsettled_trip.id],
        &ExportOptions::default(),
    )
    .await
    .expect_err("must reject unsettled trip");
    let parsed_err = err_trips
        .downcast_ref::<SettlementError>()
        .unwrap_or_else(|| panic!("expected SettlementError, got: {err_trips:?}"));
    assert_eq!(
        parsed_err,
        &SettlementError::UnsettledTrips {
            trip_ids: vec![unsettled_trip.id],
        }
    );

    let voided = void(active_settlement.id, "Sai số liệu".to_owned(), &actor).await?;
    let err_voided = build_xlsx(customer.id, "ASGL", &[voided.id], &ExportOptions::default())
        .await
        .expect_err("must reject voided settlement");
    let parsed_voided_err = err_voided
        .downcast_ref::<SettlementError>()
        .unwrap_or_else(|| panic!("expected SettlementError, got: {err_voided:?}"));
    assert_eq!(
        parsed_voided_err,
        &SettlementError::UnsettledTrips {
            trip_ids: vec![settled_trip.id],
        }
    );

    Ok(())
}

#[laravel::test]
async fn rejects_unknown_template_and_supports_all_configured_templates(_app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let order = create!(Order::factory() { customer: &customer, creator: &actor }).await?;
    let trip = create!(Trip::factory() { order: &order }).await?;
    create!(TripCharge::factory() {
        trip: &trip,
        customer: &customer,
        adjusted_price: vnd(1_200_000),
        subtotal: vnd(1_200_000),
        total: vnd(1_200_000),
    })
    .await?;
    let settlement = settle(trip.id, &actor).await?;

    let unknown = build_xlsx(
        customer.id,
        "NO_SUCH_TEMPLATE",
        &[settlement.id],
        &ExportOptions::default(),
    )
    .await
    .expect_err("unknown template must fail");
    assert_eq!(
        unknown.downcast_ref::<SettlementError>(),
        Some(&SettlementError::UnknownTemplate {
            key: "NO_SUCH_TEMPLATE".to_owned(),
        })
    );

    for template_key in ["ADVANT", "ALSB", "ASGL", "ASGL_HANG_LE"] {
        let built = build_xlsx(customer.id, template_key, &[settlement.id], &ExportOptions::default()).await?;
        assert!(!built.xlsx_bytes.is_empty(), "empty bytes for {template_key}");
        let sheet = ParsedSheet::from_xlsx(&built.xlsx_bytes);
        assert!(sheet.find_col_for_header("Phí VCHNH").is_some(), "{template_key}");
        assert!(sheet.find_col_for_header("Phí khác").is_some(), "{template_key}");
        assert!(sheet.find_col_for_header("Tổng cộng").is_some(), "{template_key}");
        assert!(
            sheet.find_col_for_header("Mã đơn hàng").is_some(),
            "missing Mã đơn hàng column for {template_key}"
        );
    }

    Ok(())
}

#[laravel::test]
async fn sds_hcm_template_exports_order_code_and_loading_unloading_fee(_app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let order = create!(Order::factory() {
        order_code: "HN-1001".to_owned(),
        customer: &customer,
        creator: &actor,
    })
    .await?;
    let trip = create!(Trip::factory() { order: &order }).await?;
    let charge = create!(TripCharge::factory() {
        trip: &trip,
        customer: &customer,
        adjusted_price: vnd(1_000_000),
        other_fees_total: vnd(300_000),
        subtotal: vnd(1_300_000),
        total: vnd(1_300_000),
    })
    .await?;
    let fee_type = create!(FeeType::factory() {
        code: "loading_unloading",
        name: "Chi phí bốc xếp",
    })
    .await?;
    create!(TripChargeFee::factory() {
        trip_charge: &charge,
        fee_type: &fee_type,
        amount: vnd(300_000),
    })
    .await?;

    let settlement = settle(trip.id, &actor).await?;
    let built = build_xlsx(customer.id, "SDS_HCM", &[settlement.id], &ExportOptions::default()).await?;
    let sheet = ParsedSheet::from_xlsx(&built.xlsx_bytes);

    let (code_col, header_row) = sheet.find_col_for_header("Mã đơn hàng").expect("Mã đơn hàng header");
    let (fee_col, fee_header_row) = sheet
        .find_col_for_header("Chi phí bốc xếp")
        .expect("Chi phí bốc xếp header");
    let (total_col, total_header_row) = sheet.find_col_for_header("Tổng cộng").expect("Tổng cộng header");
    assert_eq!(header_row, fee_header_row);
    assert_eq!(header_row, total_header_row);

    let data_row = header_row + 1;
    assert_eq!(sheet.cell_in_col_row(&code_col, data_row), Some("HN-1001"));
    assert_eq!(sheet.cell_in_col_row(&fee_col, data_row), Some("300000"));
    assert_eq!(sheet.cell_in_col_row(&total_col, data_row), Some("1300000"));

    Ok(())
}

#[laravel::test]
async fn multi_drop_statement_writes_one_row_per_delivery_point(_app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let customer = Customer::factory().create().await?;
    let order = create!(Order::factory() {
        order_code: "MULTI-01".to_owned(),
        customer: &customer,
        creator: &actor,
    })
    .await?;
    let location_a = create!(Location::factory() {
        name: "Điểm A".to_owned(),
        statement_address: Some("Số 1 A".to_owned()),
    })
    .await?;
    let location_b = create!(Location::factory() {
        name: "Điểm B".to_owned(),
        statement_address: Some("Số 2 B".to_owned()),
    })
    .await?;
    create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 1_i16,
        location: &location_a,
    })
    .await?;
    create!(RouteStop::factory() {
        order: &order,
        kind: StopKind::Delivery,
        sequence: 2_i16,
        location: &location_b,
    })
    .await?;
    let trip = create!(Trip::factory() { order: &order }).await?;
    create!(TripCharge::factory() {
        trip: &trip,
        customer: &customer,
        adjusted_price: vnd(1_000_000),
        subtotal: vnd(1_000_000),
        total: vnd(1_000_000),
    })
    .await?;

    let settlement = settle(trip.id, &actor).await?;
    let built = build_xlsx(customer.id, "ASGL", &[settlement.id], &ExportOptions::default()).await?;
    let sheet = ParsedSheet::from_xlsx(&built.xlsx_bytes);

    let (stt_col, _) = sheet.find_col_for_header("STT").expect("STT column");
    let (drop_col, header_row) = sheet
        .find_col_for_header("Điểm giao hàng")
        .expect("Điểm giao hàng header");
    let (code_col, _) = sheet.find_col_for_header("Mã đơn hàng").expect("Mã đơn hàng column");
    let (freight_col, _) = sheet
        .find_col_for_header("Cước vận chuyển")
        .expect("Cước vận chuyển column");

    let first_row = header_row + 1;
    let second_row = first_row + 1;
    assert_eq!(sheet.cell_in_col_row(&stt_col, first_row), Some("1"));
    assert_eq!(sheet.cell_in_col_row(&drop_col, first_row), Some("Số 1 A"));
    assert_eq!(sheet.cell_in_col_row(&freight_col, first_row), Some("1000000"));
    assert_eq!(sheet.cell_in_col_row(&code_col, first_row), Some("MULTI-01"));

    assert_eq!(sheet.cell_in_col_row(&stt_col, second_row), Some("1"));
    assert_eq!(sheet.cell_in_col_row(&drop_col, second_row), Some("Số 2 B"));
    assert_eq!(sheet.cell_in_col_row(&freight_col, second_row), None);
    assert_eq!(sheet.cell_in_col_row(&code_col, second_row), Some("MULTI-01"));

    Ok(())
}
