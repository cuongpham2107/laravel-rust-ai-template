use std::collections::HashMap;

use laravel::db::{self, seeder};
use laravel::model::row;

use crate::models::{Permission, Role};

#[derive(Clone, Copy)]
enum Level {
    X,
    Y,
    Z,
}

struct PermissionSeed {
    name: String,
    group_name: &'static str,
    label_vi: String,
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

fn all_permissions() -> Vec<PermissionSeed> {
    let mut list = Vec::new();
    for &(model, group_name, label_vi) in RESOURCE_CATALOG {
        list.push(PermissionSeed {
            name: format!("ViewAny:{model}"),
            group_name,
            label_vi: format!("Xem danh sách {label_vi}"),
        });
        list.push(PermissionSeed {
            name: format!("View:{model}"),
            group_name,
            label_vi: format!("Xem chi tiết {label_vi}"),
        });
        list.push(PermissionSeed {
            name: format!("Create:{model}"),
            group_name,
            label_vi: format!("Tạo {label_vi}"),
        });
        list.push(PermissionSeed {
            name: format!("Update:{model}"),
            group_name,
            label_vi: format!("Sửa {label_vi}"),
        });
        list.push(PermissionSeed {
            name: format!("Delete:{model}"),
            group_name,
            label_vi: format!("Xóa {label_vi}"),
        });
    }
    for &(name, group_name, label_vi, _) in EXTRA_PERMISSIONS {
        list.push(PermissionSeed {
            name: name.to_owned(),
            group_name,
            label_vi: label_vi.to_owned(),
        });
    }
    list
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

/// Tạo 7 vai trò chuẩn (`super_admin`, `driver`, 5 vai trò nghiệp vụ), bảng quyền và ma trận phân quyền.
#[seeder(without_events)]
pub async fn roles() -> laravel::Result<()> {
    let role_names = [
        "super_admin",
        "driver",
        "Phó TP Vận Tải",
        "Trưởng nhóm thanh toán",
        "Nhân viên thanh toán",
        "Quản lý điều phối",
        "Nhân viên điều phối",
    ];
    let role_rows = role_names.map(|name| row!(Role { name }));
    Role::upsert(role_rows, [Role::name], [Role::name]).await?;

    let seeds = all_permissions();
    let perm_rows: Vec<_> = seeds
        .iter()
        .map(|seed| {
            row!(Permission {
                name: &seed.name,
                group_name: seed.group_name,
                label_vi: &seed.label_vi,
            })
        })
        .collect();
    Permission::upsert(
        perm_rows,
        [Permission::name],
        [Permission::group_name, Permission::label_vi],
    )
    .await?;

    let role_map: HashMap<String, u64> = Role::all()
        .await?
        .into_iter()
        .map(|role| (role.name, role.id))
        .collect();
    let perm_map: HashMap<String, u64> = Permission::all()
        .await?
        .into_iter()
        .map(|perm| (perm.name, perm.id))
        .collect();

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

    for &(role_name, groups) in matrix {
        let Some(&role_id) = role_map.get(role_name) else {
            continue;
        };
        let role_id_i64 = i64::try_from(role_id)?;
        db::query!("DELETE FROM role_permissions WHERE role_id = {role_id_i64}")
            .statement()
            .await?;

        for &(group, level) in groups {
            for perm_name in permissions_for_group(group, level) {
                if let Some(&perm_id) = perm_map.get(&perm_name) {
                    let perm_id_i64 = i64::try_from(perm_id)?;
                    db::query!(
                        "INSERT INTO role_permissions (role_id, permission_id)
                         VALUES ({role_id_i64}, {perm_id_i64})
                         ON CONFLICT DO NOTHING"
                    )
                    .statement()
                    .await?;
                }
            }
        }
    }

    Ok(())
}
