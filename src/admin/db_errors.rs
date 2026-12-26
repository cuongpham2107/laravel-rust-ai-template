use laravel::db::{self, DatabaseError};
use laravel::validation::InvalidInput;

/// Dịch tên ràng buộc PostgreSQL sang thông báo tiếng Việt thân thiện cho form Halogen.
#[must_use]
pub fn describe_constraint(constraint: &str) -> Option<&'static str> {
    match constraint {
        "areas_code_unique" => Some("Mã khu vực này đã tồn tại."),
        "zones_code_unique" => Some("Mã vùng này đã tồn tại."),
        "zones_name_unique" => Some("Tên vùng này đã tồn tại."),
        "zones_area_id_foreign" => Some("Không thể xóa khu vực vì đang có vùng trực thuộc."),
        "locations_code_unique" => Some("Mã địa điểm này đã tồn tại."),
        "locations_zone_id_check" => Some("Địa điểm không phải xưởng/trạm đăng kiểm bắt buộc phải chọn vùng."),
        "locations_zone_id_foreign" => Some("Không thể xóa vùng vì đang có địa điểm sử dụng."),
        "customers_code_unique" => Some("Mã khách hàng này đã tồn tại."),
        "customer_location_customer_id_location_id_unique" => Some("Địa điểm này đã được gắn cho khách hàng."),
        "customer_location_one_default_unique" => {
            Some("Mỗi khách hàng chỉ được chọn tối đa một địa điểm mặc định.")
        }
        "customer_location_customer_id_foreign" => Some("Không thể xóa khách hàng vì đang có địa điểm gắn kèm."),
        "customer_location_location_id_foreign" => {
            Some("Không thể xóa địa điểm vì đang được gắn làm địa điểm của khách hàng.")
        }
        "vehicle_owners_name_unique" => Some("Tên chủ xe này đã tồn tại."),
        "vehicles_plate_number_unique" => Some("Biển kiểm soát này đã tồn tại."),
        "vehicles_owner_id_foreign" => Some("Chủ xe không hợp lệ hoặc đang có xe trực thuộc."),
        "vehicles_odometer_km_check" => Some("Số công tơ mét phải lớn hơn hoặc bằng 0."),
        "vehicles_km_limit_check" => Some("Định mức km phải lớn hơn hoặc bằng 0."),
        "vehicles_load_capacity_check" => Some("Tải trọng phải lớn hơn 0."),
        "vehicles_cargo_volume_check" => Some("Thể tích thùng phải lớn hơn 0."),
        "users_email_unique" => Some("Email này đã được sử dụng."),
        "users_phone_unique" => Some("Số điện thoại này đã được sử dụng."),
        "users_employee_code_unique" => Some("Mã nhân viên này đã được sử dụng."),
        "drivers_user_id_unique" => Some("Tài khoản này đã có hồ sơ lái xe."),
        "drivers_vehicle_id_work_shift_unique" => Some("Xe này đã có lái xe trực ở ca đã chọn."),
        "drivers_vehicle_id_foreign" => Some("Không thể xóa xe vì đang được phân công cho lái xe."),
        "documents_owner_check" => Some("Giấy tờ phải gắn với đúng một lái xe hoặc một xe."),
        "documents_doc_type_owner_check" => Some("Loại giấy tờ không phù hợp với đối tượng sở hữu (xe hay lái xe)."),
        "documents_driver_id_foreign" => Some("Không thể xóa lái xe vì đang có giấy tờ gắn kèm."),
        "documents_vehicle_id_foreign" => Some("Không thể xóa xe vì đang có giấy tờ gắn kèm."),
        "route_travel_times_from_location_id_to_location_id_unique" => {
            Some("Tuyến đi → đến này đã có định mức thời gian.")
        }
        "route_travel_times_standard_minutes_check" => Some("Thời gian định mức phải lớn hơn 0 phút."),
        "route_travel_times_from_location_id_foreign" | "route_travel_times_to_location_id_foreign" => {
            Some("Không thể xóa địa điểm vì đang được dùng trong định mức tuyến.")
        }
        "freight_rates_effective_to_check" => Some("Ngày kết thúc hiệu lực phải lớn hơn hoặc bằng ngày bắt đầu."),
        "freight_rates_dates_exclude" => {
            Some("Khoảng ngày hiệu lực bị trùng với bảng giá cước khác của cùng khách hàng và tuyến.")
        }
        "freight_rates_customer_id_foreign" => Some("Không thể xóa khách hàng vì đang có bảng giá cước sử dụng."),
        "freight_rates_origin_zone_id_foreign" | "freight_rates_destination_zone_id_foreign" => {
            Some("Không thể xóa vùng vì đang được sử dụng trong bảng giá cước.")
        }
        "freight_rate_tiers_size_check" => {
            Some("Mỗi bậc giá chỉ được nhập số tấn cố định hoặc khoảng từ–đến tấn.")
        }
        "freight_rate_tiers_tonnage_check" => Some("Số tấn cố định phải lớn hơn 0."),
        "freight_rate_tiers_from_ton_check" => Some("Mức tấn bắt đầu phải lớn hơn hoặc bằng 0."),
        "freight_rate_tiers_range_check" => Some("Mức tấn kết thúc phải lớn hơn mức tấn bắt đầu."),
        "freight_rate_tiers_price_check" => Some("Đơn giá không được âm."),
        "freight_rate_tiers_tonnage_unique" => Some("Trùng số tấn và loại xe trong cùng bảng giá cước."),
        "freight_rate_tiers_range_exclude" => Some("Khoảng tấn giữa các bậc giá cùng loại xe bị trùng nhau."),
        "waiting_fee_rates_place_check" => Some("Chỉ được chọn địa điểm hoặc vùng áp dụng, không chọn cả hai."),
        "waiting_fee_rates_customer_or_place_check" => {
            Some("Phải chọn ít nhất khách hàng, địa điểm hoặc vùng áp dụng.")
        }
        "waiting_fee_rates_block_minutes_check" => Some("Số phút mỗi khối tính phí phải lớn hơn 0."),
        "waiting_fee_rates_grace_minutes_check" => Some("Số phút gia hạn miễn phí phải lớn hơn hoặc bằng 0."),
        "waiting_fee_rates_effective_to_check" => Some("Ngày kết thúc hiệu lực phải lớn hơn hoặc bằng ngày bắt đầu."),
        "waiting_fee_rates_dates_exclude" => {
            Some("Khoảng ngày hiệu lực bị trùng với bảng phí chờ khác cùng điều kiện.")
        }
        "waiting_fee_rates_customer_id_foreign" => Some("Không thể xóa khách hàng vì đang có bảng phí chờ sử dụng."),
        "waiting_fee_rates_location_id_foreign" => Some("Không thể xóa địa điểm vì đang có bảng phí chờ sử dụng."),
        "waiting_fee_rates_zone_id_foreign" => Some("Không thể xóa vùng vì đang có bảng phí chờ sử dụng."),
        "waiting_fee_tiers_size_check" => Some("Mỗi bậc phí chờ chỉ được nhập số tấn cố định hoặc khoảng tấn."),
        "waiting_fee_tiers_tonnage_check" => Some("Số tấn cố định phải lớn hơn 0."),
        "waiting_fee_tiers_from_ton_check" => Some("Mức tấn bắt đầu phải lớn hơn hoặc bằng 0."),
        "waiting_fee_tiers_range_check" => Some("Mức tấn kết thúc phải lớn hơn mức tấn bắt đầu."),
        "waiting_fee_tiers_fee_check" => Some("Đơn giá phí chờ không được âm."),
        "waiting_fee_tiers_free_minutes_check" => Some("Số phút miễn phí phải lớn hơn hoặc bằng 0."),
        "waiting_fee_tiers_tonnage_unique" => Some("Trùng số tấn trong cùng bảng phí chờ."),
        "waiting_fee_tiers_any_weight_unique" => {
            Some("Mỗi bảng phí chờ chỉ có tối đa một dòng áp dụng cho mọi mức tấn.")
        }
        "waiting_fee_tiers_range_exclude" => Some("Khoảng tấn giữa các bậc phí chờ bị trùng nhau."),
        "fee_types_code_unique" => Some("Mã loại phí này đã tồn tại."),
        "fee_rates_fee_type_id_foreign" => Some("Không thể xóa loại phí vì đang có đơn giá sử dụng."),
        "fee_rates_customer_id_foreign" => Some("Không thể xóa khách hàng vì đang có đơn giá phí khác sử dụng."),
        "fee_rates_pickup_location_id_foreign" => {
            Some("Không thể xóa địa điểm vì đang được dùng trong đơn giá phí khác.")
        }
        "fee_rates_destination_zone_id_foreign" => {
            Some("Không thể xóa vùng vì đang được dùng trong đơn giá phí khác.")
        }
        "fee_rates_amount_check" => Some("Số tiền phí không được âm."),
        "fee_rate_places_place_check" => Some("Mỗi nơi áp dụng phải chọn đúng một địa điểm hoặc một vùng."),
        "fee_rate_places_location_id_foreign" => {
            Some("Không thể xóa địa điểm vì đang được dùng làm nơi áp dụng phí khác.")
        }
        "fee_rate_places_zone_id_foreign" => Some("Không thể xóa vùng vì đang được dùng làm nơi áp dụng phí khác."),
        "orders_area_id_foreign" => Some("Không thể xóa khu vực vì đang có đơn hàng sử dụng."),
        "orders_customer_id_foreign" => Some("Không thể xóa khách hàng vì đang có đơn hàng sử dụng."),
        "route_stops_location_id_foreign" => Some("Không thể xóa địa điểm vì đang được sử dụng trong đơn hàng."),
        "trips_driver_id_foreign" => Some("Không thể xóa lái xe vì đang có chuyến đi."),
        "trips_vehicle_id_foreign" => Some("Không thể xóa xe vì đang có chuyến đi."),
        "driver_shifts_driver_id_foreign" => Some("Không thể xóa lái xe vì đang có ca trực."),
        "shift_vehicles_vehicle_id_foreign" => Some("Không thể xóa xe vì đang có ca trực sử dụng."),
        "trip_charges_customer_id_foreign" => Some("Không thể xóa khách hàng vì đang có dữ liệu tính cước."),
        "trip_charges_freight_rate_id_foreign" => {
            Some("Không thể xóa bảng giá cước vì đang được sử dụng trong cước tạm tính.")
        }
        "vehicle_km_cycles_vehicle_id_foreign" => Some("Không thể xóa xe vì đang có kỳ km xe."),
        "vehicle_maintenance_jobs_vehicle_id_foreign" => Some("Không thể xóa xe vì đang có phiếu bảo dưỡng."),
        "vehicle_maintenance_jobs_workshop_id_foreign" => {
            Some("Không thể xóa địa điểm vì đang có phiếu bảo dưỡng.")
        }
        _ => None,
    }
}

/// Lấy tên ràng buộc PostgreSQL làm thao tác ghi bị từ chối.
#[must_use]
pub fn violated_constraint(error: &laravel::Error) -> Option<&str> {
    error
        .downcast_ref::<DatabaseError>()?
        .as_server_error()?
        .constraint
        .as_deref()
}

/// Tên trường trên form tương ứng với ràng buộc DB để gắn lỗi 422 đúng ô nhập.
#[must_use]
pub fn constraint_field(constraint: &str, default_field: &'static str) -> &'static str {
    match constraint {
        "areas_code_unique" | "zones_code_unique" | "locations_code_unique" | "customers_code_unique"
        | "fee_types_code_unique" => "code",
        "zones_name_unique" => "name",
        "locations_zone_id_check" => "zone_id",
        "vehicles_plate_number_unique" => "plate_number",
        "vehicles_odometer_km_check" => "odometer_km",
        "vehicles_km_limit_check" => "km_limit",
        "vehicles_load_capacity_check" => "load_capacity",
        "vehicles_cargo_volume_check" => "cargo_volume",
        "users_email_unique" => "email",
        "users_phone_unique" => "phone",
        "users_employee_code_unique" => "employee_code",
        "drivers_vehicle_id_work_shift_unique" => "work_shift",
        "documents_owner_check" => "vehicle_id",
        "documents_doc_type_owner_check" => "doc_type",
        "route_travel_times_from_location_id_to_location_id_unique" => "to_location_id",
        "route_travel_times_standard_minutes_check" => "standard_minutes",
        "freight_rates_dates_exclude" | "waiting_fee_rates_dates_exclude" => "effective_from",
        "freight_rates_effective_to_check" | "waiting_fee_rates_effective_to_check" => "effective_to",
        c if c.starts_with("freight_rate_tiers_") || c.starts_with("waiting_fee_tiers_") => "tiers",
        "waiting_fee_rates_place_check" | "waiting_fee_rates_customer_or_place_check" => "zone_id",
        "waiting_fee_rates_block_minutes_check" => "block_minutes",
        "waiting_fee_rates_grace_minutes_check" => "grace_minutes",
        "fee_rates_amount_check" => "amount",
        c if c.starts_with("fee_rate_places_") => "places",
        _ => default_field,
    }
}

/// Chuyển lỗi DB khi lưu sang lỗi validation 422 thân thiện, tránh rò lỗi 500 ra form.
#[must_use]
pub fn to_validation_error(error: laravel::Error, default_field: &'static str) -> laravel::Error {
    if error.status().is_client_error() {
        return error;
    }

    if let Some(constraint) = violated_constraint(&error) {
        let field = constraint_field(constraint, default_field);
        let message = describe_constraint(constraint).unwrap_or("Dữ liệu không hợp lệ theo ràng buộc hệ thống.");
        return InvalidInput::new().with(field, message).into();
    }

    if db::is_unique_violation(&error) {
        return InvalidInput::new()
            .with(default_field, "Dữ liệu bị trùng với bản ghi đã tồn tại.")
            .into();
    }

    if db::is_foreign_key_violation(&error) {
        return InvalidInput::new()
            .with(default_field, "Dữ liệu liên kết không tồn tại hoặc đang được sử dụng.")
            .into();
    }

    let is_integrity_error = error
        .downcast_ref::<DatabaseError>()
        .and_then(DatabaseError::as_server_error)
        .and_then(|server| server.code.as_deref())
        .is_some_and(|code| code.starts_with("23"));

    if is_integrity_error {
        return InvalidInput::new()
            .with(default_field, "Dữ liệu vi phạm ràng buộc nghiệp vụ.")
            .into();
    }

    error
}

/// Chuyển lỗi ràng buộc khóa ngoại khi xóa sang lỗi `409` kèm thông báo tiếng Việt để Halogen hiện flash lỗi.
#[must_use]
pub fn to_delete_error(error: laravel::Error) -> laravel::Error {
    if error.status().is_client_error() {
        return error;
    }

    if let Some(constraint) = violated_constraint(&error) {
        if let Some(message) = describe_constraint(constraint) {
            return laravel::abort_with(409, message);
        }
    }

    if db::is_foreign_key_violation(&error) {
        return laravel::abort_with(409, "Bản ghi này đang được sử dụng ở dữ liệu khác, không thể xóa.");
    }

    error
}

/// Chuyển kết quả xóa bản ghi và ánh xạ lỗi khóa ngoại sang thông báo tiếng Việt thân thiện.
pub fn map_delete(result: laravel::Result<()>) -> laravel::Result<()> {
    result.map_err(to_delete_error)
}
