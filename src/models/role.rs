use laravel::auth::policy;
use laravel::model::{Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

/// Vai trò trong bảng `roles` của `spatie-laravel-permission` (guard `admin`).
#[model(hooks)]
pub struct Role {
    pub id: u64,
    pub name: String,
    #[default]
    pub guard_name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Hooks for Role {
    async fn creating(role: &mut Draft<Self>) -> laravel::Result<()> {
        role.set(Role::guard_name, "admin".to_owned());
        Ok(())
    }
}

pub struct RolePolicy;

#[policy]
impl RolePolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:Role").await
    }

    pub async fn view(user: &User, _role: &Role) -> laravel::Result<bool> {
        user.has_permission("View:Role").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:Role").await
    }

    pub async fn update(user: &User, role: &Role) -> laravel::Result<bool> {
        if user.has_role(&role.name).await? && !user.has_role("super_admin").await? {
            return Ok(false);
        }

        user.has_permission("Update:Role").await
    }

    pub async fn delete(user: &User, role: &Role) -> laravel::Result<bool> {
        if matches!(role.name.as_str(), "super_admin" | "driver") {
            return Ok(false);
        }

        user.has_permission("Delete:Role").await
    }
}

#[factory(Role)]
pub struct RoleFactory;

impl RoleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Role> {
        create!(Role {
            name: format!("role_{}", fake.unique().word()),
        })
    }
}
