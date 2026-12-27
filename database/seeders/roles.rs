use std::collections::BTreeSet;

use halogen_permissions::spatie_permission::{Identifier, PermissionRegistrar};
use laravel::db::{self, seeder};

use crate::support::permissions::policy_abilities_for;

#[derive(Clone, Copy)]
enum Level {
    X,
    Y,
    Z,
}

const RESOURCE_CATALOG: &[(&str, &str, &str)] = &[
    ("Order", "Vận hành", "Đơn hàng"),
    ("Trip", "Vận hành", "Chuyến đi"),
    ("DriverShift", "Vận hành", "Ca trực"),
    ("OvertimeRegistration", "Vận hành", "Đăng ký tăng ca"),
    ("TripKmReport", "Vận hành", "Báo sai km"),
    ("FreightRate", "Cước vận chuyển", "Bảng giá cước"),
    ("WaitingFeeRate", "Cước vận chuyển", "Bảng phí chờ"),
    ("FeeType", "Cước vận chuyển", "Loại phí"),
    ("FeeRate", "Cước vận chuyển", "Đơn giá phí khác"),
    ("RouteTravelTime", "Cước vận chuyển", "Định mức tuyến"),
    ("TripCharge", "Cước vận chuyển", "Cước tạm tính"),
    ("TripSettlement", "Cước vận chuyển", "Chốt cước"),
    ("Area", "Quản lý", "Khu vực"),
    ("Zone", "Quản lý", "Vùng"),
    ("Location", "Quản lý", "Địa điểm"),
    ("Customer", "Quản lý", "Khách hàng"),
    ("Vehicle", "Quản lý", "Xe"),
    ("Document", "Quản lý", "Giấy tờ"),
    ("Driver", "Quản lý", "Lái xe"),
    ("VehicleMaintenanceJob", "Bảo dưỡng", "Phiếu bảo dưỡng"),
    ("Role", "Cấu hình", "Vai trò"),
    ("User", "Cấu hình", "Tài khoản nhân viên"),
];

const EXTRA_PERMISSIONS: &[(&str, &str, &str, Level)] = &[
    ("View:Dashboard", "Tổng quan", "Xem bảng điều hành", Level::X),
    (
        "View:VehicleDispatchBoard",
        "Vận hành",
        "Xem bảng điều phối vận hành",
        Level::X,
    ),
    (
        "View:TripStatisticsReport",
        "Cước vận chuyển",
        "Xem bảng tổng hợp cước",
        Level::X,
    ),
    ("Settle:TripSettlement", "Cước vận chuyển", "Chốt cước chuyến", Level::Y),
    ("View:ActivityLog", "Hoạt động", "Xem nhật ký hoạt động", Level::X),
    ("View:GoogleMapTracking", "Hoạt động", "Xem bản đồ trực tiếp", Level::X),
    ("View:VehicleKmCycle", "Hoạt động", "Xem kỳ km xe", Level::X),
    ("Update:VehicleKmCycle", "Hoạt động", "Sửa kỳ km xe", Level::X),
    ("View:DriverDutyReport", "Hoạt động", "Xem báo cáo trực ca", Level::X),
    (
        "View:DriverMonthlyKmReport",
        "Hoạt động",
        "Xem báo cáo km tháng",
        Level::X,
    ),
    (
        "View:DriverTimesheetReport",
        "Hoạt động",
        "Xem bảng công lái xe",
        Level::X,
    ),
    ("View:VehicleKmReport", "Hoạt động", "Xem báo cáo km xe", Level::X),
    ("View:StaffAccounts", "Cấu hình", "Xem tài khoản nhân viên", Level::X),
    (
        "Manage:StaffAccounts",
        "Cấu hình",
        "Quản lý tài khoản nhân viên",
        Level::Y,
    ),
];

fn all_domain_permissions() -> Vec<String> {
    let mut names = Vec::new();
    for &(model, _, _) in RESOURCE_CATALOG {
        for action in ["ViewAny", "View", "Create", "Update", "Delete"] {
            names.push(format!("{action}:{model}"));
        }
    }
    for &(name, _, _, _) in EXTRA_PERMISSIONS {
        names.push(name.to_owned());
    }
    names
}

fn permissions_for_group(group: &str, level: Level) -> Vec<String> {
    let mut names = Vec::new();
    for &(model, group_name, _) in RESOURCE_CATALOG {
        if group_name != group {
            continue;
        }
        names.push(format!("ViewAny:{model}"));
        names.push(format!("View:{model}"));
        if matches!(level, Level::Y | Level::Z) {
            names.push(format!("Create:{model}"));
            names.push(format!("Update:{model}"));
        }
        if matches!(level, Level::Z) {
            names.push(format!("Delete:{model}"));
        }
    }
    for &(name, group_name, _, min_level) in EXTRA_PERMISSIONS {
        if group_name != group {
            continue;
        }
        let granted = matches!(
            (min_level, level),
            (Level::X, _) | (Level::Y, Level::Y | Level::Z) | (Level::Z, Level::Z)
        );
        if granted {
            names.push(name.to_owned());
        }
    }
    names
}

const ACTION_ABILITIES: &[(&str, &str)] = &[
    ("DeleteDraftOrder::authorize", "OrderPolicy::delete"),
    ("ReplicateOrder::authorize", "OrderPolicy::create"),
    ("ImportOrderPackagesAction::authorize", "OrderPolicy::create"),
    ("CreateOrderHhhkAction::authorize", "OrderPolicy::create"),
    ("CreateOrderHnAction::authorize", "OrderPolicy::create"),
    ("CreateBulkOrdersAction::authorize", "OrderPolicy::create"),
    ("AssignTransportAction::authorize", "OrderPolicy::update"),
    ("SendOrderAction::authorize", "OrderPolicy::update"),
    ("UnsendOrderAction::authorize", "OrderPolicy::update"),
    ("CancelOrderAction::authorize", "OrderPolicy::update"),
    ("CreateReturnTripAction::authorize", "OrderPolicy::create"),
    ("CopyOrderTransportInfoAction::authorize", "OrderPolicy::view"),
    ("BulkSendOrderAction::authorize", "OrderPolicy::update"),
    ("ExportOrdersExcelAction::authorize", "OrderPolicy::view_any"),
    ("ImportDocumentsAction::authorize", "DocumentPolicy::create"),
    ("ResetDriverPassword::authorize", "DriverPolicy::update"),
    ("LockDriverAccount::authorize", "DriverPolicy::update"),
    ("UnlockDriverAccount::authorize", "DriverPolicy::update"),
    (
        "CreateMaintenanceJobWithTrip::authorize",
        "VehicleMaintenanceJobPolicy::create",
    ),
    (
        "UpdateMaintenancePlanAction::authorize",
        "VehicleMaintenanceJobPolicy::update",
    ),
    (
        "CompleteMaintenanceJobAction::authorize",
        "VehicleMaintenanceJobPolicy::update",
    ),
    ("HandoverTrip::authorize", "TripPolicy::update"),
    ("AssignReceiver::authorize", "TripPolicy::update"),
    ("AddTripCheckpoint::authorize", "TripPolicy::update"),
    ("EditTripCheckpoint::authorize", "TripPolicy::update"),
    ("DeleteTripCheckpoint::authorize", "TripPolicy::update"),
    ("CancelRunningTrip::authorize", "TripPolicy::update"),
    ("ResolveTripKmReport::authorize", "TripPolicy::update"),
    ("RejectTripKmReport::authorize", "TripPolicy::update"),
    ("CreateTrackingLink::authorize", "TripPolicy::view"),
    ("ViewTripPhotos::authorize", "TripPolicy::view"),
    ("DownloadTripPhotos::authorize", "TripPolicy::view"),
    ("CopyTransportInfoAction::authorize", "TripPolicy::view"),
    ("CreateEmptyRunAction::authorize", "TripPolicy::create"),
    ("CreateBdscTripAction::authorize", "TripPolicy::create"),
    ("EditTripAction::authorize", "TripPolicy::update"),
    ("DriverSwapAction::authorize", "TripPolicy::update"),
    ("ReassignDriverAction::authorize", "TripPolicy::update"),
    ("ReassignTransportAction::authorize", "TripPolicy::update"),
    ("ViewTripTimelineAction::authorize", "TripPolicy::view"),
    ("ExportTripsExcelAction::authorize", "TripPolicy::view_any"),
    ("BulkCreateShifts::authorize", "DriverShiftPolicy::create"),
    ("EndShiftOnBehalf::authorize", "DriverShiftPolicy::update"),
    ("EndShiftAction::authorize", "DriverShiftPolicy::update"),
    ("ImportFreightRatesAction::authorize", "FreightRatePolicy::create"),
    (
        "ImportRouteTravelTimesAction::authorize",
        "RouteTravelTimePolicy::create",
    ),
    ("ViewActivityLogDetail::authorize", "ActivityLogPolicy::view"),
    ("CreateVehicleOwner::authorize", "VehiclePolicy::create"),
    ("ResetStaffPassword::authorize", "UserPolicy::update"),
    ("LockStaffAccount::authorize", "UserPolicy::update"),
    ("UnlockStaffAccount::authorize", "UserPolicy::update"),
    ("ConfirmOvertime::authorize", "OvertimeRegistrationPolicy::update"),
    ("RejectOvertime::authorize", "OvertimeRegistrationPolicy::update"),
    (
        "ExportVehicleKmExcelAction::authorize",
        "AdminPolicy::view_vehicle_km_report",
    ),
    (
        "ImportCycleStartKmAction::authorize",
        "AdminPolicy::view_vehicle_km_cycle",
    ),
    ("CloseKmCycleAction::authorize", "AdminPolicy::view_vehicle_km_cycle"),
    ("UpdateKmLimitAction::authorize", "AdminPolicy::view_vehicle_km_cycle"),
    (
        "ExportKmCycleExcelAction::authorize",
        "AdminPolicy::view_vehicle_km_cycle",
    ),
    (
        "ExportDriverMonthlyKmAction::authorize",
        "AdminPolicy::view_driver_monthly_km_report",
    ),
    (
        "ExportDriverDutyExcelAction::authorize",
        "AdminPolicy::view_driver_duty_report",
    ),
];

fn all_ability_names() -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for &(model, _, _) in RESOURCE_CATALOG {
        for method in ["view_any", "view", "create", "update", "delete"] {
            names.insert(format!("{model}Policy::{method}"));
        }
    }
    for method in ["view_any", "view", "create", "update", "delete"] {
        names.insert(format!("ActivityLogPolicy::{method}"));
    }
    for (action, _) in ACTION_ABILITIES {
        names.insert((*action).to_owned());
    }
    for permission in all_domain_permissions() {
        names.extend(policy_abilities_for(&permission));
    }
    names
}

/// Tạo 7 vai trò chuẩn (`super_admin`, `driver`, 5 vai trò nghiệp vụ), bảng quyền domain và ability Halogen, ma trận phân quyền trên guard `admin`.
#[seeder(without_events)]
pub async fn roles() -> laravel::Result<()> {
    const ROLE_NAMES: [&str; 7] = [
        "super_admin",
        "driver",
        "Phó TP Vận Tải",
        "Trưởng nhóm thanh toán",
        "Nhân viên thanh toán",
        "Quản lý điều phối",
        "Nhân viên điều phối",
    ];

    let mut all_names: BTreeSet<String> = all_domain_permissions().into_iter().collect();
    all_names.extend(all_ability_names());

    let role_rows: Vec<_> = ROLE_NAMES
        .iter()
        .map(|name| {
            db::values! {
                name: *name,
                guard_name: "admin",
                created_at: laravel::now(),
                updated_at: laravel::now(),
            }
        })
        .collect();
    db::table("roles").insert_or_ignore(role_rows).await?;

    let permission_rows: Vec<_> = all_names
        .iter()
        .map(|name| {
            db::values! {
                name: name.as_str(),
                guard_name: "admin",
                created_at: laravel::now(),
                updated_at: laravel::now(),
            }
        })
        .collect();
    db::table("permissions").insert_or_ignore(permission_rows).await?;

    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    let matrix: &[(&str, &[(&str, Level)])] = &[
        ("driver", &[]),
        (
            "Phó TP Vận Tải",
            &[
                ("Tổng quan", Level::X),
                ("Vận hành", Level::Z),
                ("Cước vận chuyển", Level::Z),
                ("Quản lý", Level::Z),
                ("Hoạt động", Level::Z),
                ("Bảo dưỡng", Level::Z),
                ("Cấu hình", Level::Z),
            ],
        ),
        (
            "Trưởng nhóm thanh toán",
            &[
                ("Tổng quan", Level::X),
                ("Vận hành", Level::Y),
                ("Cước vận chuyển", Level::Z),
                ("Quản lý", Level::Y),
                ("Hoạt động", Level::X),
            ],
        ),
        (
            "Nhân viên thanh toán",
            &[
                ("Tổng quan", Level::X),
                ("Vận hành", Level::Y),
                ("Cước vận chuyển", Level::Y),
                ("Quản lý", Level::X),
            ],
        ),
        (
            "Quản lý điều phối",
            &[
                ("Tổng quan", Level::X),
                ("Vận hành", Level::Z),
                ("Cước vận chuyển", Level::X),
                ("Quản lý", Level::Z),
                ("Hoạt động", Level::X),
                ("Bảo dưỡng", Level::Y),
                ("Cấu hình", Level::X),
            ],
        ),
        (
            "Nhân viên điều phối",
            &[
                ("Tổng quan", Level::X),
                ("Vận hành", Level::Y),
                ("Quản lý", Level::X),
                ("Hoạt động", Level::X),
                ("Bảo dưỡng", Level::Y),
            ],
        ),
    ];

    for &role_name in &ROLE_NAMES {
        let role = registrar.find_role(role_name, "admin", None).await?;
        let granted: BTreeSet<String> = if role_name == "super_admin" {
            all_names.clone()
        } else if role_name == "driver" {
            BTreeSet::new()
        } else {
            let groups = matrix
                .iter()
                .find(|(name, _)| *name == role_name)
                .map_or(&[][..], |(_, groups)| *groups);
            let mut names = BTreeSet::new();
            for &(group, level) in groups {
                for domain in permissions_for_group(group, level) {
                    names.insert(domain.clone());
                    names.extend(policy_abilities_for(&domain));
                }
            }
            for (action, required) in ACTION_ABILITIES {
                if names.contains(*required) {
                    names.insert((*action).to_owned());
                }
            }
            names
        };
        let identifiers: Vec<Identifier> = granted.into_iter().map(Identifier::Name).collect();
        let assignments = registrar.role(&role).await?;
        Box::pin(assignments.sync_permissions(identifiers)).await?;
    }

    registrar.forget_cached_permissions().await?;
    Ok(())
}
