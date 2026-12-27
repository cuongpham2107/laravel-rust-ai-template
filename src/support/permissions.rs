/// Tên ability của Halogen tương ứng với một tên quyền nghiệp vụ (`ViewAny:Order` → `OrderPolicy::view_any`).
pub fn policy_abilities_for(permission: &str) -> Vec<String> {
    let mut abilities = Vec::new();
    if let Some((action, model)) = permission.split_once(':') {
        let method = match action {
            "ViewAny" => Some("view_any"),
            "View" => Some("view"),
            "Create" => Some("create"),
            "Update" => Some("update"),
            "Delete" => Some("delete"),
            _ => None,
        };
        if let Some(method) = method {
            abilities.push(format!("{model}Policy::{method}"));
        }
    }
    match permission {
        "View:ActivityLog" => abilities.extend([
            "ActivityLogPolicy::view_any".to_owned(),
            "ActivityLogPolicy::view".to_owned(),
        ]),
        "View:StaffAccounts" => abilities.extend(["UserPolicy::view_any".to_owned(), "UserPolicy::view".to_owned()]),
        "Manage:StaffAccounts" => abilities.extend(["UserPolicy::create".to_owned(), "UserPolicy::update".to_owned()]),
        "View:Dashboard" => abilities.push("AdminPolicy::view_dashboard".to_owned()),
        "View:VehicleDispatchBoard" => abilities.push("AdminPolicy::view_dispatch_board".to_owned()),
        "View:TripStatisticsReport" => abilities.push("AdminPolicy::view_trip_statistics".to_owned()),
        "View:GoogleMapTracking" => abilities.push("AdminPolicy::view_google_map".to_owned()),
        "View:VehicleKmCycle" => abilities.push("AdminPolicy::view_vehicle_km_cycle".to_owned()),
        "View:DriverDutyReport" => abilities.push("AdminPolicy::view_driver_duty_report".to_owned()),
        "View:DriverMonthlyKmReport" => abilities.push("AdminPolicy::view_driver_monthly_km_report".to_owned()),
        "View:DriverTimesheetReport" => abilities.push("AdminPolicy::view_driver_timesheet_report".to_owned()),
        "View:VehicleKmReport" => abilities.push("AdminPolicy::view_vehicle_km_report".to_owned()),
        _ => {}
    }
    abilities
}

pub fn permission_aliases(permission: &str) -> Vec<String> {
    let mut aliases = vec![permission.to_owned()];
    aliases.extend(policy_abilities_for(permission));
    aliases
}
