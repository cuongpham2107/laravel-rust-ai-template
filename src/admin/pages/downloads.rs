use laravel::auth::Authenticated;
use laravel::http::{Download, Query};
use laravel::prelude::*;

use crate::models::{
    DocumentPolicy, FeeRatePolicy, FeeTypePolicy, FreightRatePolicy, RouteTravelTimePolicy, User, VehiclePolicy,
    WaitingFeeRatePolicy,
};
use crate::services::exports::templates::{
    ImportTemplateKind, VehicleExportFilter, build_import_template, export_vehicles_xlsx,
};

#[laravel::query]
pub struct VehicleExportQuery {
    pub status: Option<String>,
    pub ownership: Option<String>,
    pub area: Option<String>,
    pub place: Option<String>,
}

pub async fn vehicles_export(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<VehicleExportQuery>,
) -> laravel::Result<Download> {
    if !VehiclePolicy::view_any(&user).await? {
        return Err(laravel::abort_with(403, "Bạn không có quyền xuất danh sách xe."));
    }
    let filters = VehicleExportFilter {
        status: query.status,
        ownership: query.ownership,
        area_code: query.area.or(query.place),
    };
    let bytes = export_vehicles_xlsx(&filters).await?;
    Ok(Download::new("Danh-sach-phuong-tien.xlsx", bytes))
}

async fn require_view_any(condition: bool) -> laravel::Result<()> {
    if condition {
        Ok(())
    } else {
        Err(laravel::abort_with(403, "Bạn không có quyền tải tệp mẫu."))
    }
}

pub async fn vehicle_documents_template(Authenticated(user): Authenticated<User>) -> laravel::Result<Download> {
    require_view_any(DocumentPolicy::view_any(&user).await?).await?;
    let bytes = build_import_template(ImportTemplateKind::VehicleDocuments)?;
    Ok(Download::new("Mau-import-giay-to-xe.xlsx", bytes))
}

pub async fn freight_rates_template(Authenticated(user): Authenticated<User>) -> laravel::Result<Download> {
    require_view_any(FreightRatePolicy::view_any(&user).await?).await?;
    let bytes = build_import_template(ImportTemplateKind::FreightRates)?;
    Ok(Download::new("Mau-import-bang-gia-cuoc.xlsx", bytes))
}

pub async fn waiting_fee_rates_template(Authenticated(user): Authenticated<User>) -> laravel::Result<Download> {
    require_view_any(WaitingFeeRatePolicy::view_any(&user).await?).await?;
    let bytes = build_import_template(ImportTemplateKind::WaitingFeeRates)?;
    Ok(Download::new("Mau-import-phi-gio-cho.xlsx", bytes))
}

pub async fn fee_types_template(Authenticated(user): Authenticated<User>) -> laravel::Result<Download> {
    require_view_any(FeeTypePolicy::view_any(&user).await?).await?;
    let bytes = build_import_template(ImportTemplateKind::FeeTypes)?;
    Ok(Download::new("Mau-import-loai-phi.xlsx", bytes))
}

pub async fn fee_rates_template(Authenticated(user): Authenticated<User>) -> laravel::Result<Download> {
    require_view_any(FeeRatePolicy::view_any(&user).await?).await?;
    let bytes = build_import_template(ImportTemplateKind::FeeRates)?;
    Ok(Download::new("Mau-import-don-gia-phi.xlsx", bytes))
}

pub async fn route_travel_times_template(Authenticated(user): Authenticated<User>) -> laravel::Result<Download> {
    require_view_any(RouteTravelTimePolicy::view_any(&user).await?).await?;
    let bytes = build_import_template(ImportTemplateKind::RouteTravelTimes)?;
    Ok(Download::new("Mau-import-dinh-muc-tuyen.xlsx", bytes))
}

pub async fn activity_logs_alias() -> laravel::Result<Redirect> {
    Ok(Redirect::to("/admin/activity-log"))
}

pub fn routes(route: &mut Router) {
    route.get("/activity-logs", activity_logs_alias);
    route.get("/vehicles/export", vehicles_export);
    route.get("/documents/template", vehicle_documents_template);
    route.get("/freight-rates/template", freight_rates_template);
    route.get("/waiting-fee-rates/template", waiting_fee_rates_template);
    route.get("/fee-types/template", fee_types_template);
    route.get("/fee-rates/template", fee_rates_template);
    route.get("/route-travel-times/template", route_travel_times_template);
}
