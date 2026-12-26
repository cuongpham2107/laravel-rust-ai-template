use laravel::auth::policy;
use laravel::db::Condition;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{CustomerLocation, User};

/// Khách hàng thuê vận chuyển, kèm phần trăm phụ phí nhiên liệu và phần trăm cước khi hủy chuyến.
#[model]
pub struct Customer {
    pub id: u64,
    pub code: String,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub contact_person: Option<String>,
    pub tax_code: Option<String>,
    #[default]
    pub fuel_adjustment_percent: Decimal,
    #[default]
    pub cancel_trip_percent: Decimal,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[has_many]
    pub customer_locations: HasMany<CustomerLocation>,
}

impl Customer {
    pub fn is_not_deleted() -> Condition {
        Self::deleted_at.is_null()
    }
}

pub struct CustomerPolicy;

#[policy]
impl CustomerPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission("ViewAny:Customer").await
    }

    pub async fn view(user: &User, _customer: &Customer) -> laravel::Result<bool> {
        user.has_permission("View:Customer").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission("Create:Customer").await
    }

    pub async fn update(user: &User, _customer: &Customer) -> laravel::Result<bool> {
        user.has_permission("Update:Customer").await
    }

    pub async fn delete(user: &User, _customer: &Customer) -> laravel::Result<bool> {
        user.has_permission("Delete:Customer").await
    }
}

#[factory(Customer)]
pub struct CustomerFactory;

impl CustomerFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Customer> {
        create!(Customer {
            code: fake.unique().alphanumeric(8),
            name: fake.company(),
        })
    }
}
