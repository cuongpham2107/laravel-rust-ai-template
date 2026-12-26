use laravel::config::Section;

/// Cấu hình chung cho API ứng dụng lái xe, tra cứu công khai và OSRM.
#[derive(Clone, Debug, Section)]
pub struct TmsConfig {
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
    #[env("TMS_ANDROID_STORE_URL", default = "https://play.google.com/store/apps/details?id=vn.asgl.tms")]
    pub android_store_url: String,
    #[env("TMS_OSRM_URL", default = "https://router.project-osrm.org/route/v1/driving/")]
    pub osrm_url: String,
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
