use laravel::config::Section;
use laravel::numeric::Decimal;

/// Cấu hình nghiệp vụ TMS, API ứng dụng lái xe, tra cứu công khai và dịch vụ EUP/OSRM.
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

    #[env("TMS_PUBLIC_API_KEY")]
    pub public_api_key: Option<String>,

    #[env("TMS_LATEST_VERSION", default = "1.0.0")]
    pub latest_version: String,

    #[env("TMS_MIN_VERSION", default = "1.0.0")]
    pub min_version: String,

    #[env("MIN_MOBILE_VERSION")]
    pub min_mobile_version: Option<String>,

    #[env("TMS_RELEASE_NOTES", default = "Bản phát hành ổn định cho ứng dụng lái xe.")]
    pub release_notes: String,

    #[env("TMS_IOS_STORE_URL", default = "https://apps.apple.com/app/tms-asgt")]
    pub ios_store_url: String,

    #[env(
        "TMS_ANDROID_STORE_URL",
        default = "https://play.google.com/store/apps/details?id=vn.asgl.tms"
    )]
    pub android_store_url: String,

    #[env("TMS_OSRM_URL", default = "https://router.project-osrm.org/route/v1/driving/")]
    pub osrm_url: String,

    /// Số chuyến vượt ngưỡng thì xuất Excel báo cáo KM lái xe qua queue thay vì tải trực tiếp.
    #[env("TMS_EXCEL_EXPORT_SYNC_THRESHOLD", default = 150)]
    pub excel_export_sync_threshold: usize,
}

impl TmsConfig {
    #[must_use]
    pub fn min_app_version(&self) -> &str {
        self.min_mobile_version
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or(&self.min_version)
    }
}
