use laravel::model::{Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// Quyền trong bảng `permissions` của `spatie-laravel-permission` (guard `admin`), gồm cả tên quyền nghiệp vụ và tên ability của Halogen.
#[model(hooks)]
pub struct Permission {
    pub id: u64,
    pub name: String,
    #[default]
    pub guard_name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Hooks for Permission {
    async fn creating(permission: &mut Draft<Self>) -> laravel::Result<()> {
        permission.set(Permission::guard_name, "admin".to_owned());
        Ok(())
    }
}

#[factory(Permission)]
pub struct PermissionFactory;

impl PermissionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Permission> {
        let key = fake.unique().word();
        create!(Permission {
            name: format!("ViewAny:{key}"),
        })
    }
}
