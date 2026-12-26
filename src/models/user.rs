use std::collections::HashSet;

use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::context;
use laravel::db;
use laravel::hash::PasswordHash;
use laravel::model::{Faker, HasOne, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::Driver;

const RBAC_GENERATION_KEY: &str = "rbac.generation";

/// Tài khoản đăng nhập của nhân viên và lái xe. Hồ sơ lái xe nằm ở `Driver`.
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    pub phone: Option<String>,
    pub employee_code: Option<String>,
    #[default]
    pub is_active: bool,
    #[serde(skip)]
    pub fcm_token: Option<String>,
    pub fcm_token_updated_at: Option<Timestamp>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_one]
    pub driver: HasOne<Option<Driver>>,
}

#[derive(Clone, Serialize, Deserialize)]
struct UserRbacSnapshot {
    generation: u64,
    roles: HashSet<String>,
    permissions: HashSet<String>,
}

impl User {
    /// Kiểm tra tài khoản có đang mang vai trò `role_name` hay không.
    pub async fn has_role(&self, role_name: &str) -> laravel::Result<bool> {
        let snapshot = self.rbac_snapshot().await?;
        Ok(snapshot.roles.contains(role_name))
    }

    /// Kiểm tra tài khoản có quyền `permission_name` hay không (`super_admin` luôn được phép).
    pub async fn has_permission(&self, permission_name: &str) -> laravel::Result<bool> {
        let snapshot = self.rbac_snapshot().await?;
        if snapshot.roles.contains("super_admin") {
            return Ok(true);
        }

        Ok(snapshot.permissions.contains(permission_name))
    }

    /// Kiểm tra tài khoản có được phép vào Panel `/admin` hay không (`is_active == true` và không phải `driver`).
    pub async fn can_access_admin_panel(&self) -> laravel::Result<bool> {
        if !self.is_active {
            return Ok(false);
        }

        Ok(!self.has_role("driver").await?)
    }

    /// Xóa cache phân quyền trong request hiện tại sau khi cập nhật vai trò hoặc quyền.
    pub fn clear_rbac_cache() {
        if context::Context::current().is_some() {
            let next = context::get_hidden::<u64>(RBAC_GENERATION_KEY).unwrap_or(0) + 1;
            context::add_hidden(RBAC_GENERATION_KEY, next);
        }
    }

    async fn rbac_snapshot(&self) -> laravel::Result<UserRbacSnapshot> {
        let in_context = context::Context::current().is_some();
        let generation = if in_context {
            context::get_hidden::<u64>(RBAC_GENERATION_KEY).unwrap_or(0)
        } else {
            0
        };
        let cache_key = format!("rbac.user.{}", self.id);

        if in_context
            && let Some(cached) = context::get_hidden::<UserRbacSnapshot>(&cache_key)
            && cached.generation == generation
        {
            return Ok(cached);
        }

        let user_id = i64::try_from(self.id)?;
        let rows: Vec<(String, String)> = db::query!(
            "SELECT 'r'::text AS kind, r.name::text AS item
             FROM roles r
             INNER JOIN user_roles ur ON ur.role_id = r.id
             WHERE ur.user_id = {user_id}
             UNION ALL
             SELECT 'p'::text AS kind, p.name::text AS item
             FROM permissions p
             INNER JOIN role_permissions rp ON rp.permission_id = p.id
             INNER JOIN user_roles ur ON ur.role_id = rp.role_id
             WHERE ur.user_id = {user_id}"
        )
        .select_as()
        .await?;

        let mut roles = HashSet::new();
        let mut permissions = HashSet::new();
        for (kind, item) in rows {
            if kind == "r" {
                roles.insert(item);
            } else {
                permissions.insert(item);
            }
        }

        let snapshot = UserRbacSnapshot {
            generation,
            roles,
            permissions,
        };
        if in_context {
            context::add_hidden(&cache_key, &snapshot);
        }

        Ok(snapshot)
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        Ok(user.has_permission("View:StaffAccounts").await? || user.has_permission("ViewAny:User").await?)
    }

    pub async fn view(user: &User, _target: &User) -> laravel::Result<bool> {
        Ok(user.has_permission("View:StaffAccounts").await? || user.has_permission("View:User").await?)
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        Ok(user.has_permission("Manage:StaffAccounts").await? || user.has_permission("Create:User").await?)
    }

    pub async fn update(user: &User, _target: &User) -> laravel::Result<bool> {
        Ok(user.has_permission("Manage:StaffAccounts").await? || user.has_permission("Update:User").await?)
    }

    pub async fn delete(user: &User, target: &User) -> laravel::Result<bool> {
        if user.id == target.id {
            return Ok(false);
        }

        user.has_permission("Delete:User").await
    }

    pub async fn view_staff_accounts(user: &User) -> laravel::Result<bool> {
        Ok(user.has_permission("View:StaffAccounts").await? || user.has_permission("ViewAny:User").await?)
    }

    pub async fn manage_staff_accounts(user: &User) -> laravel::Result<bool> {
        Ok(user.has_permission("Manage:StaffAccounts").await? || user.has_permission("Update:User").await?)
    }
}

pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    pub async fn view_panel(user: &User) -> laravel::Result<bool> {
        user.can_access_admin_panel().await
    }

    pub async fn view_dashboard(user: &User) -> laravel::Result<bool> {
        user.has_permission("View:Dashboard").await
    }

    pub async fn view_dispatch_board(user: &User) -> laravel::Result<bool> {
        if user.has_permission("View:VehicleDispatchBoard").await? {
            return Ok(true);
        }

        Ok(user.has_permission("ViewAny:Order").await? && user.has_permission("ViewAny:Trip").await?)
    }

    pub async fn view_activity_log(user: &User) -> laravel::Result<bool> {
        user.has_permission("View:ActivityLog").await
    }

    pub async fn view_google_map(user: &User) -> laravel::Result<bool> {
        user.has_permission("View:GoogleMapTracking").await
    }

    pub async fn view_trip_statistics(user: &User) -> laravel::Result<bool> {
        user.has_permission("View:TripStatisticsReport").await
    }

    pub async fn view_driver_duty_report(user: &User) -> laravel::Result<bool> {
        user.has_permission("View:DriverDutyReport").await
    }

    pub async fn view_driver_monthly_km_report(user: &User) -> laravel::Result<bool> {
        user.has_permission("View:DriverMonthlyKmReport").await
    }

    pub async fn view_driver_timesheet_report(user: &User) -> laravel::Result<bool> {
        user.has_permission("View:DriverTimesheetReport").await
    }

    pub async fn view_vehicle_km_report(user: &User) -> laravel::Result<bool> {
        user.has_permission("View:VehicleKmReport").await
    }

    pub async fn view_vehicle_km_cycle(user: &User) -> laravel::Result<bool> {
        user.has_permission("View:VehicleKmCycle").await
    }

    /// Người dùng có được xem nhóm widget tài chính (Cước vận chuyển) hay không.
    pub async fn view_financial_widgets(user: &User) -> laravel::Result<bool> {
        if user.has_role("super_admin").await? {
            return Ok(true);
        }

        let user_id = i64::try_from(user.id)?;
        let count: Option<i64> = db::query!(
            "SELECT COUNT(*)
             FROM user_roles ur
             INNER JOIN role_permissions rp ON rp.role_id = ur.role_id
             INNER JOIN permissions p ON p.id = rp.permission_id
             WHERE ur.user_id = {user_id} AND p.group_name = 'Cước vận chuyển'"
        )
        .scalar()
        .await?;

        Ok(count.unwrap_or(0) > 0)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn active(self) -> Self {
        self.state(|user, _| user.is_active(true))
    }
}
