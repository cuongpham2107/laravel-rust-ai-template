use laravel::config::Section;
use laravel::numeric::Decimal;

/// Cấu hình nghiệp vụ TMS: định mức vượt km, và địa chỉ dịch vụ EUP/OSRM.
#[derive(Clone, Debug, Section)]
pub struct TmsConfig {
    #[env("TMS_KM_LIMIT", default = 3_000)]
    pub default_km_limit: i32,

    #[env("TMS_OVER_FEE_PER_KM")]
    #[section(default = Decimal::from(10_000))]
    pub over_fee_per_km: Decimal,

    #[env("EUP_BASE_URL", default = "https://eup.example.com")]
    pub eup_base_url: String,

    #[env("EUP_API_KEY", default = "")]
    pub eup_api_key: String,

    #[env("OSRM_BASE_URL", default = "https://router.project-osrm.org")]
    pub osrm_base_url: String,

    /// Khóa công khai Google Maps cho trình duyệt (không phải khóa server hay EUP).
    #[env("GOOGLE_MAPS_BROWSER_KEY", default = "")]
    pub google_maps_browser_key: String,

    /// Chỉ ghi cảnh báo khi tắt; bật mới từ chối lưu mốc ngoài bán kính.
    #[env("TMS_ENFORCE_GEOFENCE", default = false)]
    pub enforce_geofence: bool,
}
