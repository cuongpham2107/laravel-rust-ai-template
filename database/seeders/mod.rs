mod billing_e2e;
mod dispatch_billing_e2e;
mod roles;

use laravel::db::seeder;
use laravel::model::create;

use crate::actions::roles as role_actions;
use crate::models::{Role, User};

pub use billing_e2e::billing_e2e;
pub use dispatch_billing_e2e::dispatch_billing_e2e;
pub use roles::roles;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    roles().await?;

    let admin = match User::query().filter(User::email.eq("admin@tms.local")).first().await? {
        Some(existing) => existing,
        None => {
            create!(User::factory() {
                name: "Quản trị viên",
                email: "admin@tms.local",
                employee_code: Some("NV001"),
                phone: Some("0900000001"),
                password: "Admin@123456",
                is_active: true,
            })
            .await?
        }
    };

    if let Some(super_role) = Role::query().filter(Role::name.eq("super_admin")).first().await? {
        role_actions::sync_user_roles(admin.id, &[super_role.id]).await?;
    }

    Ok(())
}
