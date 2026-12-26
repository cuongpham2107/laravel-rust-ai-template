use std::collections::BTreeMap;

use halogen::form::{
    Change, Check, CheckboxList, Form, Offer, Read, RelatedOption, RelatedOptions, RelatedValue, Save, TextInput,
};
use halogen::table::{Table, TextColumn};
use halogen::{Notification, Status};
use laravel::db::{self, col};

use crate::actions::roles;
use crate::admin::AdminNavGroup;
use crate::models::{Permission, Role, RolePolicy, User};

#[derive(db::FromRow)]
struct RolePermissionRow {
    role_id: i64,
    permission_id: i64,
}

pub struct RolePermissions;

impl RolePermissions {
    fn group_heading(group_name: &str) -> &str {
        match group_name {
            "Area" => "Khu vực",
            "Customer" => "Khách hàng",
            "Document" => "Giấy tờ",
            "Driver" => "Tài xế",
            "DriverShift" => "Ca trực lái xe",
            "FeeRate" => "Biểu phí phát sinh",
            "FeeType" => "Loại phí",
            "FreightRate" => "Bảng giá cước",
            "Location" => "Địa điểm",
            "Order" => "Đơn hàng",
            "OvertimeRegistration" => "Đăng ký tăng ca",
            "Role" => "Vai trò",
            "RouteTravelTime" => "Thời gian định mức",
            "Trip" => "Chuyến xe",
            "TripCharge" => "Phụ phí chuyến",
            "TripKmReport" => "Báo cáo Km",
            "TripSettlement" => "Thanh toán chuyến",
            "User" => "Tài khoản nhân viên",
            "Vehicle" => "Xe tải",
            "VehicleMaintenanceJob" => "Bảo dưỡng xe",
            "WaitingFeeRate" => "Biểu phí chờ",
            "Zone" => "Vùng tính giá",
            other => other,
        }
    }
}

impl RelatedValue<Role> for RolePermissions {
    type Value = Vec<String>;

    const OPTIONS: bool = true;

    async fn load(&self, records: &[&Role], _read: &Read) -> laravel::Result<Vec<Self::Value>> {
        if records.is_empty() {
            return Ok(Vec::new());
        }

        let role_ids: Vec<i64> = records
            .iter()
            .map(|role| i64::try_from(role.id))
            .collect::<Result<_, _>>()?;

        let rows: Vec<RolePermissionRow> = db::table("role_permissions")
            .select(["role_id", "permission_id"])
            .filter(col("role_id").is_in(role_ids))
            .order_by("permission_id")
            .get()
            .await?;

        let mut by_role: BTreeMap<u64, Vec<String>> = BTreeMap::new();
        for row in rows {
            by_role
                .entry(u64::try_from(row.role_id)?)
                .or_default()
                .push(row.permission_id.to_string());
        }

        Ok(records
            .iter()
            .map(|role| by_role.remove(&role.id).unwrap_or_default())
            .collect())
    }

    async fn options(&self, _record: Option<&Role>, offer: &Offer<'_>) -> laravel::Result<RelatedOptions> {
        let permissions = Permission::query()
            .order_by(Permission::group_name.asc())
            .order_by(Permission::id.asc())
            .get()
            .await?;

        let viewer = offer.user::<User>();
        let viewer_is_super_admin = match viewer {
            Some(user) => user.has_role("super_admin").await?,
            None => false,
        };

        let mut grouped: BTreeMap<String, Vec<RelatedOption>> = BTreeMap::new();
        for permission in permissions {
            let allowed = match viewer {
                _ if viewer_is_super_admin => true,
                Some(user) => user.has_permission(&permission.name).await?,
                None => false,
            };

            let mut option =
                RelatedOption::new(permission.id.to_string(), &permission.label_vi).description(&permission.name);
            if !allowed {
                option = option.disabled();
            }

            grouped
                .entry(Self::group_heading(&permission.group_name).to_owned())
                .or_default()
                .push(option);
        }

        let mut options = RelatedOptions::new();
        for (heading, items) in grouped {
            options = options.group(heading, items);
        }

        Ok(options)
    }

    async fn check(&self, record: Option<&Role>, value: &Self::Value, check: &Check<'_>) -> laravel::Result<()> {
        let mut parsed = Vec::with_capacity(value.len());
        for raw in value {
            let id = raw.parse::<u64>().map_err(|_| {
                laravel::validation::InvalidInput::new().with(check.field(), "Mã quyền hạn không hợp lệ.")
            })?;
            parsed.push(id);
        }

        if let Some(actor) = check.user::<User>()
            && let Some(role) = record
            && actor.has_role(&role.name).await?
            && !actor.has_role("super_admin").await?
        {
            return Err(laravel::abort_with(
                403,
                "Bạn không thể tự chỉnh sửa quyền của vai trò mình đang nắm giữ.",
            ));
        }

        let _ = parsed;
        Ok(())
    }

    async fn save(&self, record: &Role, value: Self::Value, save: &Save<'_>) -> laravel::Result<Option<Change>> {
        let permission_ids: Vec<u64> = value.iter().filter_map(|raw| raw.parse::<u64>().ok()).collect();

        if let Some(actor) = save.user::<User>() {
            roles::sync_permissions_for_actor(actor, record.id, &permission_ids).await?;
        } else {
            roles::sync_permissions(record.id, &permission_ids).await?;
        }

        Ok(None)
    }
}

#[halogen::resource(
    model = Role,
    policy = RolePolicy,
    navigation_group = AdminNavGroup::Configuration,
    navigation_label = "Vai trò",
    record_title_attribute = Role::name
)]
impl halogen::ResourceHooks for RoleResource {
    fn form(form: Form<Role>) -> Form<Role> {
        form.components((
            TextInput::new(Role::name)
                .label("Tên vai trò")
                .required()
                .max_length(255)
                .unique(),
            CheckboxList::related("permissions", RolePermissions)
                .label("Quyền hạn")
                .columns(2)
                .bulk_toggleable(),
        ))
    }

    fn table(table: Table<Role>) -> Table<Role> {
        table.columns((
            TextColumn::new(Role::name).label("Tên vai trò").searchable().sortable(),
            TextColumn::new(Role::created_at).label("Ngày tạo"),
        ))
    }

    fn created_notification(_record: &Role) -> Option<Notification> {
        Some(Notification::new("Đã tạo vai trò").status(Status::Success))
    }

    fn saved_notification(_record: &Role) -> Option<Notification> {
        Some(Notification::new("Đã cập nhật vai trò").status(Status::Success))
    }
}
