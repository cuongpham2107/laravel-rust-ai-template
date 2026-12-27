mod activity_logs;
mod areas;
mod customers;
mod documents;
mod driver_shifts;
mod drivers;
mod fee_rates;
mod fee_types;
mod freight_rates;
pub(crate) mod helpers;
mod locations;
mod orders;
mod overtime_registrations;
mod route_travel_times;
mod staff_accounts;
mod trips;
mod vehicle_maintenance_jobs;
mod vehicles;
mod waiting_fee_rates;
mod zones;

use halogen::{Notification, Panel, Status};

use crate::models::User;
use crate::services::imports::ImportReport;

pub use crate::actions::pricing_admin::{FeeRatePlaceRow, WaitingFeeTierRow};
pub use activity_logs::{ActivityLogResource, ViewActivityLogDetail};
pub use areas::AreaResource;
pub use customers::{CustomerInput, CustomerResource};
pub use documents::{DocumentResource, ImportDocumentsAction, ImportDocumentsInput};
pub use driver_shifts::{
    BulkCreateShifts, BulkCreateShiftsInput, DriverShiftResource, EndShiftAction, EndShiftOnBehalf,
    EndShiftOnBehalfInput,
};
pub use drivers::{DriverInput, DriverResource, LockDriverAccount, ResetDriverPassword, UnlockDriverAccount};
pub use fee_rates::{FeeRateInput, FeeRateResource};
pub use fee_types::FeeTypeResource;
pub use freight_rates::{FreightRateInput, FreightRateResource, ImportFreightRatesAction, ImportFreightRatesInput};
pub use helpers::ResetUserPasswordInput;
pub use locations::LocationResource;
pub use orders::export_excel_route as export_orders_excel_route;
pub use orders::{
    AssignTransportAction, AssignTransportInput, BulkSendOrderAction, CancelOrderAction, CancelOrderInput,
    CopyOrderTransportInfoAction, CreateBulkOrdersAction, CreateBulkOrdersInput, CreateOrderHhhkAction,
    CreateOrderHhhkInput, CreateOrderHnAction, CreateOrderHnInput, CreateOrderInput, CreateReturnTripAction,
    DeleteDraftOrder, ExportOrdersExcelAction, ExportOrdersInput, ImportOrderPackagesAction, ImportOrderPackagesInput,
    OrderDeliveryStopRow, OrderInput, OrderResource, OrderStatsOverviewWidget, ReplicateOrder, SendOrderAction,
    UnsendOrderAction,
};
pub use overtime_registrations::{ConfirmOvertime, OvertimeRegistrationResource, RejectOvertime};
pub use route_travel_times::{ImportRouteTravelTimesAction, ImportRouteTravelTimesInput, RouteTravelTimeResource};
pub use staff_accounts::{LockStaffAccount, ResetStaffPassword, StaffAccountResource, UnlockStaffAccount};
pub use trips::export_excel_route as export_trips_excel_route;
pub use trips::{
    AddTripCheckpoint, AddTripCheckpointInput, CancelRunningTrip, CancelRunningTripInput, CancelTrip, CopyTrackingLink,
    CopyTransportInfoAction, CreateBdscTripAction, CreateBdscTripInput, CreateEmptyRunAction, CreateEmptyRunInput,
    CreateTrackingLink, DownloadTripPhotos, DriverSwapAction, DriverSwapInput, EditTripAction, EditTripCheckpoint,
    EditTripCheckpointInput, EditTripInput, ExportTripsExcelAction, ExportTripsInput, HandoverTrip, HandoverTripInput,
    ReassignDriverAction, ReassignDriverActionInput, ReassignTransportAction, ReassignTransportActionInput,
    RejectKmReportActionInput, RejectTripKmReport, ResolveKmReportActionInput, ResolveTripKmReport,
    TripCheckpointRowInput, TripResource, TripStatsOverviewWidget, ViewTripPhotos, ViewTripTimelineAction,
};
pub use vehicle_maintenance_jobs::{
    CompleteMaintenanceJobAction, CompleteMaintenanceJobInput, CreateMaintenanceJobInput, CreateMaintenanceJobWithTrip,
    UpdateMaintenancePlanAction, VehicleMaintenanceJobResource,
};
pub use vehicles::{CreateVehicleOwner, VehicleInput, VehicleResource};
pub use waiting_fee_rates::{WaitingFeeRateInput, WaitingFeeRateResource};
pub use zones::ZoneResource;

/// Tạo thông báo flash tóm tắt kết quả nhập Excel kèm danh sách lỗi theo dòng.
pub(crate) fn import_notification(subject: &str, report: ImportReport) -> Notification {
    let status = if report.errors.is_empty() {
        Status::Success
    } else {
        Status::Warning
    };
    let mut notification = Notification::new(format!("{subject}: {} dòng thành công", report.succeeded)).status(status);
    if !report.errors.is_empty() {
        let mut lines: Vec<String> = report
            .errors
            .iter()
            .take(10)
            .map(|error| format!("Dòng {}: {}", error.row_number, error.message))
            .collect();
        if report.errors.len() > 10 {
            lines.push(format!("… và {} lỗi khác", report.errors.len() - 10));
        }
        notification = notification.body(lines.join("\n"));
    }
    notification
}

/// Đăng ký 7 resource danh mục nền tảng và 5 resource bảng giá/định mức vào Halogen panel.
pub fn register_master_and_pricing(panel: Panel<User, halogen::Admin>) -> Panel<User, halogen::Admin> {
    panel
        .resource::<AreaResource>()
        .resource::<ZoneResource>()
        .resource::<LocationResource>()
        .resource::<CustomerResource>()
        .resource::<VehicleResource>()
        .resource::<DocumentResource>()
        .resource::<DriverResource>()
        .resource::<FreightRateResource>()
        .resource::<WaitingFeeRateResource>()
        .resource::<FeeTypeResource>()
        .resource::<FeeRateResource>()
        .resource::<RouteTravelTimeResource>()
        .authenticated_routes(crate::admin::pages::downloads::routes)
}
