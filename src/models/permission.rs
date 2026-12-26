use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// Quyền chi tiết gắn với tài nguyên hoặc trang quản trị (ví dụ `ViewAny:Order`).
#[model]
pub struct Permission {
    pub id: u64,
    pub name: String,
    pub group_name: String,
    pub label_vi: String,
    pub created_at: Timestamp,
}

#[factory(Permission)]
pub struct PermissionFactory;

impl PermissionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Permission> {
        let key = fake.unique().word();
        create!(Permission {
            name: format!("ViewAny:{key}"),
            group_name: "Vận hành",
            label_vi: format!("Xem {key}"),
        })
    }
}
