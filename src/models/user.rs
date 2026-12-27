use std::collections::HashSet;

use halogen_permissions::spatie_permission::{GrantModel, PermissionRegistrar, Subject};
use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, HasOne, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Driver;
use crate::support::permissions::permission_aliases;

const ADMIN_GUARD: &str = "admin";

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

impl User {
    /// Kiểm tra tài khoản có đang mang vai trò `role_name` hay không.
    pub async fn has_role(&self, role_name: &str) -> laravel::Result<bool> {
        let registrar = laravel::resolve::<PermissionRegistrar>().await?;
        let context = registrar.user(Subject::for_model(self, ADMIN_GUARD))?;
        context.has_role(role_name.to_owned()).await
    }

    /// Kiểm tra tài khoản có vai trò `super_admin` hay không.
    pub async fn is_super_admin(&self) -> laravel::Result<bool> {
        self.has_role("super_admin").await
    }

    /// Kiểm tra tài khoản có quyền `permission_name` hay không (`super_admin` luôn được phép).
    pub async fn has_permission(&self, permission_name: &str) -> laravel::Result<bool> {
        let registrar = laravel::resolve::<PermissionRegistrar>().await?;
        let context = registrar.user(Subject::for_model(self, ADMIN_GUARD))?;
        if context.has_role("super_admin").await? {
            return Ok(true);
        }
        let granted: HashSet<String> = context
            .get_permissions_via_roles()
            .await?
            .into_iter()
            .map(|permission| permission.grant_name().to_owned())
            .collect();
        Ok(permission_aliases(permission_name)
            .iter()
            .any(|name| granted.contains(name)))
    }

    /// Kiểm tra tài khoản có được phép vào Panel `/admin` hay không (`is_active == true` và không phải `driver`).
    pub async fn can_access_admin_panel(&self) -> laravel::Result<bool> {
        if !self.is_active {
            return Ok(false);
        }

        Ok(!self.has_role("driver").await?)
    }

    /// Xóa cache phân quyền trong request hiện tại sau khi cập nhật vai trò hoặc quyền.
    pub fn clear_rbac_cache() {}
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

    pub async fn view_trip_timeline(user: &User) -> laravel::Result<bool> {
        user.has_permission("View:DriverMonthlyKmReport").await
    }

    pub async fn view_vehicle_km_cycle(user: &User) -> laravel::Result<bool> {
        user.has_permission("View:VehicleKmCycle").await
    }

    /// Người dùng có được xem nhóm widget tài chính (Cước vận chuyển) hay không.
    pub async fn view_financial_widgets(user: &User) -> laravel::Result<bool> {
        let registrar = laravel::resolve::<PermissionRegistrar>().await?;
        let context = registrar.user(Subject::for_model(user, ADMIN_GUARD))?;
        if context.has_role("super_admin").await? {
            return Ok(true);
        }
        let granted: HashSet<String> = context
            .get_permissions_via_roles()
            .await?
            .into_iter()
            .map(|permission| permission.grant_name().to_owned())
            .collect();
        let aliases: HashSet<String> = [
            "FreightRate",
            "WaitingFeeRate",
            "FeeType",
            "FeeRate",
            "RouteTravelTime",
            "TripCharge",
            "TripSettlement",
        ]
        .into_iter()
        .flat_map(|model| {
            ["ViewAny", "View", "Create", "Update", "Delete"]
                .into_iter()
                .flat_map(move |action| permission_aliases(&format!("{action}:{model}")))
        })
        .chain(
            ["View:TripStatisticsReport", "Settle:TripSettlement"]
                .into_iter()
                .flat_map(permission_aliases),
        )
        .collect();

        Ok(granted.iter().any(|name| aliases.contains(name)))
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
