use rust_xlsxwriter::{Format, Workbook};

use laravel::db::{self, Condition};
use laravel::model::Relation;
use laravel::numeric::Decimal;

use crate::models::{Vehicle, VehicleAvailability, VehicleOwnership, VehicleType};

/// Loại tệp mẫu Excel cho các màn hình nhập dữ liệu danh mục và bảng giá.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportTemplateKind {
    VehicleDocuments,
    FreightRates,
    WaitingFeeRates,
    FeeTypes,
    FeeRates,
    RouteTravelTimes,
}

/// Bộ điều kiện lọc danh sách xe khi xuất Excel.
#[derive(Clone, Debug, Default)]
pub struct VehicleExportFilter {
    pub status: Option<String>,
    pub ownership: Option<String>,
    pub area_code: Option<String>,
}

fn template_rows(kind: ImportTemplateKind) -> (&'static str, &'static [&'static str], &'static [&'static str]) {
    match kind {
        ImportTemplateKind::VehicleDocuments => (
            "Giấy tờ xe",
            &[
                "Biển số xe",
                "Loại giấy tờ",
                "Số chứng nhận",
                "Nơi cấp",
                "Ngày cấp",
                "Ngày hết hạn",
                "Phí gia hạn (VNĐ)",
                "Gia hạn lần cuối",
                "Ghi chú",
            ],
            &[
                "29C-12345",
                "Đăng kiểm",
                "DK-123456",
                "Cục Đăng kiểm",
                "01/01/2026",
                "01/01/2027",
                "500000",
                "01/01/2026",
                "Dòng ví dụ",
            ],
        ),
        ImportTemplateKind::FreightRates => (
            "3.1 Đơn giá 1 điểm trả",
            &[
                "Khách hàng",
                "Vùng đi",
                "Vùng đến",
                "Loại hàng",
                "Loại hình",
                "Từ ngày",
                "Đến ngày",
                "Loại xe",
                "Trọng tải",
                "Từ tấn",
                "Đến tấn",
                "Đơn giá",
                "Ghi chú",
            ],
            &[
                "KH01",
                "NBA",
                "NBA",
                "GCR",
                "Chuẩn",
                "01/07/2026",
                "31/12/2026",
                "Cánh dơi",
                "10",
                "",
                "",
                "2645000",
                "Dòng ví dụ",
            ],
        ),
        ImportTemplateKind::WaitingFeeRates => (
            "Phí giờ chờ",
            &[
                "Khách hàng",
                "Địa điểm",
                "Vùng",
                "Điểm dừng",
                "Kiểu chờ",
                "Block (phút)",
                "Miễn phí (phút)",
                "Trọng tải",
                "Phí mỗi block",
                "Từ ngày",
                "Đến ngày",
            ],
            &[
                "KH01",
                "NBA",
                "",
                "Cả hai",
                "Thường",
                "60",
                "30",
                "10",
                "50000",
                "01/07/2026",
                "31/12/2026",
            ],
        ),
        ImportTemplateKind::FeeTypes => (
            "Loại phí",
            &["Mã", "Tên", "Thứ tự", "Mô tả"],
            &["extra_drop", "Phí rớt điểm", "1", "Dòng ví dụ"],
        ),
        ImportTemplateKind::FeeRates => (
            "Đơn giá phí khác",
            &[
                "Loại phí",
                "Khách hàng",
                "Nhãn",
                "Cách tính",
                "Số tiền",
                "Tự động",
                "Điểm lấy hàng",
                "Vùng giao hàng",
                "Kiểu khớp",
                "Thứ tự",
            ],
            &[
                "extra_drop",
                "KH01",
                "Rớt điểm",
                "Cố định",
                "50000",
                "Có",
                "NBA",
                "",
                "Lấy hoặc trả",
                "1",
            ],
        ),
        ImportTemplateKind::RouteTravelTimes => (
            "Thời gian di chuyển TB",
            &["Điểm đi", "Điểm đến", "Số phút"],
            &["ALSC", "ASGL", "60"],
        ),
    }
}

/// Sinh tệp `.xlsx` mẫu có sẵn dòng tiêu đề tiếng Việt và một dòng ví dụ hợp lệ.
pub fn build_import_template(kind: ImportTemplateKind) -> laravel::Result<Vec<u8>> {
    let (sheet, headers, example) = template_rows(kind);
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet.set_name(sheet)?;
    let header_format = Format::new().set_bold();

    for (col, header) in headers.iter().enumerate() {
        worksheet.write_string_with_format(0, u16::try_from(col).unwrap_or(u16::MAX), *header, &header_format)?;
    }
    for (col, value) in example.iter().enumerate() {
        worksheet.write_string(1, u16::try_from(col).unwrap_or(u16::MAX), *value)?;
    }

    Ok(workbook.save_to_buffer()?)
}

/// Xuất danh sách xe đang lọc ra tệp `.xlsx`.
pub async fn export_vehicles_xlsx(filters: &VehicleExportFilter) -> laravel::Result<Vec<u8>> {
    let mut query = Vehicle::query()
        .filter(Vehicle::is_not_deleted())
        .with((Vehicle::owner, Vehicle::drivers.with(crate::models::Driver::user)));

    if let Some(status) = filters
        .status
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        query = match status {
            "on" | "available" | "active" => {
                query.filter(Vehicle::is_active.eq(true) & Vehicle::availability.eq(VehicleAvailability::Available))
            }
            "off" | "inactive" => query.filter(Vehicle::is_active.eq(false)),
            "bdsc" | "maintenance" => query.filter(Vehicle::availability.eq(VehicleAvailability::Maintenance)),
            _ => query,
        };
    }

    if let Some(ownership) = filters
        .ownership
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        query = match ownership {
            "company" | "own" | "Xe công ty" => query.filter(Vehicle::ownership.eq(VehicleOwnership::Company)),
            "rent" | "external" | "Xe thuê" => query.filter(Vehicle::ownership.eq(VehicleOwnership::Rent)),
            _ => query,
        };
    }

    if let Some(area_code) = filters
        .area_code
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let condition: Condition = db::raw!(
            "vehicles.id IN (
                SELECT t.vehicle_id
                FROM trips t
                INNER JOIN orders o ON o.id = t.order_id
                INNER JOIN areas a ON a.id = o.area_id
                WHERE a.code = {area_code}
            )"
        )
        .into();
        query = query.filter(condition);
    }

    let vehicles = query.order_by(Vehicle::plate_number.asc()).get().await?;
    let headers = [
        "STT",
        "Biển số",
        "Quản lý xe",
        "Kiểu xe",
        "Chủ xe",
        "Hiệu xe",
        "Năm SX",
        "Tải trọng (tấn)",
        "Số khối (m³)",
        "Số cửa",
        "Trạng thái",
        "Tài xế",
        "Số km hiện tại",
        "Km đầu kỳ (23 hàng tháng)",
        "Km mốc chuyến gần nhất",
        "Thời điểm mốc km gần nhất",
        "Hạn GP hàng nguy hiểm",
    ];

    let rows = vehicles
        .into_iter()
        .enumerate()
        .map(|(index, vehicle)| {
            let owner = vehicle
                .owner
                .try_loaded()
                .map_or_else(String::new, |owner| owner.name.clone());
            let drivers = if vehicle.ownership == VehicleOwnership::Rent {
                vehicle.external_driver_name.clone().unwrap_or_default()
            } else {
                vehicle
                    .drivers
                    .iter()
                    .filter_map(|driver| driver.user.try_loaded().map(|user| user.name.clone()))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let availability = match vehicle.availability {
                VehicleAvailability::Available => {
                    if vehicle.is_active {
                        "Sẵn sàng".to_owned()
                    } else {
                        "Không hoạt động".to_owned()
                    }
                }
                VehicleAvailability::Off => "Nghỉ".to_owned(),
                VehicleAvailability::Maintenance => "Bảo dưỡng".to_owned(),
            };
            vec![
                (index + 1).to_string(),
                vehicle.plate_number,
                match vehicle.ownership {
                    VehicleOwnership::Company => "Xe công ty".to_owned(),
                    VehicleOwnership::Rent => "Xe thuê".to_owned(),
                },
                vehicle_type_label(vehicle.vehicle_type).to_owned(),
                owner,
                vehicle.make.unwrap_or_default(),
                vehicle.model_year.map(|year| year.to_string()).unwrap_or_default(),
                vehicle.load_capacity.map(decimal_text).unwrap_or_default(),
                vehicle.cargo_volume.map(decimal_text).unwrap_or_default(),
                vehicle.door_count.map(|doors| doors.to_string()).unwrap_or_default(),
                availability,
                drivers,
                vehicle.odometer_km.map(decimal_text).unwrap_or_default(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
            ]
        })
        .collect::<Vec<_>>();

    super::simple_table::export_simple_table_xlsx(&headers, &rows)
}

fn decimal_text(value: Decimal) -> String {
    value.to_string()
}

fn vehicle_type_label(value: VehicleType) -> &'static str {
    match value {
        VehicleType::Normal => "Xe thường",
        VehicleType::Cold => "Xe lạnh",
        VehicleType::AntiVibration => "Chống rung",
        VehicleType::Container => "Container",
        VehicleType::Flatbed => "Xe sàn",
        VehicleType::BatWing => "Cánh dơi",
        VehicleType::AviationSecurity => "An ninh hàng không",
        VehicleType::Other => "Khác",
    }
}
